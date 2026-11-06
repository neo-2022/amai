//! Config-driven freshness decay for memory_items.
//!
//! Freshness describes the age of evidence, not retention. Protected evidence is never
//! decayed or moved to pending_review by this worker. Score changes and review transitions
//! are written to the standard forgetting audit log in the same SQL statement.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use tokio_postgres::{Client, Row};

const CONFIG_RELATIVE_PATH: &str = "config/memory_item_freshness.toml";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct DecayPolicyConfig {
    code: String,
    enabled: bool,
    half_life_days: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct MemoryItemFreshnessConfig {
    contract_version: String,
    minimum_item_age_hours: i64,
    minimum_decay_interval_hours: i64,
    minimum_score_delta: f64,
    minimum_freshness_score: f64,
    pending_review_threshold: f64,
    batch_limit: i64,
    eligible_retention_classes: Vec<String>,
    review_retention_classes: Vec<String>,
    eligible_truth_states: Vec<String>,
    eligible_lifecycle_states: Vec<String>,
    eligible_visibility_scopes: Vec<String>,
    excluded_item_kinds: Vec<String>,
    protected_derivation_kinds: Vec<String>,
    protected_retention_classes: Vec<String>,
    protected_decay_policies: Vec<String>,
    decay_policies: Vec<DecayPolicyConfig>,
}

impl MemoryItemFreshnessConfig {
    fn load() -> Result<Self> {
        let root = crate::config::discover_repo_root(None)?;
        let path = root.join(CONFIG_RELATIVE_PATH);
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let config: Self =
            toml::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        if self.contract_version.trim().is_empty() {
            bail!("memory-item freshness contract_version must not be empty");
        }
        if self.minimum_item_age_hours < 0
            || self.minimum_decay_interval_hours < 1
            || self.batch_limit < 1
            || !self.minimum_score_delta.is_finite()
            || self.minimum_score_delta <= 0.0
            || self.minimum_score_delta > 1.0
            || !self.minimum_freshness_score.is_finite()
            || !(0.0..=1.0).contains(&self.minimum_freshness_score)
            || !self.pending_review_threshold.is_finite()
            || !(0.0..=1.0).contains(&self.pending_review_threshold)
        {
            bail!("memory-item freshness limits are invalid");
        }

        for (field, values) in [
            (
                "eligible_retention_classes",
                &self.eligible_retention_classes,
            ),
            ("review_retention_classes", &self.review_retention_classes),
            ("eligible_truth_states", &self.eligible_truth_states),
            ("eligible_lifecycle_states", &self.eligible_lifecycle_states),
            (
                "eligible_visibility_scopes",
                &self.eligible_visibility_scopes,
            ),
            ("excluded_item_kinds", &self.excluded_item_kinds),
            (
                "protected_derivation_kinds",
                &self.protected_derivation_kinds,
            ),
            (
                "protected_retention_classes",
                &self.protected_retention_classes,
            ),
            ("protected_decay_policies", &self.protected_decay_policies),
        ] {
            if values.is_empty() || values.iter().any(|value| value.trim().is_empty()) {
                bail!("memory-item freshness {field} must contain non-empty values");
            }
        }

        if self.review_retention_classes.iter().any(|class| {
            !self
                .eligible_retention_classes
                .iter()
                .any(|eligible| eligible == class)
        }) {
            bail!("review_retention_classes must be a subset of eligible_retention_classes");
        }
        if self.eligible_retention_classes.iter().any(|class| {
            self.protected_retention_classes
                .iter()
                .any(|protected| protected == class)
        }) {
            bail!("protected retention classes cannot be freshness-decay eligible");
        }

        let mut seen = std::collections::HashSet::new();
        for policy in &self.decay_policies {
            if policy.code.trim().is_empty() || !seen.insert(policy.code.as_str()) {
                bail!("decay policy codes must be non-empty and unique");
            }
            if policy.enabled
                && (!policy.half_life_days.is_finite() || policy.half_life_days <= 0.0)
            {
                bail!("enabled decay policies require a positive finite half-life");
            }
            if !policy.enabled && policy.half_life_days < 0.0 {
                bail!("disabled decay policy half-lives must not be negative");
            }
            if policy.enabled
                && self
                    .protected_decay_policies
                    .iter()
                    .any(|protected| protected == &policy.code)
            {
                bail!("protected decay policies cannot be enabled");
            }
        }

        let enabled_count = self
            .decay_policies
            .iter()
            .filter(|policy| policy.enabled)
            .count();
        if enabled_count == 0 {
            bail!("at least one decay policy must be enabled");
        }
        Ok(())
    }

    fn enabled_policies(&self) -> Vec<&DecayPolicyConfig> {
        self.decay_policies
            .iter()
            .filter(|policy| policy.enabled)
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct MemoryItemFreshnessDecayReport {
    pub contract_version: String,
    pub policies_enabled: usize,
    pub items_updated: usize,
    pub items_score_decayed: usize,
    pub items_marked_pending_review: usize,
    pub batch_limit_reached: bool,
}

#[derive(Debug)]
struct FreshnessUpdate {
    previous_score: f64,
    new_score: f64,
    previous_state: String,
    new_state: String,
}

fn freshness_update_from_row(row: &Row) -> FreshnessUpdate {
    FreshnessUpdate {
        previous_score: row.get(1),
        new_score: row.get(2),
        previous_state: row.get(3),
        new_state: row.get(4),
    }
}

/// Applies one global, bounded decay batch. The update and associated audit rows are atomic.
pub async fn run_memory_item_freshness_decay_pass(
    client: &Client,
) -> Result<MemoryItemFreshnessDecayReport> {
    let config = MemoryItemFreshnessConfig::load()?;
    let policies = config.enabled_policies();
    let policies_enabled = policies.len();
    let policy_codes = policies
        .iter()
        .map(|policy| policy.code.clone())
        .collect::<Vec<_>>();
    let half_life_days = policies
        .iter()
        .map(|policy| policy.half_life_days)
        .collect::<Vec<_>>();

    let query = r#"
        WITH candidates AS MATERIALIZED (
            SELECT
                mi.memory_item_id,
                p.code AS project_code,
                n.code AS namespace_code,
                mi.freshness_score AS previous_score,
                mi.consolidation_status AS previous_state,
                mi.truth_state,
                mi.retention_class,
                mi.decay_policy,
                mi.derivation_kind,
                mi.title,
                policy.half_life_days,
                decay.next_score,
                CASE
                    WHEN mi.truth_state = 'current'
                     AND mi.retention_class = ANY($12::text[])
                     AND decay.next_score < $11::double precision
                    THEN 'pending_review'
                    ELSE mi.consolidation_status
                END AS next_state
            FROM ami.memory_items mi
            JOIN ami.projects p ON p.project_id = mi.project_id
            JOIN ami.namespaces n
              ON n.project_id = p.project_id
             AND n.namespace_id = mi.namespace_id
            JOIN UNNEST($1::text[], $2::double precision[])
                 AS policy(policy_code, half_life_days)
              ON policy.policy_code = mi.decay_policy
            CROSS JOIN LATERAL (
                SELECT GREATEST(
                    $10::double precision,
                    LEAST(
                        1.0,
                        mi.freshness_score * power(
                            0.5,
                            EXTRACT(EPOCH FROM (clock_timestamp() - mi.freshness_updated_at))
                            / 86400.0 / policy.half_life_days
                        )
                    )
                ) AS next_score
            ) decay
            WHERE mi.consolidation_status = 'active'
              AND mi.import_packet_id IS NULL
              AND mi.source_project_id IS NULL
              AND mi.retention_class = ANY($3::text[])
              AND mi.truth_state = ANY($5::text[])
              AND mi.lifecycle_state = ANY($6::text[])
              AND mi.visibility_scope = ANY($7::text[])
              AND NOT (mi.item_kind = ANY($8::text[]))
              AND NOT (mi.derivation_kind = ANY($4::text[]))
              AND NOT (mi.retention_class = ANY($9::text[]))
              AND NOT (mi.decay_policy = ANY($13::text[]))
              AND (mi.truth_state <> 'quarantined')
              AND mi.freshness_updated_at <=
                  now() - ($14::bigint * interval '1 hour')
              AND mi.created_at <= now() - ($15::bigint * interval '1 hour')
              AND (
                    mi.freshness_score - decay.next_score >= $16::double precision
                 OR (
                        mi.truth_state = 'current'
                    AND mi.retention_class = ANY($12::text[])
                    AND mi.freshness_score < $11::double precision
                 )
                 OR (
                        mi.truth_state = 'current'
                    AND mi.retention_class = ANY($12::text[])
                    AND mi.freshness_score >= $11::double precision
                    AND decay.next_score < $11::double precision
                 )
              )
            ORDER BY mi.freshness_updated_at, mi.memory_item_id
            LIMIT $17::bigint
            FOR UPDATE OF mi SKIP LOCKED
        ),
        updated AS (
            UPDATE ami.memory_items mi
            SET freshness_score = c.next_score,
                freshness_updated_at = clock_timestamp(),
                consolidation_status = c.next_state
            FROM candidates c
            WHERE mi.memory_item_id = c.memory_item_id
            RETURNING
                mi.memory_item_id,
                mi.freshness_score AS new_score,
                mi.consolidation_status AS new_state
        ),
        annotated AS (
            SELECT
                c.memory_item_id,
                c.project_code,
                c.namespace_code,
                c.previous_score,
                u.new_score,
                c.previous_state,
                u.new_state,
                c.retention_class,
                c.decay_policy,
                c.derivation_kind,
                c.title,
                c.half_life_days
            FROM candidates c
            JOIN updated u USING (memory_item_id)
        ),
        audit AS (
            INSERT INTO ami.forgetting_audit_log
                (memory_item_id, action, previous_state, new_state, reason,
                 retention_class, decay_policy, project_code, namespace_code)
            SELECT
                memory_item_id,
                CASE
                    WHEN previous_state <> 'pending_review' AND new_state = 'pending_review'
                    THEN 'revalidate_stale'
                    ELSE 'freshness_decay'
                END,
                previous_state,
                new_state,
                format(
                    'Configured memory-item freshness half-life %s days; score %s -> %s; derivation=%s; title=%s',
                    half_life_days,
                    to_char(previous_score, 'FM0.0000'),
                    to_char(new_score, 'FM0.0000'),
                    derivation_kind,
                    left(title, 100)
                ),
                retention_class,
                decay_policy,
                project_code,
                namespace_code
            FROM annotated
            RETURNING memory_item_id
        )
        SELECT
            a.memory_item_id,
            a.previous_score,
            a.new_score,
            a.previous_state,
            a.new_state
        FROM annotated a
        JOIN audit USING (memory_item_id)
        ORDER BY a.project_code, a.namespace_code, a.memory_item_id
    "#;

    let rows = client
        .query(
            query,
            &[
                &policy_codes,
                &half_life_days,
                &config.eligible_retention_classes,
                &config.protected_derivation_kinds,
                &config.eligible_truth_states,
                &config.eligible_lifecycle_states,
                &config.eligible_visibility_scopes,
                &config.excluded_item_kinds,
                &config.protected_retention_classes,
                &config.minimum_freshness_score,
                &config.pending_review_threshold,
                &config.review_retention_classes,
                &config.protected_decay_policies,
                &config.minimum_decay_interval_hours,
                &config.minimum_item_age_hours,
                &config.minimum_score_delta,
                &config.batch_limit,
            ],
        )
        .await
        .context("memory-item freshness decay batch failed")?;

    let updates = rows
        .iter()
        .map(freshness_update_from_row)
        .collect::<Vec<_>>();
    let items_score_decayed = updates
        .iter()
        .filter(|item| item.new_score < item.previous_score)
        .count();
    let items_marked_pending_review = updates
        .iter()
        .filter(|item| {
            item.previous_state != "pending_review" && item.new_state == "pending_review"
        })
        .count();
    Ok(MemoryItemFreshnessDecayReport {
        contract_version: config.contract_version.clone(),
        policies_enabled,
        items_updated: updates.len(),
        items_score_decayed,
        items_marked_pending_review,
        batch_limit_reached: updates.len() >= config.batch_limit as usize,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use crate::postgres::{
        bootstrap_schema, connect_admin, ensure_namespace, ensure_workspace, get_project_by_code,
        upsert_project,
    };
    use serde_json::json;
    use std::time::{SystemTime, UNIX_EPOCH};
    use uuid::Uuid;

    fn isolated_test_database_dsn(source: &str) -> Result<String> {
        let (base, query) = source
            .split_once('?')
            .map_or((source, None), |(base, query)| (base, Some(query)));
        let (authority, _) = base
            .rsplit_once('/')
            .context("PostgreSQL test DSN must include a database path")?;
        if !authority.starts_with("postgres://") && !authority.starts_with("postgresql://") {
            bail!("PostgreSQL test DSN must use a postgres:// or postgresql:// URI");
        }
        Ok(format!(
            "{authority}/amai_test{}",
            query.map_or_else(String::new, |query| format!("?{query}"))
        ))
    }

    async fn insert_test_item(
        client: &Client,
        project_code: &str,
        namespace_code: &str,
        suffix: &str,
        index: i32,
        derivation_kind: &str,
        retention_class: &str,
        decay_policy: &str,
        truth_state: &str,
        freshness_score: f64,
        age_days: i64,
        freshness_age_days: i64,
    ) -> Result<Uuid> {
        let title = format!("Freshness proof {suffix} item {index}");
        let source_event = format!("freshness-event-{suffix}-{index}");
        let row = client
            .query_one(
                r#"
                INSERT INTO ami.memory_items (
                    workspace_id, project_id, namespace_id, visibility_scope,
                    item_kind, identity_key, title, summary, body, sensitivity_class,
                    truth_state, trust_state, verification_state, lifecycle_state,
                    source_event_ids, derivation_kind, freshness_score, retention_class,
                    decay_policy, consolidation_status, created_at, updated_at,
                    freshness_updated_at, metadata
                )
                SELECT
                    w.workspace_id, p.project_id, n.namespace_id, p.visibility_scope,
                    'fact', $3, $4, $4, $4, 'internal',
                    $8, 'verified', 'verified', 'hot',
                    jsonb_build_array($5::text), $6, $9, $7,
                    $10, 'active', now() - ($11::bigint * interval '1 day'),
                    now() - ($11::bigint * interval '1 day'),
                    now() - ($13::bigint * interval '1 day'),
                    $12::jsonb
                FROM ami.projects p
                JOIN ami.workspaces w ON w.workspace_id = p.workspace_id
                JOIN ami.namespaces n ON n.project_id = p.project_id
                WHERE p.code = $1 AND n.code = $2
                RETURNING memory_item_id
                "#,
                &[
                    &project_code,
                    &namespace_code,
                    &format!("freshness-{suffix}-{index}"),
                    &title,
                    &source_event,
                    &derivation_kind,
                    &retention_class,
                    &truth_state,
                    &freshness_score,
                    &decay_policy,
                    &age_days,
                    &json!({"proof":"memory_item_freshness_decay"}),
                    &freshness_age_days,
                ],
            )
            .await?;
        Ok(row.get(0))
    }

    #[test]
    fn config_requires_safe_decay_policies_and_valid_limits() -> Result<()> {
        let config = MemoryItemFreshnessConfig::load()?;
        assert_eq!(config.contract_version, "memory-item-freshness-v1");
        let enabled = config.enabled_policies();
        assert!(!enabled.is_empty());
        assert!(enabled.iter().all(|policy| {
            !config
                .protected_decay_policies
                .iter()
                .any(|protected| protected == &policy.code)
        }));

        let mut unsafe_config = config.clone();
        unsafe_config.decay_policies.push(DecayPolicyConfig {
            code: "retain_forever_extra".to_string(),
            enabled: true,
            half_life_days: 30.0,
        });
        unsafe_config
            .protected_decay_policies
            .push("retain_forever_extra".to_string());
        assert!(unsafe_config.validate().is_err());
        Ok(())
    }

    #[tokio::test]
    async fn item_freshness_decays_with_configured_half_life_and_protected_items_stay_unchanged()
    -> Result<()> {
        let mut cfg = AppConfig::from_env().expect("isolated test environment must load");
        cfg.postgres_dsn = isolated_test_database_dsn(&cfg.postgres_dsn)?;
        cfg.app_postgres_dsn = isolated_test_database_dsn(&cfg.app_postgres_dsn)?;
        cfg.pg_db = "amai_test".to_string();
        assert!(
            cfg.postgres_dsn
                .split('?')
                .next()
                .is_some_and(|dsn| dsn.ends_with("/amai_test"))
        );
        let client = connect_admin(&cfg).await?;
        bootstrap_schema(&client, &cfg).await?;

        client.batch_execute("BEGIN").await?;
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_nanos()
            .to_string();
        let workspace = format!("freshness_ws_{suffix}");
        let project = format!("freshness_project_{suffix}");
        let namespace = format!("freshness_ns_{suffix}");
        let root = format!("/tmp/{project}");
        std::fs::create_dir_all(&root)?;

        let result: Result<()> = async {
            ensure_workspace(&client, &workspace, "Memory item freshness proof", "active").await?;
            upsert_project(
                &client, &project, "Memory item freshness proof", &root, Some("main"),
                &workspace, "project_shared", "local_strict",
            ).await?;
            let project_record = get_project_by_code(&client, &project).await?;
            ensure_namespace(
                &client, project_record.project_id, &namespace, None, "local_strict",
            ).await?;

            let standard = insert_test_item(&client, &project, &namespace, &suffix, 1, "extract", "standard", "standard", "current", 0.8, 100, 90).await?;
            let stale_current = insert_test_item(&client, &project, &namespace, &suffix, 2, "extract", "standard", "standard", "current", 0.08, 100, 90).await?;
            let aggressive = insert_test_item(&client, &project, &namespace, &suffix, 3, "summary", "standard", "aggressive", "proposed", 0.8, 40, 30).await?;
            let protected_derivation = insert_test_item(&client, &project, &namespace, &suffix, 4, "operator_write", "standard", "standard", "current", 0.8, 100, 90).await?;
            let protected_retention = insert_test_item(&client, &project, &namespace, &suffix, 5, "extract", "durable", "standard", "current", 0.8, 100, 90).await?;
            let protected_policy = insert_test_item(&client, &project, &namespace, &suffix, 6, "extract", "ephemeral", "retain_forever", "current", 0.8, 100, 90).await?;
            let disabled_policy = insert_test_item(&client, &project, &namespace, &suffix, 7, "extract", "standard", "none", "proposed", 0.8, 100, 90).await?;
            let recent = insert_test_item(&client, &project, &namespace, &suffix, 8, "extract", "standard", "standard", "current", 0.8, 1, 1).await?;

            let standard_anchor: i64 = client.query_one("SELECT EXTRACT(EPOCH FROM freshness_updated_at)::bigint FROM ami.memory_items WHERE memory_item_id=$1", &[&standard]).await?.get(0);
            let recent_anchor: i64 = client.query_one("SELECT EXTRACT(EPOCH FROM freshness_updated_at)::bigint FROM ami.memory_items WHERE memory_item_id=$1", &[&recent]).await?.get(0);
            let report = run_memory_item_freshness_decay_pass(&client).await?;
            assert!(report.items_updated >= 3);
            assert!(report.items_score_decayed >= 3);
            assert!(report.items_marked_pending_review >= 1);

            let standard_row = client.query_one("SELECT freshness_score, consolidation_status FROM ami.memory_items WHERE memory_item_id=$1", &[&standard]).await?;
            assert!((standard_row.get::<_, f64>(0) - 0.4).abs() < 0.002);
            assert_eq!(standard_row.get::<_, String>(1), "active");

            let stale_row = client.query_one("SELECT freshness_score, consolidation_status FROM ami.memory_items WHERE memory_item_id=$1", &[&stale_current]).await?;
            assert!((stale_row.get::<_, f64>(0) - 0.04).abs() < 0.002);
            assert_eq!(stale_row.get::<_, String>(1), "pending_review");

            let aggressive_row = client.query_one("SELECT freshness_score, consolidation_status FROM ami.memory_items WHERE memory_item_id=$1", &[&aggressive]).await?;
            assert!((aggressive_row.get::<_, f64>(0) - 0.4).abs() < 0.002);
            assert_eq!(aggressive_row.get::<_, String>(1), "active");

            for protected_id in [protected_derivation, protected_retention, protected_policy, disabled_policy] {
                let row = client.query_one("SELECT freshness_score, consolidation_status, EXTRACT(EPOCH FROM freshness_updated_at)::bigint FROM ami.memory_items WHERE memory_item_id=$1", &[&protected_id]).await?;
                assert!((row.get::<_, f64>(0)-0.8).abs()<f64::EPSILON);
                assert_eq!(row.get::<_, String>(1), "active");
                assert_eq!(row.get::<_, i64>(2), standard_anchor);
            }
            let recent_row = client.query_one("SELECT freshness_score, consolidation_status, EXTRACT(EPOCH FROM freshness_updated_at)::bigint FROM ami.memory_items WHERE memory_item_id=$1", &[&recent]).await?;
            assert!((recent_row.get::<_, f64>(0)-0.8).abs()<f64::EPSILON);
            assert_eq!(recent_row.get::<_, String>(1), "active");
            assert_eq!(recent_row.get::<_, i64>(2), recent_anchor);

            let audit_rows: i64 = client.query_one(
                "SELECT COUNT(*)::bigint FROM ami.forgetting_audit_log WHERE project_code=$1 AND namespace_code=$2 AND action IN ('freshness_decay','revalidate_stale')",
                &[&project, &namespace],
            ).await?.get(0);
            // The decay pass is intentionally global and may also audit eligible rows
            // from other fixture projects in the shared isolated database. This test's
            // project-scoped query should account for the three eligible rows inserted
            // above, not the global report total.
            assert!(
                audit_rows >= 3,
                "the three eligible test items must each have an audit row; got {audit_rows}"
            );
            let transition_rows: i64 = client.query_one(
                "SELECT COUNT(*)::bigint FROM ami.forgetting_audit_log WHERE project_code=$1 AND namespace_code=$2 AND action='revalidate_stale' AND new_state='pending_review'",
                &[&project, &namespace],
            ).await?.get(0);
            assert!(transition_rows >= 1);

            let second = run_memory_item_freshness_decay_pass(&client).await?;
            assert_eq!(second.items_updated, 0, "the minimum interval must make the decay pass idempotent within the interval");
            Ok(())
        }.await;

        let rollback = client.batch_execute("ROLLBACK").await;
        let _ = std::fs::remove_dir_all(&root);
        result?;
        rollback?;
        Ok(())
    }
}

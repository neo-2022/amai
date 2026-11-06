//! Deterministic episode summarization for durable memory cards.
//!
//! The summarizer creates derived, unverified digests. It never updates or deletes
//! source memory_items and stores links to every source item and event.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs;
use tokio_postgres::{Client, Row};
use uuid::Uuid;

use crate::postgres;

const CONFIG_RELATIVE_PATH: &str = "config/memory_summarization.toml";

const ITEM_GROUP_EXPRESSION: &str = r#"
COALESCE(
    (
        SELECT 'metadata:' || grouping_key.key_name || ':' ||
               NULLIF(BTRIM(mi.metadata ->> grouping_key.key_name), '')
        FROM UNNEST($3::text[]) WITH ORDINALITY AS grouping_key(key_name, ordinal)
        WHERE jsonb_typeof(mi.metadata -> grouping_key.key_name) IN ('string', 'number')
          AND NULLIF(BTRIM(mi.metadata ->> grouping_key.key_name), '') IS NOT NULL
        ORDER BY grouping_key.ordinal
        LIMIT 1
    ),
    CASE
        WHEN NULLIF(BTRIM(mi.correlation_id), '') IS NOT NULL
        THEN 'correlation:' || BTRIM(mi.correlation_id)
        ELSE NULL
    END
)
"#;

// Includes source content, eligibility and provenance fields. Volatile access/freshness scores
// are deliberately excluded because they decay independently from the underlying evidence.
const ITEM_FINGERPRINT_EXPRESSION: &str = r#"
md5(jsonb_build_array(
    mi.item_kind,
    mi.title,
    COALESCE(mi.summary, ''),
    COALESCE(mi.body, ''),
    mi.truth_state,
    mi.verification_state,
    mi.lifecycle_state,
    mi.sensitivity_class,
    mi.visibility_scope,
    mi.owner_agent_id::text,
    mi.source_event_ids,
    mi.artifact_refs,
    mi.message_refs,
    mi.evidence_span,
    mi.observed_at_epoch_ms,
    mi.recorded_at_epoch_ms,
    mi.created_at,
    mi.retention_class,
    mi.decay_policy,
    mi.metadata,
    mi.consolidation_status,
    mi.superseded_by_memory_item_id
)::text)
"#;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct EpisodeSummarizationConfig {
    summary_version: String,
    metadata_grouping_keys: Vec<String>,
    eligible_item_kinds: Vec<String>,
    eligible_truth_states: Vec<String>,
    eligible_verification_states: Vec<String>,
    eligible_lifecycle_states: Vec<String>,
    eligible_sensitivity_classes: Vec<String>,
    eligible_visibility_scopes: Vec<String>,
    min_source_items: i64,
    min_episode_age_days: i64,
    max_groups_per_run: i64,
    max_scopes_per_run: i64,
    max_source_items_per_episode: i64,
    max_digest_items: usize,
    max_item_text_chars: usize,
    max_summary_chars: usize,
    max_provenance_values: usize,
}

impl EpisodeSummarizationConfig {
    fn load() -> Result<Self> {
        let repo_root = crate::config::discover_repo_root(None)?;
        let path = repo_root.join(CONFIG_RELATIVE_PATH);
        let content = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let config: Self = toml::from_str(&content)
            .with_context(|| format!("failed to parse {}", path.display()))?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        if self.summary_version.trim().is_empty() {
            bail!("memory summarization summary_version must not be empty");
        }
        for (name, values) in [
            ("metadata_grouping_keys", &self.metadata_grouping_keys),
            ("eligible_item_kinds", &self.eligible_item_kinds),
            ("eligible_truth_states", &self.eligible_truth_states),
            (
                "eligible_verification_states",
                &self.eligible_verification_states,
            ),
            ("eligible_lifecycle_states", &self.eligible_lifecycle_states),
            (
                "eligible_sensitivity_classes",
                &self.eligible_sensitivity_classes,
            ),
            (
                "eligible_visibility_scopes",
                &self.eligible_visibility_scopes,
            ),
        ] {
            if values.is_empty() || values.iter().any(|value| value.trim().is_empty()) {
                bail!("memory summarization {name} must contain non-empty values");
            }
        }
        // memory_cards search does not enforce sensitivity-level access at read time.
        // Until it does, only public-only source groups may materialize as summary cards.
        if self
            .eligible_sensitivity_classes
            .iter()
            .any(|value| value != "public")
        {
            bail!(
                "episode summaries may only include public source records until memory-card retrieval enforces sensitivity scopes"
            );
        }
        if self.min_source_items < 2
            || self.min_episode_age_days < 0
            || self.max_groups_per_run < 1
            || self.max_scopes_per_run < 1
            || self.max_source_items_per_episode < self.min_source_items
            || self.max_digest_items == 0
            || self.max_item_text_chars == 0
            || self.max_summary_chars == 0
            || self.max_provenance_values < self.max_source_items_per_episode as usize
        {
            bail!("memory summarization limits are inconsistent");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct EpisodeSummarizationReport {
    pub contract_version: String,
    pub algorithm: String,
    pub summary_version: String,
    pub project_code: String,
    pub namespace_code: String,
    pub lock_acquired: bool,
    pub eligible_groups: usize,
    pub summaries_created: usize,
    pub summaries_refreshed: usize,
    pub summaries_retracted_for_ineligible_sources: usize,
    pub source_items_summarized: usize,
    pub digest_items_included: usize,
    pub oversized_groups_deferred: i64,
    pub groups_changed_during_read: usize,
    pub summary_card_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct EpisodeSummarizationSweepReport {
    pub contract_version: String,
    pub scopes_considered: usize,
    pub scopes_locked: usize,
    pub scopes_skipped_due_to_lock: usize,
    pub summaries_created: usize,
    pub summaries_refreshed: usize,
    pub summaries_retracted_for_ineligible_sources: usize,
    pub source_items_summarized: usize,
    pub oversized_groups_deferred: i64,
    pub groups_changed_during_read: usize,
    pub scope_failures: Vec<String>,
}

#[derive(Debug)]
struct EpisodeGroup {
    group_key: String,
    sensitivity_class: String,
    visibility_scope: String,
    owner_agent_id: Option<Uuid>,
    item_count: i64,
    source_signature: String,
    first_created_at: String,
    last_created_at: String,
    first_observed_at_epoch_ms: Option<i64>,
    last_recorded_at_epoch_ms: Option<i64>,
    prior_summary_id: Option<Uuid>,
}

#[derive(Debug)]
struct EpisodeSource {
    memory_item_id: Uuid,
    item_kind: String,
    title: String,
    summary: String,
    body: String,
    sensitivity_class: String,
    truth_state: String,
    verification_state: String,
    source_event_ids: Vec<String>,
    artifact_refs: Vec<String>,
    message_refs: Vec<String>,
    evidence_span: Value,
    observed_at_epoch_ms: Option<i64>,
    recorded_at_epoch_ms: Option<i64>,
    created_at: String,
}

pub async fn run_episode_summarization(
    client: &Client,
    project_code: &str,
    namespace_code: &str,
) -> Result<EpisodeSummarizationReport> {
    let config = EpisodeSummarizationConfig::load()?;
    run_episode_summarization_with_config(client, &config, project_code, namespace_code).await
}

async fn run_episode_summarization_with_config(
    client: &Client,
    config: &EpisodeSummarizationConfig,
    project_code: &str,
    namespace_code: &str,
) -> Result<EpisodeSummarizationReport> {
    client
        .batch_execute("BEGIN")
        .await
        .context("episode summarization failed to begin transaction")?;

    let result =
        run_episode_summarization_transaction(client, config, project_code, namespace_code).await;

    match result {
        Ok(report) => {
            if let Err(error) = client.batch_execute("COMMIT").await {
                let _ = client.batch_execute("ROLLBACK").await;
                return Err(error).context("episode summarization failed to commit");
            }
            Ok(report)
        }
        Err(error) => {
            let _ = client.batch_execute("ROLLBACK").await;
            Err(error)
        }
    }
}

pub async fn run_episode_summarization_for_pending_scopes(
    client: &Client,
) -> Result<EpisodeSummarizationSweepReport> {
    let config = EpisodeSummarizationConfig::load()?;
    let scopes = load_pending_scopes(client, &config).await?;
    let mut report = EpisodeSummarizationSweepReport {
        contract_version: "episode-summarization-sweep-v1".to_string(),
        scopes_considered: scopes.len(),
        ..EpisodeSummarizationSweepReport::default()
    };

    for (project_code, namespace_code) in scopes {
        match run_episode_summarization_with_config(client, &config, &project_code, &namespace_code)
            .await
        {
            Ok(scope_report) => {
                if scope_report.lock_acquired {
                    report.scopes_locked += 1;
                } else {
                    report.scopes_skipped_due_to_lock += 1;
                }
                report.summaries_created += scope_report.summaries_created;
                report.summaries_refreshed += scope_report.summaries_refreshed;
                report.summaries_retracted_for_ineligible_sources +=
                    scope_report.summaries_retracted_for_ineligible_sources;
                report.source_items_summarized += scope_report.source_items_summarized;
                report.oversized_groups_deferred += scope_report.oversized_groups_deferred;
                report.groups_changed_during_read += scope_report.groups_changed_during_read;
            }
            Err(error) => {
                report
                    .scope_failures
                    .push(format!("{project_code}/{namespace_code}: {error:#}"));
            }
        }
    }

    Ok(report)
}

async fn load_pending_scopes(
    client: &Client,
    config: &EpisodeSummarizationConfig,
) -> Result<Vec<(String, String)>> {
    let grouping_expression = ITEM_GROUP_EXPRESSION.replace("$3", "$1");
    let sql = format!(
        r#"
        WITH scoped AS (
            SELECT
                p.code AS project_code,
                n.code AS namespace_code,
                p.project_id,
                n.namespace_id,
                mi.memory_item_id,
                mi.sensitivity_class,
                mi.visibility_scope,
                mi.owner_agent_id,
                mi.created_at,
                {ITEM_FINGERPRINT_EXPRESSION} AS item_fingerprint,
                {grouping_expression} AS episode_group_key
            FROM ami.memory_items mi
            JOIN ami.projects p ON p.project_id = mi.project_id
            JOIN ami.namespaces n ON n.namespace_id = mi.namespace_id AND n.project_id = p.project_id
            WHERE mi.consolidation_status = 'active'
              AND mi.superseded_by_memory_item_id IS NULL
              AND mi.import_packet_id IS NULL
              AND mi.source_project_id IS NULL
              AND mi.item_kind = ANY($2::text[])
              AND mi.truth_state = ANY($3::text[])
              AND mi.verification_state = ANY($4::text[])
              AND mi.lifecycle_state = ANY($5::text[])
              AND mi.sensitivity_class = ANY($6::text[])
              AND mi.visibility_scope = ANY($7::text[])
              AND mi.visibility_scope = p.visibility_scope
              AND (p.visibility_scope <> 'agent_private' OR mi.owner_agent_id IS NOT NULL)
        ),
        episode_groups AS (
            SELECT
                project_code,
                namespace_code,
                project_id,
                namespace_id,
                episode_group_key,
                sensitivity_class,
                visibility_scope,
                owner_agent_id,
                COUNT(*)::bigint AS item_count,
                md5(string_agg(memory_item_id::text || ':' || item_fingerprint, ',' ORDER BY memory_item_id)) AS source_signature,
                MAX(created_at) AS last_created_at
            FROM scoped
            WHERE episode_group_key IS NOT NULL
            GROUP BY
                project_code, namespace_code, project_id, namespace_id,
                episode_group_key, sensitivity_class, visibility_scope, owner_agent_id
            HAVING COUNT(*) >= $8::bigint
               AND COUNT(*) <= $9::bigint
               AND MAX(created_at) <= now() - ($10::bigint * interval '1 day')
        ),
        pending_episode_scopes AS (
            SELECT
                g.project_code,
                g.namespace_code,
                MIN(g.last_created_at) AS first_pending_at,
                1 AS priority
            FROM episode_groups g
            LEFT JOIN LATERAL (
                SELECT
                    mc.memory_card_id,
                    mc.provenance ->> 'source_signature' AS source_signature,
                    mc.provenance ->> 'episode_summary_version' AS summary_version
                FROM ami.memory_cards mc
                WHERE mc.project_id = g.project_id
                  AND mc.namespace_id = g.namespace_id
                  AND mc.derivation_kind = 'summary'
                  AND mc.truth_state = 'current'
                  AND mc.status = 'active'
                  AND mc.provenance ->> 'source_kind' = 'memory_episode_summarization'
                  AND mc.provenance ->> 'episode_group_key' = g.episode_group_key
                  AND mc.provenance ->> 'sensitivity_class' = g.sensitivity_class
                  AND mc.provenance ->> 'visibility_scope' = g.visibility_scope
                  AND (mc.provenance ->> 'owner_agent_id') IS NOT DISTINCT FROM g.owner_agent_id::text
                ORDER BY mc.created_at DESC
                LIMIT 1
            ) prior ON TRUE
            WHERE prior.memory_card_id IS NULL
               OR prior.source_signature IS DISTINCT FROM g.source_signature
               OR prior.summary_version IS DISTINCT FROM $11
            GROUP BY g.project_code, g.namespace_code
        ),
        orphaned_summary_scopes AS (
            SELECT
                p.code AS project_code,
                n.code AS namespace_code,
                MIN(mc.created_at) AS first_pending_at,
                0 AS priority
            FROM ami.memory_cards mc
            JOIN ami.projects p ON p.project_id = mc.project_id
            JOIN ami.namespaces n ON n.namespace_id = mc.namespace_id AND n.project_id = p.project_id
            WHERE mc.derivation_kind = 'summary'
              AND mc.truth_state = 'current'
              AND mc.status = 'active'
              AND mc.provenance ->> 'source_kind' = 'memory_episode_summarization'
              AND NOT EXISTS (
                  SELECT 1
                  FROM episode_groups g
                  WHERE g.project_id = mc.project_id
                    AND g.namespace_id = mc.namespace_id
                    AND g.episode_group_key = mc.provenance ->> 'episode_group_key'
                    AND g.sensitivity_class = mc.provenance ->> 'sensitivity_class'
                    AND g.visibility_scope = mc.provenance ->> 'visibility_scope'
                    AND g.owner_agent_id::text IS NOT DISTINCT FROM
                        mc.provenance ->> 'owner_agent_id'
              )
            GROUP BY p.code, n.code
        ),
        scope_candidates AS (
            SELECT project_code, namespace_code, first_pending_at, priority
            FROM orphaned_summary_scopes
            UNION ALL
            SELECT project_code, namespace_code, first_pending_at, priority
            FROM pending_episode_scopes
        )
        SELECT project_code, namespace_code
        FROM (
            SELECT
                project_code,
                namespace_code,
                MIN(first_pending_at) AS first_pending_at,
                MIN(priority) AS priority
            FROM scope_candidates
            GROUP BY project_code, namespace_code
        ) deduplicated_scopes
        ORDER BY priority, first_pending_at, project_code, namespace_code
        LIMIT $12::bigint
        "#
    );
    let rows = client
        .query(
            &sql,
            &[
                &config.metadata_grouping_keys,
                &config.eligible_item_kinds,
                &config.eligible_truth_states,
                &config.eligible_verification_states,
                &config.eligible_lifecycle_states,
                &config.eligible_sensitivity_classes,
                &config.eligible_visibility_scopes,
                &config.min_source_items,
                &config.max_source_items_per_episode,
                &config.min_episode_age_days,
                &config.summary_version,
                &config.max_scopes_per_run,
            ],
        )
        .await
        .context("failed to discover pending episode-summary scopes")?;

    Ok(rows
        .iter()
        .map(|row| (row.get::<_, String>(0), row.get::<_, String>(1)))
        .collect())
}

async fn run_episode_summarization_transaction(
    client: &Client,
    config: &EpisodeSummarizationConfig,
    project_code: &str,
    namespace_code: &str,
) -> Result<EpisodeSummarizationReport> {
    let mut report = EpisodeSummarizationReport {
        contract_version: "episode-summarization-v1".to_string(),
        algorithm: "deterministic_extractive_digest".to_string(),
        summary_version: config.summary_version.clone(),
        project_code: project_code.to_string(),
        namespace_code: namespace_code.to_string(),
        ..EpisodeSummarizationReport::default()
    };

    let lock_key = advisory_lock_key(project_code, namespace_code);
    let lock_acquired: bool = client
        .query_one("SELECT pg_try_advisory_xact_lock($1)", &[&lock_key])
        .await
        .context("episode summarization failed to acquire scope lock")?
        .get(0);
    report.lock_acquired = lock_acquired;
    if !lock_acquired {
        return Ok(report);
    }

    report.summaries_retracted_for_ineligible_sources =
        retract_unbacked_episode_summaries(client, config, project_code, namespace_code).await?;

    let groups_deferred =
        count_oversized_groups(client, config, project_code, namespace_code).await?;
    report.oversized_groups_deferred = groups_deferred;

    let groups = load_candidate_groups(client, config, project_code, namespace_code).await?;
    report.eligible_groups = groups.len();

    for group in groups {
        if group.item_count > config.max_source_items_per_episode {
            continue;
        }
        let sources =
            load_episode_sources(client, config, project_code, namespace_code, &group).await?;

        if sources.len() != group.item_count as usize
            || sources.len() < config.min_source_items as usize
        {
            report.groups_changed_during_read += 1;
            continue;
        }

        let source_ids = sources
            .iter()
            .map(|source| source.memory_item_id)
            .collect::<Vec<_>>();
        let signature_sql = format!(
            r#"
            SELECT md5(COALESCE(
                string_agg(mi.memory_item_id::text || ':' || {ITEM_FINGERPRINT_EXPRESSION},
                           ',' ORDER BY mi.memory_item_id),
                ''
            ))
            FROM ami.memory_items mi
            WHERE mi.memory_item_id = ANY($1::uuid[])
            "#
        );
        let signature_row = client
            .query_one(&signature_sql, &[&source_ids])
            .await
            .context("episode summarization failed to verify its source signature")?;
        let observed_signature: String = signature_row.get(0);
        if observed_signature != group.source_signature {
            report.groups_changed_during_read += 1;
            continue;
        }

        let (body, digest_count) = build_digest_body(&group, &sources, config);
        if digest_count == 0 {
            report.groups_changed_during_read += 1;
            continue;
        }

        let source_item_ids = sources
            .iter()
            .map(|source| source.memory_item_id.to_string())
            .collect::<Vec<_>>();
        if source_item_ids.len() > config.max_provenance_values {
            report.oversized_groups_deferred += 1;
            continue;
        }

        let source_event_ids = collect_unique_values(
            sources
                .iter()
                .flat_map(|source| source.source_event_ids.iter()),
            config.max_provenance_values,
        );
        let artifact_refs = collect_unique_values(
            sources
                .iter()
                .flat_map(|source| source.artifact_refs.iter()),
            config.max_provenance_values,
        );
        let message_refs = collect_unique_values(
            sources.iter().flat_map(|source| source.message_refs.iter()),
            config.max_provenance_values,
        );
        let source_evidence_spans = sources
            .iter()
            .filter(|source| {
                source
                    .evidence_span
                    .as_object()
                    .is_some_and(|span| !span.is_empty())
            })
            .take(config.max_provenance_values)
            .map(|source| {
                json!({
                    "memory_item_id": source.memory_item_id,
                    "evidence_span": source.evidence_span,
                    "observed_at_epoch_ms": source.observed_at_epoch_ms,
                    "recorded_at_epoch_ms": source.recorded_at_epoch_ms,
                    "created_at": source.created_at,
                })
            })
            .collect::<Vec<_>>();
        let evidence_span = json!({
            "kind": "memory_episode_summarization",
            "episode_group_key": group.group_key,
            "source_memory_item_ids": source_item_ids,
            "source_evidence_spans": source_evidence_spans,
            "source_signature": group.source_signature,
        });
        let owner_agent_id = group.owner_agent_id.map(|id| id.to_string());
        let provenance = json!({
            "source_kind": "memory_episode_summarization",
            "derivation_kind": "summary",
            "candidate_class": "fact",
            "source_event_ids": source_event_ids,
            "source_memory_item_ids": source_item_ids,
            "artifact_refs": artifact_refs,
            "message_refs": message_refs,
            "evidence_span": evidence_span,
            "episode_group_key": group.group_key,
            "episode_summary_version": config.summary_version,
            "source_signature": group.source_signature,
            "source_item_count": group.item_count,
            "digest_item_count": digest_count,
            "sensitivity_class": group.sensitivity_class,
            "visibility_scope": group.visibility_scope,
            "owner_agent_id": owner_agent_id,
            "first_source_created_at": group.first_created_at,
            "last_source_created_at": group.last_created_at,
            "summary_algorithm": "deterministic_extractive_digest",
            "claims_verified_by_summarizer": false,
        });
        let title = format!("Сводка эпизода: {} исходных записей", group.item_count);
        let summary = format!(
            "Детерминированная сводка {} исходных записей; это извлекаемый digest, а не независимо подтверждённые факты.",
            group.item_count
        );
        let tags = vec![
            "episode_summary".to_string(),
            "extractive_digest".to_string(),
        ];

        let card = postgres::create_memory_card(
            client,
            project_code,
            namespace_code,
            &title,
            &summary,
            &body,
            &tags,
            &provenance,
            None,
            None,
            None,
            Some("current"),
            Some("raw"),
            Some("active"),
            group.first_observed_at_epoch_ms,
            group.last_recorded_at_epoch_ms,
            group.first_observed_at_epoch_ms,
            None,
            None,
        )
        .await
        .with_context(|| {
            format!(
                "failed to materialize summary card for episode {}",
                group.group_key
            )
        })?;

        if let Some(prior_summary_id) = group.prior_summary_id {
            postgres::supersede_memory_card(
                client,
                prior_summary_id,
                card.memory_card_id,
                group.last_recorded_at_epoch_ms,
                None,
            )
            .await
            .with_context(|| {
                format!(
                    "failed to supersede stale episode summary {}",
                    prior_summary_id
                )
            })?;
            report.summaries_refreshed += 1;
        } else {
            report.summaries_created += 1;
        }

        report.source_items_summarized += sources.len();
        report.digest_items_included += digest_count;
        report.summary_card_ids.push(card.memory_card_id);
    }

    Ok(report)
}

async fn retract_unbacked_episode_summaries(
    client: &Client,
    config: &EpisodeSummarizationConfig,
    project_code: &str,
    namespace_code: &str,
) -> Result<usize> {
    let sql = format!(
        r#"
        WITH scoped AS (
            SELECT
                p.project_id,
                n.namespace_id,
                mi.memory_item_id,
                mi.sensitivity_class,
                mi.visibility_scope,
                mi.owner_agent_id,
                mi.created_at,
                {ITEM_GROUP_EXPRESSION} AS episode_group_key
            FROM ami.memory_items mi
            JOIN ami.projects p ON p.project_id = mi.project_id
            JOIN ami.namespaces n ON n.namespace_id = mi.namespace_id AND n.project_id = p.project_id
            WHERE p.code = $1
              AND n.code = $2
              AND mi.consolidation_status = 'active'
              AND mi.superseded_by_memory_item_id IS NULL
              AND mi.import_packet_id IS NULL
              AND mi.source_project_id IS NULL
              AND mi.item_kind = ANY($4::text[])
              AND mi.truth_state = ANY($5::text[])
              AND mi.verification_state = ANY($6::text[])
              AND mi.lifecycle_state = ANY($7::text[])
              AND mi.sensitivity_class = ANY($8::text[])
              AND mi.visibility_scope = ANY($9::text[])
              AND mi.visibility_scope = p.visibility_scope
              AND (p.visibility_scope <> 'agent_private' OR mi.owner_agent_id IS NOT NULL)
        ),
        eligible_groups AS (
            SELECT
                project_id,
                namespace_id,
                episode_group_key,
                sensitivity_class,
                visibility_scope,
                owner_agent_id,
                COUNT(*)::bigint AS item_count,
                MAX(created_at) AS last_created_at
            FROM scoped
            WHERE episode_group_key IS NOT NULL
            GROUP BY
                project_id, namespace_id, episode_group_key,
                sensitivity_class, visibility_scope, owner_agent_id
            HAVING COUNT(*) >= $10::bigint
               AND COUNT(*) <= $11::bigint
               AND MAX(created_at) <= now() - ($12::bigint * interval '1 day')
        ),
        current_summaries AS (
            SELECT
                mc.memory_card_id,
                mc.provenance ->> 'episode_group_key' AS episode_group_key,
                mc.provenance ->> 'sensitivity_class' AS sensitivity_class,
                mc.provenance ->> 'visibility_scope' AS visibility_scope,
                mc.provenance ->> 'owner_agent_id' AS owner_agent_id
            FROM ami.memory_cards mc
            JOIN ami.projects p ON p.project_id = mc.project_id
            JOIN ami.namespaces n ON n.namespace_id = mc.namespace_id AND n.project_id = p.project_id
            WHERE p.code = $1
              AND n.code = $2
              AND mc.derivation_kind = 'summary'
              AND mc.truth_state = 'current'
              AND mc.status = 'active'
              AND mc.provenance ->> 'source_kind' = 'memory_episode_summarization'
        )
        SELECT summary.memory_card_id
        FROM current_summaries summary
        WHERE NOT EXISTS (
            SELECT 1
            FROM eligible_groups group_state
            WHERE group_state.episode_group_key = summary.episode_group_key
              AND group_state.sensitivity_class = summary.sensitivity_class
              AND group_state.visibility_scope = summary.visibility_scope
              AND group_state.owner_agent_id::text IS NOT DISTINCT FROM summary.owner_agent_id
        )
        ORDER BY summary.memory_card_id
        "#
    );
    let rows = client
        .query(
            &sql,
            &[
                &project_code,
                &namespace_code,
                &config.metadata_grouping_keys,
                &config.eligible_item_kinds,
                &config.eligible_truth_states,
                &config.eligible_verification_states,
                &config.eligible_lifecycle_states,
                &config.eligible_sensitivity_classes,
                &config.eligible_visibility_scopes,
                &config.min_source_items,
                &config.max_source_items_per_episode,
                &config.min_episode_age_days,
            ],
        )
        .await
        .context("failed to find episode summaries whose sources are no longer eligible")?;

    let mut retracted = 0usize;
    for row in rows {
        let memory_card_id: Uuid = row.get(0);
        postgres::update_memory_card_truth_state(
            client,
            memory_card_id,
            Some("retracted"),
            None,
            Some("inactive"),
            None,
        )
        .await
        .with_context(|| {
            format!(
                "failed to retract episode summary {memory_card_id} after source eligibility changed"
            )
        })?;
        retracted += 1;
    }
    Ok(retracted)
}

async fn load_candidate_groups(
    client: &Client,
    config: &EpisodeSummarizationConfig,
    project_code: &str,
    namespace_code: &str,
) -> Result<Vec<EpisodeGroup>> {
    let sql = format!(
        r#"
        WITH scoped AS (
            SELECT
                p.project_id,
                n.namespace_id,
                mi.memory_item_id,
                mi.sensitivity_class,
                mi.visibility_scope,
                mi.owner_agent_id,
                mi.created_at,
                mi.observed_at_epoch_ms,
                mi.recorded_at_epoch_ms,
                {ITEM_FINGERPRINT_EXPRESSION} AS item_fingerprint,
                {ITEM_GROUP_EXPRESSION} AS episode_group_key
            FROM ami.memory_items mi
            JOIN ami.projects p ON p.project_id = mi.project_id
            JOIN ami.namespaces n ON n.namespace_id = mi.namespace_id AND n.project_id = p.project_id
            WHERE p.code = $1
              AND n.code = $2
              AND mi.consolidation_status = 'active'
              AND mi.superseded_by_memory_item_id IS NULL
              AND mi.import_packet_id IS NULL
              AND mi.source_project_id IS NULL
              AND mi.item_kind = ANY($4::text[])
              AND mi.truth_state = ANY($5::text[])
              AND mi.verification_state = ANY($6::text[])
              AND mi.lifecycle_state = ANY($7::text[])
              AND mi.sensitivity_class = ANY($8::text[])
              AND mi.visibility_scope = ANY($9::text[])
              AND mi.visibility_scope = p.visibility_scope
              AND (p.visibility_scope <> 'agent_private' OR mi.owner_agent_id IS NOT NULL)
        ),
        episode_groups AS (
            SELECT
                project_id,
                namespace_id,
                episode_group_key,
                sensitivity_class,
                visibility_scope,
                owner_agent_id,
                COUNT(*)::bigint AS item_count,
                md5(string_agg(memory_item_id::text || ':' || item_fingerprint, ',' ORDER BY memory_item_id)) AS source_signature,
                MIN(created_at) AS first_created_at,
                MAX(created_at) AS last_created_at,
                MIN(observed_at_epoch_ms) AS first_observed_at_epoch_ms,
                MAX(recorded_at_epoch_ms) AS last_recorded_at_epoch_ms
            FROM scoped
            WHERE episode_group_key IS NOT NULL
            GROUP BY
                project_id, namespace_id, episode_group_key,
                sensitivity_class, visibility_scope, owner_agent_id
            HAVING COUNT(*) >= $10::bigint
               AND COUNT(*) <= $11::bigint
               AND MAX(created_at) <= now() - ($12::bigint * interval '1 day')
        )
        SELECT
            g.episode_group_key,
            g.sensitivity_class,
            g.visibility_scope,
            g.owner_agent_id,
            g.item_count,
            g.source_signature,
            to_char(g.first_created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'),
            to_char(g.last_created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'),
            g.first_observed_at_epoch_ms,
            g.last_recorded_at_epoch_ms,
            prior.memory_card_id
        FROM episode_groups g
        LEFT JOIN LATERAL (
            SELECT
                mc.memory_card_id,
                mc.provenance ->> 'source_signature' AS source_signature,
                mc.provenance ->> 'episode_summary_version' AS summary_version
            FROM ami.memory_cards mc
            WHERE mc.project_id = g.project_id
              AND mc.namespace_id = g.namespace_id
              AND mc.derivation_kind = 'summary'
              AND mc.truth_state = 'current'
              AND mc.status = 'active'
              AND mc.provenance ->> 'source_kind' = 'memory_episode_summarization'
              AND mc.provenance ->> 'episode_group_key' = g.episode_group_key
              AND mc.provenance ->> 'sensitivity_class' = g.sensitivity_class
              AND mc.provenance ->> 'visibility_scope' = g.visibility_scope
              AND (mc.provenance ->> 'owner_agent_id') IS NOT DISTINCT FROM g.owner_agent_id::text
            ORDER BY mc.created_at DESC
            LIMIT 1
        ) prior ON TRUE
        WHERE prior.memory_card_id IS NULL
           OR prior.source_signature IS DISTINCT FROM g.source_signature
           OR prior.summary_version IS DISTINCT FROM $13
        ORDER BY g.last_created_at ASC, g.item_count ASC, g.episode_group_key
        LIMIT $14::bigint
        "#
    );

    let rows = client
        .query(
            &sql,
            &[
                &project_code,
                &namespace_code,
                &config.metadata_grouping_keys,
                &config.eligible_item_kinds,
                &config.eligible_truth_states,
                &config.eligible_verification_states,
                &config.eligible_lifecycle_states,
                &config.eligible_sensitivity_classes,
                &config.eligible_visibility_scopes,
                &config.min_source_items,
                &config.max_source_items_per_episode,
                &config.min_episode_age_days,
                &config.summary_version,
                &config.max_groups_per_run,
            ],
        )
        .await
        .context("failed to load episode groups for summarization")?;

    Ok(rows.iter().map(episode_group_from_row).collect())
}

fn episode_group_from_row(row: &Row) -> EpisodeGroup {
    EpisodeGroup {
        group_key: row.get(0),
        sensitivity_class: row.get(1),
        visibility_scope: row.get(2),
        owner_agent_id: row.get(3),
        item_count: row.get(4),
        source_signature: row.get(5),
        first_created_at: row.get(6),
        last_created_at: row.get(7),
        first_observed_at_epoch_ms: row.get(8),
        last_recorded_at_epoch_ms: row.get(9),
        prior_summary_id: row.get(10),
    }
}

async fn load_episode_sources(
    client: &Client,
    config: &EpisodeSummarizationConfig,
    project_code: &str,
    namespace_code: &str,
    group: &EpisodeGroup,
) -> Result<Vec<EpisodeSource>> {
    let sql = format!(
        r#"
        SELECT
            mi.memory_item_id,
            mi.item_kind,
            mi.title,
            COALESCE(mi.summary, ''),
            COALESCE(mi.body, ''),
            mi.sensitivity_class,
            mi.truth_state,
            mi.verification_state,
            mi.source_event_ids,
            mi.artifact_refs,
            mi.message_refs,
            mi.evidence_span,
            mi.observed_at_epoch_ms,
            mi.recorded_at_epoch_ms,
            to_char(mi.created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
        FROM ami.memory_items mi
        JOIN ami.projects p ON p.project_id = mi.project_id
        JOIN ami.namespaces n ON n.namespace_id = mi.namespace_id AND n.project_id = p.project_id
        WHERE p.code = $1
          AND n.code = $2
          AND mi.consolidation_status = 'active'
          AND mi.superseded_by_memory_item_id IS NULL
          AND mi.import_packet_id IS NULL
          AND mi.source_project_id IS NULL
          AND mi.item_kind = ANY($4::text[])
          AND mi.truth_state = ANY($5::text[])
          AND mi.verification_state = ANY($6::text[])
          AND mi.lifecycle_state = ANY($7::text[])
          AND mi.sensitivity_class = ANY($8::text[])
          AND mi.visibility_scope = ANY($9::text[])
          AND mi.visibility_scope = p.visibility_scope
          AND (p.visibility_scope <> 'agent_private' OR mi.owner_agent_id IS NOT NULL)
          AND mi.owner_agent_id IS NOT DISTINCT FROM $10::uuid
          AND mi.sensitivity_class = $11
          AND {ITEM_GROUP_EXPRESSION} = $12
        ORDER BY
            (mi.verification_state = 'verified') DESC,
            mi.created_at DESC,
            mi.memory_item_id
        "#
    );
    let rows = client
        .query(
            &sql,
            &[
                &project_code,
                &namespace_code,
                &config.metadata_grouping_keys,
                &config.eligible_item_kinds,
                &config.eligible_truth_states,
                &config.eligible_verification_states,
                &config.eligible_lifecycle_states,
                &config.eligible_sensitivity_classes,
                &config.eligible_visibility_scopes,
                &group.owner_agent_id,
                &group.sensitivity_class,
                &group.group_key,
            ],
        )
        .await
        .context("failed to load source items for episode summary")?;

    Ok(rows.iter().map(episode_source_from_row).collect())
}

fn episode_source_from_row(row: &Row) -> EpisodeSource {
    EpisodeSource {
        memory_item_id: row.get(0),
        item_kind: row.get(1),
        title: row.get(2),
        summary: row.get(3),
        body: row.get(4),
        sensitivity_class: row.get(5),
        truth_state: row.get(6),
        verification_state: row.get(7),
        source_event_ids: json_string_array(&row.get::<_, Value>(8)),
        artifact_refs: json_string_array(&row.get::<_, Value>(9)),
        message_refs: json_string_array(&row.get::<_, Value>(10)),
        evidence_span: row.get(11),
        observed_at_epoch_ms: row.get(12),
        recorded_at_epoch_ms: row.get(13),
        created_at: row.get(14),
    }
}

async fn count_oversized_groups(
    client: &Client,
    config: &EpisodeSummarizationConfig,
    project_code: &str,
    namespace_code: &str,
) -> Result<i64> {
    let sql = format!(
        r#"
        WITH scoped AS (
            SELECT
                mi.memory_item_id,
                mi.sensitivity_class,
                mi.visibility_scope,
                mi.owner_agent_id,
                mi.created_at,
                {ITEM_GROUP_EXPRESSION} AS episode_group_key
            FROM ami.memory_items mi
            JOIN ami.projects p ON p.project_id = mi.project_id
            JOIN ami.namespaces n ON n.namespace_id = mi.namespace_id AND n.project_id = p.project_id
            WHERE p.code = $1
              AND n.code = $2
              AND mi.consolidation_status = 'active'
              AND mi.superseded_by_memory_item_id IS NULL
              AND mi.import_packet_id IS NULL
              AND mi.source_project_id IS NULL
              AND mi.item_kind = ANY($4::text[])
              AND mi.truth_state = ANY($5::text[])
              AND mi.verification_state = ANY($6::text[])
              AND mi.lifecycle_state = ANY($7::text[])
              AND mi.sensitivity_class = ANY($8::text[])
              AND mi.visibility_scope = ANY($9::text[])
              AND mi.visibility_scope = p.visibility_scope
              AND (p.visibility_scope <> 'agent_private' OR mi.owner_agent_id IS NOT NULL)
        )
        SELECT COUNT(*)::bigint
        FROM (
            SELECT episode_group_key, sensitivity_class, visibility_scope, owner_agent_id
            FROM scoped
            WHERE episode_group_key IS NOT NULL
            GROUP BY episode_group_key, sensitivity_class, visibility_scope, owner_agent_id
            HAVING COUNT(*) > $10::bigint
               AND COUNT(*) >= $11::bigint
               AND MAX(created_at) <= now() - ($12::bigint * interval '1 day')
        ) oversized
        "#
    );
    let row = client
        .query_one(
            &sql,
            &[
                &project_code,
                &namespace_code,
                &config.metadata_grouping_keys,
                &config.eligible_item_kinds,
                &config.eligible_truth_states,
                &config.eligible_verification_states,
                &config.eligible_lifecycle_states,
                &config.eligible_sensitivity_classes,
                &config.eligible_visibility_scopes,
                &config.max_source_items_per_episode,
                &config.min_source_items,
                &config.min_episode_age_days,
            ],
        )
        .await
        .context("failed to count oversized episode groups")?;
    Ok(row.get(0))
}

fn build_digest_body(
    group: &EpisodeGroup,
    sources: &[EpisodeSource],
    config: &EpisodeSummarizationConfig,
) -> (String, usize) {
    let mut body = format!(
        "Детерминированная сводка эпизода памяти.\n\
         Источники: {} записей; временной диапазон: {} — {}.\n\
         Алгоритм: extractive digest {}. Это отобранные фрагменты исходных записей, а не независимо проверенные выводы.\n",
        group.item_count, group.first_created_at, group.last_created_at, config.summary_version
    );
    let mut included = 0usize;
    for source in sources.iter().take(config.max_digest_items) {
        let summary = normalize_single_line(&source.summary);
        let body_text = normalize_single_line(&source.body);
        let source_text = match (summary.is_empty(), body_text.is_empty()) {
            (false, false) if summary != body_text && !body_text.contains(&summary) => {
                format!("{summary} — {body_text}")
            }
            (false, _) => summary,
            (true, _) => body_text,
        };
        let title = normalize_single_line(&source.title);
        let clipped_text = take_chars(&source_text, config.max_item_text_chars);
        let entry = format!(
            "\n- [{}; truth={}; verification={}; sensitivity={}; created={}] {}: {}",
            source.item_kind,
            source.truth_state,
            source.verification_state,
            source.sensitivity_class,
            source.created_at,
            title,
            if clipped_text.is_empty() {
                "В исходной записи нет текста сводки или тела.".to_string()
            } else {
                clipped_text
            }
        );
        let current_len = body.chars().count();
        let remaining = config.max_summary_chars.saturating_sub(current_len);
        if remaining == 0 {
            break;
        }
        if entry.chars().count() <= remaining {
            body.push_str(&entry);
            included += 1;
        } else {
            let clipped_entry = take_chars(&entry, remaining);
            if !clipped_entry.trim().is_empty() {
                body.push_str(&clipped_entry);
                included += 1;
            }
            break;
        }
    }
    (take_chars(&body, config.max_summary_chars), included)
}

fn normalize_single_line(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn take_chars(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

fn json_string_array(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(ToString::to_string)
        .collect()
}

fn collect_unique_values<'a>(
    values: impl Iterator<Item = &'a String>,
    limit: usize,
) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut output = Vec::new();
    for value in values {
        if output.len() >= limit {
            break;
        }
        if seen.insert(value.as_str()) {
            output.push(value.clone());
        }
    }
    output
}

fn advisory_lock_key(project_code: &str, namespace_code: &str) -> i64 {
    const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;
    let mut hash = FNV_OFFSET_BASIS;
    for byte in b"amai:episode_summarization:"
        .iter()
        .chain(project_code.as_bytes())
        .chain(b":")
        .chain(namespace_code.as_bytes())
    {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use crate::forgetting::run_forgetting_job;
    use crate::postgres::{
        bootstrap_schema, connect_admin, ensure_namespace, ensure_workspace, get_project_by_code,
        upsert_project,
    };
    use std::time::{SystemTime, UNIX_EPOCH};

    fn isolated_test_database_dsn(source: &str) -> Result<String> {
        let (dsn_without_query, query) = source
            .split_once('?')
            .map_or((source, None), |(base, query)| (base, Some(query)));
        let (authority, current_database) = dsn_without_query
            .rsplit_once('/')
            .context("PostgreSQL test DSN must include a database path")?;
        if !authority.starts_with("postgres://") && !authority.starts_with("postgresql://") {
            bail!("PostgreSQL test DSN must use a postgres:// or postgresql:// URI");
        }
        if current_database.trim().is_empty() {
            bail!("PostgreSQL test DSN database path must not be empty");
        }
        let suffix = query.map_or_else(String::new, |query| format!("?{query}"));
        Ok(format!("{authority}/amai_test{suffix}"))
    }

    #[test]
    fn summarization_config_is_valid_and_digest_is_bounded() {
        let config = EpisodeSummarizationConfig::load().expect("load summarization config");
        let mut unsafe_config = config.clone();
        unsafe_config.eligible_sensitivity_classes = vec!["internal".to_string()];
        assert!(
            unsafe_config.validate().is_err(),
            "the summarizer must reject sensitivity classes not enforced by memory-card search"
        );
        let group = EpisodeGroup {
            group_key: "metadata:session_id:test-session".to_string(),
            sensitivity_class: "internal".to_string(),
            visibility_scope: "project_shared".to_string(),
            owner_agent_id: None,
            item_count: 3,
            source_signature: "signature".to_string(),
            first_created_at: "2026-01-01T00:00:00Z".to_string(),
            last_created_at: "2026-01-02T00:00:00Z".to_string(),
            first_observed_at_epoch_ms: None,
            last_recorded_at_epoch_ms: None,
            prior_summary_id: None,
        };
        let sources = (0..3)
            .map(|index| EpisodeSource {
                memory_item_id: Uuid::new_v4(),
                item_kind: "task".to_string(),
                title: format!("Title {index}"),
                summary: "Короткая запись".to_string(),
                body: "Тело записи".to_string(),
                sensitivity_class: "internal".to_string(),
                truth_state: "current".to_string(),
                verification_state: "verified".to_string(),
                source_event_ids: Vec::new(),
                artifact_refs: Vec::new(),
                message_refs: Vec::new(),
                evidence_span: json!({}),
                observed_at_epoch_ms: None,
                recorded_at_epoch_ms: None,
                created_at: "2026-01-01T00:00:00Z".to_string(),
            })
            .collect::<Vec<_>>();
        let (body, count) = build_digest_body(&group, &sources, &config);
        assert!(body.chars().count() <= config.max_summary_chars);
        assert!(count > 0);
        assert!(body.contains("Title"));
    }

    async fn insert_episode_test_item(
        client: &Client,
        project_code: &str,
        namespace_code: &str,
        episode_key: &str,
        suffix: &str,
        index: i64,
        sensitivity_class: &str,
        age_days: i64,
    ) -> Result<Uuid> {
        let title = format!("Episode test item {index}");
        let summary = format!("Episode fact number {index}");
        let body = format!("Verifiable test detail {index} for episode summarization.");
        let event_ids = json!([format!("episode-test-event-{suffix}-{index}")]);
        let metadata = json!({
            "session_id": episode_key,
            "test_marker": suffix,
            "source_kind": "episode_summarizer_integration_test"
        });
        let causation_id = format!("episode-test-cause-{suffix}-{index}");
        let row = client
            .query_one(
                r#"
                INSERT INTO ami.memory_items(
                    workspace_id, project_id, namespace_id, visibility_scope,
                    item_kind, title, summary, body, sensitivity_class,
                    truth_state, trust_state, verification_state, lifecycle_state,
                    source_event_ids, artifact_refs, message_refs, evidence_span,
                    derivation_kind, observed_at_epoch_ms, recorded_at_epoch_ms,
                    valid_from_epoch_ms, object_version, causation_id, correlation_id,
                    utility_score, freshness_score, retention_class, decay_policy,
                    consolidation_status, metadata, created_at
                )
                SELECT
                    w.workspace_id, p.project_id, n.namespace_id, p.visibility_scope,
                    'task', $3, $4, $5, $6,
                    'current', 'verified', 'verified', 'hot',
                    $7::jsonb, '[]'::jsonb, '[]'::jsonb, '{}'::jsonb,
                    'operator_write', $8, $8, $8, 1, $9, $10,
                    0.7, 0.9, 'durable', 'retain_forever', 'active',
                    $11::jsonb, now() - ($12::bigint * interval '1 day')
                FROM ami.projects p
                JOIN ami.workspaces w ON w.workspace_id = p.workspace_id
                JOIN ami.namespaces n ON n.project_id = p.project_id
                WHERE p.code = $1 AND n.code = $2
                RETURNING memory_item_id
                "#,
                &[
                    &project_code,
                    &namespace_code,
                    &title,
                    &summary,
                    &body,
                    &sensitivity_class,
                    &event_ids,
                    &1_i64,
                    &causation_id,
                    &episode_key,
                    &metadata,
                    &age_days,
                ],
            )
            .await?;
        Ok(row.get(0))
    }

    #[tokio::test]
    async fn episode_summary_creates_traceable_card_and_is_idempotent() -> Result<()> {
        let mut cfg = AppConfig::from_env().expect("isolated test environment must load");
        // Other legacy integration tests temporarily load .env into process-global variables.
        // Build this test's DB target from the configured connection but force the isolated DB
        // in the local config, without mutating those process-global variables.
        cfg.postgres_dsn = isolated_test_database_dsn(&cfg.postgres_dsn)?;
        cfg.app_postgres_dsn = isolated_test_database_dsn(&cfg.app_postgres_dsn)?;
        cfg.pg_db = "amai_test".to_string();
        assert!(
            cfg.postgres_dsn
                .split('?')
                .next()
                .is_some_and(|dsn| dsn.ends_with("/amai_test")),
            "episode summarization integration tests must never use the production database"
        );
        let client = connect_admin(&cfg).await.expect("connect to amai_test");
        bootstrap_schema(&client, &cfg)
            .await
            .expect("bootstrap amai_test schema");

        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let workspace_code = format!("episode_sum_ws_{suffix}");
        let project_code = format!("episode_sum_proj_{suffix}");
        let namespace_code = format!("episode_sum_ns_{suffix}");
        let repo_root = format!("/tmp/{project_code}");
        let episode_key = format!("episode-summarizer-test-{suffix}");
        let test_marker = suffix.to_string();
        std::fs::create_dir_all(&repo_root)?;

        ensure_workspace(
            &client,
            &workspace_code,
            "Episode summarizer test",
            "active",
        )
        .await?;
        upsert_project(
            &client,
            &project_code,
            "Episode summarizer test",
            &repo_root,
            Some("main"),
            &workspace_code,
            "project_shared",
            "local_strict",
        )
        .await?;
        let project = get_project_by_code(&client, &project_code).await?;
        ensure_namespace(
            &client,
            project.project_id,
            &namespace_code,
            None,
            "local_strict",
        )
        .await?;

        let mut inserted_ids = Vec::new();
        for index in 0..3 {
            inserted_ids.push(
                insert_episode_test_item(
                    &client,
                    &project_code,
                    &namespace_code,
                    &episode_key,
                    &test_marker,
                    index,
                    "public",
                    2,
                )
                .await?,
            );
        }

        let confidential_episode_key = format!("confidential-episode-{suffix}");
        let internal_episode_key = format!("internal-episode-{suffix}");
        let recent_episode_key = format!("recent-episode-{suffix}");
        let mut excluded_ids = Vec::new();
        for index in 0..3 {
            excluded_ids.push(
                insert_episode_test_item(
                    &client,
                    &project_code,
                    &namespace_code,
                    &confidential_episode_key,
                    &test_marker,
                    100 + index,
                    "confidential",
                    2,
                )
                .await?,
            );
            excluded_ids.push(
                insert_episode_test_item(
                    &client,
                    &project_code,
                    &namespace_code,
                    &internal_episode_key,
                    &test_marker,
                    150 + index,
                    "internal",
                    2,
                )
                .await?,
            );
            excluded_ids.push(
                insert_episode_test_item(
                    &client,
                    &project_code,
                    &namespace_code,
                    &recent_episode_key,
                    &test_marker,
                    200 + index,
                    "public",
                    0,
                )
                .await?,
            );
        }

        let before = client
            .query_one(
                "SELECT COUNT(*)::bigint FROM ami.memory_items WHERE memory_item_id = ANY($1)",
                &[&inserted_ids],
            )
            .await?
            .get::<_, i64>(0);
        assert_eq!(before, 3);

        let mut sweep_config = EpisodeSummarizationConfig::load()?;
        sweep_config.max_scopes_per_run = 10_000;
        let candidates_before =
            load_candidate_groups(&client, &sweep_config, &project_code, &namespace_code).await?;
        assert_eq!(candidates_before.len(), 1);
        assert_eq!(
            candidates_before[0].group_key,
            format!("metadata:session_id:{episode_key}"),
            "internal/confidential and recent episodes must not become summary candidates"
        );
        let pending_before = load_pending_scopes(&client, &sweep_config).await?;
        assert!(
            pending_before.contains(&(project_code.clone(), namespace_code.clone())),
            "the sweep must discover an eligible unsummarized episode"
        );

        let job = run_forgetting_job(
            &client,
            &project_code,
            &namespace_code,
            crate::cli::ForgettingJobKind::Summarization,
            1_800_000_000_000,
            0.2,
            0.2,
            30,
        )
        .await?;
        assert_eq!(job.job_kind, "summarization_job");
        let first = serde_json::from_value::<EpisodeSummarizationReport>(
            job.summarization
                .expect("summarization_job must return a report"),
        )?;
        assert!(first.lock_acquired);
        assert_eq!(first.eligible_groups, 1);
        assert_eq!(
            first.summaries_created, 1,
            "first run must create one summary"
        );
        assert_eq!(first.source_items_summarized, 3);
        assert_eq!(first.summary_card_ids.len(), 1);
        let summary_id = first.summary_card_ids[0];

        let summary_row = client
            .query_one(
                r#"
                SELECT mc.derivation_kind, mc.truth_state, mc.verification_state, mc.status,
                       mc.body, mc.provenance -> 'source_memory_item_ids',
                       mc.provenance ->> 'source_signature'
                FROM ami.memory_cards mc
                WHERE mc.memory_card_id = $1
                "#,
                &[&summary_id],
            )
            .await?;
        assert_eq!(summary_row.get::<_, String>(0), "summary");
        assert_eq!(summary_row.get::<_, String>(1), "current");
        assert_eq!(summary_row.get::<_, String>(2), "raw");
        assert_eq!(summary_row.get::<_, String>(3), "active");
        let body: String = summary_row.get(4);
        assert!(body.contains("Episode fact number"));
        assert!(body.contains("Verifiable test detail"));
        let source_ids: Value = summary_row.get(5);
        let mut actual_source_ids = json_string_array(&source_ids);
        actual_source_ids.sort_unstable();
        let mut expected_source_ids = inserted_ids
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        expected_source_ids.sort_unstable();
        assert_eq!(actual_source_ids, expected_source_ids);
        assert!(
            excluded_ids
                .iter()
                .all(|id| !actual_source_ids.contains(&id.to_string())),
            "non-public and recent source records must never leak into an episode summary"
        );
        let source_signature: String = summary_row.get(6);
        assert!(!source_signature.is_empty());

        let source_state = client
            .query_one(
                r#"
                SELECT
                    COUNT(*) FILTER (
                        WHERE truth_state = 'current'
                          AND consolidation_status = 'active'
                          AND retention_class = 'durable'
                          AND decay_policy = 'retain_forever'
                          AND superseded_by_memory_item_id IS NULL
                    )::bigint
                FROM ami.memory_items
                WHERE memory_item_id = ANY($1)
                "#,
                &[&inserted_ids],
            )
            .await?
            .get::<_, i64>(0);
        assert_eq!(
            source_state, 3,
            "summarization must not mutate source memory items"
        );

        let unchanged = run_episode_summarization(&client, &project_code, &namespace_code).await?;
        assert_eq!(unchanged.summaries_created, 0);
        assert_eq!(unchanged.summaries_refreshed, 0);
        assert!(unchanged.summary_card_ids.is_empty());
        let pending_after_first = load_pending_scopes(&client, &sweep_config).await?;
        assert!(
            !pending_after_first.contains(&(project_code.clone(), namespace_code.clone())),
            "an unchanged episode summary must not remain in the pending queue"
        );

        client
            .execute(
                "UPDATE ami.memory_items SET body = body || ' Corrected in-place.', object_version = object_version + 1 WHERE memory_item_id = $1",
                &[&inserted_ids[0]],
            )
            .await?;
        let pending_after_in_place_edit = load_pending_scopes(&client, &sweep_config).await?;
        assert!(
            pending_after_in_place_edit.contains(&(project_code.clone(), namespace_code.clone())),
            "editing source content without changing its ID must invalidate the summary"
        );
        let in_place_refresh =
            run_episode_summarization(&client, &project_code, &namespace_code).await?;
        assert_eq!(in_place_refresh.summaries_created, 0);
        assert_eq!(in_place_refresh.summaries_refreshed, 1);
        let in_place_summary_id = in_place_refresh.summary_card_ids[0];
        assert_ne!(in_place_summary_id, summary_id);
        let in_place_body: String = client
            .query_one(
                "SELECT body FROM ami.memory_cards WHERE memory_card_id = $1",
                &[&in_place_summary_id],
            )
            .await?
            .get(0);
        assert!(
            in_place_body.contains("Corrected in-place"),
            "refreshed summary must include content changed in place"
        );
        let original_after_in_place = client
            .query_one(
                "SELECT truth_state, status, superseded_by_memory_card_id FROM ami.memory_cards WHERE memory_card_id = $1",
                &[&summary_id],
            )
            .await?;
        assert_eq!(original_after_in_place.get::<_, String>(0), "superseded");
        assert_eq!(original_after_in_place.get::<_, String>(1), "superseded");
        assert_eq!(
            original_after_in_place.get::<_, Option<Uuid>>(2),
            Some(in_place_summary_id)
        );

        let next_index = 3;
        let next_item_id = insert_episode_test_item(
            &client,
            &project_code,
            &namespace_code,
            &episode_key,
            &test_marker,
            next_index,
            "public",
            2,
        )
        .await?;
        inserted_ids.push(next_item_id);
        let pending_after_source_change = load_pending_scopes(&client, &sweep_config).await?;
        assert!(
            pending_after_source_change.contains(&(project_code.clone(), namespace_code.clone())),
            "a changed episode source signature must re-enter the pending queue"
        );

        let refreshed = run_episode_summarization(&client, &project_code, &namespace_code).await?;
        assert_eq!(refreshed.summaries_created, 0);
        assert_eq!(refreshed.summaries_refreshed, 1);
        assert_eq!(refreshed.source_items_summarized, 4);
        assert_eq!(refreshed.summary_card_ids.len(), 1);
        let refreshed_summary_id = refreshed.summary_card_ids[0];
        assert_ne!(refreshed_summary_id, in_place_summary_id);
        let prior_state = client
            .query_one(
                "SELECT truth_state, status, superseded_by_memory_card_id FROM ami.memory_cards WHERE memory_card_id = $1",
                &[&in_place_summary_id],
            )
            .await?;
        assert_eq!(prior_state.get::<_, String>(0), "superseded");
        assert_eq!(prior_state.get::<_, String>(1), "superseded");
        assert_eq!(
            prior_state.get::<_, Option<Uuid>>(2),
            Some(refreshed_summary_id)
        );

        let final_source_state = client
            .query_one(
                r#"
                SELECT COUNT(*) FILTER (
                    WHERE truth_state = 'current'
                      AND consolidation_status = 'active'
                      AND retention_class = 'durable'
                      AND decay_policy = 'retain_forever'
                      AND superseded_by_memory_item_id IS NULL
                )::bigint
                FROM ami.memory_items
                WHERE memory_item_id = ANY($1)
                "#,
                &[&inserted_ids],
            )
            .await?
            .get::<_, i64>(0);
        assert_eq!(
            final_source_state, 4,
            "refresh must preserve all source records"
        );

        let final_unchanged =
            run_episode_summarization(&client, &project_code, &namespace_code).await?;
        assert_eq!(final_unchanged.summaries_created, 0);
        assert_eq!(final_unchanged.summaries_refreshed, 0);
        assert!(final_unchanged.summary_card_ids.is_empty());
        let pending_after_refresh = load_pending_scopes(&client, &sweep_config).await?;
        assert!(
            !pending_after_refresh.contains(&(project_code.clone(), namespace_code.clone())),
            "the refreshed episode must leave the pending queue"
        );

        let mut upgraded_config = EpisodeSummarizationConfig::load()?;
        upgraded_config.summary_version = "extractive-digest-test-v2".to_string();
        let upgraded = run_episode_summarization_with_config(
            &client,
            &upgraded_config,
            &project_code,
            &namespace_code,
        )
        .await?;
        assert_eq!(upgraded.summaries_created, 0);
        assert_eq!(upgraded.summaries_refreshed, 1);
        let upgraded_summary_id = upgraded.summary_card_ids[0];
        assert_ne!(upgraded_summary_id, refreshed_summary_id);
        let prior_version_state = client
            .query_one(
                "SELECT truth_state, status, superseded_by_memory_card_id FROM ami.memory_cards WHERE memory_card_id = $1",
                &[&refreshed_summary_id],
            )
            .await?;
        assert_eq!(prior_version_state.get::<_, String>(0), "superseded");
        assert_eq!(prior_version_state.get::<_, String>(1), "superseded");
        assert_eq!(
            prior_version_state.get::<_, Option<Uuid>>(2),
            Some(upgraded_summary_id)
        );
        let upgraded_provenance_version: String = client
            .query_one(
                "SELECT provenance ->> 'episode_summary_version' FROM ami.memory_cards WHERE memory_card_id = $1",
                &[&upgraded_summary_id],
            )
            .await?
            .get(0);
        assert_eq!(upgraded_provenance_version, upgraded_config.summary_version);
        let pending_after_version_upgrade = load_pending_scopes(&client, &upgraded_config).await?;
        assert!(
            !pending_after_version_upgrade
                .contains(&(project_code.clone(), namespace_code.clone())),
            "the current summary version must not remain pending"
        );

        let withdrawn_source_ids = vec![inserted_ids[0], inserted_ids[1]];
        let withdrawn = client
            .execute(
                "UPDATE ami.memory_items SET truth_state = 'retracted' WHERE memory_item_id = ANY($1)",
                &[&withdrawn_source_ids],
            )
            .await?;
        assert_eq!(withdrawn, 2);
        let pending_after_withdrawal = load_pending_scopes(&client, &sweep_config).await?;
        assert!(
            pending_after_withdrawal.contains(&(project_code.clone(), namespace_code.clone())),
            "the global sweep must discover an episode summary whose sources are no longer eligible"
        );

        let retired = run_episode_summarization_with_config(
            &client,
            &upgraded_config,
            &project_code,
            &namespace_code,
        )
        .await?;
        assert_eq!(retired.summaries_created, 0);
        assert_eq!(retired.summaries_refreshed, 0);
        assert_eq!(retired.summaries_retracted_for_ineligible_sources, 1);
        let retired_state = client
            .query_one(
                "SELECT truth_state, status FROM ami.memory_cards WHERE memory_card_id = $1",
                &[&upgraded_summary_id],
            )
            .await?;
        assert_eq!(retired_state.get::<_, String>(0), "retracted");
        assert_eq!(retired_state.get::<_, String>(1), "inactive");
        let pending_after_retraction = load_pending_scopes(&client, &sweep_config).await?;
        assert!(
            !pending_after_retraction.contains(&(project_code.clone(), namespace_code.clone())),
            "a retracted summary must leave the summarization queue"
        );

        client
            .execute("DELETE FROM ami.projects WHERE code = $1", &[&project_code])
            .await
            .context("cleanup isolated summarization test project")?;
        let _ = std::fs::remove_dir_all(&repo_root);
        Ok(())
    }
}

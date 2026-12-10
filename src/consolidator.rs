//! Фоновый консолидатор смысловой памяти (ami.memory_cards): замыкает цикл
//! «использование → усиление → затухание → слияние дублей → архив слабого».
//!
//! Принципы (см. docs/AMAI_GLOBAL_MEMORY_ROADMAP.md, этап 9):
//! - забывание ≠ удаление: сырой журнал и provenance не трогаются;
//! - verified/защищённые карточки не архивируются автоматически;
//! - дубль не удаляется, а переводится в superseded с обратной ссылкой на держателя
//!   (с записью перехода в аудит через `supersede_memory_card`).

use anyhow::{Context, Result};
use serde::Serialize;
use tokio_postgres::Client;
use uuid::Uuid;

use crate::postgres::supersede_memory_card;

// Политика затухания/архивации живёт в config/memory_card_decay.toml
// (anti-hardcoding): пороги, полураспад и лимиты прохода читаются через
// `crate::memory_card_decay::card_decay_policy()`, встроенные значения —
// только fallback.

#[derive(Debug, Clone, Default, Serialize)]
pub struct ConsolidationReport {
    pub decayed: u64,
    pub duplicates_superseded: u64,
    pub archived: u64,
    pub marked_consolidated: u64,
    pub items_compacted: u64,
}

fn compact_duplicate_items_sql() -> String {
    let protected_predicate = crate::forgetting::forgetting_protected_predicate_sql("mi");
    format!(
        r#"
            WITH ranked AS (
                SELECT mi.memory_item_id,
                       mi.retention_class, mi.decay_policy, mi.title,
                       p.code AS project_code, n.code AS namespace_code,
                       row_number() OVER (
                           PARTITION BY mi.project_id, mi.namespace_id, mi.item_kind,
                                        mi.title, mi.summary, mi.body,
                                        mi.retention_class, mi.decay_policy, mi.derivation_kind,
                                        mi.sensitivity_class, mi.visibility_scope, mi.owner_agent_id,
                                        mi.truth_state, mi.trust_state, mi.verification_state,
                                        mi.lifecycle_state, mi.source_event_ids, mi.artifact_refs,
                                        mi.message_refs, mi.evidence_span, mi.metadata,
                                        mi.causation_id, mi.correlation_id, mi.source_project_id,
                                        mi.import_packet_id, mi.identity_key, mi.observed_at_epoch_ms,
                                        mi.recorded_at_epoch_ms, mi.valid_from_epoch_ms, mi.valid_to_epoch_ms,
                                        mi.last_verified_at_epoch_ms, mi.ttl_epoch_ms, mi.imported_from,
                                        mi.schema_version, mi.object_version
                           ORDER BY mi.access_count DESC, mi.created_at ASC, mi.memory_item_id
                       ) AS rn
                FROM ami.memory_items mi
                JOIN ami.projects p ON p.project_id = mi.project_id
                JOIN ami.namespaces n ON n.project_id = p.project_id
                                     AND n.namespace_id = mi.namespace_id
                WHERE mi.consolidation_status = 'active'
                  AND mi.truth_state = 'current'
                  AND mi.created_at < now() - interval '7 days'
                  AND NOT {protected_predicate}
            ), victims AS (
                SELECT * FROM ranked WHERE rn > 1
                ORDER BY project_code, namespace_code, memory_item_id
                LIMIT $1
            ), updated AS (
                UPDATE ami.memory_items mi
                SET consolidation_status = 'compacted', updated_at = now()
                FROM victims v
                WHERE mi.memory_item_id = v.memory_item_id
                RETURNING mi.memory_item_id
            )
            INSERT INTO ami.forgetting_audit_log
                (memory_item_id, action, previous_state, new_state, reason,
                 retention_class, decay_policy, project_code, namespace_code)
            SELECT v.memory_item_id, 'dedup_compacted', 'active', 'compacted',
                   'Exact policy/provenance-equivalent duplicate collapsed; keeper content: ' || left(v.title, 80),
                   v.retention_class, v.decay_policy, v.project_code, v.namespace_code
            FROM victims v JOIN updated u USING (memory_item_id)
            RETURNING 1
            "#
    )
}

fn decay_memory_cards_sql() -> String {
    let protected_predicate = crate::forgetting::protected_memory_card_predicate_sql("mc");
    format!(
        r#"
            UPDATE ami.memory_cards AS mc
            SET strength = GREATEST(
                    0.0,
                    mc.strength * power(0.5, EXTRACT(EPOCH FROM (now() - mc.strength_updated_at)) / $1::float8)
                ),
                strength_updated_at = now()
            WHERE mc.status = 'active'
              AND mc.strength_updated_at < now() - interval '1 day'
              AND NOT ({protected_predicate})
            "#
    )
}

fn duplicate_memory_cards_sql() -> &'static str {
    r#"
        SELECT memory_card_id, keeper_id FROM (
            SELECT memory_card_id,
                   first_value(memory_card_id) OVER w AS keeper_id
            FROM ami.memory_cards
            WHERE status = 'active'
              AND truth_state = 'current'
              AND derivation_kind NOT IN ('raw_capture', 'operator_write', 'verified_write_back')
            WINDOW w AS (
                PARTITION BY project_id, namespace_id,
                             title, summary, body, fact_subject, fact_predicate, fact_object,
                             tags, provenance, verification_state, derivation_kind, candidate_class,
                             source_kind, hot_path_write_eligible, background_consolidation_recommended,
                             valid_from_epoch_ms, valid_to_epoch_ms, last_verified_at_epoch_ms
                ORDER BY access_count DESC, recorded_at_epoch_ms DESC NULLS LAST, memory_card_id
            )
        ) t
        WHERE memory_card_id <> keeper_id
        ORDER BY memory_card_id
        LIMIT $1
        "#
}

pub async fn run_consolidation_pass(client: &Client) -> Result<ConsolidationReport> {
    let policy = crate::memory_card_decay::card_decay_policy();
    // 1. Затухание: сила уменьшается по времени с последнего обновления (полураспад).
    let decayed = client
        .execute(
            &decay_memory_cards_sql(),
            &[&policy.decay_half_life_seconds()],
        )
        .await
        .context("consolidator: decay failed")?;
    let mut report = ConsolidationReport {
        decayed,
        ..ConsolidationReport::default()
    };

    // 2. Слияние дублей: одинаковый текст в одном проекте/namespace; держатель — verified,
    //    затем самый используемый, затем самый свежий.
    let rows = client
        .query(
            duplicate_memory_cards_sql(),
            &[&policy.max_duplicates_per_pass],
        )
        .await
        .context("consolidator: duplicate scan failed")?;
    for row in rows {
        let duplicate_id: Uuid = row.get(0);
        let keeper_id: Uuid = row.get(1);
        supersede_memory_card(client, duplicate_id, keeper_id, None, None).await?;
        report.duplicates_superseded += 1;
    }

    // 3. Архив слабого: только неиспользованное, непроверенное, незащищённое и достаточно старое.
    report.archived = client
        .execute(
            r#"
            UPDATE ami.memory_cards
            SET status = 'archived'
            WHERE status = 'active'
              AND strength < $1
              AND access_count = 0
              AND verification_state IN ('raw', 'proposed')
              AND derivation_kind NOT IN ('operator_write', 'raw_capture', 'verified_write_back')
              AND created_at < now() - ($2::float8 * interval '1 day')
            "#,
            &[
                &policy.archive_strength_threshold,
                &policy.archive_min_age_days,
            ],
        )
        .await
        .context("consolidator: archive failed")?;

    // 4. Флаг «нужна фоновая консолидация» наконец имеет потребителя.
    report.marked_consolidated = client
        .execute(
            r#"
            UPDATE ami.memory_cards
            SET background_consolidation_recommended = FALSE,
                consolidated_at = now()
            WHERE background_consolidation_recommended
              AND status IN ('active', 'archived', 'superseded')
            "#,
            &[],
        )
        .await
        .context("consolidator: flag update failed")?;

    // 5. Compact only exact policy/provenance-equivalent duplicates. Protected records and
    //    records with different trust, visibility, ownership, retention, or evidence remain distinct.
    let compacted = client
        .query(
            &compact_duplicate_items_sql(),
            &[&policy.max_item_duplicates_per_pass],
        )
        .await
        .context("consolidator: item dedup failed")?;
    report.items_compacted = compacted.len() as u64;

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use crate::postgres::{
        bootstrap_schema, connect_admin, ensure_namespace, ensure_workspace, get_project_by_code,
        upsert_project,
    };
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Тест пишет в БД, поэтому выполняется ТОЛЬКО против amai_test
    /// (запуск: scripts/test_isolated.sh consolidator). Иначе пропускается.
    async fn isolated_client() -> Option<Client> {
        let cfg = AppConfig::from_env().ok()?;
        if !cfg.postgres_dsn.ends_with("/amai_test") {
            eprintln!("consolidator tests skipped: DSN is not amai_test");
            return None;
        }
        let client = connect_admin(&cfg).await.ok()?;
        bootstrap_schema(&client, &cfg).await.ok()?;
        Some(client)
    }

    async fn insert_card(
        client: &Client,
        project_id: Uuid,
        namespace_id: Uuid,
        text: &str,
        derivation_kind: &str,
        access_count: i64,
        strength: f64,
        age_days: i64,
        strength_age_days: i64,
    ) -> Uuid {
        client
            .query_one(
                r#"
                INSERT INTO ami.memory_cards
                    (project_id, namespace_id, title, summary, body, derivation_kind,
                     access_count, strength, created_at, strength_updated_at,
                     recorded_at_epoch_ms)
                VALUES ($1, $2, $3, $3, $3, $4, $5, $6,
                        now() - ($7::bigint * interval '1 day'),
                        now() - ($8::bigint * interval '1 day'),
                        (EXTRACT(EPOCH FROM now()) * 1000)::bigint)
                RETURNING memory_card_id
                "#,
                &[
                    &project_id,
                    &namespace_id,
                    &text,
                    &derivation_kind,
                    &access_count,
                    &strength,
                    &age_days,
                    &strength_age_days,
                ],
            )
            .await
            .expect("insert card")
            .get(0)
    }

    async fn insert_item(
        client: &Client,
        project_id: Uuid,
        namespace_id: Uuid,
        text: &str,
        derivation_kind: &str,
        retention_class: &str,
        decay_policy: &str,
    ) -> Uuid {
        client
            .query_one(
                r#"
                INSERT INTO ami.memory_items (
                    workspace_id, project_id, namespace_id, visibility_scope, item_kind,
                    title, summary, body, sensitivity_class, truth_state, trust_state,
                    verification_state, lifecycle_state, source_event_ids, derivation_kind,
                    retention_class, decay_policy, consolidation_status, created_at
                )
                SELECT w.workspace_id, p.project_id, n.namespace_id, p.visibility_scope,
                       'fact', $3, $3, $3, 'internal', 'current', 'verified',
                       'verified', 'hot', jsonb_build_array($3::text), $4, $5, $6,
                       'active', now() - interval '10 days'
                FROM ami.projects p
                JOIN ami.workspaces w ON w.workspace_id = p.workspace_id
                JOIN ami.namespaces n ON n.project_id = p.project_id
                WHERE p.project_id = $1 AND n.namespace_id = $2
                RETURNING memory_item_id
                "#,
                &[
                    &project_id,
                    &namespace_id,
                    &text,
                    &derivation_kind,
                    &retention_class,
                    &decay_policy,
                ],
            )
            .await
            .expect("insert memory item")
            .get(0)
    }

    #[test]
    fn compaction_preserves_protection_and_policy_provenance_boundaries() {
        let item_sql = compact_duplicate_items_sql();
        for required in [
            "NOT (",
            "raw_capture",
            "operator_write",
            "verified_write_back",
            "durable",
            "legal_hold",
            "retain_forever",
            "mi.retention_class",
            "mi.decay_policy",
            "mi.visibility_scope",
            "mi.owner_agent_id",
            "mi.source_event_ids",
            "mi.evidence_span",
            "mi.metadata",
            "mi.ttl_epoch_ms",
            "mi.imported_from",
            "mi.object_version",
        ] {
            assert!(
                item_sql.contains(required),
                "missing compaction guard {required}"
            );
        }
        let card_sql = duplicate_memory_cards_sql();
        let decay_sql = decay_memory_cards_sql();
        assert!(decay_sql.contains(
            "NOT (mc.derivation_kind IN ('raw_capture', 'operator_write', 'verified_write_back'))"
        ));
        assert!(
            decay_sql.contains("EXTRACT(EPOCH FROM (now() - mc.strength_updated_at)) / $1::float8")
        );
        assert!(!decay_sql.contains(" / 86400.0 / $1::float8"));
        assert!(card_sql.contains(
            "derivation_kind NOT IN ('raw_capture', 'operator_write', 'verified_write_back')"
        ));
        assert!(
            card_sql
                .contains("tags, provenance, verification_state, derivation_kind, candidate_class")
        );
        assert!(!card_sql.contains("md5(concat_ws"));
    }

    #[tokio::test]
    async fn consolidation_decays_merges_and_archives() {
        let Some(client) = isolated_client().await else {
            return;
        };
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let ws = format!("cons_ws_{suffix}");
        let code = format!("cons_proj_{suffix}");
        let root = format!("/tmp/{code}");
        std::fs::create_dir_all(&root).unwrap();
        ensure_workspace(&client, &ws, "Consolidator test", "active")
            .await
            .unwrap();
        upsert_project(
            &client,
            &code,
            "Consolidator test",
            &root,
            Some("main"),
            &ws,
            "project_shared",
            "local_strict",
        )
        .await
        .unwrap();
        let project = get_project_by_code(&client, &code).await.unwrap();
        let ns = ensure_namespace(&client, project.project_id, "memory", None, "local_strict")
            .await
            .unwrap();
        let (p, n) = (project.project_id, ns.namespace_id);

        // дубль: держатель — с большим access_count
        let dup_text = format!("duplicate fact {suffix}");
        let unused_dup = insert_card(&client, p, n, &dup_text, "extract", 0, 1.0, 1, 0).await;
        let used_dup = insert_card(&client, p, n, &dup_text, "extract", 5, 1.0, 1, 0).await;
        // затухание: 90 дней без обновления → сила ≈ 0.5
        let decaying = insert_card(
            &client,
            p,
            n,
            &format!("decay {suffix}"),
            "extract",
            3,
            1.0,
            1,
            90,
        )
        .await;
        // архив: слабая, старая, неиспользованная, не защищённая
        let weak = insert_card(
            &client,
            p,
            n,
            &format!("weak {suffix}"),
            "extract",
            0,
            0.01,
            400,
            0,
        )
        .await;
        // защищённая operator_write не архивируется
        let protected = insert_card(
            &client,
            p,
            n,
            &format!("protected {suffix}"),
            "operator_write",
            0,
            0.01,
            400,
            0,
        )
        .await;

        let protected_card_text = format!("protected card duplicate {suffix}");
        let protected_card_a = insert_card(
            &client,
            p,
            n,
            &protected_card_text,
            "operator_write",
            0,
            1.0,
            1,
            0,
        )
        .await;
        let protected_card_b = insert_card(
            &client,
            p,
            n,
            &protected_card_text,
            "operator_write",
            5,
            1.0,
            1,
            0,
        )
        .await;

        // Raw memory-item compaction must respect the same immutable-protection law as forgetting.
        let ordinary_text = format!("ordinary item duplicate {suffix}");
        let ordinary_a = insert_item(
            &client,
            p,
            n,
            &ordinary_text,
            "extract",
            "standard",
            "standard",
        )
        .await;
        let ordinary_b = insert_item(
            &client,
            p,
            n,
            &ordinary_text,
            "extract",
            "standard",
            "standard",
        )
        .await;
        let protected_text = format!("protected item duplicate {suffix}");
        let protected_a = insert_item(
            &client,
            p,
            n,
            &protected_text,
            "operator_write",
            "durable",
            "retain_forever",
        )
        .await;
        let protected_b = insert_item(
            &client,
            p,
            n,
            &protected_text,
            "operator_write",
            "durable",
            "retain_forever",
        )
        .await;

        client.execute(
            "UPDATE ami.memory_cards SET strength_updated_at = now() - interval '400 days' WHERE memory_card_id = ANY($1)",
            &[&vec![protected, protected_card_a, protected_card_b]],
        ).await.unwrap();
        let report = run_consolidation_pass(&client).await.unwrap();
        assert!(report.duplicates_superseded >= 1);

        let status = |id: Uuid| {
            let client = &client;
            async move {
                let row = client
                    .query_one(
                        "SELECT status, strength, superseded_by_memory_card_id FROM ami.memory_cards WHERE memory_card_id = $1",
                        &[&id],
                    )
                    .await
                    .unwrap();
                (
                    row.get::<_, String>(0),
                    row.get::<_, f64>(1),
                    row.get::<_, Option<Uuid>>(2),
                )
            }
        };
        let (s_unused, _, by) = status(unused_dup).await;
        assert_eq!(s_unused, "superseded");
        assert_eq!(by, Some(used_dup));
        assert_eq!(status(used_dup).await.0, "active");
        let (_, strength, _) = status(decaying).await;
        assert!((0.45..=0.55).contains(&strength), "strength={strength}");
        assert_eq!(status(weak).await.0, "archived");
        assert_eq!(status(protected).await.0, "active");
        let (_, protected_strength, _) = status(protected).await;
        assert!(
            (protected_strength - 0.01).abs() < 0.0001,
            "protected strength changed: {protected_strength}"
        );
        let (_, protected_card_strength, _) = status(protected_card_a).await;
        assert!(
            (protected_card_strength - 1.0).abs() < 0.0001,
            "protected duplicate strength changed: {protected_card_strength}"
        );
        assert_eq!(
            status(protected_card_a).await.0,
            "active",
            "operator_write cards must not be superseded"
        );
        assert_eq!(
            status(protected_card_b).await.0,
            "active",
            "operator_write cards must not be superseded"
        );

        assert!(
            report.items_compacted >= 1,
            "only the ordinary duplicate pair may compact"
        );
        let ordinary_states = client.query_one(
            "SELECT COUNT(*) FILTER (WHERE consolidation_status = 'active')::bigint, COUNT(*) FILTER (WHERE consolidation_status = 'compacted')::bigint FROM ami.memory_items WHERE memory_item_id = ANY($1)",
            &[&vec![ordinary_a, ordinary_b]],
        ).await.unwrap();
        assert_eq!(ordinary_states.get::<_, i64>(0), 1);
        assert_eq!(ordinary_states.get::<_, i64>(1), 1);
        let protected_states = client.query_one(
            "SELECT COUNT(*) FILTER (WHERE consolidation_status = 'active')::bigint, COUNT(*) FILTER (WHERE consolidation_status = 'compacted')::bigint FROM ami.memory_items WHERE memory_item_id = ANY($1)",
            &[&vec![protected_a, protected_b]],
        ).await.unwrap();
        assert_eq!(
            protected_states.get::<_, i64>(0),
            2,
            "protected duplicates must remain active"
        );
        assert_eq!(
            protected_states.get::<_, i64>(1),
            0,
            "protected duplicates must never compact"
        );

        // идемпотентность: повторный проход не трогает дубли и архив
        let again = run_consolidation_pass(&client).await.unwrap();
        assert_eq!(again.duplicates_superseded, 0);
    }
    #[tokio::test]
    async fn access_touch_reinforces_card() {
        let Some(client) = isolated_client().await else {
            return;
        };
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let ws = format!("touch_ws_{suffix}");
        let code = format!("touch_proj_{suffix}");
        let root = format!("/tmp/{code}");
        std::fs::create_dir_all(&root).unwrap();
        ensure_workspace(&client, &ws, "Touch test", "active")
            .await
            .unwrap();
        upsert_project(
            &client,
            &code,
            "Touch test",
            &root,
            Some("main"),
            &ws,
            "project_shared",
            "local_strict",
        )
        .await
        .unwrap();
        let project = get_project_by_code(&client, &code).await.unwrap();
        let ns = ensure_namespace(&client, project.project_id, "memory", None, "local_strict")
            .await
            .unwrap();
        let id = insert_card(
            &client,
            project.project_id,
            ns.namespace_id,
            &format!("touch {suffix}"),
            "extract",
            0,
            0.4,
            1,
            0,
        )
        .await;
        let touched = crate::postgres::touch_memory_cards_access(&client, &[id])
            .await
            .unwrap();
        assert_eq!(touched, 1);
        let row = client
            .query_one("SELECT access_count, strength, last_accessed_at IS NOT NULL FROM ami.memory_cards WHERE memory_card_id = $1", &[&id])
            .await
            .unwrap();
        assert_eq!(row.get::<_, i64>(0), 1);
        assert!((row.get::<_, f64>(1) - 0.55).abs() < 1e-9); // 0.4 + 0.6 * 0.25
        assert!(row.get::<_, bool>(2));
    }
}

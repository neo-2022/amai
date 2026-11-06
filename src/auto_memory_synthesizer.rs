use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};
use tokio_postgres::Client;
use tracing::{info, warn};
use uuid::Uuid;

use crate::postgres::{MemoryItemInsert, create_memory_item};

/// Result of one auto-extract batch.
#[derive(Debug, Clone, serde::Serialize)]
pub struct AutoExtractBatchResult {
    pub scanned: usize,
    pub created: usize,
    pub skipped_already_extracted: usize,
    pub errors: usize,
}

const BATCH_SIZE: i64 = 100;

fn advisory_lock_key(project_code: &str, namespace_code: &str) -> i64 {
    // ponytail: stable FNV-1a 64-bit hash; DefaultHasher is seeded per-process.
    const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;
    let mut hash = FNV_OFFSET_BASIS;
    let mut mix = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= b as u64;
            hash = hash.wrapping_mul(FNV_PRIME);
        }
    };
    mix(b"amai:auto_extract:");
    mix(project_code.as_bytes());
    mix(b":");
    mix(namespace_code.as_bytes());
    hash as i64
}
/// Scan raw memory events and promote unprocessed ones to memory_items.
///
/// ponytail: reuse existing create_memory_item pipeline; no new tables, no LLM, no manual tags.
/// Concurrent extractors for the same scope are serialized via a Postgres advisory lock
/// to avoid duplicate memory_items under high load.
/// (project_code, namespace_code) с необработанными raw_fact-событиями для автоизвлечения.
pub async fn pending_scopes(client: &Client) -> Result<Vec<(String, String)>> {
    let rows = client
        .query(
            r#"
            SELECT p.code, n.code
            FROM ami.memory_raw_events mre
            JOIN ami.projects p ON p.project_id = mre.project_id
            JOIN ami.namespaces n
              ON n.namespace_id = mre.namespace_id
             AND n.project_id = mre.project_id
            WHERE mre.event_kind = 'memory_candidate_write'
              AND mre.item_kind = 'raw_fact'
              AND mre.derivation_kind IN ('raw_capture', 'auto_extract')
              AND mre.visibility_scope <> 'quarantine'
              AND mre.truth_state NOT IN ('superseded', 'conflicted', 'retracted', 'archived', 'quarantined')
              AND mre.trust_state NOT IN ('disputed', 'quarantined')
              AND mre.verification_state NOT IN ('rejected', 'disputed', 'deprecated', 'quarantined')
              AND mre.lifecycle_state NOT IN ('archived', 'deprecated', 'quarantined')
              AND NOT EXISTS (
                  SELECT 1 FROM ami.memory_provenance mp
                  WHERE mp.project_id = mre.project_id
                    AND mp.namespace_id = mre.namespace_id
                    AND mp.source_event_id = mre.memory_raw_event_id::text
              )
            GROUP BY p.code, n.code
            ORDER BY MIN(mre.server_order_seq), p.code, n.code
            "#,
            &[],
        )
        .await
        .context("failed to list scopes with pending raw events")?;
    Ok(rows.iter().map(|row| (row.get(0), row.get(1))).collect())
}

pub async fn run_auto_extract(
    client: &mut Client,
    project_code: &str,
    namespace_code: &str,
    limit: i64,
) -> Result<AutoExtractBatchResult> {
    let lock_key = advisory_lock_key(project_code, namespace_code);
    let got_lock: bool = client
        .query_one("SELECT pg_try_advisory_lock($1)", &[&lock_key])
        .await
        .context("failed to acquire auto-extract advisory lock")?
        .get(0);
    if !got_lock {
        info!(
            project_code,
            namespace_code, "auto-extract skipped: another extractor is running"
        );
        return Ok(AutoExtractBatchResult {
            scanned: 0,
            created: 0,
            skipped_already_extracted: 0,
            errors: 0,
        });
    }

    let result = run_auto_extract_locked(client, project_code, namespace_code, limit).await;

    let _ = client
        .query_one("SELECT pg_advisory_unlock($1)", &[&lock_key])
        .await;

    result
}

async fn run_auto_extract_locked(
    client: &mut Client,
    project_code: &str,
    namespace_code: &str,
    limit: i64,
) -> Result<AutoExtractBatchResult> {
    let limit = if limit <= 0 { BATCH_SIZE } else { limit };
    let rows = client
        .query(
            r#"
            SELECT
                mre.memory_raw_event_id,
                mre.title,
                mre.summary,
                mre.body,
                mre.payload,
                mre.evidence_span,
                mre.server_received_at_epoch_ms,
                owner_agent.code,
                source_project.code,
                mre.import_packet_id,
                mre.visibility_scope,
                mre.sensitivity_class,
                mre.truth_state,
                mre.trust_state,
                mre.verification_state,
                mre.lifecycle_state,
                mre.identity_key,
                mre.artifact_refs,
                mre.message_refs,
                mre.source_event_ids,
                mre.causation_id,
                mre.correlation_id,
                mre.owner_agent_id
            FROM ami.memory_raw_events mre
            LEFT JOIN ami.agents owner_agent ON owner_agent.agent_id = mre.owner_agent_id
            LEFT JOIN ami.projects source_project ON source_project.project_id = mre.source_project_id
            WHERE mre.project_id = (SELECT project_id FROM ami.projects WHERE code = $1)
              AND mre.namespace_id = (SELECT namespace_id FROM ami.namespaces WHERE code = $2
                                      AND project_id = (SELECT project_id FROM ami.projects WHERE code = $1))
              AND mre.event_kind = 'memory_candidate_write'
              AND mre.item_kind = 'raw_fact'
              AND mre.derivation_kind IN ('raw_capture', 'auto_extract')
              AND mre.visibility_scope <> 'quarantine'
              AND mre.truth_state NOT IN ('superseded', 'conflicted', 'retracted', 'archived', 'quarantined')
              AND mre.trust_state NOT IN ('disputed', 'quarantined')
              AND mre.verification_state NOT IN ('rejected', 'disputed', 'deprecated', 'quarantined')
              AND mre.lifecycle_state NOT IN ('archived', 'deprecated', 'quarantined')
              AND NOT EXISTS (
                  SELECT 1 FROM ami.memory_provenance mp
                  WHERE mp.project_id = mre.project_id
                    AND mp.namespace_id = mre.namespace_id
                    AND mp.source_event_id = mre.memory_raw_event_id::text
              )
            ORDER BY mre.server_order_seq
            LIMIT $3
            "#,
            &[&project_code, &namespace_code, &limit],
        )
        .await
        .context("failed to list raw memory events for auto-extract")?;

    let mut result = AutoExtractBatchResult {
        scanned: rows.len(),
        created: 0,
        skipped_already_extracted: 0,
        errors: 0,
    };

    for row in rows {
        let raw_event_id: Uuid = row.get(0);
        let title: String = row.get(1);
        let summary: Option<String> = row.get(2);
        let body: Option<String> = row.get(3);
        let payload: JsonValue = row.get::<_, JsonValue>(4);
        let evidence_span: JsonValue = row.get::<_, JsonValue>(5);
        let server_received_at: i64 = row.get(6);
        let owner_agent_code: Option<String> = row.get(7);
        let source_project_code: Option<String> = row.get(8);
        let import_packet_id: Option<Uuid> = row.get(9);
        let visibility_scope: String = row.get(10);
        let sensitivity_class: String = row.get(11);
        let truth_state: String = row.get(12);
        let trust_state: String = row.get(13);
        let verification_state: String = row.get(14);
        let lifecycle_state: String = row.get(15);
        let identity_key: Option<String> = row.get(16);
        let artifact_refs_value: JsonValue = row.get(17);
        let message_refs_value: JsonValue = row.get(18);
        let raw_source_event_ids: JsonValue = row.get(19);
        let causation_id: Option<String> = row.get(20);
        let correlation_id: Option<String> = row.get(21);
        let owner_agent_id: Option<Uuid> = row.get(22);

        let event_id_str = raw_event_id.to_string();
        // The provenance's first source_event_id must remain this raw event ID so
        // pending-scope discovery stays idempotent. Original source IDs are kept in metadata.
        let source_event_ids = vec![event_id_str.clone()];
        if owner_agent_id.is_some() && owner_agent_code.is_none() {
            warn!(raw_event_id=%raw_event_id, "auto-extract refused raw event with unresolved owner agent");
            result.errors += 1;
            continue;
        }
        let artifact_refs: Vec<String> = match serde_json::from_value(artifact_refs_value.clone()) {
            Ok(value) => value,
            Err(error) => {
                warn!(raw_event_id=%raw_event_id, error=%error, "auto-extract refused malformed artifact_refs");
                result.errors += 1;
                continue;
            }
        };
        let message_refs: Vec<String> = match serde_json::from_value(message_refs_value.clone()) {
            Ok(value) => value,
            Err(error) => {
                warn!(raw_event_id=%raw_event_id, error=%error, "auto-extract refused malformed message_refs");
                result.errors += 1;
                continue;
            }
        };

        // Preserve the source payload's top-level fields and add an explicit policy
        // envelope rather than replacing unknown/future metadata with defaults.
        let mut metadata = if payload.is_object() {
            payload.clone()
        } else {
            json!({"source_payload": payload})
        };
        metadata["source_memory_raw_event_id"] = json!(raw_event_id);
        metadata["auto_extract_source_policy"] = json!({
            "visibility_scope": visibility_scope,
            "sensitivity_class": sensitivity_class,
            "owner_agent_id": owner_agent_id,
            "owner_agent_code": owner_agent_code,
            "source_project_code": source_project_code,
            "import_packet_id": import_packet_id,
            "truth_state": truth_state,
            "trust_state": trust_state,
            "verification_state": verification_state,
            "lifecycle_state": lifecycle_state,
            "identity_key": identity_key,
            "source_event_ids": raw_source_event_ids,
            "artifact_refs": artifact_refs_value,
            "message_refs": message_refs_value,
            "causation_id": causation_id,
            "correlation_id": correlation_id,
        });
        let imported_from = metadata.get("imported_from").cloned();
        let schema_version = metadata.get("schema_version").and_then(JsonValue::as_str);
        let retention_class = metadata.get("retention_class").and_then(JsonValue::as_str);
        let ttl_epoch_ms = metadata.get("ttl_epoch_ms").and_then(JsonValue::as_i64);
        let utility_score = metadata.get("utility_score").and_then(JsonValue::as_f64);
        let freshness_score = metadata.get("freshness_score").and_then(JsonValue::as_f64);
        let decay_policy = metadata.get("decay_policy").and_then(JsonValue::as_str);
        let consolidation_status = metadata
            .get("consolidation_status")
            .and_then(JsonValue::as_str);

        // Preserve raw event text and policy fields; do not upgrade an unknown sensitivity.
        let composed_body = body.unwrap_or_else(|| summary.clone().unwrap_or_default());
        let summary_text = summary.as_deref().unwrap_or(&title);

        let record = MemoryItemInsert {
            source_project_code: source_project_code.as_deref(),
            import_packet_id,
            owner_agent_code: owner_agent_code.as_deref(),
            item_kind: "fact",
            identity_key: identity_key.as_deref(),
            title: &title,
            summary: Some(summary_text),
            body: Some(&composed_body),
            sensitivity_class: Some(&sensitivity_class),
            truth_state: Some(&truth_state),
            trust_state: Some(&trust_state),
            verification_state: Some(&verification_state),
            lifecycle_state: Some(&lifecycle_state),
            source_event_ids: &source_event_ids,
            artifact_refs: &artifact_refs,
            message_refs: &message_refs,
            evidence_span: &evidence_span,
            derivation_kind: Some("extract"),
            observed_at_epoch_ms: Some(server_received_at),
            recorded_at_epoch_ms: None,
            valid_from_epoch_ms: Some(server_received_at),
            valid_to_epoch_ms: None,
            last_verified_at_epoch_ms: None,
            object_version: None,
            causation_id: causation_id.as_deref().or(Some(event_id_str.as_str())),
            correlation_id: correlation_id.as_deref().or(Some(event_id_str.as_str())),
            utility_score,
            freshness_score,
            retention_class: retention_class.or(Some("standard")),
            ttl_epoch_ms,
            decay_policy,
            consolidation_status,
            imported_from: imported_from.as_ref(),
            schema_version,
            superseded_by_memory_item_id: None,
            metadata: &metadata,
        };

        match create_memory_item(client, project_code, namespace_code, &record).await {
            Ok(item) => {
                info!(raw_event_id=%raw_event_id, memory_item_id=%item.memory_item_id, "auto-extracted memory item");
                result.created += 1;
            }
            Err(error) => {
                let msg = format!("{error:#}");
                if msg.contains("duplicate") || msg.contains("already exists") {
                    result.skipped_already_extracted += 1;
                } else {
                    warn!(raw_event_id=%raw_event_id, error=%msg, "auto-extract failed");
                    result.errors += 1;
                }
            }
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use crate::postgres::{
        bootstrap_schema, connect_admin, ensure_namespace, ensure_workspace, get_project_by_code,
        upsert_project,
    };
    use anyhow::{Context, Result, bail};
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

    #[tokio::test]
    async fn auto_extract_sweeps_all_pending_scopes_and_preserves_provenance() -> Result<()> {
        let mut cfg = AppConfig::from_env()?;
        cfg.postgres_dsn = isolated_test_database_dsn(&cfg.postgres_dsn)?;
        cfg.app_postgres_dsn = isolated_test_database_dsn(&cfg.app_postgres_dsn)?;
        cfg.pg_db = "amai_test".to_string();
        if !cfg
            .postgres_dsn
            .split('?')
            .next()
            .is_some_and(|dsn| dsn.ends_with("/amai_test"))
        {
            bail!("auto-extract scope integration test must only use amai_test");
        }

        let mut client = connect_admin(&cfg).await?;
        bootstrap_schema(&client, &cfg).await?;

        let now_epoch_ms = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as i64;
        let suffix = now_epoch_ms.to_string();
        let workspace_code = format!("auto_scope_ws_{suffix}");
        let project_code = format!("auto_scope_project_{suffix}");
        let repo_root = format!("/tmp/{project_code}");
        let owner_agent_code = format!("auto_scope_owner_{suffix}");
        std::fs::create_dir_all(&repo_root)?;

        let result: Result<()> = async {
            ensure_workspace(&client, &workspace_code, "Auto-extract scope test", "active")
                .await?;
            upsert_project(
                &client,
                &project_code,
                "Auto-extract scope test",
                &repo_root,
                Some("main"),
                &workspace_code,
                "project_shared",
                "local_strict",
            )
            .await?;
            let project = get_project_by_code(&client, &project_code).await?;
            let owner_agent_name = format!("Auto-extract policy owner {suffix}");
            let owner_agent_id: Uuid = client
                .query_one(
                    r#"
                    INSERT INTO ami.agents (code, display_name, workspace_id, visibility_scope, status)
                    SELECT $1, $2, workspace_id, 'agent_private', 'active'
                    FROM ami.workspaces
                    WHERE code = $3
                    RETURNING agent_id
                    "#,
                    &[&owner_agent_code, &owner_agent_name, &workspace_code],
                )
                .await?
                .get(0);
            let namespace_codes = (0..51)
                .map(|index| format!("auto_scope_{suffix}_{index:02}"))
                .collect::<Vec<_>>();
            let ineligible_scopes = vec![
                (format!("auto_scope_retracted_{suffix}"), "project_shared", "retracted", "raw", "unverified", "hot"),
                (format!("auto_scope_superseded_{suffix}"), "project_shared", "superseded", "raw", "unverified", "hot"),
                (format!("auto_scope_disputed_{suffix}"), "project_shared", "raw", "disputed", "unverified", "hot"),
                (format!("auto_scope_rejected_{suffix}"), "project_shared", "raw", "raw", "rejected", "hot"),
                (format!("auto_scope_archived_{suffix}"), "project_shared", "raw", "raw", "unverified", "archived"),
                (format!("auto_scope_quarantine_{suffix}"), "quarantine", "raw", "raw", "unverified", "hot"),
            ];

            for code in namespace_codes.iter().chain(ineligible_scopes.iter().map(|entry| &entry.0)) {
                ensure_namespace(
                    &client,
                    project.project_id,
                    code,
                    None,
                    "local_strict",
                )
                .await?;
            }

            let first_sequence: i64 = client
                .query_one(
                    "SELECT COALESCE(MIN(server_order_seq), 0) - 1000 FROM ami.memory_raw_events",
                    &[],
                )
                .await?
                .get(0);

            for (index, (namespace_code, visibility_scope, truth_state, trust_state, verification_state, lifecycle_state)) in ineligible_scopes.iter().enumerate() {
                let event_id = Uuid::new_v4();
                let event_id_text = event_id.to_string();
                let payload = json!({
                    "proof": "ineligible raw events must not be auto-extracted",
                    "scope_index": index
                });
                let inserted = client
                    .execute(
                        r#"
                        INSERT INTO ami.memory_raw_events (
                            memory_raw_event_id, workspace_id, project_id, namespace_id,
                            event_kind, item_kind, visibility_scope, sensitivity_class, derivation_kind,
                            truth_state, trust_state, verification_state, lifecycle_state,
                            title, summary, body,
                            source_event_ids, artifact_refs, message_refs, evidence_span,
                            server_received_at_epoch_ms, payload, server_order_seq
                        )
                        SELECT
                            $1::uuid, w.workspace_id, p.project_id, n.namespace_id,
                            'memory_candidate_write', 'raw_fact', $9::text, 'internal', 'auto_extract',
                            $10::text, $11::text, $12::text, $13::text,
                            'Ineligible auto-extract fixture', 'Must remain pending',
                            'A rejected or terminal raw event must not become an active memory item.',
                            jsonb_build_array($2::text), '[]'::jsonb, '[]'::jsonb, '{}'::jsonb,
                            $3, $4::jsonb, $5
                        FROM ami.workspaces w
                        JOIN ami.projects p ON p.workspace_id = w.workspace_id
                        JOIN ami.namespaces n ON n.project_id = p.project_id
                        WHERE w.code = $6 AND p.code = $7 AND n.code = $8
                        "#,
                        &[
                            &event_id,
                            &event_id_text,
                            &now_epoch_ms,
                            &payload,
                            &(first_sequence + 100 + index as i64),
                            &workspace_code,
                            &project_code,
                            namespace_code,
                            visibility_scope,
                            truth_state,
                            trust_state,
                            verification_state,
                            lifecycle_state,
                        ],
                    )
                    .await?;
                if inserted != 1 {
                    bail!("ineligible raw event fixture was not inserted for namespace {namespace_code}");
                }
            }

            for (index, namespace_code) in namespace_codes.iter().enumerate() {
                let event_id = Uuid::new_v4();
                let event_id_text = event_id.to_string();
                let payload = json!({
                    "proof": "all pending scopes are discovered",
                    "scope_index": index,
                    "stage2_runtime": {
                        "source_policy_marker": "preserve-existing-stage2",
                        "policy_and_scope_filter": {
                            "upstream_marker": "preserve-existing-policy"
                        }
                    }
                });
                let inserted = client
                    .execute(
                        r#"
                        INSERT INTO ami.memory_raw_events (
                            memory_raw_event_id, workspace_id, project_id, namespace_id, owner_agent_id,
                            event_kind, item_kind, visibility_scope, sensitivity_class, derivation_kind,
                            truth_state, trust_state, verification_state, lifecycle_state,
                            title, summary, body,
                            source_event_ids, artifact_refs, message_refs, evidence_span,
                            server_received_at_epoch_ms, payload, server_order_seq
                        )
                        SELECT
                            $1::uuid, w.workspace_id, p.project_id, n.namespace_id, $9::uuid,
                            'memory_candidate_write', 'raw_fact', p.visibility_scope, $10::text, 'auto_extract',
                            'raw', 'raw', 'unverified', 'hot',
                            'Pending scope fixture', 'Auto-extract scope proof',
                            'Fixture body for global pending-scope discovery.',
                            jsonb_build_array($2::text), '[]'::jsonb, '[]'::jsonb, '{}'::jsonb,
                            $3, $4::jsonb, $5
                        FROM ami.workspaces w
                        JOIN ami.projects p ON p.workspace_id = w.workspace_id
                        JOIN ami.namespaces n ON n.project_id = p.project_id
                        WHERE w.code = $6 AND p.code = $7 AND n.code = $8
                        "#,
                        &[
                            &event_id,
                            &event_id_text,
                            &now_epoch_ms,
                            &payload,
                            &(first_sequence + index as i64),
                            &workspace_code,
                            &project_code,
                            namespace_code,
                            &if index == 0 { Some(owner_agent_id) } else { None },
                            &if index == 0 { "confidential" } else { "internal" },
                        ],
                    )
                    .await?;
                if inserted != 1 {
                    bail!("raw event fixture was not inserted for namespace {namespace_code}");
                }
            }

            let scopes = pending_scopes(&client).await?;
            let found_for_project = scopes
                .into_iter()
                .filter_map(|(found_project, namespace)| {
                    (found_project == project_code).then_some(namespace)
                })
                .collect::<Vec<_>>();

            anyhow::ensure!(
                found_for_project == namespace_codes,
                "pending_scopes must return all 51 eligible scopes in oldest-event order and exclude terminal/untrusted scopes; found {}",
                found_for_project.len()
            );

            let mut extracted = 0usize;
            for namespace_code in &namespace_codes {
                let report =
                    run_auto_extract(&mut client, &project_code, namespace_code, 25).await?;
                anyhow::ensure!(
                    report.scanned == 1
                        && report.created == 1
                        && report.skipped_already_extracted == 0
                        && report.errors == 0,
                    "expected exactly one successful extraction for scope {namespace_code}, got {report:?}"
                );
                extracted += report.created;
            }
            anyhow::ensure!(
                extracted == namespace_codes.len(),
                "expected all 51 discovered scopes to be extracted; extracted {extracted}"
            );

            let extracted_items: i64 = client
                .query_one(
                    r#"
                    SELECT COUNT(*)::bigint
                    FROM ami.memory_items mi
                    JOIN ami.projects p ON p.project_id = mi.project_id
                    JOIN ami.namespaces n
                      ON n.namespace_id = mi.namespace_id
                     AND n.project_id = p.project_id
                    WHERE p.code = $1
                      AND n.code = ANY($2::text[])
                      AND mi.item_kind = 'fact'
                      AND mi.derivation_kind = 'extract'
                      AND mi.title = 'Pending scope fixture'
                    "#,
                    &[&project_code, &namespace_codes],
                )
                .await?
                .get(0);
            anyhow::ensure!(
                extracted_items == 51,
                "expected 51 extracted facts, found {extracted_items}"
            );
            let ineligible_item_count: i64 = client
                .query_one(
                    r#"
                    SELECT COUNT(*)::bigint
                    FROM ami.memory_items mi
                    JOIN ami.projects p ON p.project_id = mi.project_id
                    JOIN ami.namespaces n ON n.namespace_id = mi.namespace_id
                    WHERE p.code = $1
                      AND n.code = ANY($2::text[])
                      AND mi.title = 'Ineligible auto-extract fixture'
                    "#,
                    &[
                        &project_code,
                        &ineligible_scopes.iter().map(|entry| entry.0.clone()).collect::<Vec<_>>(),
                    ],
                )
                .await?
                .get(0);
            anyhow::ensure!(
                ineligible_item_count == 0,
                "terminal/untrusted raw events must not become memory items; found {ineligible_item_count}"
            );

            let linked_sources: i64 = client
                .query_one(
                    r#"
                    SELECT COUNT(DISTINCT mre.memory_raw_event_id)::bigint
                    FROM ami.memory_raw_events mre
                    JOIN ami.projects p ON p.project_id = mre.project_id
                    JOIN ami.namespaces n
                      ON n.namespace_id = mre.namespace_id
                     AND n.project_id = p.project_id
                    JOIN ami.memory_provenance mp
                      ON mp.project_id = mre.project_id
                     AND mp.namespace_id = mre.namespace_id
                     AND mp.source_event_id = mre.memory_raw_event_id::text
                    WHERE p.code = $1
                      AND n.code = ANY($2::text[])
                      AND mre.item_kind = 'raw_fact'
                      AND mre.title = 'Pending scope fixture'
                    "#,
                    &[&project_code, &namespace_codes],
                )
                .await?
                .get(0);
            anyhow::ensure!(
                linked_sources == 51,
                "all 51 source events must have explicit memory provenance; found {linked_sources}"
            );

            let policy_row = client
                .query_one(
                    r#"
                    SELECT
                        mi.metadata#>>'{auto_extract_source_policy,visibility_scope}',
                        mi.metadata#>>'{auto_extract_source_policy,sensitivity_class}',
                        mi.metadata#>>'{auto_extract_source_policy,owner_agent_code}',
                        mi.owner_agent_id,
                        mi.metadata#>>'{stage2_runtime,policy_and_scope_filter,scope_allowed}',
                        mi.metadata#>>'{stage2_runtime,source_policy_marker}',
                        mi.metadata#>>'{stage2_runtime,policy_and_scope_filter,upstream_marker}'
                    FROM ami.memory_items mi
                    JOIN ami.projects p ON p.project_id = mi.project_id
                    JOIN ami.namespaces n ON n.namespace_id = mi.namespace_id
                    WHERE p.code = $1 AND n.code = $2
                      AND mi.title = 'Pending scope fixture'
                    "#,
                    &[&project_code, &namespace_codes[0]],
                )
                .await?;
            let preserved_scope: Option<String> = policy_row.get(0);
            let preserved_sensitivity: Option<String> = policy_row.get(1);
            let preserved_owner: Option<String> = policy_row.get(2);
            let preserved_owner_id: Option<Uuid> = policy_row.get(3);
            let computed_scope_allowed: Option<String> = policy_row.get(4);
            let preserved_stage2_marker: Option<String> = policy_row.get(5);
            let preserved_policy_marker: Option<String> = policy_row.get(6);
            anyhow::ensure!(preserved_scope.as_deref() == Some("project_shared"));
            anyhow::ensure!(preserved_sensitivity.as_deref() == Some("confidential"));
            anyhow::ensure!(preserved_owner.as_deref() == Some(owner_agent_code.as_str()));
            anyhow::ensure!(preserved_owner_id == Some(owner_agent_id));
            anyhow::ensure!(computed_scope_allowed.as_deref() == Some("true"));
            anyhow::ensure!(preserved_stage2_marker.as_deref() == Some("preserve-existing-stage2"));
            anyhow::ensure!(preserved_policy_marker.as_deref() == Some("preserve-existing-policy"));
            Ok(())
        }
        .await;

        let cleanup_result: Result<()> = async {
            client.batch_execute("BEGIN").await?;
            client
                .batch_execute("ALTER TABLE ami.memory_raw_events DISABLE TRIGGER USER")
                .await?;
            client
                .execute("DELETE FROM ami.projects WHERE code = $1", &[&project_code])
                .await?;
            client
                .execute(
                    "DELETE FROM ami.agents WHERE code = $1",
                    &[&owner_agent_code],
                )
                .await?;
            client
                .execute(
                    "DELETE FROM ami.workspaces WHERE code = $1",
                    &[&workspace_code],
                )
                .await?;
            client
                .batch_execute("ALTER TABLE ami.memory_raw_events ENABLE TRIGGER USER")
                .await?;
            client.batch_execute("COMMIT").await?;
            Ok(())
        }
        .await;
        if cleanup_result.is_err() {
            let _ = client.batch_execute("ROLLBACK").await;
        }
        let _ = std::fs::remove_dir_all(&repo_root);
        result?;
        cleanup_result?;
        Ok(())
    }
}

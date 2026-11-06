use super::*;
use serde::Serialize;
use serde_json::Value;
#[cfg(test)]
use serde_json::json;
use tokio_postgres::Row;

#[cfg(test)]
const EVIDENCE_ENTITY_KINDS: &[&str] = &[
    "memory_item",
    "memory_provenance",
    "code_document",
    "code_symbol",
];
#[cfg(test)]
const TASK_EVIDENCE_RELATION_KINDS: &[&str] = &[
    "supports",
    "contradicts",
    "requires",
    "derived_from",
    "context_for",
];

#[derive(Debug, Clone)]
#[cfg(test)]
pub struct EvidenceNodeInsert<'a> {
    pub entity_kind: &'a str,
    pub entity_id: Uuid,
    pub source_kind: &'a str,
    pub source_event_id: &'a str,
    pub evidence: &'a Value,
    pub source_event_ids: &'a Value,
    pub artifact_refs: &'a Value,
    pub message_refs: &'a Value,
    pub evidence_span: &'a Value,
    pub derivation_kind: &'a str,
    pub schema_version: &'a str,
    pub recorded_at_epoch_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg(test)]
pub struct EvidenceNodeRecord {
    pub evidence_node_id: Uuid,
    pub workspace_code: String,
    pub project_code: String,
    pub namespace_code: String,
    pub entity_kind: String,
    pub entity_id: Uuid,
    pub entity_revision: String,
    pub current_entity_revision: Option<String>,
    pub freshness_state: String,
    pub source_kind: String,
    pub source_event_id: String,
    pub evidence: Value,
    pub source_event_ids: Value,
    pub artifact_refs: Value,
    pub message_refs: Value,
    pub evidence_span: Value,
    pub derivation_kind: String,
    pub schema_version: String,
    pub recorded_at_epoch_ms: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Clone)]
#[cfg(test)]
pub struct TaskEvidenceEdgeInsert<'a> {
    pub task_node_id: Uuid,
    pub evidence_node_id: Uuid,
    pub relation_kind: &'a str,
    pub edge_state: &'a str,
    pub trust_state: &'a str,
    pub source_kind: &'a str,
    pub source_event_id: &'a str,
    pub evidence: &'a Value,
    pub source_event_ids: &'a Value,
    pub artifact_refs: &'a Value,
    pub message_refs: &'a Value,
    pub evidence_span: &'a Value,
    pub derivation_kind: &'a str,
    pub schema_version: &'a str,
    pub recorded_at_epoch_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskEvidenceEdgeRecord {
    pub task_evidence_edge_id: Uuid,
    pub workspace_code: String,
    pub project_code: String,
    pub namespace_code: String,
    pub task_node_id: Uuid,
    pub evidence_node_id: Uuid,
    pub entity_kind: String,
    pub entity_id: Uuid,
    pub expected_entity_revision: String,
    pub current_entity_revision: Option<String>,
    pub freshness_state: String,
    pub relation_kind: String,
    pub edge_state: String,
    pub trust_state: String,
    pub source_kind: String,
    pub source_event_id: String,
    pub evidence: Value,
    pub source_event_ids: Value,
    pub artifact_refs: Value,
    pub message_refs: Value,
    pub evidence_span: Value,
    pub derivation_kind: String,
    pub schema_version: String,
    pub recorded_at_epoch_ms: Option<i64>,
    pub created_at: String,
}

#[cfg(test)]
const EVIDENCE_NODE_SELECT: &str = r#"
    SELECT
        evidence.evidence_node_id,
        workspace.code,
        project.code,
        ns.code,
        evidence.entity_kind,
        evidence.entity_id,
        evidence.entity_revision,
        evidence.current_entity_revision,
        evidence.freshness_state,
        evidence.source_kind,
        evidence.source_event_id,
        evidence.evidence,
        evidence.source_event_ids,
        evidence.artifact_refs,
        evidence.message_refs,
        evidence.evidence_span,
        evidence.derivation_kind,
        evidence.schema_version,
        evidence.recorded_at_epoch_ms,
        evidence.created_at::text
    FROM ami.evidence_nodes_currentness evidence
    JOIN ami.workspaces workspace ON workspace.workspace_id = evidence.workspace_id
    JOIN ami.projects project ON project.project_id = evidence.project_id
    JOIN ami.namespaces ns ON ns.namespace_id = evidence.namespace_id
"#;

const TASK_EVIDENCE_EDGE_SELECT: &str = r#"
    SELECT
        edge.task_evidence_edge_id,
        workspace.code,
        project.code,
        ns.code,
        edge.task_node_id,
        edge.evidence_node_id,
        edge.entity_kind,
        edge.entity_id,
        edge.expected_entity_revision,
        edge.current_entity_revision,
        edge.freshness_state,
        edge.relation_kind,
        edge.edge_state,
        edge.trust_state,
        edge.source_kind,
        edge.source_event_id,
        edge.evidence,
        edge.source_event_ids,
        edge.artifact_refs,
        edge.message_refs,
        edge.evidence_span,
        edge.derivation_kind,
        edge.schema_version,
        edge.recorded_at_epoch_ms,
        edge.created_at::text
    FROM ami.task_evidence_edges_currentness edge
    JOIN ami.workspaces workspace ON workspace.workspace_id = edge.workspace_id
    JOIN ami.projects project ON project.project_id = edge.project_id
    JOIN ami.namespaces ns ON ns.namespace_id = edge.namespace_id
"#;

#[cfg(test)]
fn evidence_node_record_from_row(row: &Row) -> EvidenceNodeRecord {
    EvidenceNodeRecord {
        evidence_node_id: row.get(0),
        workspace_code: row.get(1),
        project_code: row.get(2),
        namespace_code: row.get(3),
        entity_kind: row.get(4),
        entity_id: row.get(5),
        entity_revision: row.get(6),
        current_entity_revision: row.get(7),
        freshness_state: row.get(8),
        source_kind: row.get(9),
        source_event_id: row.get(10),
        evidence: row.get(11),
        source_event_ids: row.get(12),
        artifact_refs: row.get(13),
        message_refs: row.get(14),
        evidence_span: row.get(15),
        derivation_kind: row.get(16),
        schema_version: row.get(17),
        recorded_at_epoch_ms: row.get(18),
        created_at: row.get(19),
    }
}

fn task_evidence_edge_record_from_row(row: &Row) -> TaskEvidenceEdgeRecord {
    TaskEvidenceEdgeRecord {
        task_evidence_edge_id: row.get(0),
        workspace_code: row.get(1),
        project_code: row.get(2),
        namespace_code: row.get(3),
        task_node_id: row.get(4),
        evidence_node_id: row.get(5),
        entity_kind: row.get(6),
        entity_id: row.get(7),
        expected_entity_revision: row.get(8),
        current_entity_revision: row.get(9),
        freshness_state: row.get(10),
        relation_kind: row.get(11),
        edge_state: row.get(12),
        trust_state: row.get(13),
        source_kind: row.get(14),
        source_event_id: row.get(15),
        evidence: row.get(16),
        source_event_ids: row.get(17),
        artifact_refs: row.get(18),
        message_refs: row.get(19),
        evidence_span: row.get(20),
        derivation_kind: row.get(21),
        schema_version: row.get(22),
        recorded_at_epoch_ms: row.get(23),
        created_at: row.get(24),
    }
}

#[cfg(test)]
fn validate_evidence_envelope(
    source_kind: &str,
    source_event_id: &str,
    evidence: &Value,
    source_event_ids: &Value,
    artifact_refs: &Value,
    message_refs: &Value,
    evidence_span: &Value,
    derivation_kind: &str,
    schema_version: &str,
) -> Result<()> {
    if source_kind.trim().is_empty()
        || source_event_id.trim().is_empty()
        || schema_version.trim().is_empty()
    {
        anyhow::bail!("evidence graph requires non-empty source, event, and schema identifiers");
    }
    if !evidence.is_object() || !evidence_span.is_object() {
        anyhow::bail!("evidence graph and evidence_span payloads must be JSON objects");
    }
    if !source_event_ids.is_array() || !artifact_refs.is_array() || !message_refs.is_array() {
        anyhow::bail!(
            "evidence graph source_event_ids, artifact_refs and message_refs must be JSON arrays"
        );
    }
    if !matches!(
        derivation_kind,
        "raw_capture"
            | "extract"
            | "summary"
            | "merge"
            | "import"
            | "verified_write_back"
            | "operator_write"
    ) {
        anyhow::bail!("unsupported evidence graph derivation kind: {derivation_kind}");
    }
    Ok(())
}

#[cfg(test)]
pub async fn create_evidence_node(
    client: &Client,
    project_code: &str,
    namespace_code: &str,
    insert: &EvidenceNodeInsert<'_>,
) -> Result<EvidenceNodeRecord> {
    if !EVIDENCE_ENTITY_KINDS.contains(&insert.entity_kind) {
        anyhow::bail!("unsupported evidence entity kind: {}", insert.entity_kind);
    }
    validate_evidence_envelope(
        insert.source_kind,
        insert.source_event_id,
        insert.evidence,
        insert.source_event_ids,
        insert.artifact_refs,
        insert.message_refs,
        insert.evidence_span,
        insert.derivation_kind,
        insert.schema_version,
    )?;
    let (workspace_id, project, namespace) =
        resolve_scope_ids(client, project_code, namespace_code).await?;

    let row = client
        .query_opt(
            r#"
            WITH revision AS (
                SELECT ami.evidence_entity_revision($4, $5, $1, $2, $3) AS entity_revision
            ), inserted AS (
                INSERT INTO ami.evidence_nodes (
                    workspace_id, project_id, namespace_id, entity_kind, entity_id,
                    entity_revision, source_kind, source_event_id, evidence,
                    source_event_ids, artifact_refs, message_refs, evidence_span,
                    derivation_kind, schema_version, recorded_at_epoch_ms
                )
                SELECT
                    $1, $2, $3, $4, $5, revision.entity_revision, $6, $7,
                    $8::jsonb, $9::jsonb, $10::jsonb, $11::jsonb, $12::jsonb,
                    $13, $14, $15
                FROM revision
                WHERE revision.entity_revision IS NOT NULL
                ON CONFLICT (
                    workspace_id, project_id, namespace_id, entity_kind, entity_id, entity_revision
                ) DO NOTHING
                RETURNING evidence_node_id
            ), resolved AS (
                SELECT inserted.evidence_node_id FROM inserted
                UNION ALL
                SELECT existing.evidence_node_id
                FROM ami.evidence_nodes existing
                CROSS JOIN revision
                WHERE existing.workspace_id = $1
                  AND existing.project_id = $2
                  AND existing.namespace_id = $3
                  AND existing.entity_kind = $4
                  AND existing.entity_id = $5
                  AND existing.entity_revision = revision.entity_revision
                  AND NOT EXISTS (SELECT 1 FROM inserted)
            )
            SELECT evidence_node_id FROM resolved LIMIT 1
            "#,
            &[
                &workspace_id,
                &project.project_id,
                &namespace.namespace_id,
                &insert.entity_kind,
                &insert.entity_id,
                &insert.source_kind,
                &insert.source_event_id,
                &insert.evidence,
                &insert.source_event_ids,
                &insert.artifact_refs,
                &insert.message_refs,
                &insert.evidence_span,
                &insert.derivation_kind,
                &insert.schema_version,
                &insert.recorded_at_epoch_ms,
            ],
        )
        .await
        .context("failed to capture versioned evidence node")?;
    let Some(row) = row else {
        anyhow::bail!(
            "evidence source missing, outside exact project/namespace, or no longer revision-stable"
        );
    };
    get_evidence_node(
        client,
        project.project_id,
        namespace.namespace_id,
        row.get(0),
    )
    .await
}

#[cfg(test)]
pub async fn get_evidence_node(
    client: &Client,
    project_id: Uuid,
    namespace_id: Uuid,
    evidence_node_id: Uuid,
) -> Result<EvidenceNodeRecord> {
    let query = format!(
        "{EVIDENCE_NODE_SELECT} WHERE evidence.evidence_node_id = $1 AND evidence.project_id = $2 AND evidence.namespace_id = $3"
    );
    let row = client
        .query_opt(&query, &[&evidence_node_id, &project_id, &namespace_id])
        .await
        .context("failed to read evidence node")?
        .ok_or_else(|| anyhow::anyhow!("evidence node not found in exact project/namespace"))?;
    Ok(evidence_node_record_from_row(&row))
}

#[cfg(test)]
pub async fn create_task_evidence_edge(
    client: &Client,
    project_code: &str,
    namespace_code: &str,
    insert: &TaskEvidenceEdgeInsert<'_>,
) -> Result<TaskEvidenceEdgeRecord> {
    if !TASK_EVIDENCE_RELATION_KINDS.contains(&insert.relation_kind) {
        anyhow::bail!(
            "unsupported task-evidence relation kind: {}",
            insert.relation_kind
        );
    }
    if !matches!(
        insert.edge_state,
        "proposed" | "active" | "inactive" | "superseded" | "archived" | "quarantined"
    ) {
        anyhow::bail!(
            "unsupported task-evidence edge state: {}",
            insert.edge_state
        );
    }
    if !matches!(
        insert.trust_state,
        "raw" | "proposed" | "verified" | "disputed" | "quarantined"
    ) {
        anyhow::bail!(
            "unsupported task-evidence edge trust state: {}",
            insert.trust_state
        );
    }
    validate_evidence_envelope(
        insert.source_kind,
        insert.source_event_id,
        insert.evidence,
        insert.source_event_ids,
        insert.artifact_refs,
        insert.message_refs,
        insert.evidence_span,
        insert.derivation_kind,
        insert.schema_version,
    )?;
    let (workspace_id, project, namespace) =
        resolve_scope_ids(client, project_code, namespace_code).await?;

    let row = client
        .query_opt(
            r#"
            WITH inserted AS (
                INSERT INTO ami.task_evidence_edges (
                    workspace_id, project_id, namespace_id, task_node_id, evidence_node_id,
                    relation_kind, edge_state, trust_state, expected_entity_revision,
                    source_kind, source_event_id, evidence, source_event_ids, artifact_refs,
                    message_refs, evidence_span, derivation_kind, schema_version, recorded_at_epoch_ms
                )
                SELECT
                    $1, $2, $3, $4, evidence.evidence_node_id,
                    $6, $7, $8, evidence.entity_revision, $9, $10,
                    $11::jsonb, $12::jsonb, $13::jsonb, $14::jsonb, $15::jsonb,
                    $16, $17, $18
                FROM ami.evidence_nodes_currentness evidence
                WHERE evidence.evidence_node_id = $5
                  AND evidence.workspace_id = $1
                  AND evidence.project_id = $2
                  AND evidence.namespace_id = $3
                  AND evidence.freshness_state = 'current'
                ON CONFLICT (task_node_id, evidence_node_id, relation_kind) DO NOTHING
                RETURNING *
            ), audit AS (
                INSERT INTO ami.task_evidence_edge_events (
                    workspace_id, project_id, namespace_id, task_evidence_edge_id,
                    event_kind, prior_edge_state, next_edge_state,
                    prior_trust_state, next_trust_state, expected_entity_revision,
                    current_entity_revision, freshness_state, source_kind, source_event_id,
                    evidence, derivation_kind, schema_version, recorded_at_epoch_ms
                )
                SELECT
                    edge.workspace_id, edge.project_id, edge.namespace_id,
                    edge.task_evidence_edge_id, 'created', NULL, edge.edge_state,
                    NULL, edge.trust_state, edge.expected_entity_revision,
                    edge.expected_entity_revision, 'current', edge.source_kind,
                    edge.source_event_id, edge.evidence, edge.derivation_kind,
                    'task-evidence-edge-event-v1', edge.recorded_at_epoch_ms
                FROM inserted edge
                RETURNING task_evidence_edge_id
            ), resolved AS (
                SELECT inserted.task_evidence_edge_id
                FROM inserted JOIN audit USING (task_evidence_edge_id)
                UNION ALL
                SELECT existing.task_evidence_edge_id
                FROM ami.task_evidence_edges existing
                WHERE existing.workspace_id = $1
                  AND existing.project_id = $2
                  AND existing.namespace_id = $3
                  AND existing.task_node_id = $4
                  AND existing.evidence_node_id = $5
                  AND existing.relation_kind = $6
                  AND NOT EXISTS (SELECT 1 FROM inserted)
            )
            SELECT task_evidence_edge_id FROM resolved LIMIT 1
            "#,
            &[
                &workspace_id,
                &project.project_id,
                &namespace.namespace_id,
                &insert.task_node_id,
                &insert.evidence_node_id,
                &insert.relation_kind,
                &insert.edge_state,
                &insert.trust_state,
                &insert.source_kind,
                &insert.source_event_id,
                &insert.evidence,
                &insert.source_event_ids,
                &insert.artifact_refs,
                &insert.message_refs,
                &insert.evidence_span,
                &insert.derivation_kind,
                &insert.schema_version,
                &insert.recorded_at_epoch_ms,
            ],
        )
        .await
        .context("failed to link task node to current evidence revision")?;
    let Some(row) = row else {
        anyhow::bail!(
            "evidence node is stale, missing, quarantined, or outside the exact task scope"
        );
    };
    get_task_evidence_edge(
        client,
        project.project_id,
        namespace.namespace_id,
        row.get(0),
    )
    .await
}

#[cfg(test)]
pub async fn get_task_evidence_edge(
    client: &Client,
    project_id: Uuid,
    namespace_id: Uuid,
    task_evidence_edge_id: Uuid,
) -> Result<TaskEvidenceEdgeRecord> {
    let query = format!(
        "{TASK_EVIDENCE_EDGE_SELECT} WHERE edge.task_evidence_edge_id = $1 AND edge.project_id = $2 AND edge.namespace_id = $3"
    );
    let row = client
        .query_opt(
            &query,
            &[&task_evidence_edge_id, &project_id, &namespace_id],
        )
        .await
        .context("failed to read task-evidence edge")?
        .ok_or_else(|| {
            anyhow::anyhow!("task-evidence edge not found in exact project/namespace")
        })?;
    Ok(task_evidence_edge_record_from_row(&row))
}

#[cfg(test)]
pub async fn list_task_evidence_edges_for_task(
    client: &Client,
    project_id: Uuid,
    namespace_id: Uuid,
    task_node_id: Uuid,
    include_stale: bool,
    limit: i64,
) -> Result<Vec<TaskEvidenceEdgeRecord>> {
    let limit = limit.clamp(1, 512);
    let query = format!(
        "{TASK_EVIDENCE_EDGE_SELECT}
         WHERE edge.project_id = $1
           AND edge.namespace_id = $2
           AND edge.task_node_id = $3
           AND ($4 OR edge.freshness_state = 'current')
         ORDER BY
           CASE edge.freshness_state WHEN 'current' THEN 0 ELSE 1 END,
           CASE edge.trust_state WHEN 'verified' THEN 0 WHEN 'proposed' THEN 1 ELSE 2 END,
           edge.created_at DESC,
           edge.task_evidence_edge_id
         LIMIT $5"
    );
    let rows = client
        .query(
            &query,
            &[
                &project_id,
                &namespace_id,
                &task_node_id,
                &include_stale,
                &limit,
            ],
        )
        .await
        .context("failed to list task evidence edges")?;
    Ok(rows
        .iter()
        .map(task_evidence_edge_record_from_row)
        .collect())
}

pub async fn list_task_evidence_edges_for_nodes(
    client: &Client,
    project_id: Uuid,
    namespace_id: Uuid,
    task_node_ids: &[Uuid],
    include_stale: bool,
    limit: i64,
) -> Result<Vec<TaskEvidenceEdgeRecord>> {
    if task_node_ids.is_empty() {
        return Ok(Vec::new());
    }
    let limit = limit.clamp(1, 512);
    let query = format!(
        "{TASK_EVIDENCE_EDGE_SELECT}
         WHERE edge.project_id = $1
           AND edge.namespace_id = $2
           AND edge.task_node_id = ANY($3)
           AND ($4 OR edge.freshness_state = 'current')
         ORDER BY
           CASE edge.freshness_state WHEN 'current' THEN 0 ELSE 1 END,
           CASE edge.trust_state WHEN 'verified' THEN 0 WHEN 'proposed' THEN 1 ELSE 2 END,
           edge.created_at DESC,
           edge.task_node_id,
           edge.task_evidence_edge_id
         LIMIT $5"
    );
    let rows = client
        .query(
            &query,
            &[
                &project_id,
                &namespace_id,
                &task_node_ids,
                &include_stale,
                &limit,
            ],
        )
        .await
        .context("failed to list bounded task evidence edges")?;
    Ok(rows
        .iter()
        .map(task_evidence_edge_record_from_row)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn evidence_graph_versions_references_and_fails_closed_on_stale_or_concurrent_mutation()
    -> Result<()> {
        use crate::config::AppConfig;
        use crate::postgres::{
            bootstrap_schema, connect_admin, ensure_namespace, ensure_workspace,
            get_project_by_code, upsert_project,
        };
        use std::time::{Duration, SystemTime, UNIX_EPOCH};

        let cfg = AppConfig::from_env()?;
        let configured_db = cfg
            .postgres_dsn
            .split('?')
            .next()
            .and_then(|dsn| dsn.rsplit('/').next())
            .unwrap_or_default();
        if configured_db != "amai_test" {
            eprintln!("evidence graph integration test skipped: DSN is not amai_test");
            return Ok(());
        }
        let client = connect_admin(&cfg).await?;
        bootstrap_schema(&client, &cfg).await?;
        let suffix = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let workspace_code = format!("evidence_graph_ws_{suffix}");
        let project_code = format!("evidence_graph_project_{suffix}");
        let project_root = format!("/tmp/{project_code}");
        std::fs::create_dir_all(&project_root)?;
        ensure_workspace(&client, &workspace_code, "Evidence graph test", "active").await?;
        upsert_project(
            &client,
            &project_code,
            "Evidence graph test project",
            &project_root,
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
            "continuity",
            None,
            "local_strict",
        )
        .await?;
        ensure_namespace(
            &client,
            project.project_id,
            "evidence_foreign_namespace",
            None,
            "local_strict",
        )
        .await?;
        let (workspace_id, project, namespace) =
            resolve_scope_ids(&client, &project_code, "continuity").await?;

        async fn insert_task(
            client: &Client,
            project_code: &str,
            namespace_code: &str,
            suffix: &str,
            label: &str,
        ) -> Result<Uuid> {
            let row = client
                .query_one(
                    r#"
                    INSERT INTO ami.task_nodes (
                        workspace_id, project_id, namespace_id, task_key, task_role,
                        headline, execution_state, lifecycle_state, source_event_ids,
                        derivation_kind, source_kind, evidence_span
                    )
                    SELECT
                        project.workspace_id, project.project_id, namespace.namespace_id,
                        $3, 'child', $4, 'ready', 'hot', jsonb_build_array($5::text),
                        'operator_write', 'evidence_graph_test', jsonb_build_object('test', true)
                    FROM ami.projects project
                    JOIN ami.namespaces namespace ON namespace.project_id = project.project_id
                    WHERE project.code = $1 AND namespace.code = $2
                    RETURNING task_node_id
                    "#,
                    &[
                        &project_code,
                        &namespace_code,
                        &format!("evidence-graph-{suffix}-{label}"),
                        &format!("Evidence graph {label}"),
                        &format!("evidence-graph-event-{suffix}-{label}"),
                    ],
                )
                .await?;
            Ok(row.get(0))
        }

        async fn insert_memory_item(
            client: &Client,
            project_code: &str,
            namespace_code: &str,
            suffix: &str,
            label: &str,
        ) -> Result<Uuid> {
            let row = client
                .query_one(
                    r#"
                    INSERT INTO ami.memory_items (
                        workspace_id, project_id, namespace_id, item_kind, title, body,
                        derivation_kind, source_event_ids, truth_state, trust_state
                    )
                    SELECT
                        project.workspace_id, project.project_id, namespace.namespace_id,
                        'fact', $3, $4, 'operator_write', jsonb_build_array($5::text),
                        'current', 'verified'
                    FROM ami.projects project
                    JOIN ami.namespaces namespace ON namespace.project_id = project.project_id
                    WHERE project.code = $1 AND namespace.code = $2
                    RETURNING memory_item_id
                    "#,
                    &[
                        &project_code,
                        &namespace_code,
                        &format!("Evidence source {label}"),
                        &format!("Versioned evidence body {suffix} {label}"),
                        &format!("memory-evidence-{suffix}-{label}"),
                    ],
                )
                .await?;
            Ok(row.get(0))
        }

        async fn current_node(
            client: &Client,
            project_id: Uuid,
            namespace_id: Uuid,
            entity_kind: &str,
            entity_id: Uuid,
        ) -> Result<EvidenceNodeRecord> {
            let row = client
                .query_opt(
                    "SELECT evidence_node_id FROM ami.evidence_nodes_currentness WHERE project_id = $1 AND namespace_id = $2 AND entity_kind = $3 AND entity_id = $4 AND freshness_state = 'current' ORDER BY created_at DESC LIMIT 1",
                    &[&project_id, &namespace_id, &entity_kind, &entity_id],
                )
                .await?
                .ok_or_else(|| anyhow::anyhow!("automatic evidence capture missing for {entity_kind} {entity_id}"))?;
            get_evidence_node(client, project_id, namespace_id, row.get(0)).await
        }

        let task_id = insert_task(
            &client,
            &project_code,
            "continuity",
            &suffix.to_string(),
            "main",
        )
        .await?;
        let memory_id = insert_memory_item(
            &client,
            &project_code,
            "continuity",
            &suffix.to_string(),
            "main",
        )
        .await?;
        client
            .execute(
                "UPDATE ami.task_nodes SET memory_item_id = $1, artifact_refs = jsonb_build_array('src/evidence_graph_fixture.rs', 'code-symbol:evidence_fixture'), updated_at = now() WHERE task_node_id = $2",
                &[&memory_id, &task_id],
            )
            .await?;
        let provenance_id: Uuid = client
            .query_one(
                r#"
                INSERT INTO ami.memory_provenance (
                    workspace_id, project_id, namespace_id, memory_item_id,
                    source_kind, source_event_id, trust_level, derivation_kind,
                    schema_version, details
                )
                VALUES (
                    $1, $2, $3, $4, 'evidence_graph_test', $5, 'verified',
                    'operator_write', 'memory-provenance-v1', '{"fixture":true}'::jsonb
                )
                RETURNING memory_provenance_id
                "#,
                &[
                    &workspace_id,
                    &project.project_id,
                    &namespace.namespace_id,
                    &memory_id,
                    &format!("provenance-source-{suffix}"),
                ],
            )
            .await?
            .get(0);
        let document_id = Uuid::new_v4();
        let document_hash = "a".repeat(64);
        client
            .execute(
                r#"
                INSERT INTO ami.code_documents (
                    document_id, project_id, namespace_id, repo_root, absolute_path,
                    relative_path, language, source_kind, file_sha256, line_count,
                    byte_count, content, metadata
                )
                VALUES ($1, $2, $3, $4, $5, 'src/evidence_graph_fixture.rs',
                        'rust', 'evidence_graph_test', $6, 1, 24,
                        'pub fn evidence_fixture() {}', '{"fixture":true}'::jsonb)
                "#,
                &[
                    &document_id,
                    &project.project_id,
                    &namespace.namespace_id,
                    &project_root,
                    &format!("{project_root}/src/evidence_graph_fixture.rs"),
                    &document_hash,
                ],
            )
            .await?;
        let symbol_id: Uuid = client
            .query_one(
                r#"
                INSERT INTO ami.code_symbols (
                    document_id, project_id, namespace_id, name, kind,
                    start_line, end_line, start_byte, end_byte, metadata
                )
                VALUES ($1, $2, $3, 'evidence_fixture', 'function', 1, 1, 0, 24, '{"fixture":true}'::jsonb)
                RETURNING symbol_id
                "#,
                &[&document_id, &project.project_id, &namespace.namespace_id],
            )
            .await?
            .get(0);

        let empty_array = json!([]);
        let span = json!({"test":"evidence-graph"});
        let source_evidence = json!({"captured_by":"integration-test"});
        let nodes = vec![
            current_node(
                &client,
                project.project_id,
                namespace.namespace_id,
                "memory_item",
                memory_id,
            )
            .await?,
            current_node(
                &client,
                project.project_id,
                namespace.namespace_id,
                "memory_provenance",
                provenance_id,
            )
            .await?,
            current_node(
                &client,
                project.project_id,
                namespace.namespace_id,
                "code_document",
                document_id,
            )
            .await?,
            current_node(
                &client,
                project.project_id,
                namespace.namespace_id,
                "code_symbol",
                symbol_id,
            )
            .await?,
        ];
        assert!(nodes.iter().all(|node| node.freshness_state == "current"));
        assert!(nodes.iter().all(|node| !node.entity_revision.is_empty()));

        let foreign_namespace_capture = create_evidence_node(
            &client,
            &project_code,
            "evidence_foreign_namespace",
            &EvidenceNodeInsert {
                entity_kind: "memory_item",
                entity_id: memory_id,
                source_kind: "evidence_graph_test",
                source_event_id: &format!("foreign-namespace-capture-{suffix}"),
                evidence: &source_evidence,
                source_event_ids: &empty_array,
                artifact_refs: &empty_array,
                message_refs: &empty_array,
                evidence_span: &span,
                derivation_kind: "operator_write",
                schema_version: "evidence-node-envelope-v1",
                recorded_at_epoch_ms: Some(1),
            },
        )
        .await;
        assert!(
            foreign_namespace_capture.is_err(),
            "evidence capture must reject a canonical source from another namespace"
        );
        let foreign_namespace_task = insert_task(
            &client,
            &project_code,
            "evidence_foreign_namespace",
            &suffix.to_string(),
            "foreign-namespace",
        )
        .await?;
        let cross_namespace_link = create_task_evidence_edge(
            &client,
            &project_code,
            "evidence_foreign_namespace",
            &TaskEvidenceEdgeInsert {
                task_node_id: foreign_namespace_task,
                evidence_node_id: nodes[0].evidence_node_id,
                relation_kind: "supports",
                edge_state: "active",
                trust_state: "verified",
                source_kind: "evidence_graph_test",
                source_event_id: &format!("cross-namespace-link-{suffix}"),
                evidence: &source_evidence,
                source_event_ids: &empty_array,
                artifact_refs: &empty_array,
                message_refs: &empty_array,
                evidence_span: &span,
                derivation_kind: "operator_write",
                schema_version: "task-evidence-edge-envelope-v1",
                recorded_at_epoch_ms: Some(2),
            },
        )
        .await;
        assert!(
            cross_namespace_link.is_err(),
            "task-evidence edges must not cross namespace boundaries"
        );

        let linked = list_task_evidence_edges_for_task(
            &client,
            project.project_id,
            namespace.namespace_id,
            task_id,
            true,
            20,
        )
        .await?;
        assert_eq!(linked.len(), 4);
        assert!(linked.iter().all(|edge| edge.freshness_state == "current"));

        let code_document_edge = linked
            .iter()
            .find(|edge| edge.entity_kind == "code_document")
            .expect("code document evidence edge exists");
        client
            .execute(
                "UPDATE ami.task_evidence_edges SET trust_state = 'disputed', updated_at = now() WHERE task_evidence_edge_id = $1",
                &[&code_document_edge.task_evidence_edge_id],
            )
            .await?;
        let transition_audit_count: i64 = client
            .query_one(
                "SELECT count(*) FROM ami.task_evidence_edge_events WHERE task_evidence_edge_id = $1 AND event_kind = 'trust_changed' AND source_kind = 'database_lifecycle_trigger'",
                &[&code_document_edge.task_evidence_edge_id],
            )
            .await?
            .get(0);
        assert_eq!(
            transition_audit_count, 1,
            "direct SQL lifecycle transitions must be audited by the database trigger"
        );

        client
            .execute(
                "UPDATE ami.memory_items SET object_version = object_version + 1, body = body || ' revised', updated_at = now() WHERE memory_item_id = $1",
                &[&memory_id],
            )
            .await?;
        let next_document_hash = "b".repeat(64);
        client
            .execute(
                "UPDATE ami.code_documents SET file_sha256 = $2, content = content || ' revised', indexed_at = now() WHERE document_id = $1",
                &[&document_id, &next_document_hash],
            )
            .await?;
        client
            .execute(
                r#"UPDATE ami.code_symbols SET metadata = metadata || '{"reindexed":true}'::jsonb WHERE symbol_id = $1"#,
                &[&symbol_id],
            )
            .await?;
        let after_change = list_task_evidence_edges_for_task(
            &client,
            project.project_id,
            namespace.namespace_id,
            task_id,
            true,
            20,
        )
        .await?;
        assert!(
            after_change.iter().any(|edge| {
                edge.entity_kind == "memory_item" && edge.freshness_state == "stale"
            })
        );
        assert!(after_change.iter().any(|edge| {
            edge.entity_kind == "memory_provenance" && edge.freshness_state == "stale"
        }));
        assert!(after_change.iter().any(|edge| {
            edge.entity_kind == "code_document" && edge.freshness_state == "stale"
        }));
        assert!(
            after_change.iter().any(|edge| {
                edge.entity_kind == "code_symbol" && edge.freshness_state == "stale"
            })
        );
        let current_only = list_task_evidence_edges_for_task(
            &client,
            project.project_id,
            namespace.namespace_id,
            task_id,
            false,
            20,
        )
        .await?;
        assert_eq!(current_only.len(), 4);
        assert!(
            current_only
                .iter()
                .any(|edge| edge.entity_kind == "memory_item")
        );
        assert!(
            current_only
                .iter()
                .any(|edge| edge.entity_kind == "memory_provenance")
        );
        assert!(
            current_only
                .iter()
                .any(|edge| edge.entity_kind == "code_document")
        );
        assert!(
            current_only
                .iter()
                .any(|edge| edge.entity_kind == "code_symbol")
        );
        let stale_event_count: i64 = client
            .query_one(
                "SELECT count(*) FROM ami.task_evidence_edge_events WHERE project_id = $1 AND namespace_id = $2 AND event_kind = 'stale_detected'",
                &[&project.project_id, &namespace.namespace_id],
            )
            .await?
            .get(0);
        assert_eq!(stale_event_count, 5);

        let other_task_id = insert_task(
            &client,
            &project_code,
            "continuity",
            &suffix.to_string(),
            "stale-attempt",
        )
        .await?;
        let stale_link = create_task_evidence_edge(
            &client,
            &project_code,
            "continuity",
            &TaskEvidenceEdgeInsert {
                task_node_id: other_task_id,
                evidence_node_id: nodes[0].evidence_node_id,
                relation_kind: "supports",
                edge_state: "active",
                trust_state: "verified",
                source_kind: "evidence_graph_test",
                source_event_id: &format!("stale-link-{suffix}"),
                evidence: &source_evidence,
                source_event_ids: &empty_array,
                artifact_refs: &empty_array,
                message_refs: &empty_array,
                evidence_span: &span,
                derivation_kind: "operator_write",
                schema_version: "task-evidence-edge-envelope-v1",
                recorded_at_epoch_ms: Some(3),
            },
        )
        .await;
        assert!(
            stale_link.is_err(),
            "a stale source revision must not create a new task-evidence edge"
        );

        let race_memory_id = insert_memory_item(
            &client,
            &project_code,
            "continuity",
            &suffix.to_string(),
            "race",
        )
        .await?;
        let race_task_id = insert_task(
            &client,
            &project_code,
            "continuity",
            &suffix.to_string(),
            "race",
        )
        .await?;
        let race_node = create_evidence_node(
            &client,
            &project_code,
            "continuity",
            &EvidenceNodeInsert {
                entity_kind: "memory_item",
                entity_id: race_memory_id,
                source_kind: "evidence_graph_test",
                source_event_id: &format!("race-capture-{suffix}"),
                evidence: &source_evidence,
                source_event_ids: &empty_array,
                artifact_refs: &empty_array,
                message_refs: &empty_array,
                evidence_span: &span,
                derivation_kind: "operator_write",
                schema_version: "evidence-node-envelope-v1",
                recorded_at_epoch_ms: Some(4),
            },
        )
        .await?;
        let mut competing_client = connect_admin(&cfg).await?;
        let link_client = connect_admin(&cfg).await?;
        let transaction = competing_client.transaction().await?;
        transaction
            .execute(
                "UPDATE ami.memory_items SET object_version = object_version + 1, body = body || ' concurrent', updated_at = now() WHERE memory_item_id = $1",
                &[&race_memory_id],
            )
            .await?;

        let link_project_code = project_code.clone();
        let link_evidence = source_evidence.clone();
        let link_empty_array = empty_array.clone();
        let link_span = span.clone();
        let link_source_event_id = format!("race-link-{suffix}");
        let link_task = tokio::spawn(async move {
            create_task_evidence_edge(
                &link_client,
                &link_project_code,
                "continuity",
                &TaskEvidenceEdgeInsert {
                    task_node_id: race_task_id,
                    evidence_node_id: race_node.evidence_node_id,
                    relation_kind: "supports",
                    edge_state: "active",
                    trust_state: "verified",
                    source_kind: "evidence_graph_test",
                    source_event_id: &link_source_event_id,
                    evidence: &link_evidence,
                    source_event_ids: &link_empty_array,
                    artifact_refs: &link_empty_array,
                    message_refs: &link_empty_array,
                    evidence_span: &link_span,
                    derivation_kind: "operator_write",
                    schema_version: "task-evidence-edge-envelope-v1",
                    recorded_at_epoch_ms: Some(5),
                },
            )
            .await
        });
        tokio::time::sleep(Duration::from_millis(150)).await;
        assert!(
            !link_task.is_finished(),
            "link creation must wait for the in-flight canonical source mutation lock"
        );
        let blocked_link_count: i64 = client
            .query_one(
                "SELECT count(*) FROM pg_stat_activity WHERE datname = current_database() AND state = 'active' AND wait_event_type = 'Lock' AND query LIKE '%task_evidence_edges%'",
                &[],
            )
            .await?
            .get(0);
        assert!(
            blocked_link_count >= 1,
            "the concurrent evidence link should be visibly blocked on the source row lock"
        );
        transaction.commit().await?;
        let link_result = link_task
            .await
            .context("concurrent evidence link task panicked")?;
        let link_error = link_result.expect_err(
            "an evidence link racing with a committed source revision change must fail closed",
        );
        let rendered = format!("{link_error:#}");
        assert!(
            rendered.contains("stale")
                || rendered.contains("revision")
                || rendered.contains("currentness"),
            "concurrent evidence-link failure must identify a stale/currentness conflict: {rendered}"
        );
        let race_links = list_task_evidence_edges_for_task(
            &client,
            project.project_id,
            namespace.namespace_id,
            race_task_id,
            true,
            20,
        )
        .await?;
        assert!(
            race_links
                .iter()
                .all(|edge| edge.freshness_state != "current"),
            "concurrent source mutation must not leave a current link to the previous revision"
        );
        Ok(())
    }
}

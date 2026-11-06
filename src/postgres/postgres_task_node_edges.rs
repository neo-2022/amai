use super::*;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashSet};
use tokio_postgres::Row;

pub const MAX_TASK_NODE_EDGE_PREVIEW: i64 = 512;
const TASK_NODE_EDGE_KINDS: &[&str] = &[
    "depends_on",
    "blocks",
    "supports",
    "contradicts",
    "evidence_for",
    "derived_from",
    "continues",
    "supersedes",
    "related_to",
    "duplicates",
    "other",
];

#[derive(Debug, Clone)]
pub struct TaskNodeEdgeInsert<'a> {
    pub source_task_node_id: Uuid,
    pub target_task_node_id: Uuid,
    pub edge_kind: &'a str,
    pub edge_state: Option<&'a str>,
    pub trust_state: Option<&'a str>,
    pub validity_basis: Option<&'a str>,
    pub score: Option<f64>,
    pub evidence: &'a Value,
    pub source_kind: Option<&'a str>,
    pub source_event_ids: Option<&'a Value>,
    pub artifact_refs: Option<&'a Value>,
    pub message_refs: Option<&'a Value>,
    pub evidence_span: Option<&'a Value>,
    pub derivation_kind: Option<&'a str>,
    pub schema_version: Option<&'a str>,
    pub recorded_at_epoch_ms: Option<i64>,
    pub valid_from_epoch_ms: Option<i64>,
    pub valid_to_epoch_ms: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct TaskNodeEdgeTransition<'a> {
    pub task_node_edge_id: Uuid,
    pub expected_edge_state: &'a str,
    pub next_edge_state: &'a str,
    pub expected_trust_state: &'a str,
    pub next_trust_state: &'a str,
    pub source_event_id: &'a str,
    pub source_kind: &'a str,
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
pub struct TaskNodeDependencyTraversal {
    pub root_task_node_ids: Vec<Uuid>,
    pub visited_task_node_ids: Vec<Uuid>,
    pub edges: Vec<TaskNodeEdgeRecord>,
    pub max_depth: usize,
    pub max_nodes: usize,
    pub max_edges: usize,
    pub truncated: bool,
    pub omitted_edge_lower_bound: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskNodeEdgeRecord {
    pub task_node_edge_id: Uuid,
    pub workspace_code: String,
    pub project_code: String,
    pub namespace_code: String,
    pub source_task_node_id: Uuid,
    pub target_task_node_id: Uuid,
    pub edge_kind: String,
    pub edge_state: String,
    pub trust_state: String,
    pub validity_basis: String,
    pub score: Option<f64>,
    pub evidence: Value,
    pub source_kind: Option<String>,
    pub source_event_ids: Value,
    pub artifact_refs: Value,
    pub message_refs: Value,
    pub evidence_span: Value,
    pub derivation_kind: String,
    pub schema_version: String,
    pub recorded_at_epoch_ms: Option<i64>,
    pub valid_from_epoch_ms: Option<i64>,
    pub valid_to_epoch_ms: Option<i64>,
}

fn task_node_edge_record_from_row(row: &Row) -> TaskNodeEdgeRecord {
    TaskNodeEdgeRecord {
        task_node_edge_id: row.get(0),
        workspace_code: row.get(1),
        project_code: row.get(2),
        namespace_code: row.get(3),
        source_task_node_id: row.get(4),
        target_task_node_id: row.get(5),
        edge_kind: row.get(6),
        edge_state: row.get(7),
        trust_state: row.get(8),
        validity_basis: row.get(9),
        score: row.get(10),
        evidence: row.get(11),
        source_kind: row.get(12),
        source_event_ids: row.get(13),
        artifact_refs: row.get(14),
        message_refs: row.get(15),
        evidence_span: row.get(16),
        derivation_kind: row.get(17),
        schema_version: row.get(18),
        recorded_at_epoch_ms: row.get(19),
        valid_from_epoch_ms: row.get(20),
        valid_to_epoch_ms: row.get(21),
    }
}

const TASK_NODE_EDGE_SELECT: &str = r#"
    SELECT
        edge.task_node_edge_id,
        workspace.code,
        project.code,
        ns.code,
        edge.source_task_node_id,
        edge.target_task_node_id,
        edge.edge_kind,
        edge.edge_state,
        edge.trust_state,
        edge.validity_basis,
        edge.score,
        edge.evidence,
        edge.source_kind,
        edge.source_event_ids,
        edge.artifact_refs,
        edge.message_refs,
        edge.evidence_span,
        edge.derivation_kind,
        edge.schema_version,
        edge.recorded_at_epoch_ms,
        edge.valid_from_epoch_ms,
        edge.valid_to_epoch_ms
    FROM ami.task_node_edges edge
    JOIN ami.workspaces workspace ON workspace.workspace_id = edge.workspace_id
    JOIN ami.projects project ON project.project_id = edge.project_id
    JOIN ami.namespaces ns ON ns.namespace_id = edge.namespace_id
"#;

fn task_node_edge_marks_poisoned(evidence_span: &Value) -> bool {
    evidence_span
        .get("poisoned")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || evidence_span
            .get("safety")
            .and_then(Value::as_object)
            .and_then(|safety| safety.get("poisoned"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
}

fn validate_task_node_edge_insert(record: &TaskNodeEdgeInsert<'_>) -> Result<()> {
    if record.source_task_node_id == record.target_task_node_id {
        anyhow::bail!("task-node edge cannot self-link");
    }
    if !TASK_NODE_EDGE_KINDS.contains(&record.edge_kind) {
        anyhow::bail!("unsupported task-node edge kind: {}", record.edge_kind);
    }
    if record
        .score
        .is_some_and(|score| !score.is_finite() || !(0.0..=1.0).contains(&score))
    {
        anyhow::bail!("task-node edge score must be finite and within [0, 1]");
    }
    let edge_state = record.edge_state.unwrap_or("proposed");
    if !matches!(
        edge_state,
        "proposed" | "active" | "inactive" | "superseded" | "archived" | "quarantined"
    ) {
        anyhow::bail!("unsupported task-node edge state: {edge_state}");
    }
    let trust_state = record.trust_state.unwrap_or("proposed");
    if !matches!(
        trust_state,
        "raw" | "proposed" | "verified" | "disputed" | "quarantined"
    ) {
        anyhow::bail!("unsupported task-node edge trust state: {trust_state}");
    }
    let validity_basis = record.validity_basis.unwrap_or("explicit");
    if !matches!(
        validity_basis,
        "explicit" | "classifier" | "operator" | "imported" | "derived"
    ) {
        anyhow::bail!("unsupported task-node edge validity basis: {validity_basis}");
    }
    if record.valid_from_epoch_ms.is_some()
        && record.valid_to_epoch_ms.is_some()
        && record.valid_to_epoch_ms < record.valid_from_epoch_ms
    {
        anyhow::bail!("task-node edge validity window ends before it starts");
    }
    if record
        .source_kind
        .map(str::trim)
        .unwrap_or_default()
        .is_empty()
    {
        anyhow::bail!("task-node edge source_kind must not be empty");
    }
    if record
        .schema_version
        .map(str::trim)
        .unwrap_or_default()
        .is_empty()
    {
        anyhow::bail!("task-node edge schema_version must not be empty");
    }
    if !record.evidence.is_object() {
        anyhow::bail!("task-node edge evidence must be a JSON object");
    }
    let derivation_kind = record.derivation_kind.unwrap_or("extract");
    let source_event_ids = record
        .source_event_ids
        .cloned()
        .unwrap_or_else(|| json!([]));
    let artifact_refs = record.artifact_refs.cloned().unwrap_or_else(|| json!([]));
    let message_refs = record.message_refs.cloned().unwrap_or_else(|| json!([]));
    let evidence_span = record.evidence_span.cloned().unwrap_or_else(|| json!({}));
    validate_stage2_basis(
        "task-node edge",
        derivation_kind,
        &source_event_ids,
        &artifact_refs,
        &message_refs,
        &evidence_span,
    )?;
    if task_node_edge_marks_poisoned(&evidence_span) {
        anyhow::bail!("task-node edge evidence_span is flagged poisoned");
    }
    Ok(())
}

async fn task_node_edge_endpoints_match_scope(
    client: &Client,
    source_task_node_id: Uuid,
    target_task_node_id: Uuid,
    workspace_id: Uuid,
    project_id: Uuid,
    namespace_id: Uuid,
) -> Result<bool> {
    let row = client
        .query_one(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM ami.task_nodes source
                JOIN ami.task_nodes target
                  ON target.task_node_id = $2
                WHERE source.task_node_id = $1
                  AND source.workspace_id = $3
                  AND target.workspace_id = $3
                  AND source.project_id = $4
                  AND target.project_id = $4
                  AND source.namespace_id = $5
                  AND target.namespace_id = $5
            )
            "#,
            &[
                &source_task_node_id,
                &target_task_node_id,
                &workspace_id,
                &project_id,
                &namespace_id,
            ],
        )
        .await?;
    Ok(row.get(0))
}

pub async fn create_task_node_edge(
    client: &Client,
    project_code: &str,
    namespace_code: &str,
    record: &TaskNodeEdgeInsert<'_>,
) -> Result<TaskNodeEdgeRecord> {
    validate_task_node_edge_insert(record)?;
    let (workspace_id, project, namespace) =
        resolve_scope_ids(client, project_code, namespace_code).await?;
    if !task_node_edge_endpoints_match_scope(
        client,
        record.source_task_node_id,
        record.target_task_node_id,
        workspace_id,
        project.project_id,
        namespace.namespace_id,
    )
    .await?
    {
        anyhow::bail!(
            "task-node edge endpoints must both exist in the exact scope {}:{}",
            project.code,
            namespace.code
        );
    }

    let source_event_ids = record
        .source_event_ids
        .cloned()
        .unwrap_or_else(|| json!([]));
    let artifact_refs = record.artifact_refs.cloned().unwrap_or_else(|| json!([]));
    let message_refs = record.message_refs.cloned().unwrap_or_else(|| json!([]));
    let evidence_span = record.evidence_span.cloned().unwrap_or_else(|| json!({}));
    let derivation_kind = record.derivation_kind.unwrap_or("extract");
    let schema_version = record
        .schema_version
        .unwrap_or("task-node-edge-envelope-v1");
    let edge_state = record.edge_state.unwrap_or("proposed");
    let trust_state = record.trust_state.unwrap_or("proposed");
    let validity_basis = record.validity_basis.unwrap_or("explicit");

    let edge_id: Uuid = client
        .query_one(
            r#"
            WITH inserted AS (
                INSERT INTO ami.task_node_edges (
                    workspace_id, project_id, namespace_id,
                    source_task_node_id, target_task_node_id, edge_kind,
                    edge_state, trust_state, validity_basis, score, evidence,
                    source_kind, source_event_ids, artifact_refs, message_refs,
                    evidence_span, derivation_kind, schema_version, recorded_at_epoch_ms,
                    valid_from_epoch_ms, valid_to_epoch_ms
                )
                VALUES (
                    $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11::jsonb,
                    $12, $13::jsonb, $14::jsonb, $15::jsonb, $16::jsonb, $17, $18, $19, $20, $21
                )
                ON CONFLICT (source_task_node_id, target_task_node_id, edge_kind) DO NOTHING
                RETURNING *
            ),
            audit AS (
                INSERT INTO ami.task_node_edge_events (
                    workspace_id, project_id, namespace_id, task_node_edge_id,
                    event_kind, prior_edge_state, next_edge_state,
                    prior_trust_state, next_trust_state, source_event_id,
                    source_kind, evidence, source_event_ids, artifact_refs,
                    message_refs, evidence_span, derivation_kind, schema_version,
                    recorded_at_epoch_ms
                )
                SELECT
                    edge.workspace_id,
                    edge.project_id,
                    edge.namespace_id,
                    edge.task_node_edge_id,
                    'created',
                    NULL,
                    edge.edge_state,
                    NULL,
                    edge.trust_state,
                    'task-node-edge-created:' || edge.task_node_edge_id::text,
                    edge.source_kind,
                    edge.evidence,
                    edge.source_event_ids,
                    edge.artifact_refs,
                    edge.message_refs,
                    edge.evidence_span,
                    edge.derivation_kind,
                    'task-node-edge-event-v1',
                    edge.recorded_at_epoch_ms
                FROM inserted edge
                RETURNING task_node_edge_id
            )
            SELECT edge.task_node_edge_id
            FROM inserted edge
            JOIN audit ON audit.task_node_edge_id = edge.task_node_edge_id
            UNION ALL
            SELECT existing.task_node_edge_id
            FROM ami.task_node_edges existing
            WHERE existing.source_task_node_id = $4
              AND existing.target_task_node_id = $5
              AND existing.edge_kind = $6
              AND NOT EXISTS (SELECT 1 FROM inserted)
            LIMIT 1
            "#,
            &[
                &workspace_id,
                &project.project_id,
                &namespace.namespace_id,
                &record.source_task_node_id,
                &record.target_task_node_id,
                &record.edge_kind,
                &edge_state,
                &trust_state,
                &validity_basis,
                &record.score,
                &record.evidence,
                &record.source_kind,
                &source_event_ids,
                &artifact_refs,
                &message_refs,
                &evidence_span,
                &derivation_kind,
                &schema_version,
                &record.recorded_at_epoch_ms,
                &record.valid_from_epoch_ms,
                &record.valid_to_epoch_ms,
            ],
        )
        .await
        .context("failed to persist task-node edge and append its edge lifecycle audit event")?
        .get(0);
    get_task_node_edge(client, edge_id).await
}

fn task_node_edge_state_transition_allowed(current: &str, next: &str) -> bool {
    match current {
        "proposed" => matches!(next, "active" | "inactive" | "superseded" | "quarantined"),
        "active" => matches!(next, "inactive" | "superseded" | "archived" | "quarantined"),
        "inactive" => matches!(next, "active" | "superseded" | "archived" | "quarantined"),
        "superseded" => matches!(next, "archived" | "quarantined"),
        "archived" | "quarantined" => false,
        _ => false,
    }
}

fn task_node_edge_trust_transition_allowed(current: &str, next: &str) -> bool {
    match current {
        "raw" => matches!(next, "proposed" | "verified" | "disputed" | "quarantined"),
        "proposed" => matches!(next, "verified" | "disputed" | "quarantined"),
        "verified" => matches!(next, "disputed" | "quarantined"),
        "disputed" => matches!(next, "verified" | "quarantined"),
        "quarantined" => false,
        _ => false,
    }
}

/// Atomically applies a compare-and-set edge lifecycle transition and appends its audit event.
/// The caller must supply the expected prior states so stale reviewers cannot overwrite newer
/// decisions. The database trigger rejects dependency cycles even for direct SQL writers.
pub async fn transition_task_node_edge(
    client: &Client,
    project_code: &str,
    namespace_code: &str,
    transition: &TaskNodeEdgeTransition<'_>,
) -> Result<TaskNodeEdgeRecord> {
    if transition.source_event_id.trim().is_empty()
        || transition.source_kind.trim().is_empty()
        || transition.schema_version.trim().is_empty()
        || !transition.evidence.is_object()
    {
        anyhow::bail!(
            "task-node edge transition requires non-empty event/source/schema and object evidence"
        );
    }
    if !matches!(
        transition.next_edge_state,
        "proposed" | "active" | "inactive" | "superseded" | "archived" | "quarantined"
    ) || !matches!(
        transition.next_trust_state,
        "raw" | "proposed" | "verified" | "disputed" | "quarantined"
    ) {
        anyhow::bail!("unsupported task-node edge transition target state");
    }
    if transition.expected_edge_state == transition.next_edge_state
        && transition.expected_trust_state == transition.next_trust_state
    {
        anyhow::bail!("task-node edge transition must change edge or trust state");
    }
    if transition.expected_edge_state != transition.next_edge_state
        && !task_node_edge_state_transition_allowed(
            transition.expected_edge_state,
            transition.next_edge_state,
        )
    {
        anyhow::bail!(
            "task-node edge state transition is not allowed: {} -> {}",
            transition.expected_edge_state,
            transition.next_edge_state
        );
    }
    if transition.expected_trust_state != transition.next_trust_state
        && !task_node_edge_trust_transition_allowed(
            transition.expected_trust_state,
            transition.next_trust_state,
        )
    {
        anyhow::bail!(
            "task-node edge trust transition is not allowed: {} -> {}",
            transition.expected_trust_state,
            transition.next_trust_state
        );
    }
    validate_stage2_basis(
        "task-node edge transition",
        transition.derivation_kind,
        transition.source_event_ids,
        transition.artifact_refs,
        transition.message_refs,
        transition.evidence_span,
    )?;
    if task_node_edge_marks_poisoned(transition.evidence_span) {
        anyhow::bail!("task-node edge transition evidence_span is flagged poisoned");
    }

    let row = client
        .query_opt(
            r#"
            WITH updated AS (
                UPDATE ami.task_node_edges edge
                SET edge_state = $4,
                    trust_state = $5,
                    updated_at = now()
                FROM ami.projects project
                JOIN ami.namespaces namespace
                  ON namespace.project_id = project.project_id
                WHERE edge.task_node_edge_id = $1
                  AND edge.project_id = project.project_id
                  AND edge.namespace_id = namespace.namespace_id
                  AND project.code = $2
                  AND namespace.code = $3
                  AND edge.edge_state = $6
                  AND edge.trust_state = $7
                RETURNING edge.*
            ), audit AS (
                INSERT INTO ami.task_node_edge_events (
                    workspace_id, project_id, namespace_id, task_node_edge_id,
                    event_kind, prior_edge_state, next_edge_state,
                    prior_trust_state, next_trust_state, source_event_id,
                    source_kind, evidence, source_event_ids, artifact_refs,
                    message_refs, evidence_span, derivation_kind, schema_version,
                    recorded_at_epoch_ms
                )
                SELECT
                    updated.workspace_id, updated.project_id, updated.namespace_id,
                    updated.task_node_edge_id,
                    CASE WHEN $6 <> $4 THEN 'state_changed' ELSE 'trust_changed' END,
                    $6, $4, $7, $5, $8, $9, $10::jsonb,
                    $11::jsonb, $12::jsonb, $13::jsonb, $14::jsonb,
                    $15, $16, $17
                FROM updated
                RETURNING task_node_edge_id
            )
            SELECT updated.task_node_edge_id
            FROM updated
            JOIN audit USING (task_node_edge_id)
            "#,
            &[
                &transition.task_node_edge_id,
                &project_code,
                &namespace_code,
                &transition.next_edge_state,
                &transition.next_trust_state,
                &transition.expected_edge_state,
                &transition.expected_trust_state,
                &transition.source_event_id,
                &transition.source_kind,
                &transition.evidence,
                &transition.source_event_ids,
                &transition.artifact_refs,
                &transition.message_refs,
                &transition.evidence_span,
                &transition.derivation_kind,
                &transition.schema_version,
                &transition.recorded_at_epoch_ms,
            ],
        )
        .await
        .context("failed to transition task-node edge and append lifecycle audit event")?;
    let Some(row) = row else {
        anyhow::bail!(
            "task-node edge transition conflict: edge missing, scope mismatch, or expected prior state changed"
        );
    };
    get_task_node_edge(client, row.get(0)).await
}

pub async fn get_task_node_edge(
    client: &Client,
    task_node_edge_id: Uuid,
) -> Result<TaskNodeEdgeRecord> {
    let query = format!("{TASK_NODE_EDGE_SELECT} WHERE edge.task_node_edge_id = $1");
    let row = client
        .query_one(&query, &[&task_node_edge_id])
        .await
        .context("failed to read task-node edge")?;
    Ok(task_node_edge_record_from_row(&row))
}

pub async fn list_task_node_edges_for_nodes(
    client: &Client,
    project_id: Uuid,
    namespace_id: Uuid,
    node_ids: &[Uuid],
    limit: i64,
) -> Result<Vec<TaskNodeEdgeRecord>> {
    if node_ids.is_empty() {
        return Ok(Vec::new());
    }
    let limit = limit.clamp(1, MAX_TASK_NODE_EDGE_PREVIEW);
    let query = format!(
        "{TASK_NODE_EDGE_SELECT}
         WHERE edge.project_id = $1
           AND edge.namespace_id = $2
           AND edge.source_task_node_id = ANY($3::uuid[])
           AND edge.target_task_node_id = ANY($3::uuid[])
           AND edge.edge_state IN ('active', 'proposed')
           AND edge.trust_state <> 'quarantined'
         ORDER BY
           CASE edge.trust_state WHEN 'verified' THEN 0 WHEN 'proposed' THEN 1 WHEN 'disputed' THEN 2 ELSE 3 END,
           edge.created_at DESC,
           edge.task_node_edge_id
         LIMIT $4"
    );
    let rows = client
        .query(&query, &[&project_id, &namespace_id, &node_ids, &limit])
        .await
        .context("failed to list scoped task-node edges")?;
    Ok(rows.iter().map(task_node_edge_record_from_row).collect())
}

/// Bounded breadth-first traversal over trusted task dependency edges.
/// Edges are only returned when both endpoints are in the returned node set.
pub async fn traverse_task_node_dependencies(
    client: &Client,
    project_id: Uuid,
    namespace_id: Uuid,
    start_node_ids: &[Uuid],
    max_depth: usize,
    max_nodes: usize,
    max_edges: usize,
) -> Result<TaskNodeDependencyTraversal> {
    if start_node_ids.is_empty() {
        anyhow::bail!("task dependency traversal requires at least one start node");
    }
    let max_depth = max_depth.min(16);
    let max_nodes = max_nodes.clamp(1, 512);
    let max_edges = max_edges.clamp(1, 1024);
    let roots = start_node_ids.iter().copied().collect::<BTreeSet<_>>();
    let root_ids = roots.iter().copied().collect::<Vec<_>>();
    if root_ids.len() > max_nodes {
        anyhow::bail!("task dependency traversal start-node count exceeds node budget");
    }
    let root_count: i64 = client
        .query_one(
            "SELECT count(*) FROM ami.task_nodes WHERE project_id = $1 AND namespace_id = $2 AND task_node_id = ANY($3::uuid[])",
            &[&project_id, &namespace_id, &root_ids],
        )
        .await?
        .get(0);
    if root_count != root_ids.len() as i64 {
        anyhow::bail!(
            "task dependency traversal start nodes must belong to the exact project/namespace scope"
        );
    }

    let mut visited = roots.clone();
    let mut frontier = root_ids.clone();
    let mut edges = Vec::<TaskNodeEdgeRecord>::new();
    let mut edge_ids = HashSet::<Uuid>::new();
    let mut truncated = false;
    let mut omitted_edge_lower_bound = 0u64;
    let query = format!(
        "{TASK_NODE_EDGE_SELECT}
         WHERE edge.project_id = $1
           AND edge.namespace_id = $2
           AND edge.source_task_node_id = ANY($3::uuid[])
           AND edge.edge_kind = ANY($4::text[])
           AND edge.edge_state IN ('active', 'proposed')
           AND edge.trust_state IN ('verified', 'proposed')
         ORDER BY
           CASE edge.trust_state WHEN 'verified' THEN 0 ELSE 1 END,
           CASE edge.edge_state WHEN 'active' THEN 0 ELSE 1 END,
           edge.created_at DESC,
           edge.task_node_edge_id
         LIMIT $5"
    );
    let dependency_kinds = vec![
        "depends_on".to_string(),
        "blocks".to_string(),
        "continues".to_string(),
    ];

    for depth in 0..=max_depth {
        if frontier.is_empty() {
            break;
        }
        let remaining_edge_slots = max_edges.saturating_sub(edges.len());
        let fetch_limit = if depth == max_depth {
            1
        } else {
            remaining_edge_slots.saturating_add(1).max(1)
        };
        let rows = client
            .query(
                &query,
                &[
                    &project_id,
                    &namespace_id,
                    &frontier,
                    &dependency_kinds,
                    &(fetch_limit as i64),
                ],
            )
            .await
            .context("failed to read bounded task dependency traversal frontier")?;
        if depth == max_depth {
            if !rows.is_empty() {
                truncated = true;
                omitted_edge_lower_bound = omitted_edge_lower_bound.saturating_add(1);
            }
            break;
        }
        let mut frontier_next = BTreeSet::<Uuid>::new();
        for row in rows {
            let edge = task_node_edge_record_from_row(&row);
            if edge_ids.contains(&edge.task_node_edge_id) {
                continue;
            }
            let target_is_new = !visited.contains(&edge.target_task_node_id);
            if edges.len() >= max_edges {
                truncated = true;
                omitted_edge_lower_bound = omitted_edge_lower_bound.saturating_add(1);
                continue;
            }
            if target_is_new && visited.len() >= max_nodes {
                truncated = true;
                omitted_edge_lower_bound = omitted_edge_lower_bound.saturating_add(1);
                continue;
            }
            edge_ids.insert(edge.task_node_edge_id);
            if target_is_new {
                visited.insert(edge.target_task_node_id);
                frontier_next.insert(edge.target_task_node_id);
            }
            edges.push(edge);
        }
        frontier = std::mem::take(&mut frontier_next).into_iter().collect();
    }

    Ok(TaskNodeDependencyTraversal {
        root_task_node_ids: root_ids,
        visited_task_node_ids: visited.into_iter().collect(),
        edges,
        max_depth,
        max_nodes,
        max_edges,
        truncated,
        omitted_edge_lower_bound,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_insert<'a>(
        evidence: &'a Value,
        source_event_ids: &'a Value,
        artifact_refs: &'a Value,
        message_refs: &'a Value,
        evidence_span: &'a Value,
    ) -> TaskNodeEdgeInsert<'a> {
        TaskNodeEdgeInsert {
            source_task_node_id: Uuid::from_u128(1),
            target_task_node_id: Uuid::from_u128(2),
            edge_kind: "depends_on",
            edge_state: Some("proposed"),
            trust_state: Some("proposed"),
            validity_basis: Some("explicit"),
            score: Some(0.8),
            evidence,
            source_kind: Some("task_node_edge_test"),
            source_event_ids: Some(source_event_ids),
            artifact_refs: Some(artifact_refs),
            message_refs: Some(message_refs),
            evidence_span: Some(evidence_span),
            derivation_kind: Some("operator_write"),
            schema_version: Some("task-node-edge-envelope-v1"),
            recorded_at_epoch_ms: Some(1),
            valid_from_epoch_ms: Some(1),
            valid_to_epoch_ms: Some(2),
        }
    }

    fn sample_evidence() -> (Value, Value, Value, Value, Value) {
        (
            json!({"reason":"test"}),
            json!(["edge-test-event"]),
            json!([]),
            json!([]),
            json!({"test":true}),
        )
    }

    #[test]
    fn task_node_edge_validation_rejects_self_links_unknown_kinds_and_poisoned_evidence() {
        let (evidence, source_events, artifacts, messages, span) = sample_evidence();
        let mut record = sample_insert(&evidence, &source_events, &artifacts, &messages, &span);
        assert!(validate_task_node_edge_insert(&record).is_ok());
        record.target_task_node_id = record.source_task_node_id;
        assert!(validate_task_node_edge_insert(&record).is_err());
        record = sample_insert(&evidence, &source_events, &artifacts, &messages, &span);
        record.edge_kind = "invented_relation";
        assert!(validate_task_node_edge_insert(&record).is_err());
        let poisoned = json!({"safety":{"poisoned":true}});
        record = sample_insert(&evidence, &source_events, &artifacts, &messages, &poisoned);
        assert!(validate_task_node_edge_insert(&record).is_err());
        record = sample_insert(&evidence, &source_events, &artifacts, &messages, &span);
        record.score = Some(f64::NAN);
        assert!(validate_task_node_edge_insert(&record).is_err());
        record = sample_insert(&evidence, &source_events, &artifacts, &messages, &span);
        record.source_kind = Some("  ");
        assert!(validate_task_node_edge_insert(&record).is_err());
        record = sample_insert(&evidence, &source_events, &artifacts, &messages, &span);
        record.schema_version = Some("");
        assert!(validate_task_node_edge_insert(&record).is_err());
        let null_evidence = Value::Null;
        record = sample_insert(&evidence, &source_events, &artifacts, &messages, &span);
        record.evidence = &null_evidence;
        assert!(validate_task_node_edge_insert(&record).is_err());
    }

    #[test]
    fn task_node_edge_validation_rejects_inverted_time_windows() {
        let (evidence, source_events, artifacts, messages, span) = sample_evidence();
        let mut record = sample_insert(&evidence, &source_events, &artifacts, &messages, &span);
        record.valid_from_epoch_ms = Some(20);
        record.valid_to_epoch_ms = Some(10);
        assert!(validate_task_node_edge_insert(&record).is_err());
    }

    #[tokio::test]
    async fn task_node_edge_write_is_idempotent_and_scope_bound() -> Result<()> {
        use crate::config::AppConfig;
        use crate::postgres::{
            bootstrap_schema, connect_admin, ensure_namespace, ensure_workspace,
            get_project_by_code, upsert_project,
        };
        use std::time::{SystemTime, UNIX_EPOCH};

        let cfg = AppConfig::from_env()?;
        let configured_db = cfg
            .postgres_dsn
            .split('?')
            .next()
            .and_then(|dsn| dsn.rsplit('/').next())
            .unwrap_or_default();
        if configured_db != "amai_test" {
            eprintln!("task-node edge integration test skipped: DSN is not amai_test");
            return Ok(());
        }
        let client = connect_admin(&cfg).await?;
        bootstrap_schema(&client, &cfg).await?;
        let suffix = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let workspace_code = format!("task_edge_ws_{suffix}");
        let source_project_code = format!("task_edge_src_{suffix}");
        let foreign_project_code = format!("task_edge_dst_{suffix}");
        let source_root = format!("/tmp/{source_project_code}");
        let foreign_root = format!("/tmp/{foreign_project_code}");
        std::fs::create_dir_all(&source_root)?;
        std::fs::create_dir_all(&foreign_root)?;
        ensure_workspace(&client, &workspace_code, "Task edge test", "active").await?;
        upsert_project(
            &client,
            &source_project_code,
            "Task edge source",
            &source_root,
            Some("main"),
            &workspace_code,
            "project_shared",
            "local_strict",
        )
        .await?;
        upsert_project(
            &client,
            &foreign_project_code,
            "Task edge foreign",
            &foreign_root,
            Some("main"),
            &workspace_code,
            "project_shared",
            "local_strict",
        )
        .await?;
        let source_project = get_project_by_code(&client, &source_project_code).await?;
        let foreign_project = get_project_by_code(&client, &foreign_project_code).await?;
        let source_namespace = ensure_namespace(
            &client,
            source_project.project_id,
            "continuity",
            None,
            "local_strict",
        )
        .await?;
        ensure_namespace(
            &client,
            foreign_project.project_id,
            "continuity",
            None,
            "local_strict",
        )
        .await?;

        async fn insert_node(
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
                        'operator_write', 'task_node_edge_test', jsonb_build_object('test', true)
                    FROM ami.projects project
                    JOIN ami.namespaces namespace ON namespace.project_id = project.project_id
                    WHERE project.code = $1 AND namespace.code = $2
                    RETURNING task_node_id
                    "#,
                    &[
                        &project_code,
                        &namespace_code,
                        &format!("task-edge-{suffix}-{label}"),
                        &format!("Task edge {label}"),
                        &format!("task-edge-event-{suffix}-{label}"),
                    ],
                )
                .await?;
            Ok(row.get(0))
        }

        let source_id = insert_node(
            &client,
            &source_project_code,
            "continuity",
            &suffix.to_string(),
            "source",
        )
        .await?;
        let target_id = insert_node(
            &client,
            &source_project_code,
            "continuity",
            &suffix.to_string(),
            "target",
        )
        .await?;
        let foreign_id = insert_node(
            &client,
            &foreign_project_code,
            "continuity",
            &suffix.to_string(),
            "foreign",
        )
        .await?;
        let evidence = json!({"reason":"isolated task graph integration test"});
        let source_events = json!([format!("task-edge-source-{suffix}")]);
        let artifacts = json!([]);
        let messages = json!([]);
        let span = json!({"test":"task-node-edge","poisoned":false});
        let record = TaskNodeEdgeInsert {
            source_task_node_id: source_id,
            target_task_node_id: target_id,
            edge_kind: "depends_on",
            edge_state: Some("active"),
            trust_state: Some("verified"),
            validity_basis: Some("explicit"),
            score: Some(0.95),
            evidence: &evidence,
            source_kind: Some("task_node_edge_test"),
            source_event_ids: Some(&source_events),
            artifact_refs: Some(&artifacts),
            message_refs: Some(&messages),
            evidence_span: Some(&span),
            derivation_kind: Some("operator_write"),
            schema_version: Some("task-node-edge-envelope-v1"),
            recorded_at_epoch_ms: Some(1),
            valid_from_epoch_ms: Some(1),
            valid_to_epoch_ms: None,
        };
        let first =
            create_task_node_edge(&client, &source_project_code, "continuity", &record).await?;
        let mut cycle_attempt = record.clone();
        cycle_attempt.source_task_node_id = target_id;
        cycle_attempt.target_task_node_id = source_id;
        let cycle_error =
            create_task_node_edge(&client, &source_project_code, "continuity", &cycle_attempt)
                .await
                .expect_err("reverse dependency must fail closed as a directed cycle");
        assert!(
            cycle_error.to_string().contains("persist task-node edge")
                || format!("{cycle_error:#}").contains("directed cycle"),
            "unexpected cycle rejection error: {cycle_error:#}"
        );

        let mut attempted_downgrade = record.clone();
        attempted_downgrade.edge_state = Some("proposed");
        attempted_downgrade.trust_state = Some("proposed");
        let second = create_task_node_edge(
            &client,
            &source_project_code,
            "continuity",
            &attempted_downgrade,
        )
        .await?;
        assert_eq!(first.task_node_edge_id, second.task_node_edge_id);
        assert_eq!(second.trust_state, "verified");
        assert_eq!(second.edge_state, "active");
        assert_eq!(second.source_task_node_id, source_id);
        assert_eq!(second.target_task_node_id, target_id);
        let audit_rows: i64 = client
            .query_one(
                "SELECT count(*) FROM ami.task_node_edge_events WHERE task_node_edge_id = $1 AND source_kind = $2 AND source_event_id = $3",
                &[
                    &first.task_node_edge_id,
                    &"task_node_edge_test",
                    &format!("task-node-edge-created:{}", first.task_node_edge_id),
                ],
            )
            .await?
            .get(0);
        assert_eq!(
            audit_rows, 1,
            "edge creation is append-only and idempotently audited"
        );

        let mut proposed_edge = record.clone();
        proposed_edge.edge_kind = "supports";
        proposed_edge.edge_state = Some("proposed");
        proposed_edge.trust_state = Some("proposed");
        create_task_node_edge(&client, &source_project_code, "continuity", &proposed_edge).await?;
        let mut quarantined_edge = record.clone();
        quarantined_edge.edge_kind = "contradicts";
        quarantined_edge.trust_state = Some("quarantined");
        create_task_node_edge(
            &client,
            &source_project_code,
            "continuity",
            &quarantined_edge,
        )
        .await?;
        let listed = list_task_node_edges_for_nodes(
            &client,
            source_project.project_id,
            source_namespace.namespace_id,
            &[source_id, target_id],
            10,
        )
        .await?;
        assert_eq!(
            listed.len(),
            2,
            "proposed edges are visible, quarantined edges are not"
        );
        assert!(listed.iter().any(|edge| {
            edge.edge_kind == "depends_on"
                && edge.edge_state == "active"
                && edge.trust_state == "verified"
        }));
        assert!(listed.iter().any(|edge| {
            edge.edge_kind == "supports"
                && edge.edge_state == "proposed"
                && edge.trust_state == "proposed"
        }));
        assert!(!listed.iter().any(|edge| edge.edge_kind == "contradicts"));

        let traversal = traverse_task_node_dependencies(
            &client,
            source_project.project_id,
            source_namespace.namespace_id,
            &[source_id],
            4,
            10,
            10,
        )
        .await?;
        assert!(!traversal.truncated);
        assert!(traversal.visited_task_node_ids.contains(&source_id));
        assert!(traversal.visited_task_node_ids.contains(&target_id));
        assert!(
            traversal
                .edges
                .iter()
                .any(|edge| edge.task_node_edge_id == first.task_node_edge_id)
        );
        assert!(traversal.edges.iter().all(|edge| {
            traversal
                .visited_task_node_ids
                .contains(&edge.source_task_node_id)
                && traversal
                    .visited_task_node_ids
                    .contains(&edge.target_task_node_id)
        }));
        let bounded_traversal = traverse_task_node_dependencies(
            &client,
            source_project.project_id,
            source_namespace.namespace_id,
            &[source_id],
            4,
            1,
            10,
        )
        .await?;
        assert!(bounded_traversal.truncated);
        assert!(
            bounded_traversal.edges.is_empty(),
            "traversal must not emit dangling edges when the node budget is exhausted"
        );
        assert!(bounded_traversal.omitted_edge_lower_bound >= 1);

        let depth_limited = traverse_task_node_dependencies(
            &client,
            source_project.project_id,
            source_namespace.namespace_id,
            &[source_id],
            0,
            10,
            10,
        )
        .await?;
        assert!(depth_limited.truncated);
        assert!(depth_limited.edges.is_empty());
        assert!(depth_limited.omitted_edge_lower_bound >= 1);
        assert!(
            traverse_task_node_dependencies(
                &client,
                source_project.project_id,
                source_namespace.namespace_id,
                &[foreign_id],
                4,
                10,
                10,
            )
            .await
            .is_err(),
            "traversal must reject roots from a foreign project"
        );

        let transition_evidence =
            json!({"reason":"verified by isolated lifecycle transition test"});
        let transition_events = json!([format!("task-edge-transition-{suffix}")]);
        let transition_span = json!({"test":"task-node-edge-transition"});
        let transitioned = transition_task_node_edge(
            &client,
            &source_project_code,
            "continuity",
            &TaskNodeEdgeTransition {
                task_node_edge_id: first.task_node_edge_id,
                expected_edge_state: "active",
                next_edge_state: "active",
                expected_trust_state: "verified",
                next_trust_state: "disputed",
                source_event_id: &format!("task-node-edge-transition:{suffix}"),
                source_kind: "task_node_edge_test",
                evidence: &transition_evidence,
                source_event_ids: &transition_events,
                artifact_refs: &artifacts,
                message_refs: &messages,
                evidence_span: &transition_span,
                derivation_kind: "operator_write",
                schema_version: "task-node-edge-event-v1",
                recorded_at_epoch_ms: Some(2),
            },
        )
        .await?;
        assert_eq!(transitioned.edge_state, "active");
        assert_eq!(transitioned.trust_state, "disputed");
        let transition_audit_rows: i64 = client
            .query_one(
                "SELECT count(*) FROM ami.task_node_edge_events WHERE task_node_edge_id = $1 AND source_event_id = $2 AND event_kind = 'trust_changed' AND prior_trust_state = 'verified' AND next_trust_state = 'disputed'",
                &[&first.task_node_edge_id, &format!("task-node-edge-transition:{suffix}")],
            )
            .await?
            .get(0);
        assert_eq!(transition_audit_rows, 1);

        let workspace_id: Uuid = client
            .query_one(
                "SELECT workspace_id FROM ami.projects WHERE project_id = $1",
                &[&source_project.project_id],
            )
            .await?
            .get(0);
        let direct_scope_bypass = client
            .execute(
                r#"
                INSERT INTO ami.task_node_edges (
                    workspace_id, project_id, namespace_id,
                    source_task_node_id, target_task_node_id, edge_kind,
                    source_event_ids, evidence_span, source_kind, derivation_kind
                )
                VALUES (
                    $1, $2, $3, $4, $5, 'depends_on',
                    '["direct-bypass"]'::jsonb, '{"test":true}'::jsonb,
                    'task_node_edge_test', 'operator_write'
                )
                "#,
                &[
                    &workspace_id,
                    &source_project.project_id,
                    &source_namespace.namespace_id,
                    &source_id,
                    &foreign_id,
                ],
            )
            .await;
        let direct_scope_error = direct_scope_bypass.expect_err(
            "composite scope foreign keys must reject cross-project edge insertion even when the API guard is bypassed",
        );
        assert_eq!(
            direct_scope_error
                .as_db_error()
                .and_then(|error| error.constraint()),
            Some("task_node_edges_target_scope_fkey"),
            "the database-level target scope constraint, not an unrelated validation error, must reject the bypass",
        );

        let mut cross_scope = record.clone();
        cross_scope.target_task_node_id = foreign_id;
        assert!(
            create_task_node_edge(&client, &source_project_code, "continuity", &cross_scope,)
                .await
                .is_err()
        );
        let mut self_link = record.clone();
        self_link.target_task_node_id = source_id;
        assert!(
            create_task_node_edge(&client, &source_project_code, "continuity", &self_link,)
                .await
                .is_err()
        );
        Ok(())
    }
}

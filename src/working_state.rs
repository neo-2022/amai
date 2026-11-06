use crate::codex_threads;
use crate::postgres::{
    self, ExecCtlTaskLeaseRecord, ExecCtlTaskLedgerEntryRecord, NamespaceRecord,
    ObservabilitySnapshotRecord, ProjectRecord,
};
use crate::retrieval_science;
use crate::token_budget;
use crate::workspace_graph;
use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::env;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio_postgres::Client;
use uuid::Uuid;

mod working_state_host_control;
mod working_state_restore_pack;
mod working_state_restore_pack_persist;
mod working_state_shell_commands;

#[cfg(test)]
pub(crate) use self::working_state_host_control::build_host_current_thread_control_surface_for_thread;
use self::working_state_host_control::{
    build_host_current_thread_control_feedback_snapshot_for_thread,
    build_host_current_thread_control_observe_launch_command,
    host_current_thread_control_feedback_summary, host_current_thread_control_kind_for_command_id,
};
#[allow(unused_imports)]
pub(crate) use self::working_state_host_control::{
    build_host_current_thread_control_surface, build_host_current_thread_control_surface_for_stage,
    build_host_current_thread_control_surface_for_stage_and_primary_command,
    build_host_current_thread_control_surface_for_thread_and_command,
    build_host_current_thread_control_surface_for_thread_and_stage,
    build_host_current_thread_control_surface_for_thread_and_stage_with_primary_command,
    compact_host_current_thread_control_surface_for_runtime,
    host_current_thread_control_feedback_notice_text_for_command,
    normalize_host_current_thread_control_command_id,
    normalize_host_current_thread_control_feedback_kind,
};
use self::working_state_restore_pack::overlay_workspace_restore_pack;
pub(crate) use self::working_state_restore_pack::{
    build_workspace_restore_pack, ensure_runtime_workspace_restore_pack,
};
use self::working_state_restore_pack_persist::{
    materialize_restore_pack, persisted_restore_snapshot_payload,
};
use self::working_state_shell_commands::*;

const WORKING_STATE_EVENT_KIND: &str = "working_state_event";
const WORKING_STATE_RESTORE_KIND: &str = "working_state_restore";
const SESSION_GAP_MS: u64 = 30 * 60 * 1000;
const MAX_RESTORE_EVENTS: i64 = 120;
const MAX_RECENT_ACTIONS: usize = 8;
const MAX_RECENT_QUERIES: usize = 6;
const MAX_ACTIVE_FILES: usize = 8;
const MAX_OPEN_QUESTIONS: usize = 6;
const MAX_MATERIALIZED_NOTES: usize = 6;
const MAX_REQUIRED_TASK_SET: usize = 12;
const MAX_RECENT_DECISION_TRACES: usize = 3;
const MAX_PENDING_RETURN_QUEUE: usize = 6;
const MAX_EXECCTL_LEDGER_ENTRIES: i64 = 256;
const MAX_TASK_GRAPH_RESTORE_PROJECTION_NODES: i64 = 256;
const MAX_TASK_GRAPH_EVIDENCE_EDGE_PREVIEW: i64 = 128;
const MAX_TASK_GRAPH_RESTORE_OPEN_PREVIEW: usize = 6;
const MAX_TASK_GRAPH_RESTORE_PAUSED_PREVIEW: usize = 6;
const MAX_TASK_GRAPH_RESTORE_RECENTLY_CLOSED_PREVIEW: usize = 6;
const MAX_TASK_GRAPH_RESTORE_ARCHIVE_PREVIEW: usize = 6;
const MAX_PERSISTED_PROJECT_TASK_LEDGER_HISTORICAL_ENTRIES: usize = 5;
const RESTORE_EXECUTION_CARD_THREAD_WINDOW_SECONDS: i64 = 30 * 60;
const WORKING_STATE_RESTORE_REFRESH_MIN_INTERVAL_MS: u64 = 30_000;
const EXECCTL_LEASE_TTL_MS: u64 = SESSION_GAP_MS;
const EXECCTL_LEASE_HEARTBEAT_MIN_INTERVAL_MS: u64 = 5 * 60 * 1000;
const PROJECT_TASK_TREE_VERSION: &str = "project-task-tree-v1";
const PROJECT_TASK_LEDGER_VERSION: &str = "project-task-ledger-v2";
const TASK_GRAPH_STARTUP_PROJECTION_VERSION: &str = "task-graph-startup-projection-v1";
const WORKSPACE_RESTORE_PACK_VERSION: &str = "workspace-restore-pack-v2";
const WORKSPACE_RESTORE_PACK_ENVELOPE_VERSION: &str = "restore-pack-envelope-v2";
pub(crate) const CLIENT_BUDGET_BLOCKING_REPLY_CONTRACT_VERSION: &str =
    "client-budget-blocked-reply-v1";
pub(crate) const CLIENT_REPLY_BUDGET_CONTRACT_VERSION: &str = "client-reply-budget-v1";
pub(crate) const CLIENT_BUDGET_ROTATE_BLOCKING_REPLY_RESPONSE_KIND: &str = "rotate_chat_only";
pub(crate) const CLIENT_BUDGET_WAIT_BLOCKING_REPLY_RESPONSE_KIND: &str = "wait_for_budget_only";
pub(crate) const CLIENT_BUDGET_BLOCKING_REPLY_RESPONSE_KIND: &str =
    CLIENT_BUDGET_WAIT_BLOCKING_REPLY_RESPONSE_KIND;
pub(crate) const CLIENT_BUDGET_BLOCKING_REPLY_MAX_SENTENCES: u64 = 1;
pub(crate) const OPERATOR_REDIRECT_PROVENANCE_ENV: &str = "AMAI_OPERATOR_REDIRECT_PROVENANCE";
pub(crate) const USER_REDIRECT_PROVENANCE_ENV: &str = "AMAI_USER_REDIRECT_PROVENANCE";
pub(crate) const CLIENT_BUDGET_ROTATE_BLOCKING_REPLY_TEMPLATE: &str = "Этот чат жжёт внешний лимит клиента: сначала сожми текущий чат; continuity startup используй только если fallback действительно нужен.";
pub(crate) const CLIENT_BUDGET_WAIT_BLOCKING_REPLY_TEMPLATE: &str = "Внешний лимит клиента почти исчерпан во всём клиенте. Не продолжай содержательный ответ, дождись восстановления окна лимита.";
pub(crate) const CLIENT_BUDGET_BLOCKING_REPLY_TEMPLATE: &str =
    CLIENT_BUDGET_WAIT_BLOCKING_REPLY_TEMPLATE;
pub(crate) const GLOBAL_CLIENT_LIMIT_SOURCE_KIND: &str =
    "latest_observed_client_limits_without_current_thread_binding";
pub(crate) const GLOBAL_CLIENT_LIMIT_SOURCE_SUMMARY: &str = "При отсутствии current-thread binding Amai использует только последнее observed значение client limits. Этого достаточно для global warning hint и hard wait при критическом исчерпании, но недостаточно для thread-local rotate pressure.";
pub(crate) const CLIENT_REPLY_BUDGET_MODE_NORMAL: &str = "normal";
pub(crate) const CLIENT_REPLY_BUDGET_MODE_COMPACT_HIGH_SIGNAL: &str = "compact_high_signal";
pub(crate) const DEFAULT_CLIENT_BUDGET_TARGET_PERCENT: u64 = 90;
pub(crate) const MAX_CLIENT_BUDGET_TARGET_PERCENT: u64 = 90;
pub(crate) const CLIENT_BUDGET_TARGET_STEP_PERCENT: u64 = 10;
pub(crate) const HOST_CURRENT_THREAD_CONTROL_KIND: &str = "thread_overlay_open_current";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_HOST_SURFACE_KIND: &str =
    "codex_webview_internal_command";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_COMMAND_ID: &str = "thread-overlay-open-current";
pub(crate) const HOST_CURRENT_THREAD_COMPACT_WINDOW_KIND: &str = "hotkey_window_open_current";

fn continuity_profile_enabled() -> bool {
    env::var("AMAI_PROFILE_CONTINUITY")
        .ok()
        .map(|value| matches!(value.trim(), "1" | "true" | "TRUE" | "yes" | "YES"))
        .unwrap_or(false)
}

fn continuity_profile_log(stage: &str, elapsed_ms: u128, extra: &str) {
    if continuity_profile_enabled() {
        eprintln!("[amai-continuity-profile] {stage} elapsed_ms={elapsed_ms} {extra}");
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub(crate) struct WorkingStateWriteStatus {
    pub(crate) status: String,
    pub(crate) primary_write_persisted: bool,
    pub(crate) restore_refresh_status: String,
    pub(crate) warning: Option<String>,
}

impl WorkingStateWriteStatus {
    fn refreshed() -> Self {
        Self {
            status: "ok".to_string(),
            primary_write_persisted: true,
            restore_refresh_status: "refreshed".to_string(),
            warning: None,
        }
    }

    fn degraded_after_primary_write(operation: &str, error: &anyhow::Error) -> Self {
        Self {
            status: "degraded_after_primary_write".to_string(),
            primary_write_persisted: true,
            restore_refresh_status: "degraded".to_string(),
            warning: Some(format!(
                "{operation}: working_state event persisted, but restore snapshot refresh degraded: {error:#}"
            )),
        }
    }

    #[cfg(test)]
    pub(crate) fn is_degraded(&self) -> bool {
        self.status == "degraded_after_primary_write"
    }
}

async fn refresh_restore_snapshot_after_primary_write(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    operation: &str,
) -> WorkingStateWriteStatus {
    match refresh_restore_snapshot(db, project, namespace).await {
        Ok(()) => WorkingStateWriteStatus::refreshed(),
        Err(error) => {
            tracing::warn!(
                ?error,
                project = %project.code,
                namespace = %namespace.code,
                operation,
                "working_state primary write persisted but restore snapshot refresh degraded"
            );
            WorkingStateWriteStatus::degraded_after_primary_write(operation, &error)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ContextPackPreviousHandoffBinding {
    authoritative_event_id: String,
    source_snapshot_id: Option<Uuid>,
    local_path: String,
}

fn context_pack_previous_handoff_binding(
    previous_restore: Option<&Value>,
    active_lease: Option<&ExecCtlTaskLeaseRecord>,
) -> Option<ContextPackPreviousHandoffBinding> {
    let restore = previous_restore?.get("working_state_restore")?;
    if !restore_lineage_is_continuity_handoff(restore) {
        return None;
    }
    let authoritative_event_id = restore["state_lineage"]["authoritative_event_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    if let Some(active_lease) = active_lease {
        let lease_source_kind = active_lease.source_kind.trim();
        let lease_source_event_id = active_lease.source_event_id.trim();
        if (!lease_source_kind.is_empty() || !lease_source_event_id.is_empty())
            && (lease_source_kind != "continuity_handoff"
                || lease_source_event_id != authoritative_event_id)
        {
            return None;
        }
    }
    let source_snapshot_id = restore["state_lineage"]["source_snapshot_id"]
        .as_str()
        .and_then(|value| Uuid::parse_str(value).ok());
    let local_path = restore["state_lineage"]["authoritative_local_path"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            active_lease
                .and_then(|lease| lease.local_path.as_deref())
                .map(str::trim)
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_default()
        .to_string();
    Some(ContextPackPreviousHandoffBinding {
        authoritative_event_id: authoritative_event_id.to_string(),
        source_snapshot_id,
        local_path,
    })
}

fn first_meaningful_json_value(candidates: &[&Value]) -> Value {
    for candidate in candidates {
        match candidate {
            Value::String(value) if !value.trim().is_empty() => {
                return Value::String(value.clone());
            }
            Value::Null => {}
            other => return (*other).clone(),
        }
    }
    Value::Null
}

fn is_continuity_handoff_kind(value: Option<&str>) -> bool {
    value
        .map(str::trim)
        .is_some_and(|value| value == "continuity_handoff")
}

fn is_context_pack_kind(value: Option<&str>) -> bool {
    value
        .map(str::trim)
        .is_some_and(|value| matches!(value, "context_pack" | "retrieval_context_pack"))
}

fn restore_lineage_is_continuity_handoff(restore: &Value) -> bool {
    is_continuity_handoff_kind(restore["state_lineage"]["authoritative_event_kind"].as_str())
        || is_continuity_handoff_kind(
            restore["state_lineage"]["authoritative_source_kind"].as_str(),
        )
}

fn restore_should_preserve_lineage_handoff_over_context_pack(
    restore: &Value,
    live_source_kind: Option<&str>,
) -> bool {
    if !is_context_pack_kind(live_source_kind) {
        return false;
    }
    if restore_lineage_is_continuity_handoff(restore) {
        return true;
    }
    let authoritative_event_id = restore["state_lineage"]["authoritative_event_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let active_task = restore["project_task_tree"]["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|node| node["task_role"].as_str() == Some("active"));
    let active_task_event_id = active_task
        .and_then(|node| node["authoritative_event_id"].as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let current_goal = restore["current_goal"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let current_next_step = restore["next_step"].as_str().map(normalize_next_step_hint);
    let active_headline = active_task
        .and_then(|node| node["headline"].as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let active_next_step = active_task
        .and_then(|node| node["next_step"].as_str())
        .map(normalize_next_step_hint);
    authoritative_event_id.is_some()
        && authoritative_event_id != active_task_event_id
        && (current_goal != active_headline || current_next_step != active_next_step)
}

fn preserve_authoritative_identity_for_context_pack(
    authoritative_event: &Value,
    supporting_event: Option<&Value>,
) -> bool {
    let authoritative_is_handoff =
        is_continuity_handoff_kind(authoritative_event["event_kind"].as_str())
            || is_continuity_handoff_kind(authoritative_event["source_kind"].as_str());
    let supporting_is_context_pack = supporting_event.is_some_and(|event| {
        is_context_pack_kind(event["event_kind"].as_str())
            || is_context_pack_kind(event["source_kind"].as_str())
    });
    authoritative_is_handoff && supporting_is_context_pack
}

fn refresh_restore_identity_value(
    authoritative_event: &Value,
    latest_event: &Value,
    restore: &Value,
    field: &str,
) -> Value {
    if preserve_authoritative_identity_for_context_pack(authoritative_event, Some(latest_event)) {
        first_meaningful_json_value(&[&authoritative_event[field], &restore[field]])
    } else {
        first_meaningful_json_value(&[
            &latest_event[field],
            &authoritative_event[field],
            &restore[field],
        ])
    }
}

async fn refresh_restore_snapshot_after_context_pack_write(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    previous_restore: Option<&Value>,
    active_lease: Option<&ExecCtlTaskLeaseRecord>,
    supporting_event: &Value,
) -> WorkingStateWriteStatus {
    let operation = "context_pack.refresh_restore_snapshot";
    let preserve_previous_handoff =
        context_pack_previous_handoff_binding(previous_restore, active_lease);
    let refresh_result = if let (Some(previous_restore), Some(binding)) =
        (previous_restore, preserve_previous_handoff)
    {
        let restore = previous_restore
            .get("working_state_restore")
            .unwrap_or(&Value::Null);
        let recorded_at_epoch_ms = supporting_event["recorded_at_epoch_ms"]
            .as_u64()
            .unwrap_or_else(|| now_epoch_ms().unwrap_or_default());
        let authoritative_event = semantic_handoff_replay_authoritative_event(
            restore,
            &binding.authoritative_event_id,
            &binding.local_path,
            recorded_at_epoch_ms,
        );
        force_refresh_restore_snapshot_from_previous_handoff(
            db,
            project,
            namespace,
            previous_restore,
            &authoritative_event,
            binding.source_snapshot_id,
            Some(supporting_event),
        )
        .await
    } else {
        force_refresh_restore_snapshot(db, project, namespace).await
    };
    match refresh_result {
        Ok(_) => WorkingStateWriteStatus::refreshed(),
        Err(error) => {
            tracing::warn!(
                ?error,
                project = %project.code,
                namespace = %namespace.code,
                operation,
                "working_state primary write persisted but restore snapshot refresh degraded"
            );
            WorkingStateWriteStatus::degraded_after_primary_write(operation, &error)
        }
    }
}

async fn insert_restore_snapshot_and_materialize_pack(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    bundle: &Value,
) -> Result<Uuid> {
    let payload = persisted_restore_snapshot_payload(bundle);
    let snapshot_id = match postgres::insert_observability_snapshot_detailed(
        db,
        WORKING_STATE_RESTORE_KIND,
        &payload,
    )
    .await
    {
        Ok(snapshot_id) => snapshot_id,
        Err(error)
            if error.phase == postgres::ObservabilityInsertErrorPhase::OutcomeUnknownAfterWrite =>
        {
            let recovered_snapshot_id = postgres::lookup_observability_snapshot_id_for_payload(
                db,
                WORKING_STATE_RESTORE_KIND,
                &payload,
            )
            .await?
            .with_context(|| {
                format!(
                    "working_state_restore insert outcome unknown but no persisted snapshot found for event_key={}",
                    error.event_key
                )
            })?;
            continuity_profile_log(
                "insert_restore_snapshot_and_materialize_pack.recovered_snapshot_after_unknown_outcome",
                0,
                &format!(
                    "project={} namespace={} event_key={}",
                    project.code, namespace.code, error.event_key
                ),
            );
            recovered_snapshot_id
        }
        Err(error) => return Err(error.error),
    };
    materialize_restore_pack(db, project, namespace, bundle, snapshot_id).await?;
    Ok(snapshot_id)
}

async fn mirror_handoff_into_commitment_graph(
    db: &mut Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    event_id: &str,
    snapshot_id: Uuid,
    agent_scope: &str,
    session_id: &str,
    thread_id: Option<&str>,
    headline: &str,
    next_step: &str,
    summary: &str,
    local_path: &str,
    pending_return_queue: &Value,
    recorded_at_epoch_ms: i64,
) -> Result<()> {
    let existing_task = postgres::find_task_node_by_task_key(
        db,
        project.project_id,
        namespace.namespace_id,
        event_id,
    )
    .await?;

    if let Some(existing_task) = existing_task {
        if matches!(
            existing_task.task_role.as_str(),
            "root" | "workline" | "child" | "proposal"
        ) {
            return Ok(());
        }
        if task_node_is_current_legacy_continuity_mirror(&existing_task, event_id) {
            postgres::promote_legacy_continuity_handoff_task_mirror(
                db,
                &project.code,
                &namespace.code,
                project.project_id,
                namespace.namespace_id,
                &existing_task,
                snapshot_id,
                event_id,
                headline,
                summary,
                next_step,
                agent_scope,
                session_id,
                thread_id,
                local_path,
                pending_return_queue,
                recorded_at_epoch_ms,
            )
            .await?;
            let _ = postgres::reconcile_legacy_continuity_handoff_task_mirrors(
                db,
                project.project_id,
                namespace.namespace_id,
                snapshot_id,
                event_id,
                recorded_at_epoch_ms,
            )
            .await?;
            return Ok(());
        }
        return Ok(());
    }

    let pending_return_count = pending_return_queue
        .as_array()
        .map(|items| items.len() as i32)
        .unwrap_or(0);
    let execution_state = if pending_return_count > 0 {
        "blocked"
    } else {
        "active"
    };
    let memory_item_metadata = json!({
        "source_kind": "continuity_handoff",
        "source_event_id": event_id,
        "agent_scope": agent_scope,
        "session_id": session_id,
        "thread_id": thread_id,
        "local_path": local_path,
    });
    let source_event_ids = vec![event_id.to_string()];
    let artifact_refs = vec![format!("file://{local_path}")];
    let message_refs = thread_id
        .map(|thread| vec![format!("thread:{thread}")])
        .unwrap_or_default();
    let evidence_span = json!({
        "event_id": event_id,
        "snapshot_id": snapshot_id,
        "thread_id": thread_id,
    });
    let imported_from = json!({});
    let memory_item = postgres::create_memory_item(
        db,
        &project.code,
        &namespace.code,
        &postgres::MemoryItemInsert {
            source_project_code: None,
            import_packet_id: None,
            owner_agent_code: None,
            item_kind: "task",
            identity_key: Some(event_id),
            title: headline,
            summary: Some(summary),
            body: Some(summary),
            sensitivity_class: Some("internal"),
            truth_state: Some("current"),
            trust_state: Some("proposed"),
            verification_state: Some("proposed"),
            lifecycle_state: Some("hot"),
            source_event_ids: &source_event_ids,
            artifact_refs: &artifact_refs,
            message_refs: &message_refs,
            evidence_span: &evidence_span,
            derivation_kind: Some("operator_write"),
            observed_at_epoch_ms: Some(recorded_at_epoch_ms),
            recorded_at_epoch_ms: Some(recorded_at_epoch_ms),
            valid_from_epoch_ms: Some(recorded_at_epoch_ms),
            valid_to_epoch_ms: None,
            last_verified_at_epoch_ms: None,
            object_version: Some(1),
            causation_id: Some(event_id),
            correlation_id: thread_id,
            utility_score: Some(1.0),
            freshness_score: Some(1.0),
            retention_class: Some("durable"),
            ttl_epoch_ms: None,
            decay_policy: None,
            consolidation_status: None,
            imported_from: Some(&imported_from),
            schema_version: Some("memory-envelope-v1"),
            superseded_by_memory_item_id: None,
            metadata: &memory_item_metadata,
        },
    )
    .await?;
    let task_node_status_payload = json!({
        "source_kind": "continuity_handoff",
        "source_event_id": event_id,
        "source_snapshot_id": snapshot_id,
        "pending_return_queue": pending_return_queue,
    });
    let task_node_source_event_ids = json!([event_id]);
    let task_node_artifact_refs = json!([format!("file://{local_path}")]);
    let task_node_evidence_span = json!({
        "event_id": event_id,
        "snapshot_id": snapshot_id,
        "thread_id": thread_id,
    });
    let task_node_metadata = json!({
        "agent_scope": agent_scope,
        "session_id": session_id,
        "thread_id": thread_id,
        "local_path": local_path,
        "materialized_from": "execctl_task_ledger_entry"
    });
    let task_node = postgres::create_task_node(
        db,
        &project.code,
        &namespace.code,
        &postgres::TaskNodeInsert {
            parent_task_node_id: None,
            memory_item_id: Some(memory_item.memory_item_id),
            task_key: Some(event_id),
            task_role: Some("workline"),
            headline,
            summary: Some(summary),
            next_step: Some(next_step),
            execution_state: Some(execution_state),
            lifecycle_state: Some("hot"),
            confidence: Some(1.0),
            current_score: None,
            reopened_count: Some(0),
            child_count: Some(0),
            closed_child_count: Some(0),
            pending_return_count: Some(pending_return_count),
            source_event_ids: Some(&task_node_source_event_ids),
            artifact_refs: Some(&task_node_artifact_refs),
            evidence_span: Some(&task_node_evidence_span),
            derivation_kind: Some("extract"),
            status_payload: &task_node_status_payload,
            metadata: &task_node_metadata,
            opened_at_epoch_ms: Some(recorded_at_epoch_ms),
            closed_at_epoch_ms: None,
            archived_at_epoch_ms: None,
        },
    )
    .await?;
    let task_event_payload = json!({
        "source_kind": "continuity_handoff",
        "summary": summary,
        "next_step": next_step,
        "pending_return_queue": pending_return_queue,
    });
    let task_event_artifact_refs = json!([format!("file://{local_path}")]);
    let task_event_message_refs = thread_id
        .map(|thread| json!([format!("thread:{thread}")]))
        .unwrap_or_else(|| json!([]));
    let task_event_evidence_span = json!({
        "event_id": event_id,
        "snapshot_id": snapshot_id,
        "thread_id": thread_id,
        "kind": "continuity_handoff",
    });
    let _ = postgres::create_task_event(
        db,
        &project.code,
        &namespace.code,
        &postgres::TaskEventInsert {
            task_node_id: task_node.task_node_id,
            source_snapshot_id: Some(snapshot_id),
            source_event_id: Some(event_id),
            event_kind: "created",
            prior_execution_state: None,
            next_execution_state: Some(execution_state),
            prior_lifecycle_state: None,
            next_lifecycle_state: Some("hot"),
            source_kind: Some("continuity_handoff"),
            artifact_refs: Some(&task_event_artifact_refs),
            message_refs: Some(&task_event_message_refs),
            evidence_span: Some(&task_event_evidence_span),
            derivation_kind: Some("raw_capture"),
            schema_version: Some("task-event-envelope-v1"),
            event_payload: &task_event_payload,
            recorded_at_epoch_ms: Some(recorded_at_epoch_ms),
        },
    )
    .await?;
    let _ = postgres::reconcile_legacy_continuity_handoff_task_mirrors(
        db,
        project.project_id,
        namespace.namespace_id,
        snapshot_id,
        event_id,
        recorded_at_epoch_ms,
    )
    .await?;
    Ok(())
}
pub(crate) const HOST_CURRENT_THREAD_COMPACT_WINDOW_HOST_SURFACE_KIND: &str =
    "codex_webview_compact_window_route";
pub(crate) const HOST_CURRENT_THREAD_COMPACT_WINDOW_COMMAND_ID: &str = "hotkey-window-open-current";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_EXTERNAL_LAUNCH_KIND: &str =
    "vscode_extension_uri_route";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_URI_SCHEME: &str = "vscode";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_URI_AUTHORITY: &str = "openai.chatgpt";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_ROUTE_PREFIX: &str = "/thread-overlay";
pub(crate) const HOST_CURRENT_THREAD_COMPACT_WINDOW_ROUTE_PREFIX: &str = "/hotkey-window/thread";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_OBSERVE_API_LAUNCH_PATH: &str =
    "/api/client-budget-host-control-launch";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_FEEDBACK_SOURCE_KIND: &str =
    "host_current_thread_control_feedback";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_FEEDBACK_REQUESTED: &str = "requested";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_FEEDBACK_OPENED: &str = "opened";
pub(crate) const HOST_CURRENT_THREAD_CONTROL_FEEDBACK_FAILED: &str = "failed";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClientBudgetBlockingReplyMode {
    Inactive,
    #[allow(dead_code)]
    RotateChatOnly,
    // Kept for contract/test compatibility even though runtime reply blocking is removed.
    #[allow(dead_code)]
    WaitForGlobalBudgetRecovery,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClientReplyBudgetMode {
    Normal,
    CompactHighSignal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HostContextCompactionStage {
    Inactive,
    Preserve,
    CriticalRegrowth,
}

impl HostContextCompactionStage {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Inactive => "inactive",
            Self::Preserve => "preserve",
            Self::CriticalRegrowth => "critical_regrowth",
        }
    }

    pub(crate) fn preserve_active(self) -> bool {
        !matches!(self, Self::Inactive)
    }

    pub(crate) fn critical_regrowth_active(self) -> bool {
        matches!(self, Self::CriticalRegrowth)
    }
}

pub(crate) fn build_client_budget_blocking_reply_contract(
    mode: ClientBudgetBlockingReplyMode,
) -> Value {
    let (active, response_kind, template) = match mode {
        ClientBudgetBlockingReplyMode::Inactive => {
            (false, CLIENT_BUDGET_BLOCKING_REPLY_RESPONSE_KIND, None)
        }
        ClientBudgetBlockingReplyMode::RotateChatOnly => (
            true,
            CLIENT_BUDGET_ROTATE_BLOCKING_REPLY_RESPONSE_KIND,
            Some(CLIENT_BUDGET_ROTATE_BLOCKING_REPLY_TEMPLATE),
        ),
        ClientBudgetBlockingReplyMode::WaitForGlobalBudgetRecovery => (
            true,
            CLIENT_BUDGET_WAIT_BLOCKING_REPLY_RESPONSE_KIND,
            Some(CLIENT_BUDGET_WAIT_BLOCKING_REPLY_TEMPLATE),
        ),
    };
    json!({
        "contract_version": CLIENT_BUDGET_BLOCKING_REPLY_CONTRACT_VERSION,
        "active": active,
        "response_kind": response_kind,
        "max_sentences": CLIENT_BUDGET_BLOCKING_REPLY_MAX_SENTENCES,
        "must_avoid_substantive_work": true,
        "must_use_action_bundle_operator_flow": true,
        "template": template,
    })
}

pub(crate) fn default_client_budget_target_percent() -> u64 {
    DEFAULT_CLIENT_BUDGET_TARGET_PERCENT
}

pub(crate) fn normalize_client_budget_target_percent(value: u64) -> Option<u64> {
    if value <= MAX_CLIENT_BUDGET_TARGET_PERCENT
        && value.is_multiple_of(CLIENT_BUDGET_TARGET_STEP_PERCENT)
    {
        Some(value)
    } else {
        None
    }
}

pub(crate) fn client_budget_target_percent_from_restore_context(restore_context: &Value) -> u64 {
    restore_context["client_budget_target_percent"]
        .as_u64()
        .and_then(normalize_client_budget_target_percent)
        .unwrap_or(DEFAULT_CLIENT_BUDGET_TARGET_PERCENT)
}

fn compact_reply_budget_summary(target_percent: u64) -> String {
    if target_percent == 0 {
        "Target economy is set to 0%, so compact mode only activates from rotate-pressure, overspend, or other hard client-budget signals. Ответ остаётся содержательным, но должен быть жёстко compact: один абзац или максимум два bullets, сначала прямой результат, затем только изменившиеся факты без повторов.".to_string()
    } else {
        format!(
            "Exact Burn guard ниже целевой планки {target_percent}% или rotate-pressure уже materialized. Ответ остаётся содержательным, но должен быть жёстко compact: один абзац или максимум два bullets, сначала прямой результат, затем только изменившиеся факты без повторов."
        )
    }
}

pub(crate) fn build_client_reply_budget_contract_with_target(
    mode: ClientReplyBudgetMode,
    target_percent: u64,
    host_context_compaction_stage: HostContextCompactionStage,
    target_pressure_active: bool,
    current_live_turn_no_amai_activity: bool,
) -> Value {
    let host_context_compaction_preserve_active = host_context_compaction_stage.preserve_active();
    let host_context_compaction_critical_regrowth_active =
        host_context_compaction_stage.critical_regrowth_active();
    let inactive_target_pressure_active = target_pressure_active
        && !host_context_compaction_preserve_active
        && !host_context_compaction_critical_regrowth_active;
    let preserve_stage_strict_active =
        host_context_compaction_preserve_active && target_pressure_active;
    let critical_regrowth_strict_active =
        host_context_compaction_critical_regrowth_active && target_pressure_active;
    let pure_burn_turn_active = target_pressure_active && current_live_turn_no_amai_activity;
    let (
        active,
        mode_label,
        max_paragraphs_soft,
        max_bullets_soft,
        max_sentences_soft,
        max_tool_roundtrips_soft,
        summary,
    ) = {
        let preserve_summary = "Host уже compacted этот thread. Защити новую компактную поверхность: минимум промежуточных апдейтов, никаких широких разведочных проходов без прямого запроса, один плотный batched read вместо серии мелких exploratory tool turns.";
        let inactive_target_pressure_summary = "Даже без host compaction exact Burn guard уже ниже целевой планки, поэтому режь расход заранее: короткий ответ без commentary-only апдейтов и без нового tool turn, пока не появится точная material delta-goal.";
        let preserve_target_pressure_summary = "Целевая планка уже не держится даже в preserve-stage, поэтому экономию нужно защищать сразу: не отправляй commentary-only апдейты, не дроби tool-чтение на серию мелких запросов и жди meaningful result перед следующим progress reply.";
        let critical_regrowth_summary = "После host compaction thread уже снова отъел заметную долю восстановленной поверхности. С этого момента каждый лишний tool turn дорог: не отправляй commentary-only апдейты, не дроби чтение на мелкие запросы, отвечай только после meaningful patch/result delta и не гоняй повторные live-diagnostic reread/retry loops без новой дельты.";
        let pure_burn_turn_summary = "Текущий live-turn уже показывает no_amai_activity_in_current_live_turn, значит этот turn пока только сжигает окно клиента. Не отправляй новый progress reply без material patch/result/decision delta и не начинай новый tool turn без точной гипотезы, что именно изменится.";
        match mode {
            ClientReplyBudgetMode::Normal => (
                false,
                CLIENT_REPLY_BUDGET_MODE_NORMAL,
                None,
                None,
                None,
                None,
                "Обычный режим ответа без дополнительного client-budget сжатия.".to_string(),
            ),
            ClientReplyBudgetMode::CompactHighSignal => {
                let max_bullets_soft = if pure_burn_turn_active
                    || host_context_compaction_critical_regrowth_active
                    || preserve_stage_strict_active
                {
                    Some(0)
                } else if inactive_target_pressure_active || host_context_compaction_preserve_active
                {
                    Some(1)
                } else {
                    Some(2)
                };
                let max_sentences_soft = if pure_burn_turn_active
                    || host_context_compaction_critical_regrowth_active
                    || preserve_stage_strict_active
                {
                    Some(1)
                } else if inactive_target_pressure_active || host_context_compaction_preserve_active
                {
                    Some(2)
                } else {
                    Some(3)
                };
                let mut summary = compact_reply_budget_summary(target_percent);
                if host_context_compaction_critical_regrowth_active {
                    summary.push(' ');
                    summary.push_str(preserve_summary);
                    summary.push(' ');
                    summary.push_str(critical_regrowth_summary);
                    if pure_burn_turn_active {
                        summary.push(' ');
                        summary.push_str(pure_burn_turn_summary);
                    }
                } else if preserve_stage_strict_active {
                    summary.push(' ');
                    summary.push_str(preserve_summary);
                    summary.push(' ');
                    summary.push_str(preserve_target_pressure_summary);
                    if pure_burn_turn_active {
                        summary.push(' ');
                        summary.push_str(pure_burn_turn_summary);
                    }
                } else if inactive_target_pressure_active {
                    summary.push(' ');
                    summary.push_str(inactive_target_pressure_summary);
                    if pure_burn_turn_active {
                        summary.push(' ');
                        summary.push_str(pure_burn_turn_summary);
                    }
                } else if host_context_compaction_preserve_active {
                    summary.push(' ');
                    summary.push_str(preserve_summary);
                }
                (
                    true,
                    CLIENT_REPLY_BUDGET_MODE_COMPACT_HIGH_SIGNAL,
                    Some(1),
                    max_bullets_soft,
                    max_sentences_soft,
                    Some(
                        if pure_burn_turn_active
                            || critical_regrowth_strict_active
                            || inactive_target_pressure_active
                        {
                            0
                        } else if host_context_compaction_critical_regrowth_active
                            || preserve_stage_strict_active
                        {
                            1
                        } else if host_context_compaction_preserve_active {
                            2
                        } else {
                            3
                        },
                    ),
                    summary,
                )
            }
        }
    };
    json!({
        "contract_version": CLIENT_REPLY_BUDGET_CONTRACT_VERSION,
        "active": active,
        "mode": mode_label,
        "must_preserve_truthfulness": true,
        "must_preserve_technical_accuracy": true,
        "must_disclose_unknowns_instead_of_guessing": true,
        "must_answer_directly_first": active,
        "must_avoid_unrequested_recaps": active,
        "must_avoid_repeating_known_context": active,
        "must_keep_only_changed_facts_when_possible": active,
        "must_prefer_patch_or_result_over_narration_when_coding": active,
        "must_prefer_short_paragraphs": active,
        "host_context_compaction_stage":
            if active { Some(host_context_compaction_stage.as_str()) } else { None },
        "host_context_compaction_target_pressure_active":
            active && target_pressure_active,
        "host_context_compaction_inactive_target_pressure_active":
            active && inactive_target_pressure_active,
        "current_live_turn_no_amai_activity":
            active && current_live_turn_no_amai_activity,
        "same_meter_pure_burn_turn_active":
            active && pure_burn_turn_active,
        "host_context_compaction_preserve_active":
            active && host_context_compaction_preserve_active,
        "host_context_compaction_preserve_strict_active":
            active && preserve_stage_strict_active,
        "host_context_compaction_critical_regrowth_active":
            active && host_context_compaction_critical_regrowth_active,
        "must_protect_recent_host_compaction_gain":
            active && host_context_compaction_preserve_active,
        "must_minimize_nonessential_progress_updates":
            active && host_context_compaction_preserve_active,
        "must_avoid_broad_exploration_without_user_request":
            active && host_context_compaction_preserve_active,
        "must_prefer_single_batched_tool_read_when_exploring":
            active && host_context_compaction_preserve_active,
        "must_avoid_commentary_only_updates":
            active && (
                host_context_compaction_critical_regrowth_active
                    || preserve_stage_strict_active
                    || inactive_target_pressure_active
            ),
        "must_batch_all_tool_reads_before_reply":
            active && (
                host_context_compaction_critical_regrowth_active
                    || preserve_stage_strict_active
                    || inactive_target_pressure_active
            ),
        "must_wait_for_meaningful_result_before_progress_reply":
            active && (
                host_context_compaction_critical_regrowth_active
                    || preserve_stage_strict_active
                    || inactive_target_pressure_active
            ),
        "must_reuse_latest_live_diagnostics_before_reread":
            active && host_context_compaction_critical_regrowth_active,
        "must_avoid_repeated_live_guard_polls_without_new_delta":
            active && host_context_compaction_critical_regrowth_active,
        "must_avoid_serial_same_thread_host_control_retries_without_effect_delta":
            active && host_context_compaction_critical_regrowth_active,
        "must_prefer_single_same_thread_control_then_measure":
            active && host_context_compaction_critical_regrowth_active,
        "must_require_material_delta_before_next_reply":
            active && (
                pure_burn_turn_active
                    || critical_regrowth_strict_active
                    || inactive_target_pressure_active
            ),
        "must_avoid_progress_reply_when_only_guard_changed":
            active && (
                pure_burn_turn_active
                    || critical_regrowth_strict_active
                    || inactive_target_pressure_active
            ),
        "must_avoid_new_tool_turn_without_specific_delta_goal":
            active && (
                pure_burn_turn_active
                    || critical_regrowth_strict_active
                    || inactive_target_pressure_active
            ),
        "max_paragraphs_soft": max_paragraphs_soft,
        "max_bullets_soft": max_bullets_soft,
        "max_sentences_soft": max_sentences_soft,
        "max_tool_roundtrips_soft": max_tool_roundtrips_soft,
        "summary": summary,
    })
}

pub(crate) fn build_global_client_limit_source_contract() -> Value {
    json!({
        "source_kind": GLOBAL_CLIENT_LIMIT_SOURCE_KIND,
        "derived_from_latest_observed_client_limits": true,
        "truly_global_source_materialized": false,
        "authoritative_for": [
            "global_client_limit_hint",
            "wait_for_global_client_budget_recovery_when_critical"
        ],
        "not_authoritative_for": [
            "thread_local_rotate_pressure",
            "live_turn_rows"
        ],
        "summary": GLOBAL_CLIENT_LIMIT_SOURCE_SUMMARY,
    })
}

#[allow(dead_code)]
pub(crate) fn client_budget_guard_requires_rotate_before_reply(guard: &Value) -> bool {
    guard["reply_execution_gate"]["must_rotate_before_reply"].as_bool() == Some(true)
}

pub(crate) fn client_budget_guard_blocks_reply(guard: &Value) -> bool {
    let _ = guard;
    // User-visible reply blocking is removed from the client-budget contour.
    false
}

#[cfg(test)]
pub(crate) fn client_budget_guard_blocks_expensive_tool_turn(guard: &Value) -> bool {
    let _ = guard;
    // Tool-turn blocking is removed from the client-budget contour. Pressure
    // signals such as same_meter_pure_burn_turn_active or max_tool_roundtrips_soft=0
    // remain advisory-only and must not hard-block tools.
    false
}

#[cfg(test)]
pub async fn record_handoff_event(
    db: &mut Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    headline: &str,
    next_step: &str,
    details: &str,
    resolve_current_goal: bool,
    resolved_headlines: &[String],
    resolved_task_ids: &[String],
    local_path: &str,
) -> Result<()> {
    record_handoff_event_with_refresh_contract(
        db,
        project,
        namespace,
        headline,
        next_step,
        details,
        resolve_current_goal,
        resolved_headlines,
        resolved_task_ids,
        local_path,
        None,
        true,
        true,
    )
    .await
    .map(|_| ())
}

pub async fn record_handoff_event_with_previous_restore_contract(
    db: &mut Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    headline: &str,
    next_step: &str,
    details: &str,
    resolve_current_goal: bool,
    resolved_headlines: &[String],
    resolved_task_ids: &[String],
    local_path: &str,
    previous_restore: Option<&Value>,
    promote_active_workline: bool,
) -> Result<String> {
    record_handoff_event_with_refresh_contract(
        db,
        project,
        namespace,
        headline,
        next_step,
        details,
        resolve_current_goal,
        resolved_headlines,
        resolved_task_ids,
        local_path,
        previous_restore,
        true,
        promote_active_workline,
    )
    .await
}

#[cfg(test)]
async fn record_handoff_event_with_refresh(
    db: &mut Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    headline: &str,
    next_step: &str,
    details: &str,
    resolve_current_goal: bool,
    resolved_headlines: &[String],
    resolved_task_ids: &[String],
    local_path: &str,
    previous_restore: Option<&Value>,
    refresh_restore_snapshot_after_write: bool,
) -> Result<()> {
    record_handoff_event_with_refresh_contract(
        db,
        project,
        namespace,
        headline,
        next_step,
        details,
        resolve_current_goal,
        resolved_headlines,
        resolved_task_ids,
        local_path,
        previous_restore,
        refresh_restore_snapshot_after_write,
        true,
    )
    .await
    .map(|_| ())
}

async fn record_handoff_event_with_refresh_contract(
    db: &mut Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    headline: &str,
    next_step: &str,
    details: &str,
    resolve_current_goal: bool,
    resolved_headlines: &[String],
    resolved_task_ids: &[String],
    local_path: &str,
    previous_restore: Option<&Value>,
    refresh_restore_snapshot_after_write: bool,
    promote_active_workline: bool,
) -> Result<String> {
    let total_started = Instant::now();
    let recorded_at_epoch_ms = now_epoch_ms()?;
    let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
    let next_step = normalize_next_step_hint(next_step);
    let thread_id = resolve_execctl_live_thread_id_checked(None)?;
    let live_active_lease = postgres::get_execctl_task_lease(
        db,
        project.project_id,
        namespace.namespace_id,
        &agent_scope,
        recorded_at_epoch_ms as i64,
    )
    .await?;
    let previous_restore_started = Instant::now();
    let previous_restore = match previous_restore {
        Some(restore) => Some(restore.clone()),
        None => load_recent_restore_bundle_without_live_guard(db, project, namespace).await?,
    };
    continuity_profile_log(
        "record_handoff.previous_restore",
        previous_restore_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let live_active_lease_is_active = live_active_lease
        .as_ref()
        .is_some_and(|lease| lease.lease_state.trim() == "active");
    if let Some(conflict) = execctl_foreign_thread_handoff_conflict(
        live_active_lease.as_ref(),
        thread_id.as_deref(),
        previous_restore.as_ref(),
    ) {
        if let Some(owner_thread_id) = conflict.owner_thread_id.as_deref() {
            let owner_phrase = if conflict.owner_binding_source == "working_state_restore" {
                format!("restore lineage still binds this workline to thread {owner_thread_id}")
            } else {
                format!(
                    "active ExecCtl lease for scope {agent_scope} is owned by thread {owner_thread_id}"
                )
            };
            if let Some(current_thread_id) = conflict.current_thread_id.as_deref() {
                return Err(anyhow::anyhow!(
                    "continuity handoff blocked: {owner_phrase} and currently tracks '{}' (source_event_id={}); current thread {} must run continuity startup first to rebind that workline or use a distinct AMAI_AGENT_SCOPE for side-agent/private work",
                    conflict.headline,
                    conflict.source_event_id,
                    current_thread_id,
                ));
            }
            return Err(anyhow::anyhow!(
                "continuity handoff blocked: {owner_phrase} and currently tracks '{}' (source_event_id={}); current thread binding is missing, so this write cannot prove same-thread ownership. Run from a thread-bound client after continuity startup or use a distinct AMAI_AGENT_SCOPE for side-agent/private work",
                conflict.headline,
                conflict.source_event_id,
            ));
        }
        if let Some(current_thread_id) = conflict.current_thread_id.as_deref() {
            return Err(anyhow::anyhow!(
                "continuity handoff blocked: active ExecCtl lease for scope {agent_scope} currently tracks '{}' (source_event_id={}) but has no durable or restorable thread binding; current thread {} cannot prove same-thread ownership. Run continuity startup from the correct thread-bound client or use a distinct AMAI_AGENT_SCOPE for side-agent/private work",
                conflict.headline,
                conflict.source_event_id,
                current_thread_id,
            ));
        }
        return Err(anyhow::anyhow!(
            "continuity handoff blocked: active ExecCtl lease for scope {agent_scope} currently tracks '{}' (source_event_id={}) but has no durable or restorable thread binding, and the current thread binding is missing. Run continuity startup from a thread-bound client or use a distinct AMAI_AGENT_SCOPE for side-agent/private work",
            conflict.headline,
            conflict.source_event_id,
        ));
    }
    if !live_active_lease_is_active
        && let Some(conflict) = previous_restore_foreign_thread_handoff_conflict(
            previous_restore.as_ref(),
            thread_id.as_deref(),
            local_path,
        )
    {
        if let Some(owner_thread_id) = conflict.owner_thread_id.as_deref() {
            if let Some(current_thread_id) = conflict.current_thread_id.as_deref() {
                return Err(anyhow::anyhow!(
                    "continuity handoff blocked: latest restore for '{}' still binds this workline to thread {} (source_event_id={}); current thread {} must run continuity startup first to rebind that workline or use a distinct AMAI_AGENT_SCOPE for side-agent/private work",
                    conflict.headline,
                    owner_thread_id,
                    conflict.source_event_id,
                    current_thread_id,
                ));
            }
            return Err(anyhow::anyhow!(
                "continuity handoff blocked: latest restore for '{}' still binds this workline to thread {} (source_event_id={}); current thread binding is missing, so this write cannot prove same-thread ownership. Run from a thread-bound client after continuity startup or use a distinct AMAI_AGENT_SCOPE for side-agent/private work",
                conflict.headline,
                owner_thread_id,
                conflict.source_event_id,
            ));
        }
        if let Some(current_thread_id) = conflict.current_thread_id.as_deref() {
            return Err(anyhow::anyhow!(
                "continuity handoff blocked: latest restore for '{}' (source_event_id={}) has no durable or restorable thread binding; current thread {} cannot prove same-thread ownership. Run continuity startup from the correct thread-bound client or use a distinct AMAI_AGENT_SCOPE for side-agent/private work",
                conflict.headline,
                conflict.source_event_id,
                current_thread_id,
            ));
        }
        return Err(anyhow::anyhow!(
            "continuity handoff blocked: latest restore for '{}' (source_event_id={}) has no durable or restorable thread binding, and the current thread binding is missing. Run continuity startup from a thread-bound client or use a distinct AMAI_AGENT_SCOPE for side-agent/private work",
            conflict.headline,
            conflict.source_event_id,
        ));
    }
    let competing_active_headline = same_scope_competing_handoff_active_headline(
        previous_restore.as_ref(),
        headline,
        &next_step,
    );
    if let Some(active_headline) = competing_active_headline.as_deref() {
        if !promote_active_workline {
            return Err(anyhow::anyhow!(
                "continuity handoff blocked: same-thread same-scope write would replace active line '{}' with competing line '{}' without explicit promotion contract. Re-run with --promote-active-workline for a real main workline redirect or use a distinct AMAI_AGENT_SCOPE for critic/private work",
                active_headline,
                headline.trim(),
            ));
        }
        if !handoff_promotion_contract_allows_active_line_switch(details) {
            return Err(anyhow::anyhow!(
                "continuity handoff blocked: same-thread same-scope promotion from '{}' to '{}' is missing a valid promotion_contract. Add 'promotion_contract: user_redirect' only for an explicit user redirect with AMAI_USER_REDIRECT_PROVENANCE set, 'promotion_contract: operator_redirect' only for an explicit operator/synthetic mainline redirect with AMAI_OPERATOR_REDIRECT_PROVENANCE set, 'promotion_contract: resume_required_return_task' only when resuming the required return task, or use a distinct AMAI_AGENT_SCOPE for critic/private work",
                active_headline,
                headline.trim(),
            ));
        }
    }
    let effective_promote_active_workline =
        promote_active_workline && competing_active_headline.is_some();
    let client_budget_target_percent = previous_restore.as_ref().and_then(|value| {
        value["working_state_restore"]["client_budget_target_percent"]
            .as_u64()
            .and_then(normalize_client_budget_target_percent)
    });
    let pending_return_queue = derive_pending_return_queue(
        previous_restore
            .as_ref()
            .map(|value| &value["working_state_restore"]),
        headline,
        &next_step,
        recorded_at_epoch_ms,
        resolve_current_goal,
        resolved_headlines,
        resolved_task_ids,
    );
    let session_id_started = Instant::now();
    let session_id = resolve_session_id(
        db,
        &project.code,
        &namespace.code,
        &agent_scope,
        recorded_at_epoch_ms,
    )
    .await?;
    continuity_profile_log(
        "record_handoff.resolve_session_id",
        session_id_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    if handoff_semantic_replay_matches_previous_restore(
        previous_restore.as_ref(),
        local_path,
        headline,
        &next_step,
        details,
        recorded_at_epoch_ms,
        resolve_current_goal,
        resolved_headlines,
        resolved_task_ids,
    ) && let Some((source_event_id, source_snapshot_id)) =
        semantic_handoff_replay_previous_binding(previous_restore.as_ref(), local_path)
    {
        let lease_expires_at_epoch_ms =
            recorded_at_epoch_ms.saturating_add(EXECCTL_LEASE_TTL_MS) as i64;
        let lease_started = Instant::now();
        postgres::upsert_execctl_task_lease(
            db,
            &postgres::ExecCtlTaskLeaseInsert {
                project_id: project.project_id,
                namespace_id: namespace.namespace_id,
                agent_scope: &agent_scope,
                owner_session_id: Some(session_id.as_str()),
                owner_thread_id: thread_id.as_deref(),
                source_snapshot_id,
                source_event_id: source_event_id.as_str(),
                source_kind: "continuity_handoff",
                lease_state: "active",
                headline,
                next_step: &next_step,
                local_path: Some(local_path),
                acquired_at_epoch_ms: recorded_at_epoch_ms as i64,
                heartbeat_at_epoch_ms: recorded_at_epoch_ms as i64,
                expires_at_epoch_ms: lease_expires_at_epoch_ms,
            },
        )
        .await?;
        continuity_profile_log(
            "record_handoff.semantic_replay_upsert_lease",
            lease_started.elapsed().as_millis(),
            &format!("project={} namespace={}", project.code, namespace.code),
        );
        if refresh_restore_snapshot_after_write {
            let refresh_started = Instant::now();
            if let (Some(previous_restore_value), Some(restore_node), Some(source_snapshot_id)) = (
                previous_restore.as_ref(),
                previous_restore
                    .as_ref()
                    .and_then(|value| value.get("working_state_restore")),
                source_snapshot_id,
            ) {
                let authoritative_event = semantic_handoff_replay_authoritative_event(
                    restore_node,
                    source_event_id.as_str(),
                    local_path,
                    recorded_at_epoch_ms,
                );
                let _ = force_refresh_restore_snapshot_from_previous_handoff(
                    db,
                    project,
                    namespace,
                    previous_restore_value,
                    &authoritative_event,
                    Some(source_snapshot_id),
                    None,
                )
                .await?;
            } else {
                let _ = force_refresh_restore_snapshot(db, project, namespace).await?;
            }
            continuity_profile_log(
                "record_handoff.semantic_replay_refresh_restore_snapshot",
                refresh_started.elapsed().as_millis(),
                &format!("project={} namespace={}", project.code, namespace.code),
            );
        }
        continuity_profile_log(
            "record_handoff.total",
            total_started.elapsed().as_millis(),
            &format!(
                "project={} namespace={} semantic_replay_noop=true",
                project.code, namespace.code
            ),
        );
        return Ok(source_event_id);
    }
    let event_id = Uuid::new_v4().to_string();
    let active_files = extract_paths_from_text(details);
    let recent_paths = active_files.clone();
    let summary = summarize_details(details, headline, &next_step);
    let open_questions = derive_open_questions(details);
    let materialized_notes = extract_materialized_notes(details);
    let payload = json!({
        "working_state_event": {
            "event_id": event_id,
            "project": project_json(project),
            "namespace": namespace_json(namespace),
            "recorded_at_epoch_ms": recorded_at_epoch_ms,
            "event_kind": "continuity_handoff",
            "session_id": session_id,
            "agent_scope": agent_scope,
            "thread_id": thread_id,
            "source_kind": "continuity_handoff",
            "headline": headline,
            "next_step_hint": next_step,
            "summary": summary,
            "active_files": active_files,
            "recent_paths": recent_paths,
            "visible_projects": vec![project.code.clone()],
            "query": Value::Null,
            "query_type": Value::Null,
            "target_kind": "handoff",
            "current_hypothesis": extract_first_question(details),
            "rejected_hypotheses": Vec::<String>::new(),
            "open_questions": open_questions,
            "materialized_notes": materialized_notes,
            "required_task_set": extract_required_task_set(details),
            "pending_return_queue": pending_return_queue,
            "client_budget_target_percent": client_budget_target_percent,
            "resolve_current_goal": resolve_current_goal,
            "promote_active_workline": effective_promote_active_workline,
            "promotion_contract": handoff_promotion_contract(details),
            "user_redirect_provenance": user_redirect_provenance_from_env(),
            "operator_redirect_provenance": operator_redirect_provenance_from_env(),
            "resolved_pending_return_headlines": resolved_headlines,
            "resolved_pending_return_task_ids": resolved_task_ids,
            "last_command": "continuity handoff".to_string(),
            "last_results_summary": format!("Зафиксирован handoff для {} :: {}", project.code, namespace.code),
            "local_path": local_path,
        }
    });
    let insert_snapshot_started = Instant::now();
    let snapshot_id =
        postgres::insert_observability_snapshot(db, WORKING_STATE_EVENT_KIND, &payload).await?;
    continuity_profile_log(
        "record_handoff.insert_working_state_event",
        insert_snapshot_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let ledger_started = Instant::now();
    postgres::insert_execctl_task_ledger_entry(
        db,
        &postgres::ExecCtlTaskLedgerEntryInsert {
            project_id: project.project_id,
            namespace_id: namespace.namespace_id,
            agent_scope: &agent_scope,
            session_id: Some(session_id.as_str()),
            thread_id: thread_id.as_deref(),
            source_snapshot_id: Some(snapshot_id),
            source_event_id: event_id.as_str(),
            event_kind: "continuity_handoff",
            source_kind: "continuity_handoff",
            headline,
            next_step: &next_step,
            summary: summary.as_str(),
            active_files: &payload["working_state_event"]["active_files"],
            open_questions: &payload["working_state_event"]["open_questions"],
            materialized_notes: &payload["working_state_event"]["materialized_notes"],
            pending_return_queue: &payload["working_state_event"]["pending_return_queue"],
            local_path: Some(local_path),
            recorded_at_epoch_ms: recorded_at_epoch_ms as i64,
        },
    )
    .await?;
    continuity_profile_log(
        "record_handoff.insert_ledger",
        ledger_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    if let Err(error) = mirror_handoff_into_commitment_graph(
        db,
        project,
        namespace,
        event_id.as_str(),
        snapshot_id,
        &agent_scope,
        session_id.as_str(),
        thread_id.as_deref(),
        headline,
        &next_step,
        summary.as_str(),
        local_path,
        &payload["working_state_event"]["pending_return_queue"],
        recorded_at_epoch_ms as i64,
    )
    .await
    {
        tracing::warn!(
            ?error,
            project = %project.code,
            namespace = %namespace.code,
            source_event_id = %event_id,
            "failed to mirror continuity handoff into commitment graph"
        );
    }
    let lease_expires_at_epoch_ms =
        recorded_at_epoch_ms.saturating_add(EXECCTL_LEASE_TTL_MS) as i64;
    let lease_started = Instant::now();
    postgres::upsert_execctl_task_lease(
        db,
        &postgres::ExecCtlTaskLeaseInsert {
            project_id: project.project_id,
            namespace_id: namespace.namespace_id,
            agent_scope: &agent_scope,
            owner_session_id: Some(session_id.as_str()),
            owner_thread_id: thread_id.as_deref(),
            source_snapshot_id: Some(snapshot_id),
            source_event_id: event_id.as_str(),
            source_kind: "continuity_handoff",
            lease_state: "active",
            headline,
            next_step: &next_step,
            local_path: Some(local_path),
            acquired_at_epoch_ms: recorded_at_epoch_ms as i64,
            heartbeat_at_epoch_ms: recorded_at_epoch_ms as i64,
            expires_at_epoch_ms: lease_expires_at_epoch_ms,
        },
    )
    .await?;
    continuity_profile_log(
        "record_handoff.upsert_lease",
        lease_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    if refresh_restore_snapshot_after_write {
        let refresh_started = Instant::now();
        let _ = if let Some(previous_restore) = previous_restore.as_ref() {
            force_refresh_restore_snapshot_from_previous_handoff(
                db,
                project,
                namespace,
                previous_restore,
                &payload["working_state_event"],
                Some(snapshot_id),
                None,
            )
            .await?
        } else {
            force_refresh_restore_snapshot(db, project, namespace).await?
        };
        continuity_profile_log(
            "record_handoff.refresh_restore_snapshot",
            refresh_started.elapsed().as_millis(),
            &format!("project={} namespace={}", project.code, namespace.code),
        );
    }
    continuity_profile_log(
        "record_handoff.total",
        total_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    Ok(event_id)
}

pub async fn record_client_budget_target_event(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    target_percent: u64,
) -> Result<WorkingStateWriteStatus> {
    record_client_budget_target_event_with_thread_hint(db, project, namespace, target_percent, None)
        .await
}

pub async fn record_client_budget_target_event_with_thread_hint(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    target_percent: u64,
    thread_id_hint: Option<&str>,
) -> Result<WorkingStateWriteStatus> {
    let total_started = Instant::now();
    let target_percent =
        normalize_client_budget_target_percent(target_percent).ok_or_else(|| {
            anyhow::anyhow!(
                "client budget target must be one of 0, 10, 20, 30, 40, 50, 60, 70, 80, 90"
            )
        })?;
    let previous_restore_started = Instant::now();
    let previous_restore =
        load_recent_restore_bundle_without_live_guard(db, project, namespace).await?;
    continuity_profile_log(
        "client_budget_target.previous_restore",
        previous_restore_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} target={target_percent}",
            project.code, namespace.code
        ),
    );
    let current_goal = previous_restore
        .as_ref()
        .and_then(|value| value["working_state_restore"]["current_goal"].as_str())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("Продолжить активную рабочую линию");
    let next_step = previous_restore
        .as_ref()
        .and_then(|value| value["working_state_restore"]["next_step"].as_str())
        .filter(|value| !value.trim().is_empty())
        .map(normalize_next_step_hint)
        .unwrap_or_else(|| "Продолжить работу с новым target для клиентской экономии.".to_string());
    let recorded_at_epoch_ms = now_epoch_ms()?;
    let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
    let thread_id =
        resolve_thread_id_for_project_repo_root_checked(&project.repo_root, thread_id_hint)?;
    let session_id_started = Instant::now();
    let session_id = resolve_session_id(
        db,
        &project.code,
        &namespace.code,
        &agent_scope,
        recorded_at_epoch_ms,
    )
    .await?;
    continuity_profile_log(
        "client_budget_target.resolve_session_id",
        session_id_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} target={target_percent}",
            project.code, namespace.code
        ),
    );
    let event_id = Uuid::new_v4().to_string();
    let summary = format!("Client budget target set to {target_percent}%.");
    let payload = json!({
        "working_state_event": {
            "event_id": event_id,
            "project": project_json(project),
            "namespace": namespace_json(namespace),
            "recorded_at_epoch_ms": recorded_at_epoch_ms,
            "event_kind": "client_budget_target_update",
            "session_id": session_id,
            "agent_scope": agent_scope,
            "thread_id": thread_id,
            "source_kind": "client_budget_target_update",
            "headline": current_goal,
            "next_step_hint": next_step,
            "summary": summary,
            "active_files": Vec::<String>::new(),
            "recent_paths": Vec::<String>::new(),
            "visible_projects": vec![project.code.clone()],
            "query": Value::Null,
            "query_type": Value::Null,
            "target_kind": "client_budget_target",
            "current_hypothesis": Value::Null,
            "rejected_hypotheses": Vec::<String>::new(),
            "open_questions": Vec::<String>::new(),
            "materialized_notes": vec![format!("Client budget target = {target_percent}%")],
            "pending_return_queue": Value::Null,
            "client_budget_target_percent": target_percent,
            "resolve_current_goal": false,
            "resolved_pending_return_headlines": Vec::<String>::new(),
            "last_command": "continuity client-budget-target".to_string(),
            "last_results_summary": summary,
            "local_path": "Amai client budget target".to_string(),
        }
    });
    let insert_snapshot_started = Instant::now();
    let _ = postgres::insert_observability_snapshot(db, WORKING_STATE_EVENT_KIND, &payload).await?;
    continuity_profile_log(
        "client_budget_target.insert_working_state_event",
        insert_snapshot_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} target={target_percent}",
            project.code, namespace.code
        ),
    );
    let refresh_started = Instant::now();
    let write_status = refresh_restore_snapshot_after_primary_write(
        db,
        project,
        namespace,
        "client_budget_target.refresh_restore_snapshot",
    )
    .await;
    continuity_profile_log(
        "client_budget_target.refresh_restore_snapshot",
        refresh_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} target={target_percent}",
            project.code, namespace.code
        ),
    );
    continuity_profile_log(
        "client_budget_target.total",
        total_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} target={target_percent}",
            project.code, namespace.code
        ),
    );
    Ok(write_status)
}

pub async fn record_host_current_thread_control_feedback_with_thread_hint(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    feedback_kind: &str,
    command_id_hint: Option<&str>,
    thread_id_hint: Option<&str>,
) -> Result<WorkingStateWriteStatus> {
    let feedback_kind = normalize_host_current_thread_control_feedback_kind(feedback_kind)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "host current-thread control feedback must be one of requested, opened, failed"
            )
        })?;
    let previous_restore =
        load_recent_restore_bundle_without_live_guard(db, project, namespace).await?;
    let current_goal = previous_restore
        .as_ref()
        .and_then(|value| value["working_state_restore"]["current_goal"].as_str())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("Продолжить активную рабочую линию");
    let next_step = previous_restore
        .as_ref()
        .and_then(|value| value["working_state_restore"]["next_step"].as_str())
        .filter(|value| !value.trim().is_empty())
        .map(normalize_next_step_hint)
        .unwrap_or_else(|| {
            "Продолжить работу по same-thread control для клиентской экономии.".to_string()
        });
    let client_budget_target_percent = previous_restore.as_ref().and_then(|value| {
        value["working_state_restore"]["client_budget_target_percent"]
            .as_u64()
            .and_then(normalize_client_budget_target_percent)
    });
    let command_id = command_id_hint
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| normalize_host_current_thread_control_command_id(Some(value)))
        .unwrap_or(HOST_CURRENT_THREAD_CONTROL_COMMAND_ID);
    let recorded_at_epoch_ms = now_epoch_ms()?;
    let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
    let thread_id =
        resolve_thread_id_for_project_repo_root_checked(&project.repo_root, thread_id_hint)?;
    let session_id = resolve_session_id(
        db,
        &project.code,
        &namespace.code,
        &agent_scope,
        recorded_at_epoch_ms,
    )
    .await?;
    let event_id = Uuid::new_v4().to_string();
    let summary = host_current_thread_control_feedback_summary(feedback_kind, Some(command_id));
    let feedback_snapshot =
        build_host_current_thread_control_feedback_snapshot_for_thread(thread_id.as_deref());
    let payload = json!({
        "working_state_event": {
            "event_id": event_id,
            "project": project_json(project),
            "namespace": namespace_json(namespace),
            "recorded_at_epoch_ms": recorded_at_epoch_ms,
            "event_kind": HOST_CURRENT_THREAD_CONTROL_FEEDBACK_SOURCE_KIND,
            "session_id": session_id,
            "agent_scope": agent_scope,
            "thread_id": thread_id,
            "source_kind": HOST_CURRENT_THREAD_CONTROL_FEEDBACK_SOURCE_KIND,
            "headline": current_goal,
            "next_step_hint": next_step,
            "summary": summary,
            "active_files": Vec::<String>::new(),
            "recent_paths": Vec::<String>::new(),
            "visible_projects": vec![project.code.clone()],
            "query": Value::Null,
            "query_type": Value::Null,
            "target_kind": "host_current_thread_control",
            "current_hypothesis": Value::Null,
            "rejected_hypotheses": Vec::<String>::new(),
            "open_questions": Vec::<String>::new(),
            "materialized_notes": vec![
                format!("Host current-thread control feedback = {feedback_kind}"),
                format!("Host current-thread control command = {command_id}")
            ],
            "pending_return_queue": Value::Null,
            "client_budget_target_percent": client_budget_target_percent,
            "resolve_current_goal": false,
            "resolved_pending_return_headlines": Vec::<String>::new(),
            "last_command": "dashboard client-budget-host-control-feedback".to_string(),
            "last_results_summary": summary,
            "local_path": "Amai host current-thread control feedback".to_string(),
            "host_current_thread_control_feedback": {
                "feedback_version": "host-current-thread-control-feedback-v2",
                "feedback_kind": feedback_kind,
                "command_id": command_id,
                "control_kind": host_current_thread_control_kind_for_command_id(command_id),
                "feedback_snapshot": feedback_snapshot,
            }
        }
    });
    let _ = postgres::insert_observability_snapshot(db, WORKING_STATE_EVENT_KIND, &payload).await?;
    Ok(refresh_restore_snapshot_after_primary_write(
        db,
        project,
        namespace,
        "host_current_thread_control_feedback.refresh_restore_snapshot",
    )
    .await)
}

pub async fn record_context_pack_event(
    db: &Client,
    payload: &Value,
    token_source_kind: &str,
) -> Result<WorkingStateWriteStatus> {
    let node = payload
        .as_object()
        .context("context pack payload must be a JSON object")?;
    let project_code = node["project"]["code"].as_str().unwrap_or_default();
    let namespace_code = node["namespace"]["code"].as_str().unwrap_or_default();
    if project_code.is_empty() || namespace_code.is_empty() {
        return Ok(WorkingStateWriteStatus::refreshed());
    }
    let project = ProjectSummary {
        code: project_code.to_string(),
        display_name: node["project"]["display_name"]
            .as_str()
            .unwrap_or(project_code)
            .to_string(),
        repo_root: node["project"]["repo_root"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    };
    let namespace = NamespaceSummary {
        code: namespace_code.to_string(),
        display_name: node["namespace"]["display_name"]
            .as_str()
            .unwrap_or(namespace_code)
            .to_string(),
    };
    let query = node["query"].as_str().unwrap_or_default().to_string();
    let query_type = token_budget::derive_query_type(&query).to_string();
    let active_files = extract_active_files_from_context_pack(payload);
    let visible_projects = extract_visible_projects(node.get("visible_projects"));
    let exact_documents = node["retrieval"]["exact_documents"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    let symbol_hits = node["retrieval"]["symbol_hits"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    let lexical_chunks = node["retrieval"]["lexical_chunks"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    let semantic_chunks = node["retrieval"]["semantic_chunks"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    let target_kind = if exact_documents > 0 {
        "document"
    } else if symbol_hits > 0 {
        "symbol"
    } else if lexical_chunks > 0 || semantic_chunks > 0 {
        "file"
    } else {
        "unknown"
    };
    let recorded_at_epoch_ms = now_epoch_ms()?;
    let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
    let env_thread_id = crate::thread_binding::current_thread_id_result()?;
    let thread_id = if let Some(thread_id) = env_thread_id {
        Some(thread_id)
    } else if project.repo_root.trim().is_empty() {
        None
    } else {
        token_budget::preferred_dashboard_thread_binding_hint(db, Path::new(&project.repo_root))
            .await?
    };
    let turn_id = thread_id
        .as_deref()
        .and_then(|thread_id| {
            codex_threads::latest_rollout_client_meter_observation_for_thread(thread_id)
                .ok()
                .flatten()
        })
        .map(|observation| observation.turn_id)
        .filter(|value| !value.trim().is_empty());
    let session_id = resolve_session_id(
        db,
        &project.code,
        &namespace.code,
        &agent_scope,
        recorded_at_epoch_ms,
    )
    .await?;
    let memory_cards = payload["retrieval"]["memory_cards"]
        .as_array()
        .map_or(0, Vec::len);
    let query_summary = format!(
        "Найдено: документов {}, символов {}, lexical chunks {}, semantic chunks {}, memory cards {}.",
        exact_documents, symbol_hits, lexical_chunks, semantic_chunks, memory_cards
    );
    let traffic_class = token_budget::derive_traffic_class(token_source_kind);
    let payload = json!({
        "working_state_event": {
            "event_id": Uuid::new_v4().to_string(),
            "project": project,
            "namespace": namespace,
            "recorded_at_epoch_ms": recorded_at_epoch_ms,
            "event_kind": "retrieval_context_pack",
            "session_id": session_id,
            "agent_scope": agent_scope,
            "thread_id": thread_id,
            "turn_id": turn_id,
            "source_kind": "context_pack",
            "token_source_kind": token_source_kind,
            "traffic_class": traffic_class,
            "headline": format!("Рабочий запрос: {}", query),
            "next_step_hint": derive_retrieval_next_step(&active_files, target_kind),
            "summary": format!("{} {}", query, query_summary),
            "active_files": active_files,
            "recent_paths": extract_active_files_from_context_pack(payload),
            "visible_projects": visible_projects,
            "query": query,
            "query_type": query_type,
            "target_kind": target_kind,
            "current_hypothesis": derive_retrieval_hypothesis(payload),
            "rejected_hypotheses": Vec::<String>::new(),
            "open_questions": derive_open_questions(
                node["query"].as_str().unwrap_or_default()
            ),
            "last_command": format!(
                "context pack --project {} --namespace {} --query {}",
                project.code,
                namespace.code,
                node["query"].as_str().unwrap_or_default()
            ),
            "last_results_summary": query_summary,
            "context_pack_id": node["context_pack_id"].as_str().unwrap_or_default(),
            "retrieval_mode": node["effective_retrieval_mode"].as_str().unwrap_or_default(),
            "latency_ms": node["retrieval_runtime"]["total_ms"].clone(),
            "decision_trace": node.get("decision_trace").cloned().unwrap_or(Value::Null),
            "workspace_graph": node.get("workspace_graph").cloned().unwrap_or(Value::Null),
        }
    });
    let persisted_project = postgres::get_project_by_code(db, &project.code).await?;
    let project_record = ProjectRecord {
        project_id: persisted_project.project_id,
        code: project.code,
        display_name: project.display_name,
        repo_root: project.repo_root.clone(),
        visibility_scope: persisted_project.visibility_scope,
        updated_at: String::new(),
    };
    let persisted_namespace =
        postgres::get_namespace_by_code(db, project_record.project_id, &namespace.code).await?;
    let namespace_record = NamespaceRecord {
        namespace_id: persisted_namespace.namespace_id,
        code: namespace.code,
        display_name: namespace.display_name,
        retrieval_mode: persisted_namespace.retrieval_mode,
    };
    let previous_restore =
        load_recent_restore_bundle_without_live_guard(db, &project_record, &namespace_record)
            .await?;
    let active_lease = postgres::get_execctl_task_lease(
        db,
        project_record.project_id,
        namespace_record.namespace_id,
        &agent_scope,
        recorded_at_epoch_ms as i64,
    )
    .await?;
    postgres::insert_observability_snapshot(db, WORKING_STATE_EVENT_KIND, &payload).await?;
    if traffic_class == "live"
        && !project.repo_root.is_empty()
        && let Ok(recorded_at_epoch_ms) = i64::try_from(recorded_at_epoch_ms)
    {
        let _ = token_budget::bump_dashboard_live_turn_retrieval_invalidation(
            Path::new(&project.repo_root),
            recorded_at_epoch_ms,
        );
    }
    Ok(refresh_restore_snapshot_after_context_pack_write(
        db,
        &project_record,
        &namespace_record,
        previous_restore.as_ref(),
        active_lease.as_ref(),
        &payload["working_state_event"],
    )
    .await)
}

async fn build_restore_bundle_without_live_guard(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
) -> Result<Option<Value>> {
    let total_started = Instant::now();
    let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
    let step_started = Instant::now();
    let events = load_selected_working_state_events(db, project, namespace).await?;
    continuity_profile_log(
        "build_restore_bundle_without_live_guard.load_selected_events",
        step_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} events={}",
            project.code,
            namespace.code,
            events.len()
        ),
    );
    if events.is_empty() {
        continuity_profile_log(
            "build_restore_bundle_without_live_guard.total",
            total_started.elapsed().as_millis(),
            &format!(
                "project={} namespace={} no_events=true",
                project.code, namespace.code
            ),
        );
        return Ok(None);
    }
    let step_started = Instant::now();
    let mut bundle =
        compose_restore_bundle(&project_json(project), &namespace_json(namespace), &events);
    continuity_profile_log(
        "build_restore_bundle_without_live_guard.compose_restore_bundle",
        step_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let step_started = Instant::now();
    let durable_entries = postgres::list_execctl_task_ledger_entries(
        db,
        project.project_id,
        namespace.namespace_id,
        &agent_scope,
        Some(MAX_EXECCTL_LEDGER_ENTRIES),
    )
    .await?;
    continuity_profile_log(
        "build_restore_bundle_without_live_guard.list_execctl_task_ledger_entries",
        step_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} entries={}",
            project.code,
            namespace.code,
            durable_entries.len()
        ),
    );
    let step_started = Instant::now();
    overlay_durable_project_task_ledger(
        &mut bundle,
        &project_json(project),
        &namespace_json(namespace),
        &durable_entries,
    );
    continuity_profile_log(
        "build_restore_bundle_without_live_guard.overlay_durable_project_task_ledger",
        step_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let step_started = Instant::now();
    let active_lease = postgres::get_execctl_task_lease(
        db,
        project.project_id,
        namespace.namespace_id,
        &agent_scope,
        now_epoch_ms()? as i64,
    )
    .await?;
    continuity_profile_log(
        "build_restore_bundle_without_live_guard.get_execctl_task_lease",
        step_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} has_lease={}",
            project.code,
            namespace.code,
            active_lease.is_some()
        ),
    );
    let step_started = Instant::now();
    overlay_execctl_active_lease(&mut bundle, active_lease.as_ref());
    continuity_profile_log(
        "build_restore_bundle_without_live_guard.overlay_execctl_active_lease",
        step_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let step_started = Instant::now();
    overlay_task_graph_restore_projection(db, &mut bundle, project, namespace).await?;
    continuity_profile_log(
        "build_restore_bundle_without_live_guard.overlay_task_graph_restore_projection",
        step_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let step_started = Instant::now();
    overlay_restore_execution_card(db, project, namespace, &mut bundle).await?;
    continuity_profile_log(
        "build_restore_bundle_without_live_guard.overlay_restore_execution_card",
        step_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let step_started = Instant::now();
    overlay_workspace_restore_pack(&mut bundle);
    continuity_profile_log(
        "build_restore_bundle_without_live_guard.overlay_workspace_restore_pack",
        step_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    continuity_profile_log(
        "build_restore_bundle_without_live_guard.total",
        total_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    Ok(Some(bundle))
}

#[derive(Debug, Clone)]
struct RestoreExecutionCardBinding {
    thread_id: Option<String>,
    runtime: Option<String>,
    model: Option<String>,
    tool: Option<String>,
    model_provider: Option<String>,
    binding_source: String,
}

fn normalize_lower_token(token: &str) -> Option<String> {
    let trimmed = token.trim().to_lowercase();
    let normalized = trimmed
        .chars()
        .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
        .collect::<String>();
    let compact = normalized.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.len() < 3 {
        return None;
    }
    match compact.as_str() {
        "the" | "and" | "for" | "with" | "that" | "this" | "from" | "into" | "или" | "для"
        | "как" | "что" | "при" | "это" | "если" | "его" | "без" => None,
        _ => Some(compact),
    }
}

fn collect_restore_relevance_terms(node: &Value) -> BTreeSet<String> {
    let mut terms = BTreeSet::new();
    for text in [
        node["current_goal"].as_str(),
        node["next_step"].as_str(),
        node["current_focus"].as_str(),
        node["source_summary"].as_str(),
    ]
    .into_iter()
    .flatten()
    {
        for token in text.split_whitespace() {
            if let Some(term) = normalize_lower_token(token) {
                terms.insert(term);
            }
        }
    }
    for query in node["recent_queries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        for token in query.split_whitespace() {
            if let Some(term) = normalize_lower_token(token) {
                terms.insert(term);
            }
        }
    }
    terms
}

fn score_restore_execution_card_relevance(card: &Value, terms: &BTreeSet<String>) -> i32 {
    if terms.is_empty() {
        return 0;
    }
    let mut haystacks = Vec::new();
    for text in [
        card["skill_title"].as_str(),
        card["skill_goal"].as_str(),
        card["skill_expected_outcome"].as_str(),
    ]
    .into_iter()
    .flatten()
    {
        haystacks.push(text.to_lowercase());
    }
    for key in [
        "skill_trigger_conditions",
        "skill_execution_steps",
        "skill_preconditions",
        "skill_stop_conditions",
        "skill_forbidden_when",
        "skill_context_constraints",
    ] {
        for value in card[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            haystacks.push(value.to_lowercase());
        }
    }

    let mut score = 0;
    for term in terms {
        for haystack in &haystacks {
            if haystack.contains(term) {
                score += if haystack
                    == &card["skill_title"]
                        .as_str()
                        .unwrap_or_default()
                        .to_lowercase()
                {
                    4
                } else {
                    2
                };
                break;
            }
        }
    }
    score
}

fn compact_restore_execution_card(
    card: &Value,
    relevance_score: i32,
    binding: &RestoreExecutionCardBinding,
) -> Value {
    json!({
        "skill_card_id": card["skill_card_id"].clone(),
        "skill_id": card["skill_id"].clone(),
        "skill_version": card["skill_version"].clone(),
        "skill_title": card["skill_title"].clone(),
        "skill_goal": card["skill_goal"].clone(),
        "skill_trigger_conditions": card["skill_trigger_conditions"].clone(),
        "skill_preconditions": card["skill_preconditions"].clone(),
        "skill_execution_steps": card["skill_execution_steps"].clone(),
        "skill_stop_conditions": card["skill_stop_conditions"].clone(),
        "skill_forbidden_when": card["skill_forbidden_when"].clone(),
        "skill_expected_outcome": card["skill_expected_outcome"].clone(),
        "skill_trust_state": card["skill_trust_state"].clone(),
        "skill_verification_state": card["skill_verification_state"].clone(),
        "skill_candidate_class": card["skill_candidate_class"].clone(),
        "skill_scope_type": card["skill_scope_type"].clone(),
        "skill_owner_scope": card["skill_owner_scope"].clone(),
        "skill_context_constraints": card["skill_context_constraints"].clone(),
        "skill_runtime_constraints": card["skill_runtime_constraints"].clone(),
        "skill_model_constraints": card["skill_model_constraints"].clone(),
        "skill_tool_constraints": card["skill_tool_constraints"].clone(),
        "skill_utility_score": card["skill_utility_score"].clone(),
        "skill_success_count": card["skill_success_count"].clone(),
        "skill_failure_count": card["skill_failure_count"].clone(),
        "skill_reuse_count": card["skill_reuse_count"].clone(),
        "skill_patch_parent_id": card["skill_patch_parent_id"].clone(),
        "skill_merge_group_id": card["skill_merge_group_id"].clone(),
        "restore_relevance_score": relevance_score,
        "binding": {
            "thread_id": binding.thread_id,
            "runtime": binding.runtime,
            "model": binding.model,
            "tool": binding.tool,
            "model_provider": binding.model_provider,
            "binding_source": binding.binding_source,
        }
    })
}

fn summarize_restore_execution_card(card: &Value) -> Option<String> {
    let title = card["skill_title"]
        .as_str()
        .filter(|value| !value.is_empty())?;
    let trust = card["skill_trust_state"].as_str().unwrap_or("candidate");
    let first_step = card["skill_execution_steps"]
        .as_array()
        .and_then(|items| items.first())
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or("без шага");
    Some(format!("{title} [{trust}] -> {first_step}"))
}

fn resolve_restore_execution_card_binding(
    project: &ProjectRecord,
    node: &Value,
) -> RestoreExecutionCardBinding {
    let explicit_runtime = env::var("AMAI_RESTORE_EXECUTION_CARD_RUNTIME")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let explicit_model = env::var("AMAI_RESTORE_EXECUTION_CARD_MODEL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let explicit_tool = env::var("AMAI_RESTORE_EXECUTION_CARD_TOOL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let explicit_thread_id = node["thread_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let (thread_id, thread_binding_conflict) = if explicit_thread_id.is_some() {
        (explicit_thread_id, false)
    } else {
        match resolve_thread_id_for_project_repo_root_checked(&project.repo_root, None) {
            Ok(thread_id) => (thread_id, false),
            Err(_) => (None, true),
        }
    };

    let recent_thread = if thread_binding_conflict {
        None
    } else {
        codex_threads::recent_client_thread_records(RESTORE_EXECUTION_CARD_THREAD_WINDOW_SECONDS)
            .ok()
            .and_then(|items| {
                items.into_iter().find(|item| {
                    thread_id.as_deref() == Some(item.thread_id.as_str())
                        || (!project.repo_root.trim().is_empty() && item.cwd == project.repo_root)
                })
            })
    };

    let model =
        explicit_model.or_else(|| recent_thread.as_ref().and_then(|item| item.model.clone()));
    let model_provider = recent_thread
        .as_ref()
        .and_then(|item| item.model_provider.clone());
    let runtime = explicit_runtime.or_else(|| model.as_ref().map(|_| "codex".to_string()));
    let tool = explicit_tool.or_else(|| runtime.as_ref().map(|_| "exec_command".to_string()));
    let binding_source = if env::var("AMAI_RESTORE_EXECUTION_CARD_MODEL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .is_some()
    {
        "env_override".to_string()
    } else if recent_thread.is_some() {
        "recent_client_thread".to_string()
    } else if runtime.is_some() || tool.is_some() {
        "runtime_default_without_model".to_string()
    } else {
        "unbound".to_string()
    };

    RestoreExecutionCardBinding {
        thread_id,
        runtime,
        model,
        tool,
        model_provider,
        binding_source,
    }
}

async fn overlay_restore_execution_card(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    bundle: &mut Value,
) -> Result<()> {
    let total_started = Instant::now();
    let Some(node) = bundle
        .get_mut("working_state_restore")
        .and_then(Value::as_object_mut)
    else {
        return Ok(());
    };
    let node_snapshot = Value::Object(node.clone());
    let step_started = Instant::now();
    let binding = resolve_restore_execution_card_binding(project, &node_snapshot);
    continuity_profile_log(
        "overlay_restore_execution_card.resolve_binding",
        step_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let Some(model) = binding.model.as_deref() else {
        node.insert("skill_execution_card".to_string(), Value::Null);
        node.insert("skill_execution_card_summary".to_string(), Value::Null);
        node.insert(
            "skill_execution_card_binding".to_string(),
            json!({
                "thread_id": binding.thread_id,
                "runtime": binding.runtime,
                "model": binding.model,
                "tool": binding.tool,
                "model_provider": binding.model_provider,
                "binding_source": binding.binding_source,
                "binding_ready": false,
            }),
        );
        continuity_profile_log(
            "overlay_restore_execution_card.total",
            total_started.elapsed().as_millis(),
            &format!(
                "project={} namespace={} binding_ready=false",
                project.code, namespace.code
            ),
        );
        return Ok(());
    };

    let step_started = Instant::now();
    let cards = postgres::build_skill_execution_cards(
        db,
        &project.code,
        &namespace.code,
        None,
        binding.runtime.as_deref(),
        Some(model),
        binding.tool.as_deref(),
        true,
        false,
        false,
        None,
        None,
    )
    .await?;
    continuity_profile_log(
        "overlay_restore_execution_card.build_skill_execution_cards",
        step_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} cards={}",
            project.code,
            namespace.code,
            cards.as_array().map(|items| items.len()).unwrap_or(0)
        ),
    );
    let step_started = Instant::now();
    let terms = collect_restore_relevance_terms(&node_snapshot);
    let selected = cards
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|card| {
            let score = score_restore_execution_card_relevance(card, &terms);
            (score > 0).then_some((score, card))
        })
        .max_by(|(left_score, left_card), (right_score, right_card)| {
            left_score.cmp(right_score).then_with(|| {
                left_card["skill_utility_score"]
                    .as_f64()
                    .partial_cmp(&right_card["skill_utility_score"].as_f64())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        });
    continuity_profile_log(
        "overlay_restore_execution_card.select_card",
        step_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} terms={}",
            project.code,
            namespace.code,
            terms.len()
        ),
    );

    if let Some((score, card)) = selected {
        let compact = compact_restore_execution_card(card, score, &binding);
        let summary = summarize_restore_execution_card(&compact);
        node.insert("skill_execution_card".to_string(), compact);
        node.insert(
            "skill_execution_card_summary".to_string(),
            summary.map(Value::String).unwrap_or(Value::Null),
        );
    } else {
        node.insert("skill_execution_card".to_string(), Value::Null);
        node.insert("skill_execution_card_summary".to_string(), Value::Null);
    }
    node.insert(
        "skill_execution_card_binding".to_string(),
        json!({
            "thread_id": binding.thread_id,
            "runtime": binding.runtime,
            "model": binding.model,
            "tool": binding.tool,
            "model_provider": binding.model_provider,
            "binding_source": binding.binding_source,
            "binding_ready": true,
        }),
    );
    continuity_profile_log(
        "overlay_restore_execution_card.total",
        total_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} binding_ready=true selected={}",
            project.code,
            namespace.code,
            selected.is_some()
        ),
    );
    Ok(())
}

pub async fn load_recent_restore_bundle_without_live_guard(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
) -> Result<Option<Value>> {
    let latest_snapshot = postgres::list_observability_snapshots_by_kind_for_scope_index_only(
        db,
        WORKING_STATE_RESTORE_KIND,
        &project.code,
        &namespace.code,
        Some(1),
    )
    .await?;
    if let Some(snapshot) = latest_snapshot.first() {
        let captured_at_epoch_ms =
            snapshot_payload_captured_at_epoch_ms(snapshot, "working_state_restore");
        if now_epoch_ms()?.saturating_sub(captured_at_epoch_ms)
            <= WORKING_STATE_RESTORE_REFRESH_MIN_INTERVAL_MS
        {
            let events = load_selected_working_state_events(db, project, namespace).await?;
            if !events.is_empty()
                && restore_snapshot_matches_latest_relevant_events(&snapshot.payload, &events)
            {
                let mut bundle = snapshot.payload.clone();
                ensure_runtime_workspace_restore_pack(&mut bundle);
                let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
                let active_lease = postgres::get_execctl_task_lease(
                    db,
                    project.project_id,
                    namespace.namespace_id,
                    &agent_scope,
                    now_epoch_ms()? as i64,
                )
                .await?;
                overlay_execctl_active_lease(&mut bundle, active_lease.as_ref());
                overlay_task_graph_restore_projection(db, &mut bundle, project, namespace).await?;
                overlay_restore_execution_card(db, project, namespace, &mut bundle).await?;
                overlay_workspace_restore_pack(&mut bundle);
                return Ok(Some(bundle));
            }
        }
    }
    build_restore_bundle_without_live_guard(db, project, namespace).await
}

pub async fn build_restore_bundle_with_options(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    skip_live_client_budget_guard: bool,
) -> Result<Option<Value>> {
    let total_started = Instant::now();
    let Some(mut bundle) = build_restore_bundle_without_live_guard(db, project, namespace).await?
    else {
        continuity_profile_log(
            "build_restore_bundle.total",
            total_started.elapsed().as_millis(),
            &format!(
                "project={} namespace={} no_bundle=true",
                project.code, namespace.code
            ),
        );
        return Ok(None);
    };
    if skip_live_client_budget_guard {
        continuity_profile_log(
            "build_restore_bundle.skip_live_current_session_budget_guard",
            0,
            &format!("project={} namespace={}", project.code, namespace.code),
        );
        continuity_profile_log(
            "build_restore_bundle.total",
            total_started.elapsed().as_millis(),
            &format!(
                "project={} namespace={} skipped_live_client_budget_guard=true",
                project.code, namespace.code
            ),
        );
        return Ok(Some(bundle));
    }
    let step_started = Instant::now();
    let client_budget_guard =
        token_budget::collect_live_current_session_budget_guard(db, Some(&bundle))
            .await
            .unwrap_or_else(|error| fallback_client_budget_guard_from_error(&error.to_string()));
    continuity_profile_log(
        "build_restore_bundle.collect_live_current_session_budget_guard",
        step_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let step_started = Instant::now();
    overlay_client_budget_guard(&mut bundle, &client_budget_guard);
    continuity_profile_log(
        "build_restore_bundle.overlay_client_budget_guard",
        step_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let step_started = Instant::now();
    overlay_workspace_restore_pack(&mut bundle);
    continuity_profile_log(
        "build_restore_bundle.overlay_workspace_restore_pack",
        step_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    continuity_profile_log(
        "build_restore_bundle.total",
        total_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    Ok(Some(bundle))
}

pub async fn build_restore_bundle(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
) -> Result<Option<Value>> {
    build_restore_bundle_with_options(db, project, namespace, false).await
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ExecCtlStartupLeaseRefreshCandidate {
    source_event_id: String,
    source_kind: String,
    headline: String,
    next_step: String,
    local_path: Option<String>,
}

fn execctl_startup_same_thread_lease_refresh_candidate(
    restore_bundle: &Value,
    current_thread_id: Option<&str>,
) -> Option<ExecCtlStartupLeaseRefreshCandidate> {
    let restore = restore_bundle.get("working_state_restore")?;
    let current_thread_id = current_thread_id
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    let _ = current_thread_id;

    let active_task = restore["project_task_tree"]["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|node| node["task_role"].as_str() == Some("active"));
    let preserve_lineage_handoff = restore_should_preserve_lineage_handoff_over_context_pack(
        restore,
        restore["execctl_active_lease"]["source_kind"].as_str(),
    );
    let source_event_id = if preserve_lineage_handoff {
        restore["state_lineage"]["authoritative_event_id"]
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                active_task
                    .and_then(|node| node["authoritative_event_id"].as_str())
                    .filter(|value| !value.trim().is_empty())
            })?
            .trim()
            .to_string()
    } else {
        active_task
            .and_then(|node| node["authoritative_event_id"].as_str())
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                restore["state_lineage"]["authoritative_event_id"]
                    .as_str()
                    .filter(|value| !value.trim().is_empty())
            })?
            .trim()
            .to_string()
    };
    let source_kind = if preserve_lineage_handoff {
        restore["state_lineage"]["authoritative_source_kind"]
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("continuity_handoff")
            .trim()
            .to_string()
    } else {
        active_task
            .and_then(|node| node["source_kind"].as_str())
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                restore["state_lineage"]["authoritative_source_kind"]
                    .as_str()
                    .filter(|value| !value.trim().is_empty())
            })
            .unwrap_or("working_state_restore")
            .trim()
            .to_string()
    };
    let headline = if preserve_lineage_handoff {
        restore["current_goal"]
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                active_task
                    .and_then(|node| node["headline"].as_str())
                    .filter(|value| !value.trim().is_empty())
            })?
            .trim()
            .to_string()
    } else {
        active_task
            .and_then(|node| node["headline"].as_str())
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                restore["current_goal"]
                    .as_str()
                    .filter(|value| !value.trim().is_empty())
            })?
            .trim()
            .to_string()
    };
    let next_step = if preserve_lineage_handoff {
        restore["next_step"]
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                active_task
                    .and_then(|node| node["next_step"].as_str())
                    .filter(|value| !value.trim().is_empty())
            })
            .map(normalize_next_step_hint)
            .unwrap_or_else(|| "ещё нет данных".to_string())
    } else {
        active_task
            .and_then(|node| node["next_step"].as_str())
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                restore["next_step"]
                    .as_str()
                    .filter(|value| !value.trim().is_empty())
            })
            .map(normalize_next_step_hint)
            .unwrap_or_else(|| "ещё нет данных".to_string())
    };
    let local_path = restore["state_lineage"]["authoritative_local_path"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .map(|value| value.trim().to_string())
        .or_else(|| {
            restore["project_task_ledger"]["entries"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|entry| entry["task_role"].as_str() == Some("active"))
                .and_then(|entry| entry["local_path"].as_str())
                .filter(|value| !value.trim().is_empty())
                .map(|value| value.trim().to_string())
        });

    Some(ExecCtlStartupLeaseRefreshCandidate {
        source_event_id,
        source_kind,
        headline,
        next_step,
        local_path,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ExecCtlForeignThreadHandoffConflict {
    owner_thread_id: Option<String>,
    current_thread_id: Option<String>,
    source_event_id: String,
    headline: String,
    owner_binding_source: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExecCtlLeaseRefreshIntent {
    Startup,
    Guard,
}

fn restore_thread_id_hint_for_active_lease(
    active_lease: &ExecCtlTaskLeaseRecord,
    previous_restore: Option<&Value>,
) -> Option<String> {
    let restore = previous_restore?.get("working_state_restore")?;
    let lease_source_event_id = active_lease.source_event_id.trim();
    if !lease_source_event_id.is_empty() {
        let restore_lease_source_event_id = restore["execctl_active_lease"]["source_event_id"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let restore_lineage_event_id = restore["state_lineage"]["authoritative_event_id"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if restore_lease_source_event_id != Some(lease_source_event_id)
            && restore_lineage_event_id != Some(lease_source_event_id)
        {
            return None;
        }
    }
    restore["thread_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn execctl_foreign_thread_handoff_conflict(
    active_lease: Option<&ExecCtlTaskLeaseRecord>,
    current_thread_id: Option<&str>,
    previous_restore: Option<&Value>,
) -> Option<ExecCtlForeignThreadHandoffConflict> {
    let active_lease = active_lease?;
    if active_lease.lease_state.trim() != "active" {
        return None;
    }
    let owner_thread_id = active_lease
        .owner_thread_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| restore_thread_id_hint_for_active_lease(active_lease, previous_restore));
    let owner_binding_source = if active_lease
        .owner_thread_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_some()
    {
        "execctl_active_lease"
    } else if owner_thread_id.is_some() {
        "working_state_restore"
    } else {
        "missing"
    };
    let current_thread_id = current_thread_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if owner_thread_id
        .as_deref()
        .is_some_and(|owner| current_thread_id.as_deref() == Some(owner))
    {
        return None;
    }
    let source_event_id = active_lease.source_event_id.trim();
    let headline = active_lease.headline.trim();
    Some(ExecCtlForeignThreadHandoffConflict {
        owner_thread_id,
        current_thread_id,
        source_event_id: if source_event_id.is_empty() {
            "unknown".to_string()
        } else {
            source_event_id.to_string()
        },
        headline: if headline.is_empty() {
            "активная рабочая линия".to_string()
        } else {
            headline.to_string()
        },
        owner_binding_source,
    })
}

fn previous_restore_thread_id_hint_for_handoff(
    previous_restore: Option<&Value>,
    local_path: &str,
) -> Option<String> {
    let restore = previous_restore?.get("working_state_restore")?;
    if restore["state_lineage"]["authoritative_event_kind"].as_str() != Some("continuity_handoff") {
        return None;
    }
    if restore["state_lineage"]["authoritative_local_path"].as_str() != Some(local_path) {
        return None;
    }
    restore["thread_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn previous_restore_foreign_thread_handoff_conflict(
    previous_restore: Option<&Value>,
    current_thread_id: Option<&str>,
    local_path: &str,
) -> Option<ExecCtlForeignThreadHandoffConflict> {
    let restore = previous_restore?.get("working_state_restore")?;
    if restore["state_lineage"]["authoritative_event_kind"].as_str() != Some("continuity_handoff") {
        return None;
    }
    if restore["state_lineage"]["authoritative_local_path"].as_str() != Some(local_path) {
        return None;
    }
    let owner_thread_id = previous_restore_thread_id_hint_for_handoff(previous_restore, local_path);
    let current_thread_id = current_thread_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if owner_thread_id
        .as_deref()
        .is_some_and(|owner| current_thread_id.as_deref() == Some(owner))
    {
        return None;
    }
    let source_event_id = restore["state_lineage"]["authoritative_event_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("unknown");
    let headline = restore["current_goal"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("активная рабочая линия");
    Some(ExecCtlForeignThreadHandoffConflict {
        owner_thread_id,
        current_thread_id,
        source_event_id: source_event_id.to_string(),
        headline: headline.to_string(),
        owner_binding_source: "working_state_restore",
    })
}

fn same_scope_competing_handoff_active_headline(
    previous_restore: Option<&Value>,
    new_headline: &str,
    _new_next_step: &str,
) -> Option<String> {
    let restore = previous_restore?.get("working_state_restore")?;
    let previous_headline = restore["current_goal"]
        .as_str()
        .map(str::trim)
        .filter(|value| is_meaningful_pending_return_headline(value))?;
    let new_headline = new_headline.trim();
    if new_headline.is_empty() || previous_headline == new_headline {
        return None;
    }
    Some(previous_headline.to_string())
}

fn handoff_promotion_contract(details: &str) -> Option<String> {
    details.lines().find_map(|line| {
        let trimmed = line.trim();
        let value = trimmed
            .strip_prefix("promotion_contract:")
            .or_else(|| trimmed.strip_prefix("promotion_contract ="))?
            .trim();
        (!value.is_empty()).then(|| value.to_string())
    })
}

pub(crate) fn operator_redirect_provenance_from_env() -> Option<String> {
    std::env::var(OPERATOR_REDIRECT_PROVENANCE_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub(crate) fn user_redirect_provenance_from_env() -> Option<String> {
    std::env::var(USER_REDIRECT_PROVENANCE_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn handoff_promotion_contract_allows_active_line_switch(details: &str) -> bool {
    match handoff_promotion_contract(details).as_deref() {
        Some("user_redirect") => user_redirect_provenance_from_env().is_some(),
        Some("resume_required_return_task") => true,
        Some("operator_redirect") => operator_redirect_provenance_from_env().is_some(),
        _ => false,
    }
}

fn execctl_live_thread_lease_refresh_allowed(
    active_lease: Option<&ExecCtlTaskLeaseRecord>,
    current_thread_id: Option<&str>,
    previous_restore: Option<&Value>,
    candidate_source_event_id: &str,
    intent: ExecCtlLeaseRefreshIntent,
) -> bool {
    let Some(current_thread_id) = current_thread_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return false;
    };
    let Some(active_lease) = active_lease else {
        return true;
    };
    if active_lease.lease_state.trim() != "active" {
        return true;
    }
    let live_source_event_id = active_lease.source_event_id.trim();
    let candidate_source_event_id = candidate_source_event_id.trim();
    if live_source_event_id.is_empty()
        || candidate_source_event_id.is_empty()
        || live_source_event_id != candidate_source_event_id
    {
        return false;
    }
    let owner_thread_id = active_lease
        .owner_thread_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    match owner_thread_id {
        Some(owner_thread_id) if owner_thread_id == current_thread_id => true,
        Some(_) => intent == ExecCtlLeaseRefreshIntent::Startup,
        None => {
            restore_thread_id_hint_for_active_lease(active_lease, previous_restore).as_deref()
                == Some(current_thread_id)
        }
    }
}

fn execctl_same_thread_lease_refresh_required(
    active_lease: Option<&ExecCtlTaskLeaseRecord>,
    current_thread_id: Option<&str>,
    now_epoch_ms: u64,
    min_refresh_interval_ms: u64,
) -> bool {
    let Some(current_thread_id) = current_thread_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return false;
    };
    let Some(active_lease) = active_lease else {
        return true;
    };
    let owner_thread_id = active_lease
        .owner_thread_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if owner_thread_id != Some(current_thread_id) {
        return true;
    }
    let heartbeat_at_epoch_ms = active_lease.heartbeat_at_epoch_ms.max(0) as u64;
    let expires_at_epoch_ms = active_lease.expires_at_epoch_ms.max(0) as u64;
    now_epoch_ms.saturating_sub(heartbeat_at_epoch_ms) >= min_refresh_interval_ms
        || expires_at_epoch_ms.saturating_sub(now_epoch_ms) <= min_refresh_interval_ms
}

fn execctl_same_thread_lineage_handoff_rebind_required(
    active_lease: Option<&ExecCtlTaskLeaseRecord>,
    current_thread_id: Option<&str>,
    previous_restore: Option<&Value>,
    candidate_source_event_id: &str,
    candidate_source_kind: &str,
) -> bool {
    let Some(current_thread_id) = current_thread_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return false;
    };
    let Some(active_lease) = active_lease else {
        return false;
    };
    if active_lease.lease_state.trim() != "active"
        || !is_continuity_handoff_kind(Some(candidate_source_kind))
    {
        return false;
    }
    let Some(restore) = previous_restore.and_then(|value| value.get("working_state_restore"))
    else {
        return false;
    };
    if !restore_should_preserve_lineage_handoff_over_context_pack(
        restore,
        Some(active_lease.source_kind.as_str()),
    ) {
        return false;
    }
    let live_source_event_id = active_lease.source_event_id.trim();
    let candidate_source_event_id = candidate_source_event_id.trim();
    if live_source_event_id.is_empty()
        || candidate_source_event_id.is_empty()
        || live_source_event_id == candidate_source_event_id
    {
        return false;
    }
    let owner_thread_id = active_lease
        .owner_thread_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| restore_thread_id_hint_for_active_lease(active_lease, previous_restore));
    owner_thread_id.as_deref() == Some(current_thread_id)
}

pub fn print_restore_bundle_human(restore: &Value) {
    let node = &restore["working_state_restore"];
    let next_step = node["next_step"]
        .as_str()
        .map(normalize_next_step_hint)
        .unwrap_or_else(|| "ещё нет данных".to_string());
    println!("Рабочее состояние Amai:");
    println!(
        "- Agent scope: {}",
        node["agent_scope"].as_str().unwrap_or("shared")
    );
    println!(
        "- Активная сессия: {}",
        human_duration_ms(node["session_age_ms"].as_u64().unwrap_or(0))
    );
    println!(
        "- Текущая цель: {}",
        node["current_goal"].as_str().unwrap_or("ещё нет данных")
    );
    println!("- Ближайший следующий шаг: {}", next_step);
    println!(
        "- Целевой client-budget target: {}%",
        client_budget_target_percent_from_restore_context(node)
    );
    if let Some(value) = node["execctl_active_lease_summary"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        println!("- Активный lease ExecCtl: {value}");
    }
    if let Some(value) = node["restore_confidence"]
        .as_str()
        .filter(|value| *value == "preliminary")
    {
        let _ = value;
        println!("- Статус recovery: предварительно, потому что живая выборка ещё маленькая.");
    }
    if let Some(value) = node["current_hypothesis"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        println!("- Рабочая гипотеза: {value}");
    }
    print_string_list("- Активные файлы", &node["active_files"], MAX_ACTIVE_FILES);
    print_string_list(
        "- Последние рабочие запросы",
        &node["recent_queries"],
        MAX_RECENT_QUERIES,
    );
    print_string_list(
        "- Открытые вопросы",
        &node["open_questions"],
        MAX_OPEN_QUESTIONS,
    );
    print_string_list(
        "- Materialized решения",
        &node["materialized_notes"],
        MAX_MATERIALIZED_NOTES,
    );
    if let Some(value) = node["pending_return_summary"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        println!("- Незавершённые линии к возврату: {value}");
    }
    if let Some(value) = node["skill_execution_card_summary"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        println!("- Исполнимая procedural-карточка: {value}");
    }
    if let Some(value) = node["included_reasons_summary"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        println!("- Почему вошло: {value}");
    }
    if let Some(value) = node["excluded_reasons_summary"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        println!("- Почему часть не вошла: {value}");
    }
    if let Some(summary) = workspace_graph::human_summary(&node["workspace_graph"]) {
        println!("- Структурный граф рабочей области: {summary}");
    }
    print_recent_actions("- Недавние действия", &node["recent_actions"], 3);
}

async fn refresh_restore_snapshot(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
) -> Result<()> {
    let total_started = Instant::now();
    let now_epoch_ms = now_epoch_ms()?;
    let latest_snapshot_started = Instant::now();
    let latest_snapshot = postgres::list_observability_snapshots_by_kind_for_scope_index_only(
        db,
        WORKING_STATE_RESTORE_KIND,
        &project.code,
        &namespace.code,
        Some(1),
    )
    .await?;
    continuity_profile_log(
        "refresh_restore_snapshot.list_latest_snapshot",
        latest_snapshot_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    if let Some(snapshot) = latest_snapshot.first() {
        let captured_at_epoch_ms =
            snapshot_payload_captured_at_epoch_ms(snapshot, "working_state_restore");
        if now_epoch_ms.saturating_sub(captured_at_epoch_ms)
            <= WORKING_STATE_RESTORE_REFRESH_MIN_INTERVAL_MS
        {
            let selected_events_started = Instant::now();
            let events = load_selected_working_state_events(db, project, namespace).await?;
            continuity_profile_log(
                "refresh_restore_snapshot.load_selected_events_fast_check",
                selected_events_started.elapsed().as_millis(),
                &format!(
                    "project={} namespace={} events={}",
                    project.code,
                    namespace.code,
                    events.len()
                ),
            );
            if !events.is_empty()
                && restore_snapshot_matches_latest_relevant_events(&snapshot.payload, &events)
            {
                continuity_profile_log(
                    "refresh_restore_snapshot.total",
                    total_started.elapsed().as_millis(),
                    &format!(
                        "project={} namespace={} reused_snapshot=true",
                        project.code, namespace.code
                    ),
                );
                return Ok(());
            }
        }
    }
    let build_bundle_started = Instant::now();
    let Some(bundle) = build_restore_bundle_without_live_guard(db, project, namespace).await?
    else {
        continuity_profile_log(
            "refresh_restore_snapshot.total",
            total_started.elapsed().as_millis(),
            &format!(
                "project={} namespace={} no_bundle=true",
                project.code, namespace.code
            ),
        );
        return Ok(());
    };
    continuity_profile_log(
        "refresh_restore_snapshot.build_bundle",
        build_bundle_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let insert_snapshot_started = Instant::now();
    let snapshot_id =
        insert_restore_snapshot_and_materialize_pack(db, project, namespace, &bundle).await?;
    continuity_profile_log(
        "refresh_restore_snapshot.insert_snapshot",
        insert_snapshot_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    continuity_profile_log(
        "refresh_restore_snapshot.materialize_restore_pack",
        insert_snapshot_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} snapshot_id={snapshot_id}",
            project.code, namespace.code
        ),
    );
    continuity_profile_log(
        "refresh_restore_snapshot.total",
        total_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} reused_snapshot=false",
            project.code, namespace.code
        ),
    );
    Ok(())
}

async fn force_refresh_restore_snapshot(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
) -> Result<Option<Value>> {
    let Some(bundle) = build_restore_bundle_without_live_guard(db, project, namespace).await?
    else {
        return Ok(None);
    };
    let _ = insert_restore_snapshot_and_materialize_pack(db, project, namespace, &bundle).await?;
    Ok(Some(bundle))
}

pub(crate) async fn force_refresh_restore_snapshot_for_startup_reconcile(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
) -> Result<Option<Value>> {
    force_refresh_restore_snapshot(db, project, namespace).await
}

async fn force_refresh_restore_snapshot_from_previous_handoff(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    previous_restore: &Value,
    authoritative_event: &Value,
    source_snapshot_id: Option<Uuid>,
    supporting_event: Option<&Value>,
) -> Result<Option<Value>> {
    let project_value = project_json(project);
    let namespace_value = namespace_json(namespace);
    let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
    let durable_entries_started = Instant::now();
    let durable_entries = postgres::list_execctl_task_ledger_entries(
        db,
        project.project_id,
        namespace.namespace_id,
        &agent_scope,
        Some(MAX_EXECCTL_LEDGER_ENTRIES),
    )
    .await?;
    continuity_profile_log(
        "force_refresh_restore_snapshot_from_previous_handoff.load_durable_entries",
        durable_entries_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let active_lease_started = Instant::now();
    let active_lease = postgres::get_execctl_task_lease(
        db,
        project.project_id,
        namespace.namespace_id,
        &agent_scope,
        now_epoch_ms()? as i64,
    )
    .await?;
    continuity_profile_log(
        "force_refresh_restore_snapshot_from_previous_handoff.load_active_lease",
        active_lease_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let mut bundle = previous_restore.clone();
    let Some(restore) = bundle
        .get_mut("working_state_restore")
        .and_then(Value::as_object_mut)
    else {
        return force_refresh_restore_snapshot(db, project, namespace).await;
    };
    let now_epoch_ms = now_epoch_ms().unwrap_or_default();
    let latest_event = supporting_event.unwrap_or(authoritative_event);
    let recorded_at_epoch_ms = latest_event["recorded_at_epoch_ms"]
        .as_u64()
        .unwrap_or(now_epoch_ms);
    let current_goal = authoritative_event["headline"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("ещё нет данных")
        .to_string();
    let next_step = authoritative_event["next_step_hint"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("ещё нет данных")
        .to_string();
    let pending_return_queue = authoritative_event["pending_return_queue"].clone();
    let pending_return_summary = summarize_pending_return_queue(&pending_return_queue);
    let required_task_set = extract_required_task_set_from_event(authoritative_event);
    let required_task_set_summary = summarize_required_task_set(&required_task_set);
    let prior_authoritative_event_id = restore["state_lineage"]["authoritative_event_id"]
        .as_str()
        .unwrap_or_default();
    let refreshed_authoritative_event_id = authoritative_event["event_id"]
        .as_str()
        .unwrap_or_default();
    let same_authoritative_event = !prior_authoritative_event_id.is_empty()
        && prior_authoritative_event_id == refreshed_authoritative_event_id;
    let (required_task_refs, required_task_refs_integrity) = if same_authoritative_event {
        (
            restore
                .get("required_task_refs")
                .cloned()
                .unwrap_or_else(|| json!([])),
            restore
                .get("required_task_refs_integrity")
                .cloned()
                .unwrap_or_else(|| {
                    required_task_refs_result(
                        "blocked",
                        "required_task_refs_missing_from_previous_restore",
                        Vec::new(),
                        json!({"authoritative_event_id": refreshed_authoritative_event_id}),
                    )
                }),
        )
    } else if required_task_set.is_empty()
        && pending_return_queue.as_array().is_some_and(|items| !items.is_empty())
    {
        (
            json!([]),
            required_task_refs_result(
                "blocked",
                "required_task_refs_not_recomputed_for_new_authoritative_event",
                Vec::new(),
                json!({
                    "previous_authoritative_event_id": prior_authoritative_event_id,
                    "refreshed_authoritative_event_id": refreshed_authoritative_event_id,
                }),
            ),
        )
    } else {
        (
            json!([]),
            required_task_refs_result(
                "not_required",
                "explicit_required_task_set_or_no_pending_return_queue",
                Vec::new(),
                json!({"authoritative_event_id": refreshed_authoritative_event_id}),
            ),
        )
    };
    restore.insert("required_task_refs".to_string(), required_task_refs.clone());
    restore.insert(
        "required_task_refs_integrity".to_string(),
        required_task_refs_integrity.clone(),
    );

    let mut active_files = Vec::new();
    if let Some(supporting_event) = supporting_event {
        collect_active_files(&mut active_files, &supporting_event["active_files"]);
    }
    collect_active_files(&mut active_files, &authoritative_event["active_files"]);
    collect_active_files(&mut active_files, &restore["active_files"]);
    let mut visible_projects = Vec::new();
    if let Some(supporting_event) = supporting_event {
        collect_unique_strings(&mut visible_projects, &supporting_event["visible_projects"]);
    }
    collect_unique_strings(
        &mut visible_projects,
        &authoritative_event["visible_projects"],
    );
    collect_unique_strings(&mut visible_projects, &restore["visible_projects"]);
    let mut recent_queries = Vec::new();
    if let Some(query) = supporting_event
        .and_then(|event| event["query"].as_str())
        .filter(|value| !value.is_empty())
    {
        push_unique(&mut recent_queries, query.to_string());
    }
    if let Some(query) = authoritative_event["query"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        push_unique(&mut recent_queries, query.to_string());
    }
    collect_unique_strings(&mut recent_queries, &restore["recent_queries"]);
    let mut open_questions = Vec::new();
    collect_open_questions(&mut open_questions, &authoritative_event["open_questions"]);
    collect_open_questions(&mut open_questions, &restore["open_questions"]);
    let mut rejected_hypotheses = Vec::new();
    if let Some(supporting_event) = supporting_event {
        collect_unique_strings(
            &mut rejected_hypotheses,
            &supporting_event["rejected_hypotheses"],
        );
    }
    collect_unique_strings(
        &mut rejected_hypotheses,
        &authoritative_event["rejected_hypotheses"],
    );
    collect_unique_strings(&mut rejected_hypotheses, &restore["rejected_hypotheses"]);
    let mut materialized_notes = Vec::new();
    if let Some(supporting_event) = supporting_event {
        collect_materialized_notes(
            &mut materialized_notes,
            &supporting_event["materialized_notes"],
        );
    }
    collect_materialized_notes(
        &mut materialized_notes,
        &authoritative_event["materialized_notes"],
    );
    collect_materialized_notes(&mut materialized_notes, &restore["materialized_notes"]);
    let current_hypothesis = supporting_event
        .and_then(|event| event["current_hypothesis"].as_str())
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            authoritative_event["current_hypothesis"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        })
        .or_else(|| {
            restore["current_hypothesis"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        });
    let last_command = supporting_event
        .and_then(|event| event["last_command"].as_str())
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            authoritative_event["last_command"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        })
        .or_else(|| {
            restore["last_command"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        });
    let last_results_summary = supporting_event
        .and_then(|event| event["last_results_summary"].as_str())
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            authoritative_event["last_results_summary"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        })
        .or_else(|| {
            restore["last_results_summary"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        });
    let decision_trace_event = supporting_event.unwrap_or(authoritative_event);
    let included_reasons_summary = decision_trace_summary(Some(decision_trace_event), "included");
    let excluded_reasons_summary =
        decision_trace_summary(Some(decision_trace_event), "not_included");
    let current_focus = derive_restore_current_focus(
        &active_files,
        &recent_queries,
        current_hypothesis.as_deref(),
    );
    let source_summary = derive_restore_source_summary(
        authoritative_event,
        &active_files,
        included_reasons_summary.as_deref(),
    );
    let authoritative_event_id = authoritative_event["event_id"]
        .as_str()
        .unwrap_or_default()
        .to_string();

    let mut recent_actions = Vec::new();
    if let Some(supporting_event) = supporting_event {
        let supporting_recorded_at_epoch_ms = supporting_event["recorded_at_epoch_ms"]
            .as_u64()
            .unwrap_or(recorded_at_epoch_ms);
        recent_actions.push(json!({
            "event_id": supporting_event["event_id"],
            "event_kind": supporting_event["event_kind"],
            "source_kind": supporting_event["source_kind"],
            "headline": supporting_event["headline"],
            "summary": supporting_event["summary"],
            "recorded_at_epoch_ms": supporting_event["recorded_at_epoch_ms"],
            "local_path": supporting_event["local_path"],
            "host_current_thread_control_feedback": if supporting_event["host_current_thread_control_feedback"].is_object() {
                supporting_event["host_current_thread_control_feedback"].clone()
            } else {
                Value::Null
            },
            "execution_state": classify_action_state(
                supporting_event,
                &authoritative_event_id,
                supporting_recorded_at_epoch_ms,
                now_epoch_ms,
            ),
            "authoritative": false,
        }));
    }
    recent_actions.push(json!({
        "event_id": authoritative_event["event_id"],
        "event_kind": authoritative_event["event_kind"],
        "source_kind": authoritative_event["source_kind"],
        "headline": authoritative_event["headline"],
        "summary": authoritative_event["summary"],
        "recorded_at_epoch_ms": authoritative_event["recorded_at_epoch_ms"],
        "local_path": authoritative_event["local_path"],
        "host_current_thread_control_feedback": if authoritative_event["host_current_thread_control_feedback"].is_object() {
            authoritative_event["host_current_thread_control_feedback"].clone()
        } else {
            Value::Null
        },
        "execution_state": "succeeded",
        "authoritative": true,
    }));
    if let Some(items) = restore["recent_actions"].as_array() {
        for item in items {
            if recent_actions.len() >= MAX_RECENT_ACTIONS {
                break;
            }
            if item["event_id"] == authoritative_event["event_id"] {
                continue;
            }
            if supporting_event.is_some_and(|event| item["event_id"] == event["event_id"]) {
                continue;
            }
            let mut updated = item.clone();
            updated["authoritative"] = Value::Bool(false);
            if updated["event_kind"].as_str() == Some("continuity_handoff") {
                updated["execution_state"] = Value::String("superseded".to_string());
            }
            recent_actions.push(updated);
        }
    }
    let action_state_counts = collect_action_state_counts(&recent_actions);
    let lineage_supporting_event_ids = recent_actions
        .iter()
        .filter_map(|item| item["event_id"].as_str().map(ToOwned::to_owned))
        .collect::<Vec<_>>();
    let lineage_nodes = recent_actions
        .iter()
        .filter_map(|item| {
            let event_id = item["event_id"].as_str()?;
            Some(json!({
                "node_id": event_id,
                "event_kind": item["event_kind"],
                "source_kind": item["source_kind"],
                "headline": item["headline"],
                "execution_state": item["execution_state"],
                "authoritative": item["authoritative"],
                "recorded_at_epoch_ms": item["recorded_at_epoch_ms"],
            }))
        })
        .collect::<Vec<_>>();
    let lineage_edges = recent_actions
        .iter()
        .filter_map(|item| {
            let event_id = item["event_id"].as_str()?;
            if event_id == authoritative_event_id {
                return None;
            }
            Some(json!({
                "from_event_id": event_id,
                "to_event_id": authoritative_event_id,
                "relation": lineage_relation(item["execution_state"].as_str().unwrap_or("unknown")),
            }))
        })
        .collect::<Vec<_>>();

    let project_task_tree = build_project_task_tree(
        &project_value,
        &namespace_value,
        authoritative_event,
        &current_goal,
        &next_step,
        &pending_return_queue,
    );
    let project_task_tree_summary = summarize_project_task_tree(&project_task_tree);
    let project_task_ledger = build_durable_project_task_ledger(
        &project_value,
        &namespace_value,
        &durable_entries,
        &authoritative_event_id,
        &pending_return_queue,
    );
    let project_task_ledger_summary = summarize_project_task_ledger(&project_task_ledger);
    let client_budget_guard = default_client_budget_guard();
    let mut execctl_resume_contract = build_execctl_resume_contract(
        &project_task_tree,
        &pending_return_queue,
        &required_task_set,
    );
    execctl_resume_contract["required_task_refs"] = required_task_refs.clone();
    execctl_resume_contract["required_task_refs_integrity"] =
        required_task_refs_integrity.clone();
    let execctl_resume_contract_summary =
        summarize_execctl_resume_contract(&execctl_resume_contract);
    let startup_next_action = build_startup_next_action(
        &current_goal,
        &next_step,
        &execctl_resume_contract,
        &client_budget_guard,
        Some(project.code.as_str()),
        Some(namespace.code.as_str()),
        Some(project.repo_root.as_str()),
    );
    let startup_next_action_summary = summarize_startup_next_action(&startup_next_action);
    let restore_identity_source = Value::Object(restore.clone());
    let refresh_agent_scope = refresh_restore_identity_value(
        authoritative_event,
        latest_event,
        &restore_identity_source,
        "agent_scope",
    );
    let refresh_thread_id = refresh_restore_identity_value(
        authoritative_event,
        latest_event,
        &restore_identity_source,
        "thread_id",
    );
    let refresh_session_id = refresh_restore_identity_value(
        authoritative_event,
        latest_event,
        &restore_identity_source,
        "session_id",
    );

    restore.insert("project".to_string(), project_value.clone());
    restore.insert("namespace".to_string(), namespace_value.clone());
    restore.insert("captured_at_epoch_ms".to_string(), json!(now_epoch_ms));
    restore.insert("agent_scope".to_string(), refresh_agent_scope.clone());
    restore.insert("thread_id".to_string(), refresh_thread_id.clone());
    restore.insert("session_id".to_string(), refresh_session_id.clone());
    restore.insert(
        "session_age_ms".to_string(),
        json!(now_epoch_ms.saturating_sub(recorded_at_epoch_ms)),
    );
    restore.insert(
        "events_count".to_string(),
        Value::from(
            restore["events_count"]
                .as_u64()
                .unwrap_or_default()
                .saturating_add(1),
        ),
    );
    restore.insert("current_goal".to_string(), json!(current_goal));
    restore.insert("next_step".to_string(), json!(next_step));
    restore.insert("next_step_state".to_string(), json!("planned"));
    restore.insert(
        "current_hypothesis".to_string(),
        current_hypothesis.map(Value::String).unwrap_or(Value::Null),
    );
    restore.insert(
        "current_focus".to_string(),
        current_focus.map(Value::String).unwrap_or(Value::Null),
    );
    restore.insert("open_questions".to_string(), json!(open_questions));
    restore.insert(
        "rejected_hypotheses".to_string(),
        json!(rejected_hypotheses),
    );
    restore.insert("materialized_notes".to_string(), json!(materialized_notes));
    restore.insert("required_task_set".to_string(), json!(required_task_set));
    restore.insert(
        "required_task_set_summary".to_string(),
        required_task_set_summary
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    restore.insert("active_files".to_string(), json!(active_files));
    restore.insert("visible_projects".to_string(), json!(visible_projects));
    restore.insert("recent_queries".to_string(), json!(recent_queries));
    restore.insert("recent_actions".to_string(), json!(recent_actions));
    restore.insert(
        "pending_return_queue".to_string(),
        pending_return_queue.clone(),
    );
    restore.insert(
        "pending_return_summary".to_string(),
        pending_return_summary
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    restore.insert(
        "execctl_resume_state".to_string(),
        json!(task_graph_resume_state_from_contract(
            &execctl_resume_contract
        )),
    );
    restore.insert(
        "execctl_resume_contract".to_string(),
        execctl_resume_contract.clone(),
    );
    restore.insert(
        "execctl_resume_contract_summary".to_string(),
        execctl_resume_contract_summary
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    restore.insert(
        "required_return_task".to_string(),
        execctl_resume_contract["required_return_task"].clone(),
    );
    restore.insert(
        "client_budget_guard".to_string(),
        client_budget_guard.clone(),
    );
    restore.insert("startup_next_action".to_string(), startup_next_action);
    restore.insert(
        "startup_next_action_summary".to_string(),
        startup_next_action_summary
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    restore.insert("project_task_tree".to_string(), project_task_tree);
    restore.insert(
        "project_task_tree_summary".to_string(),
        project_task_tree_summary
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    restore.insert("project_task_ledger".to_string(), project_task_ledger);
    restore.insert(
        "project_task_ledger_summary".to_string(),
        project_task_ledger_summary
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    restore.insert(
        "last_command".to_string(),
        last_command.map(Value::String).unwrap_or(Value::Null),
    );
    restore.insert(
        "last_results_summary".to_string(),
        last_results_summary
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    restore.insert(
        "source_summary".to_string(),
        source_summary.map(Value::String).unwrap_or(Value::Null),
    );
    restore.insert(
        "latest_decision_trace".to_string(),
        supporting_event
            .and_then(summarize_decision_trace)
            .unwrap_or(Value::Null),
    );
    restore.insert(
        "included_reasons_summary".to_string(),
        included_reasons_summary
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    restore.insert(
        "excluded_reasons_summary".to_string(),
        excluded_reasons_summary
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    restore.insert("action_state_counts".to_string(), action_state_counts);
    restore.insert(
        "restore_confidence".to_string(),
        restore
            .get("restore_confidence")
            .cloned()
            .unwrap_or_else(|| json!("high")),
    );
    restore.insert("restore_freshness_state".to_string(), json!("fresh"));
    restore.insert(
        "state_lineage".to_string(),
        json!({
            "lineage_model_version": restore["execution_catalog"]["lineage_model_version"].clone(),
            "authoritative_event_id": authoritative_event["event_id"],
            "authoritative_event_kind": authoritative_event["event_kind"],
            "authoritative_source_kind": authoritative_event["source_kind"],
            "authoritative_local_path": authoritative_event["local_path"],
            "agent_scope": refresh_agent_scope,
            "thread_id": refresh_thread_id,
            "session_id": refresh_session_id,
            "source_snapshot_id": source_snapshot_id.map(|value| value.to_string()),
            "supporting_event_ids": lineage_supporting_event_ids,
            "truth_ranking": restore["execution_catalog"]["truth_ranking"].clone(),
            "nodes": lineage_nodes,
            "edges": lineage_edges,
        }),
    );
    restore.insert("is_preliminary".to_string(), json!(false));

    let overlay_lease_started = Instant::now();
    overlay_execctl_active_lease(&mut bundle, active_lease.as_ref());
    continuity_profile_log(
        "force_refresh_restore_snapshot_from_previous_handoff.overlay_active_lease",
        overlay_lease_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let overlay_task_graph_started = Instant::now();
    overlay_task_graph_restore_projection(db, &mut bundle, project, namespace).await?;
    continuity_profile_log(
        "force_refresh_restore_snapshot_from_previous_handoff.overlay_task_graph_restore_projection",
        overlay_task_graph_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let overlay_execution_card_started = Instant::now();
    overlay_restore_execution_card(db, project, namespace, &mut bundle).await?;
    continuity_profile_log(
        "force_refresh_restore_snapshot_from_previous_handoff.overlay_execution_card",
        overlay_execution_card_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    let overlay_restore_pack_started = Instant::now();
    overlay_workspace_restore_pack(&mut bundle);
    continuity_profile_log(
        "force_refresh_restore_snapshot_from_previous_handoff.overlay_workspace_restore_pack",
        overlay_restore_pack_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );

    let insert_snapshot_started = Instant::now();
    let snapshot_id =
        insert_restore_snapshot_and_materialize_pack(db, project, namespace, &bundle).await?;
    continuity_profile_log(
        "force_refresh_restore_snapshot_from_previous_handoff.insert_snapshot",
        insert_snapshot_started.elapsed().as_millis(),
        &format!("project={} namespace={}", project.code, namespace.code),
    );
    continuity_profile_log(
        "force_refresh_restore_snapshot_from_previous_handoff.materialize_restore_pack",
        insert_snapshot_started.elapsed().as_millis(),
        &format!(
            "project={} namespace={} snapshot_id={snapshot_id}",
            project.code, namespace.code
        ),
    );
    Ok(Some(bundle))
}

pub(crate) async fn refresh_same_thread_execctl_active_lease_for_startup(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    restore: Option<&Value>,
) -> Result<Option<Value>> {
    let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
    let advisory_lock_key =
        postgres::execctl_task_lease_advisory_lock_key(namespace.namespace_id, &agent_scope);
    postgres::with_postgres_advisory_lock(
        db,
        advisory_lock_key,
        format!(
            "failed to acquire continuity execctl advisory lock for {}:{}:{}",
            project.code, namespace.code, agent_scope
        ),
        format!(
            "failed to release continuity execctl advisory lock for {}:{}:{}",
            project.code, namespace.code, agent_scope
        ),
        || async {
            refresh_same_thread_execctl_active_lease_for_startup_unlocked(
                db, project, namespace, restore,
            )
            .await
        },
    )
    .await
}

async fn refresh_same_thread_execctl_active_lease_for_startup_unlocked(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    restore: Option<&Value>,
) -> Result<Option<Value>> {
    let Some(restore) = restore else {
        return Ok(None);
    };
    let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
    let current_thread_id = resolve_execctl_live_thread_id_checked(None)?;
    let Some(candidate) =
        execctl_startup_same_thread_lease_refresh_candidate(restore, current_thread_id.as_deref())
    else {
        let live_active_lease = postgres::get_execctl_task_lease(
            db,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            now_epoch_ms()? as i64,
        )
        .await?;
        return refresh_startup_restore_bundle_with_live_lease(
            db,
            project,
            namespace,
            restore,
            live_active_lease.as_ref(),
        )
        .await
        .map(Some);
    };
    let live_active_lease = postgres::get_execctl_task_lease(
        db,
        project.project_id,
        namespace.namespace_id,
        &agent_scope,
        now_epoch_ms()? as i64,
    )
    .await?;
    let now_epoch_ms = now_epoch_ms()?;
    let preserve_lineage_handoff_rebind = execctl_same_thread_lineage_handoff_rebind_required(
        live_active_lease.as_ref(),
        current_thread_id.as_deref(),
        Some(restore),
        candidate.source_event_id.as_str(),
        candidate.source_kind.as_str(),
    );
    if !preserve_lineage_handoff_rebind
        && !execctl_same_thread_lease_refresh_required(
            live_active_lease.as_ref(),
            current_thread_id.as_deref(),
            now_epoch_ms,
            0,
        )
    {
        return refresh_startup_restore_bundle_with_live_lease(
            db,
            project,
            namespace,
            restore,
            live_active_lease.as_ref(),
        )
        .await
        .map(Some);
    }
    if !preserve_lineage_handoff_rebind
        && !execctl_live_thread_lease_refresh_allowed(
            live_active_lease.as_ref(),
            current_thread_id.as_deref(),
            Some(restore),
            candidate.source_event_id.as_str(),
            ExecCtlLeaseRefreshIntent::Startup,
        )
    {
        return refresh_startup_restore_bundle_with_live_lease(
            db,
            project,
            namespace,
            restore,
            live_active_lease.as_ref(),
        )
        .await
        .map(Some);
    }
    let recorded_at_epoch_ms = now_epoch_ms;
    let session_id = resolve_session_id(
        db,
        &project.code,
        &namespace.code,
        &agent_scope,
        recorded_at_epoch_ms,
    )
    .await?;
    let lease_expires_at_epoch_ms =
        recorded_at_epoch_ms.saturating_add(EXECCTL_LEASE_TTL_MS) as i64;
    postgres::upsert_execctl_task_lease(
        db,
        &postgres::ExecCtlTaskLeaseInsert {
            project_id: project.project_id,
            namespace_id: namespace.namespace_id,
            agent_scope: &agent_scope,
            owner_session_id: Some(session_id.as_str()),
            owner_thread_id: current_thread_id.as_deref(),
            source_snapshot_id: None,
            source_event_id: candidate.source_event_id.as_str(),
            source_kind: candidate.source_kind.as_str(),
            lease_state: "active",
            headline: candidate.headline.as_str(),
            next_step: candidate.next_step.as_str(),
            local_path: candidate.local_path.as_deref(),
            acquired_at_epoch_ms: recorded_at_epoch_ms as i64,
            heartbeat_at_epoch_ms: recorded_at_epoch_ms as i64,
            expires_at_epoch_ms: lease_expires_at_epoch_ms,
        },
    )
    .await?;
    let refreshed_lease = postgres::get_execctl_task_lease(
        db,
        project.project_id,
        namespace.namespace_id,
        &agent_scope,
        now_epoch_ms as i64,
    )
    .await?;
    refresh_startup_restore_bundle_with_live_lease(
        db,
        project,
        namespace,
        restore,
        refreshed_lease.as_ref(),
    )
    .await
    .map(Some)
}

async fn refresh_startup_restore_bundle_with_live_lease(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    restore: &Value,
    live_active_lease: Option<&ExecCtlTaskLeaseRecord>,
) -> Result<Value> {
    let mut refreshed_bundle = restore.clone();
    overlay_execctl_active_lease(&mut refreshed_bundle, live_active_lease);
    overlay_task_graph_restore_projection(db, &mut refreshed_bundle, project, namespace).await?;
    overlay_workspace_restore_pack(&mut refreshed_bundle);
    let client_budget_guard =
        token_budget::collect_live_current_session_budget_guard(db, Some(&refreshed_bundle))
            .await
            .unwrap_or_else(|error| fallback_client_budget_guard_from_error(&error.to_string()));
    overlay_client_budget_guard(&mut refreshed_bundle, &client_budget_guard);
    overlay_workspace_restore_pack(&mut refreshed_bundle);
    Ok(refreshed_bundle)
}

pub(crate) async fn maintain_same_thread_execctl_active_lease_for_guard(
    db: &Client,
    restore: Option<&Value>,
    explicit_thread_id_hint: Option<&str>,
) -> Result<()> {
    let Some(restore) = restore else {
        return Ok(());
    };
    let project_code = restore["working_state_restore"]["project"]["code"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let namespace_code = restore["working_state_restore"]["namespace"]["code"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let Some(project_code) = project_code else {
        return Ok(());
    };
    let Some(namespace_code) = namespace_code else {
        return Ok(());
    };
    let project = postgres::get_project_by_code(db, project_code).await?;
    let Some(namespace) =
        postgres::find_namespace_by_code(db, project.project_id, namespace_code).await?
    else {
        return Ok(());
    };
    let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
    let advisory_lock_key =
        postgres::execctl_task_lease_advisory_lock_key(namespace.namespace_id, &agent_scope);
    postgres::with_postgres_advisory_lock(
        db,
        advisory_lock_key,
        format!(
            "failed to acquire continuity execctl advisory lock for {}:{}:{}",
            project.code, namespace.code, agent_scope
        ),
        format!(
            "failed to release continuity execctl advisory lock for {}:{}:{}",
            project.code, namespace.code, agent_scope
        ),
        || async {
            maintain_same_thread_execctl_active_lease_for_guard_unlocked(
                db,
                &project,
                &namespace,
                restore,
                explicit_thread_id_hint,
                agent_scope.as_str(),
            )
            .await
        },
    )
    .await
}

async fn maintain_same_thread_execctl_active_lease_for_guard_unlocked(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    restore: &Value,
    explicit_thread_id_hint: Option<&str>,
    agent_scope: &str,
) -> Result<()> {
    let current_thread_id = resolve_execctl_live_thread_id_checked(explicit_thread_id_hint)?;
    let Some(candidate) =
        execctl_startup_same_thread_lease_refresh_candidate(restore, current_thread_id.as_deref())
    else {
        return Ok(());
    };
    let now_epoch_ms = now_epoch_ms()?;
    let live_active_lease = postgres::get_execctl_task_lease(
        db,
        project.project_id,
        namespace.namespace_id,
        agent_scope,
        now_epoch_ms as i64,
    )
    .await?;
    let preserve_lineage_handoff_rebind = execctl_same_thread_lineage_handoff_rebind_required(
        live_active_lease.as_ref(),
        current_thread_id.as_deref(),
        Some(restore),
        candidate.source_event_id.as_str(),
        candidate.source_kind.as_str(),
    );
    if !preserve_lineage_handoff_rebind
        && !execctl_same_thread_lease_refresh_required(
            live_active_lease.as_ref(),
            current_thread_id.as_deref(),
            now_epoch_ms,
            EXECCTL_LEASE_HEARTBEAT_MIN_INTERVAL_MS,
        )
    {
        return Ok(());
    }
    if !preserve_lineage_handoff_rebind
        && !execctl_live_thread_lease_refresh_allowed(
            live_active_lease.as_ref(),
            current_thread_id.as_deref(),
            Some(restore),
            candidate.source_event_id.as_str(),
            ExecCtlLeaseRefreshIntent::Guard,
        )
    {
        return Ok(());
    }
    let session_id = resolve_session_id(
        db,
        &project.code,
        &namespace.code,
        agent_scope,
        now_epoch_ms,
    )
    .await?;
    let lease_expires_at_epoch_ms = now_epoch_ms.saturating_add(EXECCTL_LEASE_TTL_MS) as i64;
    postgres::upsert_execctl_task_lease(
        db,
        &postgres::ExecCtlTaskLeaseInsert {
            project_id: project.project_id,
            namespace_id: namespace.namespace_id,
            agent_scope,
            owner_session_id: Some(session_id.as_str()),
            owner_thread_id: current_thread_id.as_deref(),
            source_snapshot_id: None,
            source_event_id: candidate.source_event_id.as_str(),
            source_kind: candidate.source_kind.as_str(),
            lease_state: "active",
            headline: candidate.headline.as_str(),
            next_step: candidate.next_step.as_str(),
            local_path: candidate.local_path.as_deref(),
            acquired_at_epoch_ms: now_epoch_ms as i64,
            heartbeat_at_epoch_ms: now_epoch_ms as i64,
            expires_at_epoch_ms: lease_expires_at_epoch_ms,
        },
    )
    .await?;
    let _ = force_refresh_restore_snapshot(db, project, namespace).await?;
    Ok(())
}

async fn load_selected_working_state_events(
    db: &Client,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
) -> Result<Vec<ObservabilitySnapshotRecord>> {
    let agent_scope = current_agent_scope_for_result(&project.code, &namespace.code)?;
    let snapshots = postgres::list_observability_snapshots_by_kind_for_scope_index_only(
        db,
        WORKING_STATE_EVENT_KIND,
        &project.code,
        &namespace.code,
        Some(MAX_RESTORE_EVENTS),
    )
    .await?;
    Ok(select_relevant_events(
        snapshots,
        &project.code,
        &namespace.code,
        &agent_scope,
    ))
}

fn snapshot_payload_captured_at_epoch_ms(
    snapshot: &ObservabilitySnapshotRecord,
    payload_root: &str,
) -> u64 {
    snapshot.payload[payload_root]["captured_at_epoch_ms"]
        .as_u64()
        .or_else(|| snapshot.payload[payload_root]["recorded_at_epoch_ms"].as_u64())
        .unwrap_or(snapshot.created_at_epoch_ms.max(0) as u64)
}

fn inferred_restore_thread_id(events: &[ObservabilitySnapshotRecord]) -> Option<String> {
    let mut inferred = None::<String>;
    for snapshot in events.iter().take(MAX_RECENT_ACTIONS) {
        let thread_id = snapshot.payload["working_state_event"]["thread_id"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let Some(thread_id) = thread_id else {
            continue;
        };
        if let Some(existing) = inferred.as_deref() {
            if existing != thread_id {
                return None;
            }
        } else {
            inferred = Some(thread_id.to_string());
        }
    }
    inferred
}

fn restore_snapshot_matches_latest_relevant_events(
    snapshot_payload: &Value,
    events: &[ObservabilitySnapshotRecord],
) -> bool {
    if events.is_empty() {
        return false;
    }
    let restore = &snapshot_payload["working_state_restore"];
    let latest_event = &events[0].payload["working_state_event"];
    let latest_event_id = latest_event["event_id"].as_str().unwrap_or_default();
    let restore_latest_event_id = restore["recent_actions"]
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item["event_id"].as_str())
        .unwrap_or_default();
    if !latest_event_id.is_empty() && latest_event_id != restore_latest_event_id {
        return false;
    }
    let authoritative_event = events
        .iter()
        .map(|snapshot| &snapshot.payload["working_state_event"])
        .find(|event| {
            event["event_kind"].as_str() == Some("continuity_handoff")
                && !is_meta_continuity_event(event)
        })
        .unwrap_or(latest_event);
    let authoritative_event_id = authoritative_event["event_id"].as_str().unwrap_or_default();
    let restore_authoritative_event_id = restore["state_lineage"]["authoritative_event_id"]
        .as_str()
        .unwrap_or_default();
    if !authoritative_event_id.is_empty()
        && authoritative_event_id != restore_authoritative_event_id
    {
        return false;
    }
    let latest_agent_scope = latest_event["agent_scope"].as_str().unwrap_or("shared");
    let restore_agent_scope = restore["agent_scope"].as_str().unwrap_or("shared");
    if !latest_agent_scope.is_empty() && latest_agent_scope != restore_agent_scope {
        return false;
    }
    let latest_session_id = latest_event["session_id"].as_str().unwrap_or_default();
    let restore_session_id = restore["session_id"].as_str().unwrap_or_default();
    if !latest_session_id.is_empty() && latest_session_id != restore_session_id {
        return false;
    }

    let mut active_files = Vec::new();
    let mut recent_queries = Vec::new();
    collect_active_files(&mut active_files, &latest_event["active_files"]);
    if let Some(query) = latest_event["query"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        recent_queries.push(query.to_string());
    }
    let expected_focus = derive_restore_current_focus(
        &active_files,
        &recent_queries,
        restore["current_hypothesis"].as_str(),
    );
    if let Some(expected_focus) = expected_focus {
        let restore_focus = restore["current_focus"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if restore_focus != Some(expected_focus.as_str()) {
            return false;
        }
    }
    let expected_source_summary =
        derive_restore_source_summary(authoritative_event, &active_files, None);
    if let Some(expected_source_summary) = expected_source_summary {
        let restore_source_summary = restore["source_summary"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if restore_source_summary != Some(expected_source_summary.as_str()) {
            return false;
        }
    }
    true
}

fn compose_restore_bundle(
    project: &Value,
    namespace: &Value,
    events: &[ObservabilitySnapshotRecord],
) -> Value {
    let latest_event = events
        .iter()
        .map(|snapshot| &snapshot.payload["working_state_event"])
        .find(|event| !is_meta_continuity_event(event))
        .unwrap_or(&events[0].payload["working_state_event"]);
    let latest = latest_event;
    let authoritative_event = events
        .iter()
        .map(|snapshot| &snapshot.payload["working_state_event"])
        .find(|event| {
            event["event_kind"].as_str() == Some("continuity_handoff")
                && !is_meta_continuity_event(event)
        })
        .unwrap_or(latest_event);
    let authoritative_event_id = authoritative_event["event_id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let session_id = latest["session_id"].as_str().unwrap_or_default();
    let thread_id = latest["thread_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| inferred_restore_thread_id(events));
    let latest_recorded_at = latest["recorded_at_epoch_ms"]
        .as_u64()
        .unwrap_or(events[0].created_at_epoch_ms.max(0) as u64);
    let mut current_goal = latest["headline"]
        .as_str()
        .unwrap_or("ещё нет данных")
        .to_string();
    let mut next_step = latest["next_step_hint"]
        .as_str()
        .unwrap_or("ещё нет данных")
        .to_string();
    if authoritative_event["event_kind"].as_str() == Some("continuity_handoff") {
        let handoff = authoritative_event;
        if let Some(value) = handoff["headline"]
            .as_str()
            .filter(|value| !value.is_empty())
        {
            current_goal = value.to_string();
        }
        if let Some(value) = handoff["next_step_hint"]
            .as_str()
            .filter(|value| !value.is_empty())
        {
            next_step = value.to_string();
        }
    }

    let mut active_files = Vec::new();
    let mut visible_projects = Vec::new();
    let mut recent_queries = Vec::new();
    let mut open_questions = Vec::new();
    let mut rejected_hypotheses = Vec::new();
    let mut materialized_notes = Vec::new();
    let mut current_hypothesis = None::<String>;
    let mut last_command = None::<String>;
    let mut last_results_summary = None::<String>;
    let mut recent_actions = Vec::new();
    let mut recent_decision_traces = Vec::new();
    let mut workspace_graph_inputs = Vec::new();
    let now_epoch_ms = now_epoch_ms().unwrap_or(latest_recorded_at);

    for snapshot in events.iter().take(MAX_RECENT_ACTIONS) {
        let event = &snapshot.payload["working_state_event"];
        if is_meta_continuity_event(event) {
            continue;
        }
        collect_active_files(&mut active_files, &event["active_files"]);
        collect_unique_strings(&mut visible_projects, &event["visible_projects"]);
        if let Some(query) = event["query"].as_str().filter(|value| !value.is_empty()) {
            push_unique(&mut recent_queries, query.to_string());
        }
        collect_open_questions(&mut open_questions, &event["open_questions"]);
        collect_unique_strings(&mut rejected_hypotheses, &event["rejected_hypotheses"]);
        collect_materialized_notes(&mut materialized_notes, &event["materialized_notes"]);
        if current_hypothesis.is_none() {
            current_hypothesis = event["current_hypothesis"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned);
        }
        if last_command.is_none() {
            last_command = event["last_command"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned);
        }
        if last_results_summary.is_none() {
            last_results_summary = event["last_results_summary"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned);
        }
        if recent_decision_traces.len() < MAX_RECENT_DECISION_TRACES
            && let Some(trace) = summarize_decision_trace(event)
        {
            recent_decision_traces.push(trace);
        }
        let action_state = classify_action_state(
            event,
            &authoritative_event_id,
            latest_recorded_at,
            now_epoch_ms,
        );
        recent_actions.push(json!({
            "event_id": event["event_id"],
            "event_kind": event["event_kind"],
            "source_kind": event["source_kind"],
            "headline": event["headline"],
            "summary": event["summary"],
            "recorded_at_epoch_ms": event["recorded_at_epoch_ms"],
            "local_path": event["local_path"],
            "host_current_thread_control_feedback": if event["host_current_thread_control_feedback"].is_object() {
                event["host_current_thread_control_feedback"].clone()
            } else {
                Value::Null
            },
            "execution_state": action_state,
            "authoritative": event["event_id"].as_str() == Some(authoritative_event_id.as_str()),
        }));
        if !event["workspace_graph"].is_null() {
            workspace_graph_inputs.push(event["workspace_graph"].clone());
        }
    }
    let required_task_set = extract_required_task_set_from_event(authoritative_event);
    let required_task_set_summary = summarize_required_task_set(&required_task_set);

    let restore_confidence = if events.len() >= 4 && latest_recorded_at > 0 {
        if now_epoch_ms - latest_recorded_at <= 15 * 60 * 1000 {
            "high"
        } else {
            "medium"
        }
    } else {
        "preliminary"
    };
    let execution_catalog = retrieval_science::execution_state_catalog_json().unwrap_or_else(|_| {
        json!({
            "execution_state_model_version": "execution-state-v1",
            "lineage_model_version": "lineage-v2",
            "states": ["planned", "attempted", "succeeded", "superseded", "stale"],
            "truth_ranking": ["continuity_handoff", "working_state_restore", "live_context_pack"]
        })
    });
    let lineage_supporting_event_ids = recent_actions
        .iter()
        .filter_map(|item| item["event_id"].as_str().map(ToOwned::to_owned))
        .collect::<Vec<_>>();
    let lineage_nodes = recent_actions
        .iter()
        .filter_map(|item| {
            let event_id = item["event_id"].as_str()?;
            Some(json!({
                "node_id": event_id,
                "event_kind": item["event_kind"],
                "source_kind": item["source_kind"],
                "headline": item["headline"],
                "execution_state": item["execution_state"],
                "authoritative": item["authoritative"],
                "recorded_at_epoch_ms": item["recorded_at_epoch_ms"],
            }))
        })
        .collect::<Vec<_>>();
    let lineage_edges = recent_actions
        .iter()
        .filter_map(|item| {
            let event_id = item["event_id"].as_str()?;
            if event_id == authoritative_event_id {
                return None;
            }
            Some(json!({
                "from_event_id": event_id,
                "to_event_id": authoritative_event_id,
                "relation": lineage_relation(item["execution_state"].as_str().unwrap_or("unknown")),
            }))
        })
        .collect::<Vec<_>>();
    let action_state_counts = collect_action_state_counts(&recent_actions);
    let pending_return_queue = extract_pending_return_queue(
        authoritative_event,
        latest_recorded_at,
        &current_goal,
        &next_step,
    );
    let required_task_refs_integrity = derive_required_task_refs_from_pending_queue(
        authoritative_event,
        &pending_return_queue,
        &required_task_set,
        events,
        project["code"].as_str().unwrap_or_default(),
        namespace["code"].as_str().unwrap_or_default(),
    );
    let required_task_refs = required_task_refs_integrity["refs"].clone();
    let client_budget_target_percent = events
        .iter()
        .find_map(|snapshot| {
            snapshot.payload["working_state_event"]["client_budget_target_percent"]
                .as_u64()
                .and_then(normalize_client_budget_target_percent)
        })
        .unwrap_or(DEFAULT_CLIENT_BUDGET_TARGET_PERCENT);
    let pending_return_summary = summarize_pending_return_queue(&pending_return_queue);
    let restore_freshness_state =
        if now_epoch_ms.saturating_sub(latest_recorded_at) > 15 * 60 * 1000 {
            "stale"
        } else {
            "fresh"
        };
    let merged_workspace_graph = workspace_graph::merge_workspace_graphs(&workspace_graph_inputs);
    let latest_decision_trace = recent_decision_traces
        .first()
        .cloned()
        .unwrap_or(Value::Null);
    let included_reasons_summary = decision_trace_summary(Some(&latest_decision_trace), "included");
    let excluded_reasons_summary =
        decision_trace_summary(Some(&latest_decision_trace), "not_included");
    let current_focus = derive_restore_current_focus(
        &active_files,
        &recent_queries,
        current_hypothesis.as_deref(),
    );
    let source_summary = derive_restore_source_summary(
        authoritative_event,
        &active_files,
        included_reasons_summary.as_deref(),
    );
    let project_task_tree = build_project_task_tree(
        project,
        namespace,
        authoritative_event,
        &current_goal,
        &next_step,
        &pending_return_queue,
    );
    let project_task_tree_summary = summarize_project_task_tree(&project_task_tree);
    let project_task_ledger = build_project_task_ledger(
        project,
        namespace,
        events,
        &authoritative_event_id,
        &pending_return_queue,
    );
    let project_task_ledger_summary = summarize_project_task_ledger(&project_task_ledger);
    let mut execctl_resume_contract = build_execctl_resume_contract(
        &project_task_tree,
        &pending_return_queue,
        &required_task_set,
    );
    execctl_resume_contract["required_task_refs"] = required_task_refs.clone();
    execctl_resume_contract["required_task_refs_integrity"] =
        required_task_refs_integrity.clone();
    let execctl_resume_state = task_graph_resume_state_from_contract(&execctl_resume_contract);
    let execctl_resume_contract_summary =
        summarize_execctl_resume_contract(&execctl_resume_contract);
    let client_budget_guard = default_client_budget_guard();
    let startup_next_action = build_startup_next_action(
        &current_goal,
        &next_step,
        &execctl_resume_contract,
        &client_budget_guard,
        project["code"].as_str(),
        namespace["code"].as_str(),
        project["repo_root"].as_str(),
    );
    let startup_next_action_summary = summarize_startup_next_action(&startup_next_action);

    json!({
        "working_state_restore": {
            "project": project,
            "namespace": namespace,
            "captured_at_epoch_ms": now_epoch_ms,
            "agent_scope": latest["agent_scope"].as_str().unwrap_or("shared"),
            "thread_id": thread_id,
            "session_id": session_id,
            "session_age_ms": now_epoch_ms.saturating_sub(latest_recorded_at),
            "events_count": events.len(),
            "current_goal": current_goal,
            "next_step": next_step,
            "next_step_state": "planned",
            "current_hypothesis": current_hypothesis,
            "current_focus": current_focus,
            "open_questions": open_questions,
            "rejected_hypotheses": rejected_hypotheses,
            "materialized_notes": materialized_notes,
            "required_task_set": required_task_set,
            "required_task_set_summary": required_task_set_summary,
            "required_task_refs": required_task_refs,
            "required_task_refs_integrity": required_task_refs_integrity,
            "active_files": active_files,
            "visible_projects": visible_projects,
            "recent_queries": recent_queries,
            "recent_actions": recent_actions,
            "pending_return_queue": pending_return_queue,
            "pending_return_summary": pending_return_summary,
            "client_budget_target_percent": client_budget_target_percent,
            "execctl_resume_state": execctl_resume_state,
            "execctl_resume_contract": execctl_resume_contract,
            "execctl_resume_contract_summary": execctl_resume_contract_summary,
            "required_return_task": execctl_resume_contract["required_return_task"].clone(),
            "client_budget_guard": client_budget_guard,
            "startup_next_action": startup_next_action,
            "startup_next_action_summary": startup_next_action_summary,
            "project_task_tree": project_task_tree,
            "project_task_tree_summary": project_task_tree_summary,
            "project_task_ledger": project_task_ledger,
            "project_task_ledger_summary": project_task_ledger_summary,
            "last_command": last_command,
            "last_results_summary": last_results_summary,
            "source_summary": source_summary,
            "latest_decision_trace": latest_decision_trace,
            "included_reasons_summary": included_reasons_summary,
            "excluded_reasons_summary": excluded_reasons_summary,
            "recent_decision_traces": recent_decision_traces,
            "restore_confidence": restore_confidence,
            "restore_freshness_state": restore_freshness_state,
            "execution_catalog": execution_catalog,
            "action_state_counts": action_state_counts,
            "workspace_graph": merged_workspace_graph,
            "state_lineage": {
                "lineage_model_version": execution_catalog["lineage_model_version"].clone(),
                "authoritative_event_id": authoritative_event["event_id"],
                "authoritative_event_kind": authoritative_event["event_kind"],
                "authoritative_source_kind": authoritative_event["source_kind"],
                "authoritative_local_path": authoritative_event["local_path"],
                "supporting_event_ids": lineage_supporting_event_ids,
                "truth_ranking": execution_catalog["truth_ranking"].clone(),
                "nodes": lineage_nodes,
                "edges": lineage_edges,
            },
            "is_preliminary": events.len() < 3,
        }
    })
}

fn derive_restore_current_focus(
    active_files: &[String],
    recent_queries: &[String],
    current_hypothesis: Option<&str>,
) -> Option<String> {
    let primary_file = active_files
        .iter()
        .map(|value| value.trim())
        .find(|value| !value.is_empty() && *value != "ещё нет данных");
    let recent_query = recent_queries
        .iter()
        .map(|value| value.trim())
        .find(|value| !value.is_empty() && *value != "ещё нет данных");

    match (primary_file, recent_query) {
        (Some(path), Some(query)) => Some(format!(
            "Сейчас основной фокус: {path} по запросу «{query}»."
        )),
        (Some(path), None) => Some(format!("Сейчас основной фокус: {path}.")),
        (None, Some(query)) => Some(format!("Сейчас основной фокус: запрос «{query}».")),
        (None, None) => current_hypothesis
            .map(str::trim)
            .filter(|value| !value.is_empty() && *value != "ещё нет данных")
            .map(ToOwned::to_owned),
    }
}

fn derive_restore_source_summary(
    authoritative_event: &Value,
    active_files: &[String],
    included_reasons_summary: Option<&str>,
) -> Option<String> {
    let source_kind = authoritative_event["source_kind"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "ещё нет данных")?;
    let local_path = authoritative_event["local_path"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "ещё нет данных");
    let primary_file = active_files
        .iter()
        .map(|value| value.trim())
        .find(|value| !value.is_empty() && *value != "ещё нет данных");
    let retrieval_summary = included_reasons_summary
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let mut parts = Vec::new();
    match local_path {
        Some(path) => parts.push(format!("Источник истины: {source_kind} ({path}).")),
        None => parts.push(format!("Источник истины: {source_kind}.")),
    }
    if let Some(path) = primary_file {
        parts.push(format!("Главный подтверждающий артефакт: {path}."));
    }
    if let Some(summary) = retrieval_summary {
        parts.push(format!("Почему это вошло: {summary}"));
    }
    Some(parts.join(" "))
}

pub fn degradation_proof_scenarios(captured_at_epoch_ms: u64) -> Result<Vec<Value>> {
    let base = captured_at_epoch_ms as i64;
    let exact = synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
        project_code: "art",
        namespace_code: "continuity",
        agent_scope: "art::primary",
        session_id: "session-a",
        event_kind: "retrieval_context_pack",
        headline: "exact-scope",
        next_step_hint: "",
        summary: "",
        offset: base,
    });
    let foreign = synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
        project_code: "art",
        namespace_code: "continuity",
        agent_scope: "art::secondary",
        session_id: "session-b",
        event_kind: "retrieval_context_pack",
        headline: "foreign-scope",
        next_step_hint: "",
        summary: "",
        offset: base - 1,
    });
    let exact_selected = select_relevant_events(
        vec![exact.clone(), foreign.clone()],
        "art",
        "continuity",
        "art::primary",
    );
    let foreign_only_selected =
        select_relevant_events(vec![foreign], "art", "continuity", "art::primary");
    let cross_agent_pass = exact_selected.len() == 1
        && exact_selected[0].payload["working_state_event"]["headline"] == json!("exact-scope")
        && foreign_only_selected.is_empty();

    let corrupt_project_selected = select_relevant_events(
        vec![synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art-corrupt",
            namespace_code: "continuity",
            agent_scope: "art::primary",
            session_id: "session-corrupt-project",
            event_kind: "retrieval_context_pack",
            headline: "corrupt-project",
            next_step_hint: "",
            summary: "",
            offset: base - 4,
        })],
        "art",
        "continuity",
        "art::primary",
    );
    let corrupt_namespace_selected = select_relevant_events(
        vec![synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity-corrupt",
            agent_scope: "art::primary",
            session_id: "session-corrupt-namespace",
            event_kind: "retrieval_context_pack",
            headline: "corrupt-namespace",
            next_step_hint: "",
            summary: "",
            offset: base - 5,
        })],
        "art",
        "continuity",
        "art::primary",
    );
    let corrupt_scope_selected = select_relevant_events(
        vec![synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::pr1mary?",
            session_id: "session-corrupt-scope",
            event_kind: "retrieval_context_pack",
            headline: "corrupt-scope",
            next_step_hint: "",
            summary: "",
            offset: base - 6,
        })],
        "art",
        "continuity",
        "art::primary",
    );
    let corrupt_scope_metadata_pass = corrupt_project_selected.is_empty()
        && corrupt_namespace_selected.is_empty()
        && corrupt_scope_selected.is_empty();

    let partial_refresh_events = vec![
        synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-partial-refresh",
            event_kind: "continuity_handoff",
            headline: "Partial refresh handoff",
            next_step_hint: "Finish continuity refresh.",
            summary: "Only the newest handoff landed so far.",
            offset: base - 60_000,
        }),
        synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-partial-refresh",
            event_kind: "retrieval_context_pack",
            headline: "Partial refresh retrieval",
            next_step_hint: "Inspect refresh gap.",
            summary: "Only one supporting retrieval event is available.",
            offset: base - 60_001,
        }),
    ];
    let partial_refresh_bundle = compose_restore_bundle(
        &json!({"code":"art"}),
        &json!({"code":"continuity"}),
        &partial_refresh_events,
    );
    let partial_refresh_restore = &partial_refresh_bundle["working_state_restore"];
    let partial_refresh_pass = partial_refresh_restore["restore_confidence"]
        == json!("preliminary")
        && partial_refresh_restore["is_preliminary"] == json!(true)
        && partial_refresh_restore["current_goal"] == json!("Partial refresh handoff")
        && partial_refresh_restore["state_lineage"]["authoritative_event_kind"]
            == json!("continuity_handoff");

    let stale_events = vec![
        synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-stale",
            event_kind: "continuity_handoff",
            headline: "Stale authoritative handoff",
            next_step_hint: "Refresh continuity.",
            summary: "Old but authoritative handoff.",
            offset: base - 16 * 60 * 1000,
        }),
        synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-stale",
            event_kind: "continuity_handoff",
            headline: "Older stale handoff",
            next_step_hint: "Do older stale thing.",
            summary: "Older stale handoff.",
            offset: base - 16 * 60 * 1000 - 1,
        }),
        synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-stale",
            event_kind: "retrieval_context_pack",
            headline: "Stale retrieval",
            next_step_hint: "Inspect stale state.",
            summary: "Stale retrieval.",
            offset: base - 16 * 60 * 1000 - 2,
        }),
        synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-stale",
            event_kind: "retrieval_context_pack",
            headline: "Older retrieval",
            next_step_hint: "Inspect older state.",
            summary: "Older retrieval.",
            offset: base - 16 * 60 * 1000 - 3,
        }),
    ];
    let stale_bundle = compose_restore_bundle(
        &json!({"code":"art"}),
        &json!({"code":"continuity"}),
        &stale_events,
    );
    let stale_restore = &stale_bundle["working_state_restore"];
    let stale_handoff_pass = stale_restore["restore_freshness_state"] == json!("stale")
        && stale_restore["current_goal"] == json!("Stale authoritative handoff");

    let conflict_events = vec![
        synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-conflict",
            event_kind: "continuity_handoff",
            headline: "Authoritative handoff",
            next_step_hint: "Ship the next change.",
            summary: "Materialized authoritative result.",
            offset: base,
        }),
        synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-conflict",
            event_kind: "continuity_handoff",
            headline: "Older handoff",
            next_step_hint: "Do older thing.",
            summary: "Superseded result.",
            offset: base - 1,
        }),
        synthetic_snapshot_with_kind(SyntheticSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-conflict",
            event_kind: "retrieval_context_pack",
            headline: "Рабочий запрос: current context",
            next_step_hint: "Inspect file.",
            summary: "Attempted retrieval.",
            offset: base - 2,
        }),
    ];
    let conflict_bundle = compose_restore_bundle(
        &json!({"code":"art"}),
        &json!({"code":"continuity"}),
        &conflict_events,
    );
    let conflict_restore = &conflict_bundle["working_state_restore"];
    let working_state_conflict_pass = conflict_restore["state_lineage"]["authoritative_event_kind"]
        == json!("continuity_handoff")
        && conflict_restore["action_state_counts"]["succeeded"] == json!(1)
        && conflict_restore["action_state_counts"]["superseded"] == json!(1)
        && conflict_restore["action_state_counts"]["attempted"] == json!(1);

    Ok(vec![
        json!({
            "class_key": "cross_agent_scope",
            "title": "Чужой рабочий контур агента",
            "status": if cross_agent_pass { "pass" } else { "critical" },
            "reason": if cross_agent_pass {
                "select_relevant_events выбирает exact agent_scope и fail-closed отбрасывает чужой scope без shared fallback."
            } else {
                "working-state selection смешал чужой agent_scope или не отфильтровал foreign-only scope."
            },
            "details": {
                "exact_scope_selected_count": exact_selected.len(),
                "foreign_only_selected_count": foreign_only_selected.len(),
            }
        }),
        json!({
            "class_key": "corrupt_scope_metadata",
            "title": "Битые scope-метаданные",
            "status": if corrupt_scope_metadata_pass { "pass" } else { "critical" },
            "reason": if corrupt_scope_metadata_pass {
                "working-state selection держит exact project/namespace/agent scope и fail-closed отбрасывает битые scope-метаданные без nearest-scope угадывания."
            } else {
                "working-state selection принял битые project/namespace/agent scope-метаданные вместо безопасного пустого результата."
            },
            "details": {
                "corrupt_project_selected_count": corrupt_project_selected.len(),
                "corrupt_namespace_selected_count": corrupt_namespace_selected.len(),
                "corrupt_agent_scope_selected_count": corrupt_scope_selected.len(),
            }
        }),
        json!({
            "class_key": "partial_refresh",
            "title": "Неполный refresh",
            "status": if partial_refresh_pass { "pass" } else { "critical" },
            "reason": if partial_refresh_pass {
                "build_restore_bundle не маскирует неполный refresh под свежий: оставляет restore_confidence = preliminary и явный authoritative lineage."
            } else {
                "restore bundle замаскировал неполный refresh под полноценный свежий restore."
            },
            "details": {
                "events_count": partial_refresh_restore["events_count"].clone(),
                "restore_confidence": partial_refresh_restore["restore_confidence"].clone(),
                "is_preliminary": partial_refresh_restore["is_preliminary"].clone(),
                "current_goal": partial_refresh_restore["current_goal"].clone(),
            }
        }),
        json!({
            "class_key": "stale_handoff",
            "title": "Устаревший handoff",
            "status": if stale_handoff_pass { "pass" } else { "critical" },
            "reason": if stale_handoff_pass {
                "compose_restore_bundle честно помечает устаревший handoff как stale и сохраняет authoritative lineage."
            } else {
                "restore bundle не пометил старый handoff как stale."
            },
            "details": {
                "restore_freshness_state": stale_restore["restore_freshness_state"].clone(),
                "current_goal": stale_restore["current_goal"].clone(),
            }
        }),
        json!({
            "class_key": "working_state_conflict",
            "title": "Конфликт рабочего состояния",
            "status": if working_state_conflict_pass { "pass" } else { "critical" },
            "reason": if working_state_conflict_pass {
                "restore bundle не скрывает конфликт: сохраняет authoritative lineage и явные execution states succeeded/superseded/attempted."
            } else {
                "restore bundle потерял lineage или скрыл conflict execution states."
            },
            "details": {
                "action_state_counts": conflict_restore["action_state_counts"].clone(),
                "state_lineage": conflict_restore["state_lineage"].clone(),
            }
        }),
    ])
}

#[cfg(test)]
pub fn degradation_proof_report(captured_at_epoch_ms: u64) -> Result<Value> {
    let scenarios = degradation_proof_scenarios(captured_at_epoch_ms)?;
    Ok(json!({
        "degradation_verification": {
            "captured_at_epoch_ms": captured_at_epoch_ms,
            "scenarios": scenarios,
        }
    }))
}

fn is_meta_continuity_event(event: &Value) -> bool {
    if event["event_kind"].as_str() != Some("continuity_handoff") {
        return false;
    }
    let headline = event["headline"]
        .as_str()
        .unwrap_or_default()
        .to_lowercase();
    let next_step = event["next_step_hint"]
        .as_str()
        .unwrap_or_default()
        .to_lowercase();
    let summary = event["summary"].as_str().unwrap_or_default().to_lowercase();
    headline.contains("continuity restored")
        || headline.contains("continuity reported")
        || headline.contains("restored and reported for new chat")
        || headline.contains("restored and reported for new clean work surface")
        || next_step.contains("ждать указание пользователя")
        || summary.contains("пользователь спросил, на чем остановились")
        || summary.contains("пользователь спросил, на чём остановились")
        || summary.contains("обязательный startup-path")
}

fn select_relevant_events(
    snapshots: Vec<ObservabilitySnapshotRecord>,
    project_code: &str,
    namespace_code: &str,
    agent_scope: &str,
) -> Vec<ObservabilitySnapshotRecord> {
    let project_events = snapshots
        .into_iter()
        .filter(|snapshot| {
            let node = &snapshot.payload["working_state_event"];
            node["project"]["code"].as_str() == Some(project_code)
                && node["namespace"]["code"].as_str() == Some(namespace_code)
        })
        .collect::<Vec<_>>();
    if project_events.is_empty() {
        return Vec::new();
    }

    let exact_scope = project_events.iter().any(|snapshot| {
        snapshot.payload["working_state_event"]["agent_scope"].as_str() == Some(agent_scope)
    });
    let shared_scope = project_events.iter().any(|snapshot| {
        matches!(
            snapshot.payload["working_state_event"]["agent_scope"].as_str(),
            Some("shared") | None | Some("")
        )
    });

    let scoped = if exact_scope {
        project_events
            .into_iter()
            .filter(|snapshot| {
                snapshot.payload["working_state_event"]["agent_scope"].as_str() == Some(agent_scope)
            })
            .collect::<Vec<_>>()
    } else if shared_scope {
        project_events
            .into_iter()
            .filter(|snapshot| {
                matches!(
                    snapshot.payload["working_state_event"]["agent_scope"].as_str(),
                    Some("shared") | None | Some("")
                )
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    if scoped.is_empty() {
        return scoped;
    }
    let latest_session_id = scoped[0].payload["working_state_event"]["session_id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    if latest_session_id.is_empty() {
        return scoped.into_iter().take(1).collect();
    }
    let mut selected = scoped
        .iter()
        .filter(|snapshot| {
            snapshot.payload["working_state_event"]["session_id"].as_str()
                == Some(latest_session_id.as_str())
        })
        .cloned()
        .collect::<Vec<_>>();
    let selected_has_handoff = selected.iter().any(|snapshot| {
        let event = &snapshot.payload["working_state_event"];
        event["event_kind"].as_str() == Some("continuity_handoff")
            && !is_meta_continuity_event(event)
    });
    if !selected_has_handoff
        && let Some(previous_handoff) = scoped.iter().find(|snapshot| {
            let event = &snapshot.payload["working_state_event"];
            snapshot.payload["working_state_event"]["session_id"].as_str()
                != Some(latest_session_id.as_str())
                && event["event_kind"].as_str() == Some("continuity_handoff")
                && !is_meta_continuity_event(event)
        })
    {
        selected.push(previous_handoff.clone());
    }
    selected
}

fn classify_action_state(
    event: &Value,
    authoritative_event_id: &str,
    latest_recorded_at: u64,
    now_epoch_ms: u64,
) -> &'static str {
    let recorded_at = event["recorded_at_epoch_ms"].as_u64().unwrap_or_default();
    if !authoritative_event_id.is_empty()
        && event["event_id"].as_str() == Some(authoritative_event_id)
        && event["event_kind"].as_str() == Some("continuity_handoff")
    {
        "succeeded"
    } else if event["event_kind"].as_str() == Some("continuity_handoff") {
        "superseded"
    } else if now_epoch_ms.saturating_sub(recorded_at.max(latest_recorded_at)) > 15 * 60 * 1000 {
        "stale"
    } else {
        "attempted"
    }
}

fn collect_action_state_counts(actions: &[Value]) -> Value {
    let mut counts = serde_json::Map::new();
    for action in actions {
        let state = action["execution_state"].as_str().unwrap_or("unknown");
        let next = counts
            .get(state)
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .saturating_add(1);
        counts.insert(state.to_string(), json!(next));
    }
    Value::Object(counts)
}

fn lineage_relation(execution_state: &str) -> &'static str {
    match execution_state {
        "superseded" => "superseded_by",
        "stale" => "stale_support_for",
        _ => "supports",
    }
}

fn summarize_decision_trace(event: &Value) -> Option<Value> {
    let trace = event["decision_trace"].as_object()?;
    let included = trace
        .get("included")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .take(4)
                .map(|item| {
                    json!({
                        "strategy": item["strategy"],
                        "count": item["count"],
                        "reason": item["reason"],
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let not_included = trace
        .get("not_included")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .take(4)
                .map(|item| {
                    json!({
                        "strategy": item["strategy"],
                        "reason": item["reason"],
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    Some(json!({
        "event_id": event["event_id"],
        "headline": event["headline"],
        "query": event["query"],
        "recorded_at_epoch_ms": event["recorded_at_epoch_ms"],
        "scope": trace.get("scope").cloned().unwrap_or(Value::Null),
        "selection_priority": trace.get("selection_priority").cloned().unwrap_or(Value::Null),
        "included": included,
        "not_included": not_included,
        "semantic_guard": trace.get("semantic_guard").cloned().unwrap_or(Value::Null),
    }))
}

fn decision_trace_strategy_label(strategy: &str) -> &str {
    match strategy {
        "exact_documents" => "точные совпадения",
        "symbol_hits" => "совпадения по символам",
        "lexical_chunks" => "текстовые фрагменты",
        "semantic_chunks" => "смысловые фрагменты",
        _ => strategy,
    }
}

fn decision_trace_summary(trace: Option<&Value>, key: &str) -> Option<String> {
    let items = trace?.get(key)?.as_array()?;
    let parts = items
        .iter()
        .take(3)
        .filter_map(|item| {
            let reason = item["reason"].as_str()?.trim();
            if reason.is_empty() {
                return None;
            }
            let strategy =
                decision_trace_strategy_label(item["strategy"].as_str().unwrap_or_default());
            let count = item["count"].as_u64();
            Some(match count {
                Some(value) if value > 0 => format!("{strategy} ({value}) — {reason}"),
                _ => format!("{strategy} — {reason}"),
            })
        })
        .collect::<Vec<_>>();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" • "))
    }
}

async fn resolve_session_id(
    db: &Client,
    project_code: &str,
    namespace_code: &str,
    agent_scope: &str,
    recorded_at_epoch_ms: u64,
) -> Result<String> {
    let snapshots = postgres::list_observability_snapshots_by_kind_for_scope_index_only(
        db,
        WORKING_STATE_EVENT_KIND,
        project_code,
        namespace_code,
        Some(60),
    )
    .await?;
    let events = select_relevant_events(snapshots, project_code, namespace_code, agent_scope);
    if let Some(latest) = events.first() {
        let node = &latest.payload["working_state_event"];
        let latest_recorded = node["recorded_at_epoch_ms"]
            .as_u64()
            .unwrap_or(latest.created_at_epoch_ms.max(0) as u64);
        if recorded_at_epoch_ms.saturating_sub(latest_recorded) <= SESSION_GAP_MS
            && let Some(session_id) = node["session_id"]
                .as_str()
                .filter(|value| !value.is_empty())
        {
            return Ok(session_id.to_string());
        }
    }
    Ok(format!(
        "{}::{}::{}",
        project_code, agent_scope, recorded_at_epoch_ms
    ))
}

#[cfg(test)]
pub(crate) fn current_agent_scope_for(project_code: &str, namespace_code: &str) -> String {
    current_agent_scope_for_result(project_code, namespace_code)
        .unwrap_or_else(|_| format!("{project_code}::{namespace_code}::default"))
}

pub(crate) fn current_agent_scope_for_result(
    project_code: &str,
    namespace_code: &str,
) -> Result<String> {
    let mut selected: Option<(&'static str, String)> = None;
    for key in AGENT_SCOPE_ALIAS_ENV_KEYS {
        if let Ok(value) = env::var(key) {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((selected_key, selected_value)) = selected.as_ref() {
                if selected_value != trimmed {
                    anyhow::bail!(
                        "conflicting agent scope aliases: {selected_key}='{}' and {key}='{}' differ",
                        selected_value,
                        trimmed
                    );
                }
            } else {
                selected = Some((key, trimmed.to_string()));
            }
        }
    }
    if let Some((_, value)) = selected {
        return Ok(value);
    }
    if let Some(&key) = ENV_AGENT_SCOPE_KEYS.last() {
        if let Ok(value) = env::var(key) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_string());
            }
        }
    }
    Ok(format!("{project_code}::{namespace_code}::default"))
}

const ENV_AGENT_SCOPE_KEYS: &[&str] = &[
    "AMAI_AGENT_SCOPE",
    "CODEX_AGENT_SCOPE",
    "AMAI_CLIENT_SCOPE",
    "AMAI_AGENT_CODE",
];
const AGENT_SCOPE_ALIAS_ENV_KEYS: &[&str] =
    &["AMAI_AGENT_SCOPE", "CODEX_AGENT_SCOPE", "AMAI_CLIENT_SCOPE"];

struct SyntheticSnapshotSpec<'a> {
    project_code: &'a str,
    namespace_code: &'a str,
    agent_scope: &'a str,
    session_id: &'a str,
    event_kind: &'a str,
    headline: &'a str,
    next_step_hint: &'a str,
    summary: &'a str,
    offset: i64,
}

fn synthetic_snapshot_with_kind(spec: SyntheticSnapshotSpec<'_>) -> ObservabilitySnapshotRecord {
    ObservabilitySnapshotRecord {
        snapshot_id: Uuid::new_v4(),
        snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
        payload: json!({
            "working_state_event": {
                "event_id": format!("{}-{}", spec.headline, spec.offset),
                "project": { "code": spec.project_code },
                "namespace": { "code": spec.namespace_code },
                "agent_scope": spec.agent_scope,
                "session_id": spec.session_id,
                "event_kind": spec.event_kind,
                "source_kind": "synthetic_degradation_proof",
                "headline": spec.headline,
                "next_step_hint": spec.next_step_hint,
                "summary": spec.summary,
                "local_path": "/tmp/degradation-proof",
                "recorded_at_epoch_ms": spec.offset,
            }
        }),
        created_at_epoch_ms: spec.offset,
    }
}

fn resolved_thread_id_with_candidates(
    explicit_thread_id_hint: Option<&str>,
    env_thread_id: Option<&str>,
    repo_preferred_thread_id: Option<&str>,
) -> Option<String> {
    explicit_thread_id_hint
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| {
            env_thread_id
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
        .or_else(|| {
            repo_preferred_thread_id
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
}

fn resolved_live_thread_id_with_candidates(
    explicit_thread_id_hint: Option<&str>,
    env_thread_id: Option<&str>,
) -> Option<String> {
    explicit_thread_id_hint
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| {
            env_thread_id
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
}

fn resolve_execctl_live_thread_id_checked(
    explicit_thread_id_hint: Option<&str>,
) -> Result<Option<String>> {
    let env_thread_id = crate::thread_binding::current_thread_id_result()?;
    Ok(resolved_live_thread_id_with_candidates(
        explicit_thread_id_hint,
        env_thread_id.as_deref(),
    ))
}

fn resolve_thread_id_for_project_repo_root_checked(
    repo_root: &str,
    explicit_thread_id_hint: Option<&str>,
) -> Result<Option<String>> {
    let env_thread_id = crate::thread_binding::current_thread_id_result()?;
    let repo_preferred_thread_id = if repo_root.trim().is_empty() {
        None
    } else {
        codex_threads::preferred_thread_id_for_repo(repo_root)
            .ok()
            .flatten()
    };
    Ok(resolved_thread_id_with_candidates(
        explicit_thread_id_hint,
        env_thread_id.as_deref(),
        repo_preferred_thread_id.as_deref(),
    ))
}

fn project_json(project: &ProjectRecord) -> Value {
    json!({
        "code": project.code,
        "display_name": project.display_name,
        "repo_root": project.repo_root,
        "visibility_scope": project.visibility_scope,
    })
}

fn namespace_json(namespace: &NamespaceRecord) -> Value {
    json!({
        "code": namespace.code,
        "display_name": namespace.display_name,
        "retrieval_mode": namespace.retrieval_mode,
    })
}

#[derive(Debug, Clone, Serialize)]
struct ProjectSummary {
    code: String,
    display_name: String,
    repo_root: String,
}

#[derive(Debug, Clone, Serialize)]
struct NamespaceSummary {
    code: String,
    display_name: String,
}

fn extract_active_files_from_context_pack(payload: &Value) -> Vec<String> {
    let retrieval = &payload["retrieval"];
    let mut active_files = Vec::new();
    for key in [
        "exact_documents",
        "symbol_hits",
        "lexical_chunks",
        "semantic_chunks",
    ] {
        if let Some(items) = retrieval[key].as_array() {
            for item in items {
                if let Some(path) = item["relative_path"]
                    .as_str()
                    .filter(|value| !value.is_empty())
                {
                    push_unique(&mut active_files, path.to_string());
                } else if let Some(path) = item["provenance"]["path"]
                    .as_str()
                    .filter(|value| !value.is_empty())
                {
                    push_unique(&mut active_files, path.to_string());
                }
                if active_files.len() >= MAX_ACTIVE_FILES {
                    return active_files;
                }
            }
        }
    }
    if active_files.is_empty() {
        for path in payload["cache_reuse_reference"]["active_files"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if let Some(path) = path.as_str().filter(|value| !value.is_empty()) {
                push_unique(&mut active_files, path.to_string());
            }
            if active_files.len() >= MAX_ACTIVE_FILES {
                return active_files;
            }
        }
    }
    active_files
}

fn extract_visible_projects(value: Option<&Value>) -> Vec<String> {
    let mut visible = Vec::new();
    let Some(items) = value.and_then(Value::as_array) else {
        return visible;
    };
    for item in items {
        if let Some(project_code) = item["project_code"]
            .as_str()
            .filter(|value| !value.is_empty())
        {
            push_unique(&mut visible, project_code.to_string());
        }
    }
    visible
}

fn derive_retrieval_hypothesis(payload: &Value) -> Option<String> {
    let active_files = extract_active_files_from_context_pack(payload);
    if active_files.is_empty() {
        None
    } else {
        Some(format!(
            "Вероятный рабочий контекст сейчас лежит в: {}",
            active_files
                .into_iter()
                .take(3)
                .collect::<Vec<_>>()
                .join(", ")
        ))
    }
}

fn derive_retrieval_next_step(active_files: &[String], target_kind: &str) -> String {
    if let Some(path) = active_files.first() {
        format!("Откройте {} и продолжайте работу от этого артефакта.", path)
    } else {
        format!(
            "Уточните запрос или задайте follow-up, если текущий {} ещё не дал нужный контекст.",
            target_kind
        )
    }
}

fn derive_pending_return_queue(
    restore_node: Option<&Value>,
    new_headline: &str,
    new_next_step: &str,
    queued_at_epoch_ms: u64,
    resolve_current_goal: bool,
    resolved_headlines: &[String],
    resolved_task_ids: &[String],
) -> Vec<Value> {
    let mut queue = restore_node
        .and_then(|node| node["pending_return_queue"].as_array())
        .cloned()
        .unwrap_or_default();
    let resumed_pending_return_task_id = restore_node
        .and_then(|node| infer_resumed_pending_return_task_id(node, new_headline, new_next_step));
    if let Some(task_id) = resumed_pending_return_task_id {
        prune_resolved_pending_return_items(&mut queue, &[], &[task_id]);
    }
    prune_resolved_pending_return_items(&mut queue, resolved_headlines, resolved_task_ids);
    let Some(node) = restore_node else {
        return queue;
    };
    let previous_goal = node["current_goal"]
        .as_str()
        .filter(|value| !value.is_empty())
        .unwrap_or_default();
    let previous_next_step = node["next_step"]
        .as_str()
        .map(normalize_next_step_hint)
        .unwrap_or_default();
    let previous_authoritative_event_id = node["state_lineage"]["authoritative_event_id"]
        .as_str()
        .unwrap_or_default();
    let previous_task_id = task_id_for_authoritative_event(previous_authoritative_event_id);
    if !is_meaningful_pending_return_headline(previous_goal)
        || previous_goal == new_headline
        || resolve_current_goal
        || resolved_pending_return_headline_matches(previous_goal, resolved_headlines)
        || resolved_pending_return_task_id_matches(
            previous_task_id.as_deref(),
            previous_authoritative_event_id,
            resolved_task_ids,
        )
    {
        return queue;
    }
    let candidate = json!({
        "task_id": previous_task_id,
        "headline": previous_goal,
        "next_step": previous_next_step,
        "queued_at_epoch_ms": queued_at_epoch_ms,
        "queued_reason": "interrupted_by_new_handoff",
        "resume_state": "pending_return",
        "authoritative_event_id": node["state_lineage"]["authoritative_event_id"],
        "authoritative_event_kind": node["state_lineage"]["authoritative_event_kind"],
        "authoritative_local_path": node["state_lineage"]["authoritative_local_path"],
    });
    prepend_pending_return_item(&mut queue, candidate);
    queue.truncate(MAX_PENDING_RETURN_QUEUE);
    queue
}

fn infer_resumed_pending_return_task_id(
    restore_node: &Value,
    new_headline: &str,
    new_next_step: &str,
) -> Option<String> {
    let headline = new_headline.trim();
    if headline.is_empty() {
        return None;
    }
    let normalized_new_next_step = normalize_next_step_hint(new_next_step);
    let pending_items = restore_node["pending_return_queue"].as_array()?;
    let exact_matches = pending_items
        .iter()
        .filter(|item| {
            item["headline"].as_str().map(str::trim) == Some(headline)
                && normalize_next_step_hint(item["next_step"].as_str().unwrap_or_default())
                    == normalized_new_next_step
        })
        .collect::<Vec<_>>();
    if exact_matches.len() == 1 {
        return pending_return_item_task_id(exact_matches[0]);
    }
    let headline_matches = pending_items
        .iter()
        .filter(|item| item["headline"].as_str().map(str::trim) == Some(headline))
        .collect::<Vec<_>>();
    if headline_matches.len() == 1 {
        return pending_return_item_task_id(headline_matches[0]);
    }
    None
}

fn pending_return_item_task_id(item: &Value) -> Option<String> {
    item["task_id"]
        .as_str()
        .and_then(normalize_resolved_task_id)
        .or_else(|| {
            task_id_for_authoritative_event(
                item["authoritative_event_id"].as_str().unwrap_or_default(),
            )
        })
}

fn resolved_pending_return_headline_matches(value: &str, resolved_headlines: &[String]) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty()
        && resolved_headlines
            .iter()
            .map(|item| item.trim())
            .filter(|item| !item.is_empty())
            .any(|item| item == trimmed)
}

fn normalize_resolved_task_id(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(stripped) = trimmed.strip_prefix("task::") {
        let stripped = stripped.trim();
        if stripped.is_empty() {
            None
        } else {
            Some(format!("task::{stripped}"))
        }
    } else {
        Some(format!("task::{trimmed}"))
    }
}

fn task_id_for_authoritative_event(event_id: &str) -> Option<String> {
    let trimmed = event_id.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(format!("task::{trimmed}"))
    }
}

fn resolved_pending_return_task_id_matches(
    task_id: Option<&str>,
    authoritative_event_id: &str,
    resolved_task_ids: &[String],
) -> bool {
    let Some(candidate_task_id) = task_id
        .and_then(normalize_resolved_task_id)
        .or_else(|| task_id_for_authoritative_event(authoritative_event_id))
    else {
        return false;
    };
    resolved_task_ids.iter().any(|item| {
        normalize_resolved_task_id(item)
            .as_deref()
            .is_some_and(|value| value == candidate_task_id)
    })
}

fn prune_resolved_pending_return_items(
    queue: &mut Vec<Value>,
    resolved_headlines: &[String],
    resolved_task_ids: &[String],
) {
    if resolved_headlines.is_empty() && resolved_task_ids.is_empty() {
        return;
    }
    queue.retain(|item| {
        !resolved_pending_return_headline_matches(
            item["headline"].as_str().unwrap_or_default(),
            resolved_headlines,
        ) && !resolved_pending_return_task_id_matches(
            item["task_id"].as_str(),
            item["authoritative_event_id"].as_str().unwrap_or_default(),
            resolved_task_ids,
        )
    });
}

fn extract_pending_return_queue(
    authoritative_event: &Value,
    fallback_epoch_ms: u64,
    current_goal: &str,
    current_next_step: &str,
) -> Value {
    let mut queue = authoritative_event["pending_return_queue"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    queue.retain(|item| {
        let headline = item["headline"].as_str().unwrap_or_default();
        let next_step = item["next_step"].as_str().unwrap_or_default();
        is_meaningful_pending_return_headline(headline)
            && !(headline == current_goal
                && normalize_next_step_hint(next_step)
                    == normalize_next_step_hint(current_next_step))
    });
    for item in &mut queue {
        if item["queued_at_epoch_ms"].is_null() {
            item["queued_at_epoch_ms"] = json!(fallback_epoch_ms);
        }
        if item["task_id"].is_null()
            && let Some(task_id) = task_id_for_authoritative_event(
                item["authoritative_event_id"].as_str().unwrap_or_default(),
            )
        {
            item["task_id"] = json!(task_id);
        }
        if item["resume_state"].is_null() {
            item["resume_state"] = json!("pending_return");
        }
        if item["queued_reason"].is_null() {
            item["queued_reason"] = json!("interrupted_by_new_handoff");
        }
    }
    queue.truncate(MAX_PENDING_RETURN_QUEUE);
    Value::Array(queue)
}

fn required_task_refs_result(status: &str, reason: &str, refs: Vec<Value>, source: Value) -> Value {
    json!({
        "version": "required-task-refs-v1",
        "status": status,
        "reason": reason,
        "count": refs.len(),
        "source": source,
        "refs": refs,
        "graph_validation": {
            "status": "not_checked",
            "reason": "task_graph_projection_not_run",
            "truth_claim": false,
        },
        "truth_claim": status == "resolved",
    })
}

fn set_required_task_refs_graph_validation(
    restore: &mut serde_json::Map<String, Value>,
    status: &str,
    reason: &str,
) {
    let mut integrity = restore
        .get("required_task_refs_integrity")
        .cloned()
        .filter(Value::is_object)
        .unwrap_or_else(|| {
            required_task_refs_result(
                "blocked",
                "required_task_refs_integrity_missing",
                Vec::new(),
                Value::Null,
            )
        });
    integrity["graph_validation"] = json!({
        "status": status,
        "reason": reason,
        "validated_required_task_refs_count": restore["required_task_refs"]
            .as_array()
            .map_or(0, Vec::len),
        "source_truth_tables": ["ami.task_nodes", "ami.task_events"],
        "truth_claim": false,
    });
    restore.insert("required_task_refs_integrity".to_string(), integrity.clone());
    if let Some(contract) = restore
        .get_mut("execctl_resume_contract")
        .and_then(Value::as_object_mut)
    {
        contract.insert("required_task_refs_integrity".to_string(), integrity);
    }
}

fn derive_required_task_refs_from_pending_queue(
    authoritative_event: &Value,
    pending_return_queue: &Value,
    explicit_required_task_set: &[String],
    events: &[ObservabilitySnapshotRecord],
    project_code: &str,
    namespace_code: &str,
) -> Value {
    let Some(queue) = pending_return_queue.as_array().filter(|items| !items.is_empty()) else {
        return required_task_refs_result(
            "not_required",
            "pending_return_queue_empty",
            Vec::new(),
            Value::Null,
        );
    };

    let parent_ref = &queue[0];
    let parent_task_id = parent_ref["task_id"]
        .as_str()
        .and_then(normalize_resolved_task_id);
    let parent_event_id = parent_ref["authoritative_event_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let Some(parent_task_id) = parent_task_id else {
        return required_task_refs_result(
            "blocked",
            "required_return_parent_task_id_missing_or_invalid",
            Vec::new(),
            json!({"queue_head": parent_ref}),
        );
    };
    let Some(parent_event_id) = parent_event_id else {
        return required_task_refs_result(
            "blocked",
            "required_return_parent_event_id_missing",
            Vec::new(),
            json!({"parent_task_id": parent_task_id, "queue_head": parent_ref}),
        );
    };
    if parent_task_id != format!("task::{parent_event_id}") {
        return required_task_refs_result(
            "blocked",
            "required_return_parent_task_event_identity_mismatch",
            Vec::new(),
            json!({
                "parent_task_id": parent_task_id,
                "parent_event_id": parent_event_id,
                "queue_head": parent_ref,
            }),
        );
    }

    let linked_parent_events = events
        .iter()
        .map(|snapshot| &snapshot.payload["working_state_event"])
        .filter(|event| event["event_id"].as_str() == Some(parent_event_id))
        .collect::<Vec<_>>();
    if linked_parent_events.len() != 1 {
        return required_task_refs_result(
            "blocked",
            if linked_parent_events.is_empty() {
                "required_return_parent_authoritative_event_missing"
            } else {
                "required_return_parent_authoritative_event_ambiguous"
            },
            Vec::new(),
            json!({
                "parent_task_id": parent_task_id,
                "parent_event_id": parent_event_id,
                "matches": linked_parent_events.len(),
            }),
        );
    }

    let parent_event = linked_parent_events[0];
    let parent_event_kind = parent_event["event_kind"].as_str().unwrap_or_default();
    let current_scope = authoritative_event["agent_scope"].as_str().unwrap_or_default();
    let parent_scope = parent_event["agent_scope"].as_str().unwrap_or_default();
    let parent_headline = parent_event["headline"].as_str().unwrap_or_default().trim();
    let queued_headline = parent_ref["headline"].as_str().unwrap_or_default().trim();
    let parent_next_step = normalize_next_step_hint(
        parent_event["next_step_hint"].as_str().unwrap_or_default(),
    );
    let queued_next_step =
        normalize_next_step_hint(parent_ref["next_step"].as_str().unwrap_or_default());
    if parent_event_kind != "continuity_handoff"
        || parent_ref["authoritative_event_kind"].as_str() != Some(parent_event_kind)
        || parent_event["project"]["code"].as_str() != Some(project_code)
        || parent_event["namespace"]["code"].as_str() != Some(namespace_code)
        || current_scope.is_empty()
        || parent_scope != current_scope
        || parent_headline.is_empty()
        || parent_headline != queued_headline
        || parent_next_step.is_empty()
        || parent_next_step != queued_next_step
    {
        return required_task_refs_result(
            "blocked",
            "required_return_parent_event_identity_or_payload_mismatch",
            Vec::new(),
            json!({
                "parent_task_id": parent_task_id,
                "parent_event_id": parent_event_id,
                "expected_project": project_code,
                "observed_project": parent_event["project"]["code"],
                "expected_namespace": namespace_code,
                "observed_namespace": parent_event["namespace"]["code"],
                "expected_scope": current_scope,
                "observed_scope": parent_scope,
                "expected_headline": queued_headline,
                "observed_headline": parent_headline,
            }),
        );
    }

    let Some(child_items) = parent_event["pending_return_queue"].as_array() else {
        if !explicit_required_task_set.is_empty() {
            return required_task_refs_result(
                "not_required",
                "linked_parent_has_no_structured_child_queue_but_explicit_task_set_exists",
                Vec::new(),
                json!({"parent_task_id": parent_task_id, "parent_event_id": parent_event_id}),
            );
        }
        return required_task_refs_result(
            "blocked",
            "required_return_parent_child_queue_missing",
            Vec::new(),
            json!({"parent_task_id": parent_task_id, "parent_event_id": parent_event_id}),
        );
    };
    if child_items.is_empty() {
        if !explicit_required_task_set.is_empty() {
            return required_task_refs_result(
                "not_required",
                "linked_parent_child_queue_empty_but_explicit_task_set_exists",
                Vec::new(),
                json!({"parent_task_id": parent_task_id, "parent_event_id": parent_event_id}),
            );
        }
        return required_task_refs_result(
            "blocked",
            "required_return_parent_child_queue_empty",
            Vec::new(),
            json!({"parent_task_id": parent_task_id, "parent_event_id": parent_event_id}),
        );
    }

    let mut refs = Vec::with_capacity(child_items.len());
    let mut seen_task_ids = BTreeSet::new();
    let mut seen_event_ids = BTreeSet::new();
    for (index, item) in child_items.iter().enumerate() {
        let task_id = item["task_id"]
            .as_str()
            .and_then(normalize_resolved_task_id);
        let event_id = item["authoritative_event_id"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let Some(task_id) = task_id else {
            return required_task_refs_result(
                "blocked",
                "required_task_child_id_missing_or_invalid",
                Vec::new(),
                json!({"parent_task_id": parent_task_id, "parent_event_id": parent_event_id, "queue_index": index}),
            );
        };
        let Some(event_id) = event_id else {
            return required_task_refs_result(
                "blocked",
                "required_task_child_authoritative_event_id_missing",
                Vec::new(),
                json!({"parent_task_id": parent_task_id, "parent_event_id": parent_event_id, "child_task_id": task_id, "queue_index": index}),
            );
        };
        if task_id != format!("task::{event_id}") {
            return required_task_refs_result(
                "blocked",
                "required_task_child_task_event_identity_mismatch",
                Vec::new(),
                json!({"parent_task_id": parent_task_id, "parent_event_id": parent_event_id, "child_task_id": task_id, "child_event_id": event_id, "queue_index": index}),
            );
        }
        let headline = item["headline"].as_str().unwrap_or_default().trim();
        let next_step = item["next_step"].as_str().unwrap_or_default().trim();
        if !is_meaningful_pending_return_headline(headline) || next_step.is_empty() {
            return required_task_refs_result(
                "blocked",
                "required_task_child_payload_incomplete",
                Vec::new(),
                json!({"parent_task_id": parent_task_id, "parent_event_id": parent_event_id, "child_task_id": task_id, "child_event_id": event_id, "queue_index": index}),
            );
        }
        if !seen_task_ids.insert(task_id.clone()) || !seen_event_ids.insert(event_id.to_string()) {
            return required_task_refs_result(
                "blocked",
                "required_task_child_identity_duplicate",
                Vec::new(),
                json!({"parent_task_id": parent_task_id, "parent_event_id": parent_event_id, "child_task_id": task_id, "child_event_id": event_id, "queue_index": index}),
            );
        }
        refs.push(json!({
            "task_id": task_id,
            "authoritative_event_id": event_id,
            "headline": headline,
            "next_step": next_step,
            "sequence": index + 1,
            "queued_at_epoch_ms": item["queued_at_epoch_ms"],
            "resume_state": item["resume_state"].as_str().unwrap_or("pending_return"),
            "queued_reason": item["queued_reason"].as_str().unwrap_or("interrupted_by_new_handoff"),
            "source_parent_task_id": parent_task_id,
            "source_parent_event_id": parent_event_id,
            "source_parent_kind": parent_event_kind,
            "source_kind": "linked_authoritative_handoff_pending_return_queue",
            "truth_claim": false,
        }));
    }

    required_task_refs_result(
        "resolved",
        "exact_linked_parent_handoff_pending_return_queue",
        refs,
        json!({
            "parent_task_id": parent_task_id,
            "parent_event_id": parent_event_id,
            "parent_headline": parent_headline,
            "parent_next_step": parent_next_step,
            "parent_scope": parent_scope,
        }),
    )
}

fn prepend_pending_return_item(queue: &mut Vec<Value>, candidate: Value) {
    let candidate_event_id = candidate["authoritative_event_id"]
        .as_str()
        .unwrap_or_default();
    let candidate_headline = candidate["headline"].as_str().unwrap_or_default();
    let candidate_next_step = candidate["next_step"].as_str().unwrap_or_default();
    queue.retain(|item| {
        let item_event_id = item["authoritative_event_id"].as_str().unwrap_or_default();
        let item_headline = item["headline"].as_str().unwrap_or_default();
        let item_next_step = item["next_step"].as_str().unwrap_or_default();
        if !candidate_event_id.is_empty() && item_event_id == candidate_event_id {
            return false;
        }
        !(item_headline == candidate_headline && item_next_step == candidate_next_step)
    });
    queue.insert(0, candidate);
}

fn semantic_handoff_replay_previous_binding(
    previous_restore: Option<&Value>,
    local_path: &str,
) -> Option<(String, Option<Uuid>)> {
    let restore = previous_restore?.get("working_state_restore")?;
    if restore["state_lineage"]["authoritative_event_kind"].as_str() != Some("continuity_handoff") {
        return None;
    }
    if restore["state_lineage"]["authoritative_local_path"].as_str() != Some(local_path) {
        return None;
    }
    let authoritative_event_id = restore["state_lineage"]["authoritative_event_id"]
        .as_str()
        .filter(|value| !value.trim().is_empty())?
        .to_string();
    let source_snapshot_id = restore["state_lineage"]["source_snapshot_id"]
        .as_str()
        .and_then(|value| Uuid::parse_str(value).ok());
    Some((authoritative_event_id, source_snapshot_id))
}

fn semantic_handoff_replay_authoritative_event(
    restore: &Value,
    authoritative_event_id: &str,
    local_path: &str,
    recorded_at_epoch_ms: u64,
) -> Value {
    let summary = restore["recent_actions"]
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item["summary"].as_str())
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            restore["last_results_summary"]
                .as_str()
                .filter(|value| !value.trim().is_empty())
        })
        .unwrap_or("Зафиксирован handoff.")
        .to_string();
    json!({
        "event_id": authoritative_event_id,
        "event_kind": "continuity_handoff",
        "source_kind": "continuity_handoff",
        "recorded_at_epoch_ms": recorded_at_epoch_ms,
        "headline": restore["current_goal"].clone(),
        "next_step_hint": restore["next_step"].clone(),
        "agent_scope": restore["agent_scope"].clone(),
        "thread_id": restore["thread_id"].clone(),
        "session_id": restore["session_id"].clone(),
        "turn_id": restore["turn_id"].clone(),
        "summary": summary,
        "active_files": restore["active_files"].clone(),
        "visible_projects": restore["visible_projects"].clone(),
        "query": restore["query"].clone(),
        "query_type": restore["query_type"].clone(),
        "current_hypothesis": restore["current_hypothesis"].clone(),
        "rejected_hypotheses": restore["rejected_hypotheses"].clone(),
        "open_questions": restore["open_questions"].clone(),
        "materialized_notes": restore["materialized_notes"].clone(),
        "pending_return_queue": restore["pending_return_queue"].clone(),
        "client_budget_target_percent": restore["client_budget_target_percent"].clone(),
        "last_command": restore["last_command"].clone(),
        "last_results_summary": restore["last_results_summary"].clone(),
        "local_path": local_path,
    })
}

pub(crate) fn handoff_semantic_replay_matches_previous_restore(
    previous_restore: Option<&Value>,
    local_path: &str,
    headline: &str,
    next_step: &str,
    details: &str,
    queued_at_epoch_ms: u64,
    resolve_current_goal: bool,
    resolved_headlines: &[String],
    resolved_task_ids: &[String],
) -> bool {
    if resolve_current_goal || !resolved_headlines.is_empty() || !resolved_task_ids.is_empty() {
        continuity_profile_log(
            "handoff.semantic_replay.reject",
            0,
            "reason=resolved_or_force_resolve",
        );
        return false;
    }
    let Some(restore) = previous_restore.and_then(|value| value.get("working_state_restore"))
    else {
        continuity_profile_log(
            "handoff.semantic_replay.reject",
            0,
            "reason=missing_previous_restore",
        );
        return false;
    };
    let Some((_authoritative_event_id, _source_snapshot_id)) =
        semantic_handoff_replay_previous_binding(previous_restore, local_path)
    else {
        continuity_profile_log(
            "handoff.semantic_replay.reject",
            0,
            "reason=missing_previous_binding",
        );
        return false;
    };
    let normalized_next_step = normalize_next_step_hint(next_step);
    let expected_pending_return_queue = json!(derive_pending_return_queue(
        Some(restore),
        headline,
        &normalized_next_step,
        queued_at_epoch_ms,
        resolve_current_goal,
        resolved_headlines,
        resolved_task_ids,
    ));
    let expected_active_files = json!(extract_paths_from_text(details));
    let expected_open_questions = json!(derive_open_questions(details));
    let expected_materialized_notes = json!(extract_materialized_notes(details));
    let expected_required_task_set = json!(extract_required_task_set(details));
    let expected_current_hypothesis = extract_first_question(details)
        .filter(|value| !value.trim().is_empty())
        .map(|value| value.to_string());
    let current_hypothesis = restore["current_hypothesis"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .map(ToOwned::to_owned);
    let restore_current_goal = restore["current_goal"]
        .as_str()
        .filter(|value| !value.trim().is_empty());
    let restore_next_step = restore["next_step"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .map(normalize_next_step_hint);
    let recent_action_matches = restore["recent_actions"]
        .as_array()
        .and_then(|items| items.first())
        .is_some_and(|item| {
            item["event_kind"].as_str() == Some("continuity_handoff")
                && item["headline"].as_str() == Some(headline)
                && item["execution_state"].as_str() == Some("succeeded")
        });

    let matched = restore_current_goal == Some(headline)
        && restore_next_step.as_deref() == Some(normalized_next_step.as_str())
        && restore["pending_return_queue"] == expected_pending_return_queue
        && restore["active_files"] == expected_active_files
        && restore["open_questions"] == expected_open_questions
        && restore["materialized_notes"] == expected_materialized_notes
        && restore["required_task_set"] == expected_required_task_set
        && current_hypothesis == expected_current_hypothesis
        && recent_action_matches;
    if !matched {
        continuity_profile_log(
            "handoff.semantic_replay.reject",
            0,
            &format!(
                "reason=field_mismatch goal={} next_step={} pending={} active_files={} open_questions={} notes={} required_task_set={} hypothesis={} recent_action={}",
                restore_current_goal == Some(headline),
                restore_next_step.as_deref() == Some(normalized_next_step.as_str()),
                restore["pending_return_queue"] == expected_pending_return_queue,
                restore["active_files"] == expected_active_files,
                restore["open_questions"] == expected_open_questions,
                restore["materialized_notes"] == expected_materialized_notes,
                restore["required_task_set"] == expected_required_task_set,
                current_hypothesis == expected_current_hypothesis,
                recent_action_matches,
            ),
        );
    }
    matched
}

fn is_meaningful_pending_return_headline(value: &str) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty()
        && trimmed != "ещё нет данных"
        && trimmed != "Продолжить активную рабочую линию"
}

fn summarize_pending_return_queue(value: &Value) -> Option<String> {
    let items = value.as_array()?;
    let rendered = items
        .iter()
        .filter_map(|item| {
            let headline = item["headline"].as_str().unwrap_or_default();
            if !is_meaningful_pending_return_headline(headline) {
                None
            } else {
                Some(collapse_human_text(headline, 72))
            }
        })
        .collect::<Vec<_>>();
    if rendered.is_empty() {
        None
    } else {
        let more = rendered.len().saturating_sub(1);
        let mut summary = format!("pending_return({}): {}", rendered.len(), rendered[0]);
        if more > 0 {
            summary.push_str(&format!("; +{more} more"));
        }
        Some(summary)
    }
}

fn build_project_task_tree(
    project: &Value,
    namespace: &Value,
    authoritative_event: &Value,
    current_goal: &str,
    current_next_step: &str,
    pending_return_queue: &Value,
) -> Value {
    let project_code = project["code"].as_str().unwrap_or_default();
    let namespace_code = namespace["code"].as_str().unwrap_or_default();
    let root_task_id = format!("{project_code}::{namespace_code}::open-task-root");
    let active_event_id = authoritative_event["event_id"].as_str().unwrap_or_default();
    let active_task_id = if active_event_id.is_empty() {
        format!("{root_task_id}::active")
    } else {
        format!("task::{active_event_id}")
    };
    let active_recorded_at = authoritative_event["recorded_at_epoch_ms"].as_u64();
    let active_source_kind = authoritative_event["source_kind"]
        .as_str()
        .unwrap_or("working_state_restore");
    let mut nodes = vec![json!({
        "task_id": active_task_id,
        "parent_task_id": root_task_id,
        "task_role": "active",
        "task_state": "active",
        "resume_state": "active",
        "headline": current_goal,
        "next_step": current_next_step,
        "authoritative_event_id": active_event_id,
        "recorded_at_epoch_ms": active_recorded_at,
        "source_kind": active_source_kind,
    })];
    let mut edges = vec![json!({
        "from_task_id": root_task_id,
        "to_task_id": nodes[0]["task_id"].clone(),
        "relation": "tracks_open_task",
        "priority_rank": 0,
    })];

    if let Some(items) = pending_return_queue.as_array() {
        for (index, item) in items.iter().enumerate() {
            let pending_event_id = item["authoritative_event_id"].as_str().unwrap_or_default();
            let task_id = if pending_event_id.is_empty() {
                format!("{root_task_id}::pending-return-{}", index + 1)
            } else {
                format!("task::{pending_event_id}")
            };
            let priority_rank = (index + 1) as u64;
            nodes.push(json!({
                "task_id": task_id,
                "parent_task_id": root_task_id,
                "task_role": "pending_return",
                "task_state": "suspended",
                "resume_state": item["resume_state"].as_str().unwrap_or("pending_return"),
                "headline": item["headline"].as_str().unwrap_or_default(),
                "next_step": item["next_step"].as_str().unwrap_or_default(),
                "authoritative_event_id": pending_event_id,
                "queued_at_epoch_ms": item["queued_at_epoch_ms"].as_u64(),
                "queued_reason": item["queued_reason"].as_str().unwrap_or("interrupted_by_new_handoff"),
                "source_kind": "pending_return_queue",
            }));
            edges.push(json!({
                "from_task_id": root_task_id,
                "to_task_id": nodes.last().and_then(|node| node.get("task_id")).cloned().unwrap_or(Value::Null),
                "relation": "tracks_open_task",
                "priority_rank": priority_rank,
            }));
        }
    }

    json!({
        "tree_version": PROJECT_TASK_TREE_VERSION,
        "project_code": project_code,
        "namespace_code": namespace_code,
        "root_task_id": root_task_id,
        "open_tasks_count": nodes.len(),
        "pending_return_count": nodes.len().saturating_sub(1),
        "nodes": nodes,
        "edges": edges,
    })
}

fn summarize_project_task_tree(value: &Value) -> Option<String> {
    let nodes = value["nodes"].as_array()?;
    if nodes.is_empty() {
        return None;
    }
    let active = nodes
        .iter()
        .find(|item| item["task_role"].as_str() == Some("active"));
    let active_headline = active
        .and_then(|item| item["headline"].as_str())
        .filter(|value| !value.is_empty())
        .unwrap_or("ещё нет данных");
    let pending = nodes
        .iter()
        .filter(|item| item["task_role"].as_str() == Some("pending_return"))
        .collect::<Vec<_>>();
    let excluded_legacy_suffix = summarize_project_task_projection_excluded_legacy(value);
    if pending.is_empty() {
        let mut summary = format!("active: {}", collapse_human_text(active_headline, 72));
        if let Some(excluded_legacy_suffix) = excluded_legacy_suffix {
            summary.push_str("; ");
            summary.push_str(&excluded_legacy_suffix);
        }
        return Some(summary);
    }
    let pending_headline = pending
        .iter()
        .filter_map(|item| item["headline"].as_str())
        .find(|headline| !headline.is_empty())
        .map(|headline| collapse_human_text(headline, 72))
        .unwrap_or_else(|| "ещё нет данных".to_string());
    let more = pending.len().saturating_sub(1);
    let mut pending_summary = format!("pending_return({}): {pending_headline}", pending.len());
    if more > 0 {
        pending_summary.push_str(&format!("; +{more} more"));
    }
    let mut summary = format!(
        "active: {}; {pending_summary}",
        collapse_human_text(active_headline, 72)
    );
    if let Some(excluded_legacy_suffix) = excluded_legacy_suffix {
        summary.push_str("; ");
        summary.push_str(&excluded_legacy_suffix);
    }
    Some(summary)
}

fn build_project_task_ledger(
    project: &Value,
    namespace: &Value,
    events: &[ObservabilitySnapshotRecord],
    authoritative_event_id: &str,
    pending_return_queue: &Value,
) -> Value {
    let project_code = project["code"].as_str().unwrap_or_default();
    let namespace_code = namespace["code"].as_str().unwrap_or_default();
    let pending_event_ids = pending_return_queue
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["authoritative_event_id"].as_str())
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    let mut entries = Vec::new();
    let mut seen_event_ids = Vec::<String>::new();

    for snapshot in events {
        let event = &snapshot.payload["working_state_event"];
        if event["event_kind"].as_str() != Some("continuity_handoff")
            || is_meta_continuity_event(event)
        {
            continue;
        }
        let event_id = event["event_id"].as_str().unwrap_or_default();
        if !event_id.is_empty() {
            if seen_event_ids.iter().any(|value| value == event_id) {
                continue;
            }
            seen_event_ids.push(event_id.to_string());
        }
        let task_role = if !authoritative_event_id.is_empty() && event_id == authoritative_event_id
        {
            "active"
        } else if pending_event_ids.iter().any(|value| value == event_id) {
            "pending_return"
        } else {
            "historical_handoff"
        };
        let task_state = match task_role {
            "active" => "active",
            "pending_return" => "suspended",
            _ => "superseded",
        };
        let resume_state = match task_role {
            "active" => "active",
            "pending_return" => "pending_return",
            _ => "historical_only",
        };
        let task_id = if event_id.is_empty() {
            format!(
                "task::{project_code}::{namespace_code}::historical-{}",
                entries.len() + 1
            )
        } else {
            format!("task::{event_id}")
        };
        entries.push(json!({
            "task_id": task_id,
            "headline": event["headline"].as_str().unwrap_or_default(),
            "next_step": event["next_step_hint"].as_str().unwrap_or_default(),
            "task_role": task_role,
            "task_state": task_state,
            "resume_state": resume_state,
            "authoritative_event_id": event_id,
            "recorded_at_epoch_ms": event["recorded_at_epoch_ms"].as_u64(),
            "source_kind": event["source_kind"].as_str().unwrap_or("continuity_handoff"),
            "local_path": event["local_path"].as_str().unwrap_or_default(),
        }));
    }

    if let Some(items) = pending_return_queue.as_array() {
        for (index, item) in items.iter().enumerate() {
            let pending_event_id = item["authoritative_event_id"].as_str().unwrap_or_default();
            if !pending_event_id.is_empty()
                && entries
                    .iter()
                    .any(|entry| entry["authoritative_event_id"].as_str() == Some(pending_event_id))
            {
                continue;
            }
            let task_id = if pending_event_id.is_empty() {
                format!(
                    "task::{project_code}::{namespace_code}::pending-return-history-{}",
                    index + 1
                )
            } else {
                format!("task::{pending_event_id}")
            };
            entries.push(json!({
                "task_id": task_id,
                "headline": item["headline"].as_str().unwrap_or_default(),
                "next_step": item["next_step"].as_str().unwrap_or_default(),
                "task_role": "pending_return",
                "task_state": "suspended",
                "resume_state": item["resume_state"].as_str().unwrap_or("pending_return"),
                "authoritative_event_id": pending_event_id,
                "recorded_at_epoch_ms": item["queued_at_epoch_ms"].as_u64(),
                "source_kind": "pending_return_queue",
                "queued_reason": item["queued_reason"].as_str().unwrap_or("interrupted_by_new_handoff"),
            }));
        }
    }

    let open_tasks_count = entries
        .iter()
        .filter(|entry| {
            matches!(
                entry["task_role"].as_str().unwrap_or_default(),
                "active" | "pending_return"
            )
        })
        .count();
    let historical_handoffs_count = entries
        .iter()
        .filter(|entry| entry["task_role"].as_str() == Some("historical_handoff"))
        .count();

    json!({
        "ledger_version": PROJECT_TASK_LEDGER_VERSION,
        "project_code": project_code,
        "namespace_code": namespace_code,
        "entries_count": entries.len(),
        "open_tasks_count": open_tasks_count,
        "historical_handoffs_count": historical_handoffs_count,
        "persistence_state": "restore_side_only",
        "storage_lane": "working_state_restore_window",
        "entries": entries,
    })
}

fn summarize_project_task_ledger(value: &Value) -> Option<String> {
    let entries = value["entries"].as_array()?;
    if entries.is_empty() {
        return None;
    }
    let active = entries
        .iter()
        .find(|item| item["task_role"].as_str() == Some("active"));
    let active_headline = active
        .and_then(|item| item["headline"].as_str())
        .filter(|value| !value.is_empty())
        .unwrap_or("ещё нет данных");
    let pending = entries
        .iter()
        .filter(|item| item["task_role"].as_str() == Some("pending_return"))
        .count();
    let historical = entries
        .iter()
        .filter(|item| item["task_role"].as_str() == Some("historical_handoff"))
        .count();
    let mut summary = format!(
        "active: {}; pending_return({pending}); historical_handoffs({historical})",
        collapse_human_text(active_headline, 72)
    );
    if let Some(excluded_legacy_suffix) = summarize_project_task_projection_excluded_legacy(value) {
        summary.push_str("; ");
        summary.push_str(&excluded_legacy_suffix);
    }
    Some(summary)
}

fn summarize_project_task_projection_excluded_legacy(value: &Value) -> Option<String> {
    let validation = &value["validation"];
    let projection_source = validation["projection_source"]
        .as_str()
        .or_else(|| value["projection_source"].as_str());
    if projection_source != Some("graph_first_sql_validated") {
        return None;
    }
    if validation["status"].as_str() != Some("valid") {
        return None;
    }
    let excluded_total = validation["projection_excluded_sql_nodes_count"]
        .as_u64()
        .or_else(|| value["projection_excluded_sql_nodes_count"].as_u64())
        .unwrap_or(0);
    if excluded_total == 0 {
        return None;
    }
    let deprecated_total = validation["deprecated_sql_nodes_count"]
        .as_u64()
        .or_else(|| value["deprecated_sql_nodes_count"].as_u64())
        .unwrap_or(0);
    let quarantined_total = validation["quarantined_sql_nodes_count"]
        .as_u64()
        .or_else(|| value["quarantined_sql_nodes_count"].as_u64())
        .unwrap_or(0);
    let detail = match (deprecated_total, quarantined_total) {
        (deprecated, 0) if deprecated == excluded_total => format!("{excluded_total} deprecated"),
        (0, quarantined) if quarantined == excluded_total => {
            format!("{excluded_total} quarantined")
        }
        (deprecated, quarantined) if deprecated > 0 && quarantined > 0 => {
            format!("{excluded_total}: {deprecated} deprecated, {quarantined} quarantined")
        }
        _ => excluded_total.to_string(),
    };
    Some(format!("excluded_legacy({detail})"))
}

fn summarize_execctl_active_lease(value: &Value) -> Option<String> {
    let owner_state = value["lease_owner_state"]
        .as_str()
        .filter(|item| !item.is_empty())
        .unwrap_or("unknown_owner");
    let headline = value["headline"].as_str().filter(|item| !item.is_empty())?;
    Some(format!(
        "{owner_state}: {}",
        collapse_human_text(headline, 72)
    ))
}

fn overlay_durable_project_task_ledger(
    bundle: &mut Value,
    project: &Value,
    namespace: &Value,
    durable_entries: &[ExecCtlTaskLedgerEntryRecord],
) {
    let Some(restore) = bundle
        .get_mut("working_state_restore")
        .and_then(Value::as_object_mut)
    else {
        return;
    };
    if durable_entries.is_empty() {
        if let Some(ledger) = restore
            .get_mut("project_task_ledger")
            .and_then(Value::as_object_mut)
        {
            ledger.insert("persistence_state".to_string(), json!("restore_side_only"));
            ledger.insert(
                "storage_lane".to_string(),
                json!("working_state_restore_window"),
            );
        }
        return;
    }

    let pending_return_queue = restore
        .get("pending_return_queue")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let authoritative_event_id = restore
        .get("state_lineage")
        .and_then(|value| value["authoritative_event_id"].as_str())
        .unwrap_or_default()
        .to_string();
    let ledger = build_durable_project_task_ledger(
        project,
        namespace,
        durable_entries,
        &authoritative_event_id,
        &pending_return_queue,
    );
    let summary = summarize_project_task_ledger(&ledger);
    restore.insert("project_task_ledger".to_string(), ledger);
    if let Some(summary) = summary {
        restore.insert("project_task_ledger_summary".to_string(), json!(summary));
    }
}

fn task_graph_projection_bounds_json() -> Value {
    json!({
        "max_nodes_read": MAX_TASK_GRAPH_RESTORE_PROJECTION_NODES,
        "max_open_preview": MAX_TASK_GRAPH_RESTORE_OPEN_PREVIEW,
        "max_paused_preview": MAX_TASK_GRAPH_RESTORE_PAUSED_PREVIEW,
        "max_recently_closed_preview": MAX_TASK_GRAPH_RESTORE_RECENTLY_CLOSED_PREVIEW,
        "max_archive_preview": MAX_TASK_GRAPH_RESTORE_ARCHIVE_PREVIEW,
        "max_task_node_edge_preview": postgres::MAX_TASK_NODE_EDGE_PREVIEW,
    })
}

fn task_graph_record_source_event_id(
    record: &postgres::TaskGraphRestoreProjectionNodeRecord,
) -> Option<&str> {
    record
        .task_node
        .task_key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            record
                .task_node
                .source_event_ids
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::trim)
                .find(|value| !value.is_empty())
        })
}

fn task_graph_record_matches_event_id(
    record: &postgres::TaskGraphRestoreProjectionNodeRecord,
    event_id: &str,
) -> bool {
    let event_id = event_id.trim();
    if event_id.is_empty() {
        return false;
    }
    task_graph_record_source_event_id(record) == Some(event_id)
        || record
            .task_node
            .source_event_ids
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|value| value.trim() == event_id)
}

fn task_graph_restore_active_source_event_id(restore: &Value) -> Option<String> {
    if restore_should_preserve_lineage_handoff_over_context_pack(
        restore,
        restore["execctl_active_lease"]["source_kind"].as_str(),
    ) {
        return restore["state_lineage"]["authoritative_event_id"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .or_else(|| {
                restore["execctl_active_lease"]["source_event_id"]
                    .as_str()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
            })
            .map(ToOwned::to_owned);
    }
    restore["execctl_active_lease"]["source_event_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            restore["state_lineage"]["authoritative_event_id"]
                .as_str()
                .map(str::trim)
                .filter(|value| !value.is_empty())
        })
        .map(ToOwned::to_owned)
}

fn task_graph_projection_authoritative_event_id_for_record(
    record: &postgres::TaskGraphRestoreProjectionNodeRecord,
    preferred_event_id: Option<&str>,
) -> Option<String> {
    let preferred_event_id = preferred_event_id
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(preferred_event_id) = preferred_event_id
        && task_graph_record_matches_event_id(record, preferred_event_id)
    {
        return Some(preferred_event_id.to_string());
    }
    task_graph_record_source_event_id(record).map(ToOwned::to_owned)
}

fn task_graph_projection_node_json(
    record: &postgres::TaskGraphRestoreProjectionNodeRecord,
    task_role: &str,
    task_state: &str,
    resume_state: &str,
    authoritative_event_id_override: Option<&str>,
) -> Value {
    let source_event_id = task_graph_projection_authoritative_event_id_for_record(
        record,
        authoritative_event_id_override,
    );
    json!({
        "task_id": record.task_node.task_node_id.to_string(),
        "sql_task_node_id": record.task_node.task_node_id.to_string(),
        "parent_task_id": record.task_node.parent_task_node_id.map(|value| value.to_string()),
        "memory_item_id": record.task_node.memory_item_id.map(|value| value.to_string()),
        "task_key": record.task_node.task_key,
        "task_role": task_role,
        "sql_task_role": record.task_node.task_role,
        "task_state": task_state,
        "execution_state": record.task_node.execution_state,
        "lifecycle_state": record.task_node.lifecycle_state,
        "resume_state": resume_state,
        "headline": record.task_node.headline,
        "summary": record.task_node.summary,
        "next_step": record.task_node.next_step,
        "authoritative_event_id": source_event_id,
        "source_event_ids": record.task_node.source_event_ids,
        "source_kind": record.task_node.source_kind,
        "opened_at_epoch_ms": record.task_node.opened_at_epoch_ms,
        "closed_at_epoch_ms": record.task_node.closed_at_epoch_ms,
        "archived_at_epoch_ms": record.task_node.archived_at_epoch_ms,
        "pending_return_count": record.task_node.pending_return_count,
        "sql_event_count": record.event_count,
        "latest_event_kind": record.latest_event_kind,
        "latest_event_recorded_at_epoch_ms": record.latest_event_recorded_at_epoch_ms,
        "projection_source": "ami.task_nodes",
    })
}

fn task_graph_projection_active_node_event_id(projected_tree: &Value) -> Option<String> {
    projected_tree["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|node| node["task_role"].as_str() == Some("active"))
        .and_then(|node| {
            node["authoritative_event_id"]
                .as_str()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        })
}

fn task_graph_projection_root_node(
    root_task_id: &str,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
) -> Value {
    json!({
        "task_id": root_task_id,
        "node_type": "projection_root",
        "task_role": "projection_root",
        "task_state": "projection",
        "execution_state": "summary",
        "lifecycle_state": "hot",
        "resume_state": "projection_only",
        "headline": "Restore projection root",
        "summary": "Synthetic container for this bounded restore projection; not a persisted task or source of truth.",
        "parent_task_id": Value::Null,
        "project_code": project.code,
        "namespace_code": namespace.code,
        "projection_source": "synthetic_projection_root",
        "projection_only": true,
        "truth_claim": false,
    })
}

fn attach_task_evidence_refs_to_restore_projection(
    tree: &mut Value,
    evidence_edges: &[postgres::TaskEvidenceEdgeRecord],
) {
    let mut total_current = 0usize;
    let mut total_stale = 0usize;
    let mut total_excluded = 0usize;
    let mut total_eligible = 0usize;
    let total_truncated = evidence_edges.len() >= MAX_TASK_GRAPH_EVIDENCE_EDGE_PREVIEW as usize;

    if let Some(nodes) = tree.get_mut("nodes").and_then(Value::as_array_mut) {
        for node in nodes {
            let Some(task_id) = node
                .get("sql_task_node_id")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
            else {
                continue;
            };
            let related = evidence_edges
                .iter()
                .filter(|edge| edge.task_node_id.to_string() == task_id)
                .collect::<Vec<_>>();
            let current_refs = related
                .iter()
                .filter(|edge| {
                    edge.freshness_state == "current"
                        && !matches!(
                            edge.edge_state.as_str(),
                            "inactive" | "superseded" | "archived" | "quarantined"
                        )
                        && !matches!(edge.trust_state.as_str(), "disputed" | "quarantined")
                })
                .map(|edge| {
                    let eligible = edge.edge_state == "active" && edge.trust_state == "verified";
                    if eligible {
                        total_eligible += 1;
                    }
                    total_current += 1;
                    json!({
                        "task_evidence_edge_id": edge.task_evidence_edge_id,
                        "evidence_node_id": edge.evidence_node_id,
                        "entity_kind": edge.entity_kind,
                        "entity_id": edge.entity_id,
                        "entity_revision": edge.expected_entity_revision,
                        "current_entity_revision": edge.current_entity_revision,
                        "freshness_state": edge.freshness_state,
                        "relation_kind": edge.relation_kind,
                        "edge_state": edge.edge_state,
                        "trust_state": edge.trust_state,
                        "source_kind": edge.source_kind,
                        "source_event_id": edge.source_event_id,
                        "source_event_ids": edge.source_event_ids,
                        "artifact_refs": edge.artifact_refs,
                        "message_refs": edge.message_refs,
                        "evidence_span": edge.evidence_span,
                        "evidence": edge.evidence,
                        "derivation_kind": edge.derivation_kind,
                        "schema_version": edge.schema_version,
                        "recorded_at_epoch_ms": edge.recorded_at_epoch_ms,
                        "usable_for_restore": true,
                        "eligible_for_authoritative_use": eligible,
                        "truth_claim": false,
                    })
                })
                .collect::<Vec<_>>();
            let excluded_refs = related
                .iter()
                .filter(|edge| {
                    edge.freshness_state == "current"
                        && (matches!(
                            edge.edge_state.as_str(),
                            "inactive" | "superseded" | "archived" | "quarantined"
                        ) || matches!(edge.trust_state.as_str(), "disputed" | "quarantined"))
                })
                .map(|edge| {
                    total_excluded += 1;
                    json!({
                        "task_evidence_edge_id": edge.task_evidence_edge_id,
                        "evidence_node_id": edge.evidence_node_id,
                        "entity_kind": edge.entity_kind,
                        "entity_id": edge.entity_id,
                        "freshness_state": edge.freshness_state,
                        "edge_state": edge.edge_state,
                        "trust_state": edge.trust_state,
                        "usable_for_restore": false,
                        "truth_claim": false,
                    })
                })
                .collect::<Vec<_>>();
            let stale_refs = related
                .iter()
                .filter(|edge| edge.freshness_state != "current")
                .map(|edge| {
                    total_stale += 1;
                    json!({
                        "task_evidence_edge_id": edge.task_evidence_edge_id,
                        "evidence_node_id": edge.evidence_node_id,
                        "entity_kind": edge.entity_kind,
                        "entity_id": edge.entity_id,
                        "expected_entity_revision": edge.expected_entity_revision,
                        "current_entity_revision": edge.current_entity_revision,
                        "freshness_state": edge.freshness_state,
                        "relation_kind": edge.relation_kind,
                        "edge_state": edge.edge_state,
                        "trust_state": edge.trust_state,
                        "usable_for_restore": false,
                        "truth_claim": false,
                    })
                })
                .collect::<Vec<_>>();
            let current_count = current_refs.len();
            let stale_count = stale_refs.len();
            let excluded_count = excluded_refs.len();
            node["evidence_refs"] = json!(current_refs);
            node["stale_evidence_refs"] = json!(stale_refs);
            node["excluded_evidence_refs"] = json!(excluded_refs);
            node["evidence_summary"] = json!({
                "current_count": current_count,
                "stale_count": stale_count,
                "excluded_count": excluded_count,
                "eligible_for_authoritative_use_count": current_refs.iter()
                    .filter(|edge| edge["eligible_for_authoritative_use"] == true)
                    .count(),
                "automatic_materialization": true,
                "truth_claim": false,
            });
        }
    }

    if let Some(object) = tree.as_object_mut() {
        object.insert(
            "evidence_graph".to_string(),
            json!({
                "source_truth_tables": [
                    "ami.evidence_nodes",
                    "ami.task_evidence_edges",
                    "ami.task_evidence_edge_events"
                ],
                "current_refs_count": total_current,
                "stale_refs_count": total_stale,
                "excluded_refs_count": total_excluded,
                "eligible_for_authoritative_use_count": total_eligible,
                "edge_preview_limit": MAX_TASK_GRAPH_EVIDENCE_EDGE_PREVIEW,
                "preview_truncated": total_truncated,
                "automatic_materialization": true,
                "truth_claim": false,
            }),
        );
    }
}

fn task_graph_projection_edges(
    root_task_id: &str,
    nodes: &[Value],
    persisted_edges: &[postgres::TaskNodeEdgeRecord],
) -> Vec<Value> {
    let visible_ids = nodes
        .iter()
        .filter_map(|node| node["task_id"].as_str())
        .collect::<BTreeSet<_>>();
    let mut edges = nodes
        .iter()
        .filter_map(|node| {
            let task_id = node["task_id"].as_str()?;
            if task_id == root_task_id {
                return None;
            }
            let parent_task_id = node["parent_task_id"].as_str();
            if let Some(parent_task_id) = parent_task_id
                && parent_task_id != root_task_id
                && visible_ids.contains(parent_task_id)
            {
                let pending_return_projection = node["projection_source"].as_str()
                    == Some("ami.task_nodes.status_payload.pending_return_queue");
                return Some(json!({
                    "from_task_id": parent_task_id,
                    "to_task_id": task_id,
                    "relation": if pending_return_projection { "pending_return" } else { "parent_of" },
                    "edge_source": if pending_return_projection {
                        "ami.task_nodes.status_payload.pending_return_queue"
                    } else {
                        "ami.task_nodes.parent_task_node_id"
                    },
                    "projection_only": pending_return_projection,
                    "truth_claim": false,
                }));
            }
            Some(json!({
                "from_task_id": root_task_id,
                "to_task_id": task_id,
                "relation": if node["task_role"].as_str() == Some("archive_candidate") {
                    "tracks_archive_candidate"
                } else {
                    "tracks_restore_projection"
                },
                "edge_source": "synthetic_projection_anchor",
                "projection_only": true,
                "omitted_parent_task_id": node["parent_task_id"].clone(),
                "truth_claim": false,
            }))
        })
        .collect::<Vec<_>>();
    let mut edge_keys = edges
        .iter()
        .filter_map(|edge| {
            Some((
                edge["from_task_id"].as_str()?.to_string(),
                edge["to_task_id"].as_str()?.to_string(),
                edge["relation"].as_str()?.to_string(),
            ))
        })
        .collect::<BTreeSet<_>>();
    for edge in persisted_edges {
        let from_task_id = edge.source_task_node_id.to_string();
        let to_task_id = edge.target_task_node_id.to_string();
        if !visible_ids.contains(from_task_id.as_str())
            || !visible_ids.contains(to_task_id.as_str())
        {
            continue;
        }
        let key = (
            from_task_id.clone(),
            to_task_id.clone(),
            edge.edge_kind.clone(),
        );
        if !edge_keys.insert(key) {
            continue;
        }
        edges.push(json!({
            "from_task_id": from_task_id,
            "to_task_id": to_task_id,
            "relation": edge.edge_kind,
            "edge_source": "ami.task_node_edges",
            "edge_id": edge.task_node_edge_id,
            "edge_state": edge.edge_state,
            "trust_state": edge.trust_state,
            "validity_basis": edge.validity_basis,
            "score": edge.score,
            "evidence": edge.evidence,
            "source_kind": edge.source_kind,
            "source_event_ids": edge.source_event_ids,
            "artifact_refs": edge.artifact_refs,
            "message_refs": edge.message_refs,
            "evidence_span": edge.evidence_span,
            "derivation_kind": edge.derivation_kind,
            "schema_version": edge.schema_version,
            "recorded_at_epoch_ms": edge.recorded_at_epoch_ms,
            "valid_from_epoch_ms": edge.valid_from_epoch_ms,
            "valid_to_epoch_ms": edge.valid_to_epoch_ms,
            "projection_only": false,
            "eligible_for_authoritative_traversal": edge.edge_state == "active" && edge.trust_state == "verified",
            "truth_claim": false,
        }));
    }
    edges
}

fn task_graph_projection_pending_queue_node_json(
    item: &Value,
    index: usize,
    parent_task_id: &str,
) -> Value {
    let event_id = item["authoritative_event_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    json!({
        "task_id": event_id
            .map(|value| format!("task::{value}"))
            .unwrap_or_else(|| format!("{parent_task_id}::pending-return-{}", index + 1)),
        "parent_task_id": parent_task_id,
        "projection_source": "ami.task_nodes.status_payload.pending_return_queue",
        "task_role": "pending_return",
        "sql_task_role": Value::Null,
        "task_state": "suspended",
        "execution_state": "waiting_external",
        "lifecycle_state": "hot",
        "resume_state": item["resume_state"].as_str().unwrap_or("pending_return"),
        "headline": item["headline"].as_str().unwrap_or_default(),
        "next_step": item["next_step"].as_str().unwrap_or_default(),
        "authoritative_event_id": event_id,
        "queued_at_epoch_ms": item["queued_at_epoch_ms"].as_u64(),
        "queued_reason": item["queued_reason"].as_str().unwrap_or("interrupted_by_new_handoff"),
        "projection_source": "ami.task_nodes.status_payload.pending_return_queue",
    })
}

fn push_preview_node(
    target: &mut Vec<Value>,
    node: Value,
    limit: usize,
    seen: &mut BTreeSet<String>,
) {
    if target.len() >= limit {
        return;
    }
    let key = node["task_id"]
        .as_str()
        .or_else(|| node["authoritative_event_id"].as_str())
        .unwrap_or_default()
        .to_string();
    if key.is_empty() || seen.insert(key) {
        target.push(node);
    }
}

fn task_graph_projection_summary(tree: &Value) -> Option<String> {
    let active_headline = tree["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|node| node["task_role"].as_str() == Some("active"))
        .and_then(|node| node["headline"].as_str())
        .filter(|value| !value.is_empty())
        .map(|value| collapse_human_text(value, 72))
        .unwrap_or_else(|| "ещё нет данных".to_string());
    let open = tree["open_siblings_count"].as_u64().unwrap_or(0);
    let paused = tree["paused_branches_count"].as_u64().unwrap_or(0);
    let recently_closed = tree["recently_closed_count"].as_u64().unwrap_or(0);
    let archive = tree["archive_candidates_count"].as_u64().unwrap_or(0);
    let mut parts = vec![format!("active: {active_headline}")];
    if open > 0 {
        parts.push(format!("open({open})"));
    }
    if paused > 0 {
        parts.push(format!("pending_return({paused})"));
    }
    if recently_closed > 0 {
        parts.push(format!("recently_closed({recently_closed})"));
    }
    if archive > 0 {
        parts.push(format!("archive_candidates({archive})"));
    }
    if let Some(excluded_legacy_suffix) = summarize_project_task_projection_excluded_legacy(tree) {
        parts.push(excluded_legacy_suffix);
    }
    Some(parts.join("; "))
}

fn task_graph_projection_ledger_summary(ledger: &Value) -> Option<String> {
    let entries = ledger["entries"].as_array()?;
    let active = entries
        .iter()
        .find(|entry| entry["task_role"].as_str() == Some("active"));
    let active_headline = active
        .and_then(|entry| entry["headline"].as_str())
        .filter(|value| !value.is_empty())
        .map(|value| collapse_human_text(value, 72))
        .unwrap_or_else(|| "ещё нет данных".to_string());
    let mut summary = format!(
        "active: {}; open({}); pending_return({}); recently_closed({}); archive_candidates({})",
        active_headline,
        ledger["open_entries_count"].as_u64().unwrap_or(0),
        ledger["pending_return_entries_count"].as_u64().unwrap_or(0),
        ledger["recently_closed_entries_count"]
            .as_u64()
            .unwrap_or(0),
        ledger["archive_candidate_entries_count"]
            .as_u64()
            .unwrap_or(0),
    );
    if let Some(excluded_legacy_suffix) = summarize_project_task_projection_excluded_legacy(ledger)
    {
        summary.push_str("; ");
        summary.push_str(&excluded_legacy_suffix);
    }
    Some(summary)
}

fn task_graph_record_is_graph_native(
    record: &postgres::TaskGraphRestoreProjectionNodeRecord,
) -> bool {
    matches!(
        record.task_node.task_role.as_str(),
        "root" | "workline" | "child" | "proposal"
    )
}

fn task_graph_projection_sql_nodes_total(
    records: &[postgres::TaskGraphRestoreProjectionNodeRecord],
    counts: &Value,
) -> u64 {
    counts["sql_nodes_total"]
        .as_u64()
        .unwrap_or(records.len() as u64)
}

fn task_node_is_current_legacy_continuity_mirror(
    task_node: &postgres::TaskNodeRecord,
    event_id: &str,
) -> bool {
    let source_event_id_matches = task_node.status_payload["source_event_id"].as_str()
        == Some(event_id)
        || task_node.task_key.as_deref() == Some(event_id);
    let source_kind_matches =
        matches!(task_node.source_kind.as_deref(), Some("continuity_handoff"))
            || task_node.status_payload["source_kind"].as_str() == Some("continuity_handoff")
            || task_node.metadata["materialized_from"].as_str()
                == Some("execctl_task_ledger_entry");
    task_node.task_role == "historical"
        && task_node.lifecycle_state == "hot"
        && source_event_id_matches
        && source_kind_matches
}

fn task_graph_projection_blocking_reason(
    restore: &Value,
    records: &[postgres::TaskGraphRestoreProjectionNodeRecord],
    counts: &Value,
) -> Option<String> {
    if let Some(reason) = task_graph_required_task_refs_blocking_reason(restore, records) {
        return Some(reason);
    }
    if records.is_empty() {
        return Some("no_sql_task_nodes".to_string());
    }
    let Some(active_source_event_id) = task_graph_restore_active_source_event_id(restore) else {
        return Some("missing_active_source_event_id".to_string());
    };
    let active_matches = records
        .iter()
        .filter(|record| task_graph_record_matches_event_id(record, &active_source_event_id))
        .collect::<Vec<_>>();
    if active_matches.is_empty() {
        return Some("no_active_task_node_for_current_lease".to_string());
    }
    if active_matches.len() > 1 {
        return Some("ambiguous_active_task_nodes_for_current_lease".to_string());
    }
    let active_record = active_matches[0];
    if active_record.event_count <= 0 {
        return Some("active_task_node_has_no_task_events".to_string());
    }
    if !task_graph_record_is_graph_native(active_record) {
        return Some("active_task_node_is_legacy_mirror_not_graph_native".to_string());
    }
    if counts["hot_historical_sql_nodes_count"]
        .as_u64()
        .unwrap_or(0)
        > 0
    {
        return Some("legacy_hot_historical_nodes_present".to_string());
    }
    if task_graph_projection_sql_nodes_total(records, counts) > records.len() as u64 {
        return Some("projection_preview_limited".to_string());
    }
    None
}

fn task_graph_required_task_refs_blocking_reason(
    restore: &Value,
    records: &[postgres::TaskGraphRestoreProjectionNodeRecord],
) -> Option<String> {
    let refs_integrity = &restore["required_task_refs_integrity"];
    if refs_integrity["status"].as_str() == Some("blocked") {
        let detail = refs_integrity["reason"].as_str().unwrap_or("unknown");
        return Some(format!("required_task_refs_integrity_blocked:{detail}"));
    }
    let refs = restore["required_task_refs"].as_array().cloned().unwrap_or_default();
    let task_set = restore["required_task_set"].as_array().cloned().unwrap_or_default();
    let return_required = restore["execctl_resume_contract"]["resume_state"].as_str()
        == Some("return_required")
        || restore["required_return_task"].is_object();
    if return_required && task_set.is_empty() && refs.is_empty() {
        return Some("required_task_refs_missing_for_required_return".to_string());
    }
    if refs.is_empty() {
        return None;
    }
    if refs_integrity["status"].as_str() != Some("resolved") {
        return Some("required_task_refs_not_authoritatively_resolved".to_string());
    }

    let mut seen_task_ids = BTreeSet::new();
    let mut seen_event_ids = BTreeSet::new();
    let mut prior_sequence = 0u64;
    for item in refs {
        let task_id = item["task_id"].as_str().map(str::trim).unwrap_or_default();
        let task_key = task_id.strip_prefix("task::").unwrap_or(task_id);
        let event_id = item["authoritative_event_id"]
            .as_str()
            .map(str::trim)
            .unwrap_or_default();
        let sequence = item["sequence"].as_u64().unwrap_or(0);
        if task_key.is_empty()
            || event_id.is_empty()
            || task_id != format!("task::{event_id}")
            || sequence == 0
            || sequence <= prior_sequence
            || !seen_task_ids.insert(task_id.to_string())
            || !seen_event_ids.insert(event_id.to_string())
        {
            return Some("required_task_refs_identity_or_order_invalid".to_string());
        }
        prior_sequence = sequence;

        let matches = records
            .iter()
            .filter(|record| {
                record.task_node.task_key.as_deref() == Some(task_key)
                    || task_graph_record_matches_event_id(record, event_id)
            })
            .collect::<Vec<_>>();
        if matches.is_empty() {
            return Some(format!(
                "required_task_ref_node_missing_or_lifecycle_excluded:{task_id}"
            ));
        }
        if matches.len() != 1 {
            return Some(format!("required_task_ref_node_ambiguous:{task_id}"));
        }
        let record = matches[0];
        let matches_task_key = record.task_node.task_key.as_deref() == Some(task_key);
        let source_event_matches = record
            .task_node
            .source_event_ids
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|candidate| candidate.trim() == event_id);
        if !matches_task_key && !source_event_matches {
            return Some(format!("required_task_ref_source_event_mismatch:{task_id}"));
        }
        if record.event_count <= 0 {
            return Some(format!("required_task_ref_has_no_physical_task_event:{task_id}"));
        }
        if !task_graph_record_is_graph_native(record) {
            return Some(format!("required_task_ref_not_graph_native:{task_id}"));
        }
        if record.task_node.lifecycle_state != "hot"
            || matches!(
                record.task_node.execution_state.as_str(),
                "superseded" | "succeeded" | "completed" | "cancelled" | "abandoned" | "failed"
            )
        {
            return Some(format!(
                "required_task_ref_not_executable:{}:{}:{}",
                task_id, record.task_node.execution_state, record.task_node.lifecycle_state
            ));
        }
    }
    None
}

fn task_graph_required_return_signature(task: &Value) -> Value {
    if !task.is_object() {
        return Value::Null;
    }
    json!({
        "task_id": task["task_id"].clone(),
        "authoritative_event_id": task["authoritative_event_id"].clone(),
        "headline": task["headline"].clone(),
        "next_step": task["next_step"].clone(),
    })
}

fn task_graph_resume_state_from_contract(contract: &Value) -> &'static str {
    match contract["resume_state"].as_str() {
        Some("return_required") | Some("pending_return_queue_present") => "return_required",
        Some("clear") => "clear",
        _ if contract["required_return_task"].is_object() => "return_required",
        _ => "clear",
    }
}

fn task_graph_projection_control_invariant_report(
    restore: &Value,
    projected_tree: &Value,
) -> Value {
    let current_goal = restore["current_goal"]
        .as_str()
        .unwrap_or("ещё нет данных")
        .to_string();
    let next_step = restore["next_step"]
        .as_str()
        .unwrap_or("ещё нет данных")
        .to_string();
    let pending_return_queue = restore["pending_return_queue"].clone();
    let required_task_set = restore["required_task_set"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let client_budget_guard = restore
        .get("client_budget_guard")
        .cloned()
        .unwrap_or_else(default_client_budget_guard);
    let current_contract = if restore["execctl_resume_contract"].is_object() {
        restore["execctl_resume_contract"].clone()
    } else {
        build_execctl_resume_contract(
            &restore["project_task_tree"],
            &pending_return_queue,
            &required_task_set,
        )
    };
    let projected_contract =
        build_execctl_resume_contract(projected_tree, &pending_return_queue, &required_task_set);
    let current_action = build_startup_next_action(
        &current_goal,
        &next_step,
        &current_contract,
        &client_budget_guard,
        restore["project"]["code"].as_str(),
        restore["namespace"]["code"].as_str(),
        restore["project"]["repo_root"].as_str(),
    );
    let projected_action = build_startup_next_action(
        &current_goal,
        &next_step,
        &projected_contract,
        &client_budget_guard,
        restore["project"]["code"].as_str(),
        restore["namespace"]["code"].as_str(),
        restore["project"]["repo_root"].as_str(),
    );
    let current_signature = json!({
        "active_source_event_id": task_graph_restore_active_source_event_id(restore),
        "required_return_task": task_graph_required_return_signature(&current_contract["required_return_task"]),
        "pending_return_count": current_contract["pending_return_count"],
        "execctl_resume_state": task_graph_resume_state_from_contract(&current_contract),
        "startup_next_action_kind": current_action["action_kind"],
    });
    let projected_signature = json!({
        "active_source_event_id": task_graph_projection_active_node_event_id(projected_tree),
        "required_return_task": task_graph_required_return_signature(&projected_contract["required_return_task"]),
        "pending_return_count": projected_contract["pending_return_count"],
        "execctl_resume_state": task_graph_resume_state_from_contract(&projected_contract),
        "startup_next_action_kind": projected_action["action_kind"],
    });
    json!({
        "status": if current_signature == projected_signature { "passed" } else { "failed" },
        "checked_fields": [
            "active_source_event_id",
            "required_return_task",
            "pending_return_count",
            "execctl_resume_state",
            "startup_next_action_kind"
        ],
        "current_execctl_signature": current_signature,
        "projected_graph_signature": projected_signature,
    })
}

#[cfg(test)]
fn build_task_graph_restore_projection(
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    restore: &Value,
    records: &[postgres::TaskGraphRestoreProjectionNodeRecord],
    counts: &Value,
    generated_at_epoch_ms: u64,
) -> Option<(Value, Value, Value)> {
    build_task_graph_restore_projection_with_edges(
        project,
        namespace,
        restore,
        records,
        &[],
        counts,
        generated_at_epoch_ms,
    )
}

fn build_task_graph_restore_projection_with_edges(
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    restore: &Value,
    records: &[postgres::TaskGraphRestoreProjectionNodeRecord],
    persisted_edges: &[postgres::TaskNodeEdgeRecord],
    counts: &Value,
    generated_at_epoch_ms: u64,
) -> Option<(Value, Value, Value)> {
    if task_graph_projection_blocking_reason(restore, records, counts).is_some() {
        return None;
    }
    let active_source_event_id = task_graph_restore_active_source_event_id(restore)?;
    let active_matches = records
        .iter()
        .filter(|record| task_graph_record_matches_event_id(record, &active_source_event_id))
        .collect::<Vec<_>>();
    if active_matches.len() != 1 || active_matches[0].event_count <= 0 {
        return None;
    }
    let active_record = active_matches[0];
    let active_node = task_graph_projection_node_json(
        active_record,
        "active",
        "active",
        "active",
        Some(active_source_event_id.as_str()),
    );
    let root_task_id = format!("{}::{}::task-graph-root", project.code, namespace.code);
    let active_task_id = active_node["task_id"]
        .as_str()
        .unwrap_or(root_task_id.as_str())
        .to_string();
    let mut seen = BTreeSet::new();
    seen.insert(root_task_id.clone());
    let mut nodes = vec![
        task_graph_projection_root_node(&root_task_id, project, namespace),
        active_node.clone(),
    ];
    let mut open_nodes = Vec::new();
    let mut paused_nodes = Vec::new();
    let mut recently_closed_nodes = Vec::new();
    let mut archive_nodes = Vec::new();

    if let Some(items) = active_record
        .task_node
        .status_payload
        .get("pending_return_queue")
        .and_then(Value::as_array)
    {
        for (index, item) in items.iter().enumerate() {
            push_preview_node(
                &mut paused_nodes,
                task_graph_projection_pending_queue_node_json(item, index, &active_task_id),
                MAX_TASK_GRAPH_RESTORE_PAUSED_PREVIEW,
                &mut seen,
            );
        }
    }

    for record in records {
        if record.task_node.task_node_id == active_record.task_node.task_node_id {
            continue;
        }
        let lifecycle = record.task_node.lifecycle_state.as_str();
        let execution = record.task_node.execution_state.as_str();
        let role = record.task_node.task_role.as_str();
        match (lifecycle, role, execution) {
            ("hot", "pending_return", _) => push_preview_node(
                &mut paused_nodes,
                task_graph_projection_node_json(
                    record,
                    "pending_return",
                    "suspended",
                    "pending_return",
                    None,
                ),
                MAX_TASK_GRAPH_RESTORE_PAUSED_PREVIEW,
                &mut seen,
            ),
            ("hot", "root" | "workline" | "child" | "proposal", state)
                if !matches!(state, "done" | "failed" | "canceled" | "superseded") =>
            {
                push_preview_node(
                    &mut open_nodes,
                    task_graph_projection_node_json(record, "open", state, "open", None),
                    MAX_TASK_GRAPH_RESTORE_OPEN_PREVIEW,
                    &mut seen,
                )
            }
            ("closed", _, _) => push_preview_node(
                &mut recently_closed_nodes,
                task_graph_projection_node_json(
                    record,
                    "recently_closed",
                    "done",
                    "historical_only",
                    None,
                ),
                MAX_TASK_GRAPH_RESTORE_RECENTLY_CLOSED_PREVIEW,
                &mut seen,
            ),
            ("archived", _, _) => push_preview_node(
                &mut archive_nodes,
                task_graph_projection_node_json(
                    record,
                    "archive_candidate",
                    "archived",
                    "archive_only",
                    None,
                ),
                MAX_TASK_GRAPH_RESTORE_ARCHIVE_PREVIEW,
                &mut seen,
            ),
            ("hot", "historical", _) => push_preview_node(
                &mut archive_nodes,
                task_graph_projection_node_json(
                    record,
                    "archive_candidate",
                    "superseded",
                    "archive_candidate",
                    None,
                ),
                MAX_TASK_GRAPH_RESTORE_ARCHIVE_PREVIEW,
                &mut seen,
            ),
            _ => {}
        }
    }

    nodes.extend(open_nodes.iter().cloned());
    nodes.extend(paused_nodes.iter().cloned());
    nodes.extend(recently_closed_nodes.iter().cloned());
    nodes.extend(archive_nodes.iter().cloned());
    let edges = task_graph_projection_edges(&root_task_id, &nodes, persisted_edges);
    let sql_edges_total = counts["sql_edges_total"].as_u64().unwrap_or_default();
    let edge_preview_limited = sql_edges_total > persisted_edges.len() as u64;
    let persisted_task_node_edges_preview_count = edges
        .iter()
        .filter(|edge| edge["edge_source"].as_str() == Some("ami.task_node_edges"))
        .count() as u64;
    let sql_parent_edges_preview_count = edges
        .iter()
        .filter(|edge| edge["edge_source"].as_str() == Some("ami.task_nodes.parent_task_node_id"))
        .count() as u64;
    let projection_only_edges_count = edges
        .iter()
        .filter(|edge| edge["projection_only"].as_bool() == Some(true))
        .count() as u64;

    let open_siblings_count = counts["hot_open_sql_nodes_count"]
        .as_i64()
        .unwrap_or_default()
        .saturating_sub(1)
        .max(open_nodes.len() as i64) as u64;
    let paused_branches_count = paused_nodes.len() as u64;
    let recently_closed_count = counts["closed_sql_nodes_count"]
        .as_u64()
        .unwrap_or(recently_closed_nodes.len() as u64);
    let archive_candidates_count = counts["hot_historical_sql_nodes_count"]
        .as_u64()
        .unwrap_or_default()
        .saturating_sub(1)
        .saturating_add(
            counts["archived_sql_nodes_count"]
                .as_u64()
                .unwrap_or_default(),
        );
    let open_tasks_count = 1_u64
        .saturating_add(open_siblings_count)
        .saturating_add(paused_branches_count);
    let sql_nodes_total = task_graph_projection_sql_nodes_total(records, counts);
    let sql_events_total = counts["sql_events_total"].as_u64().unwrap_or_default();
    let open_preview_limited = open_siblings_count > open_nodes.len() as u64;
    let paused_preview_limited = active_record
        .task_node
        .status_payload
        .get("pending_return_queue")
        .and_then(Value::as_array)
        .is_some_and(|items| items.len() > paused_nodes.len());
    let recently_closed_preview_limited =
        recently_closed_count > recently_closed_nodes.len() as u64;
    let archive_preview_limited = archive_candidates_count > archive_nodes.len() as u64;
    let projection_preview_limited = (sql_nodes_total as usize) > records.len()
        || open_preview_limited
        || paused_preview_limited
        || recently_closed_preview_limited
        || archive_preview_limited;
    let validation = json!({
        "projection_kind": TASK_GRAPH_STARTUP_PROJECTION_VERSION,
        "status": "valid",
        "validation_state": "valid",
        "projection_source": "graph_first_sql_validated",
        "source_truth_tables": ["ami.task_nodes", "ami.task_events", "ami.task_node_edges"],
        "truth_claim": false,
        "generated_at_epoch_ms": generated_at_epoch_ms,
        "bounds": task_graph_projection_bounds_json(),
        "active_source_event_id": active_source_event_id,
        "active_sql_task_node_id": active_record.task_node.task_node_id.to_string(),
        "sql_nodes_total": sql_nodes_total,
        "sql_events_total": sql_events_total,
        "sql_edges_total": sql_edges_total,
        "all_sql_edges_total": counts["all_sql_edges_total"].clone(),
        "all_sql_nodes_total": counts["all_sql_nodes_total"].clone(),
        "all_sql_events_total": counts["all_sql_events_total"].clone(),
        "projection_excluded_sql_nodes_count": counts["projection_excluded_sql_nodes_count"].clone(),
        "deprecated_sql_nodes_count": counts["deprecated_sql_nodes_count"].clone(),
        "quarantined_sql_nodes_count": counts["quarantined_sql_nodes_count"].clone(),
        "project_code": project.code,
        "namespace_code": namespace.code,
        "counts": {
            "active_tasks_count": 1,
            "open_siblings_count": open_siblings_count,
            "paused_branches_count": paused_branches_count,
            "recently_closed_count": recently_closed_count,
            "archive_candidates_count": archive_candidates_count,
        },
        "warnings": {
            "legacy_hot_historical_sql_nodes_count": counts["hot_historical_sql_nodes_count"].clone(),
            "projection_preview_limited": projection_preview_limited,
            "edge_preview_limited": edge_preview_limited,
            "open_preview_limited": open_preview_limited,
            "paused_preview_limited": paused_preview_limited,
            "recently_closed_preview_limited": recently_closed_preview_limited,
            "archive_preview_limited": archive_preview_limited,
        }
    });
    let tree = json!({
        "tree_version": PROJECT_TASK_TREE_VERSION,
        "projection_kind": TASK_GRAPH_STARTUP_PROJECTION_VERSION,
        "projection_source": "graph_first_sql_validated",
        "source_truth_tables": ["ami.task_nodes", "ami.task_events", "ami.task_node_edges"],
        "truth_claim": false,
        "validation_state": "valid",
        "storage_lane": "ami.task_nodes",
        "edge_storage_lane": "ami.task_node_edges",
        "project_code": project.code,
        "namespace_code": namespace.code,
        "root_task_id": root_task_id,
        "open_tasks_count": open_tasks_count,
        "active_tasks_count": 1,
        "open_siblings_count": open_siblings_count,
        "pending_return_count": paused_branches_count,
        "paused_branches_count": paused_branches_count,
        "recently_closed_count": recently_closed_count,
        "archive_candidates_count": archive_candidates_count,
        "sql_nodes_total": sql_nodes_total,
        "sql_events_total": sql_events_total,
        "nodes_total": sql_nodes_total,
        "nodes_total_source": "sql_total",
        "edges_total": edges.len(),
        "nodes_preview_count": nodes.len(),
        "sql_nodes_preview_count": nodes.len().saturating_sub(1),
        "synthetic_nodes_count": 1,
        "edges_preview_count": edges.len(),
        "edges_total_source": "bounded_projection_edges",
        "sql_edges_total": sql_edges_total,
        "all_sql_edges_total": counts["all_sql_edges_total"].clone(),
        "persisted_task_node_edges_preview_count": persisted_task_node_edges_preview_count,
        "sql_parent_edges_preview_count": sql_parent_edges_preview_count,
        "projection_only_edges_count": projection_only_edges_count,
        "edge_preview_limited": edge_preview_limited,
        "node_preview_limited": projection_preview_limited,
        "preview_limited": projection_preview_limited || edge_preview_limited,
        "nodes": nodes,
        "edges": edges,
        "validation": validation,
    });
    let ledger_entries = tree["nodes"]
        .as_array()
        .map(|nodes| {
            nodes
                .iter()
                .filter(|node| node["node_type"].as_str() != Some("projection_root"))
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let ledger = json!({
        "ledger_version": PROJECT_TASK_LEDGER_VERSION,
        "projection_kind": TASK_GRAPH_STARTUP_PROJECTION_VERSION,
        "projection_source": "graph_first_sql_validated",
        "source_truth_tables": ["ami.task_nodes", "ami.task_events", "ami.task_node_edges"],
        "truth_claim": false,
        "validation_state": "valid",
        "project_code": project.code,
        "namespace_code": namespace.code,
        "entries_count": sql_nodes_total,
        "entries_count_source": "sql_total",
        "entries_preview_count": ledger_entries.len(),
        "preview_limited": projection_preview_limited || edge_preview_limited,
        "node_preview_limited": projection_preview_limited,
        "edge_preview_limited": edge_preview_limited,
        "sql_edges_total": sql_edges_total,
        "all_sql_edges_total": counts["all_sql_edges_total"].clone(),
        "persisted_task_node_edges_preview_count": persisted_task_node_edges_preview_count,
        "open_tasks_count": open_tasks_count,
        "active_entries_count": 1,
        "open_entries_count": open_siblings_count,
        "pending_return_entries_count": paused_branches_count,
        "recently_closed_entries_count": recently_closed_count,
        "archive_candidate_entries_count": archive_candidates_count,
        "historical_handoffs_count": archive_candidates_count.saturating_add(recently_closed_count),
        "sql_nodes_total": sql_nodes_total,
        "sql_events_total": sql_events_total,
        "persistence_state": "graph_first_sql_validated",
        "storage_lane": "ami.task_nodes+ami.task_events",
        "edge_storage_lane": "ami.task_node_edges",
        "entries": ledger_entries,
        "validation": validation,
    });
    Some((tree, ledger, validation))
}

async fn overlay_task_graph_restore_projection(
    db: &Client,
    bundle: &mut Value,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
) -> Result<()> {
    let Some(restore) = bundle
        .get_mut("working_state_restore")
        .and_then(Value::as_object_mut)
    else {
        return Ok(());
    };
    let generated_at_epoch_ms = now_epoch_ms()?;
    let records = match postgres::list_task_graph_restore_projection_nodes(
        db,
        project.project_id,
        namespace.namespace_id,
        MAX_TASK_GRAPH_RESTORE_PROJECTION_NODES,
    )
    .await
    {
        Ok(records) => records,
        Err(error) => {
            set_required_task_refs_graph_validation(
                restore,
                "unknown",
                "task_graph_projection_nodes_read_failed",
            );
            restore.insert(
                "task_graph_projection_validation".to_string(),
                json!({
                    "projection_kind": TASK_GRAPH_STARTUP_PROJECTION_VERSION,
                    "status": "fallback_to_execctl_ledger",
                    "validation_state": "fallback_to_execctl_ledger",
                    "projection_source": "execctl_ledger_fallback",
                    "source_truth_tables": ["ami.task_nodes", "ami.task_events"],
                    "truth_claim": false,
                    "generated_at_epoch_ms": generated_at_epoch_ms,
                    "bounds": task_graph_projection_bounds_json(),
                    "reason": "task graph projection SQL node read failed",
                    "error": error.to_string(),
                }),
            );
            return Ok(());
        }
    };
    let counts = match postgres::task_graph_restore_projection_counts(
        db,
        project.project_id,
        namespace.namespace_id,
    )
    .await
    {
        Ok(counts) => counts,
        Err(error) => {
            set_required_task_refs_graph_validation(
                restore,
                "unknown",
                "task_graph_projection_counts_read_failed",
            );
            restore.insert(
                "task_graph_projection_validation".to_string(),
                json!({
                    "projection_kind": TASK_GRAPH_STARTUP_PROJECTION_VERSION,
                    "status": "fallback_to_execctl_ledger",
                    "validation_state": "fallback_to_execctl_ledger",
                    "projection_source": "execctl_ledger_fallback",
                    "source_truth_tables": ["ami.task_nodes", "ami.task_events"],
                    "truth_claim": false,
                    "generated_at_epoch_ms": generated_at_epoch_ms,
                    "bounds": task_graph_projection_bounds_json(),
                    "records_preview_count": records.len(),
                    "reason": "task graph projection SQL count read failed",
                    "error": error.to_string(),
                }),
            );
            return Ok(());
        }
    };
    let restore_value = Value::Object(restore.clone());
    if let Some(reason) = task_graph_projection_blocking_reason(&restore_value, &records, &counts) {
        set_required_task_refs_graph_validation(restore, "blocked", &reason);
        restore.insert(
            "task_graph_projection_validation".to_string(),
            json!({
                "projection_kind": TASK_GRAPH_STARTUP_PROJECTION_VERSION,
                "status": "fallback_to_execctl_ledger",
                "validation_state": "fallback_to_execctl_ledger",
                "projection_source": "execctl_ledger_fallback",
                "source_truth_tables": ["ami.task_nodes", "ami.task_events"],
                "truth_claim": false,
                "generated_at_epoch_ms": generated_at_epoch_ms,
                "bounds": task_graph_projection_bounds_json(),
                "sql_counts": counts,
                "reason": reason,
                "records_preview_count": records.len(),
            }),
        );
        return Ok(());
    }
    let visible_task_node_ids = records
        .iter()
        .map(|record| record.task_node.task_node_id)
        .collect::<Vec<_>>();
    let persisted_edges = match postgres::list_task_node_edges_for_nodes(
        db,
        project.project_id,
        namespace.namespace_id,
        &visible_task_node_ids,
        postgres::MAX_TASK_NODE_EDGE_PREVIEW,
    )
    .await
    {
        Ok(edges) => edges,
        Err(error) => {
            set_required_task_refs_graph_validation(
                restore,
                "unknown",
                "task_graph_projection_edges_read_failed",
            );
            restore.insert(
                "task_graph_projection_validation".to_string(),
                json!({
                    "projection_kind": TASK_GRAPH_STARTUP_PROJECTION_VERSION,
                    "status": "fallback_to_execctl_ledger",
                    "validation_state": "fallback_to_execctl_ledger",
                    "projection_source": "execctl_ledger_fallback",
                    "source_truth_tables": ["ami.task_nodes", "ami.task_events", "ami.task_node_edges"],
                    "truth_claim": false,
                    "generated_at_epoch_ms": generated_at_epoch_ms,
                    "bounds": task_graph_projection_bounds_json(),
                    "sql_counts": counts,
                    "records_preview_count": records.len(),
                    "reason": "task graph typed-edge read failed",
                    "error": error.to_string(),
                }),
            );
            return Ok(());
        }
    };
    let evidence_edges = match postgres::list_task_evidence_edges_for_nodes(
        db,
        project.project_id,
        namespace.namespace_id,
        &visible_task_node_ids,
        true,
        MAX_TASK_GRAPH_EVIDENCE_EDGE_PREVIEW,
    )
    .await
    {
        Ok(edges) => edges,
        Err(error) => {
            set_required_task_refs_graph_validation(
                restore,
                "unknown",
                "task_graph_projection_evidence_edges_read_failed",
            );
            restore.insert(
                "task_graph_projection_validation".to_string(),
                json!({
                    "projection_kind": TASK_GRAPH_STARTUP_PROJECTION_VERSION,
                    "status": "fallback_to_execctl_ledger",
                    "validation_state": "fallback_to_execctl_ledger",
                    "projection_source": "execctl_ledger_fallback",
                    "source_truth_tables": [
                        "ami.task_nodes", "ami.task_events", "ami.task_node_edges",
                        "ami.evidence_nodes", "ami.task_evidence_edges"
                    ],
                    "truth_claim": false,
                    "generated_at_epoch_ms": generated_at_epoch_ms,
                    "bounds": task_graph_projection_bounds_json(),
                    "sql_counts": counts,
                    "records_preview_count": records.len(),
                    "reason": "task graph evidence-edge read failed",
                    "error": error.to_string(),
                }),
            );
            return Ok(());
        }
    };
    let Some((mut tree, ledger, validation)) = build_task_graph_restore_projection_with_edges(
        project,
        namespace,
        &restore_value,
        &records,
        &persisted_edges,
        &counts,
        generated_at_epoch_ms,
    ) else {
        set_required_task_refs_graph_validation(
            restore,
            "blocked",
            "task_graph_projection_active_node_not_unique_or_event_backed",
        );
        restore.insert(
            "task_graph_projection_validation".to_string(),
            json!({
                "projection_kind": TASK_GRAPH_STARTUP_PROJECTION_VERSION,
                "status": "fallback_to_execctl_ledger",
                "validation_state": "fallback_to_execctl_ledger",
                "projection_source": "execctl_ledger_fallback",
                "source_truth_tables": ["ami.task_nodes", "ami.task_events"],
                "truth_claim": false,
                "generated_at_epoch_ms": generated_at_epoch_ms,
                "bounds": task_graph_projection_bounds_json(),
                "sql_counts": counts,
                "reason": "task graph projection could not identify exactly one event-backed active task for the current lease/lineage",
            }),
        );
        return Ok(());
    };
    attach_task_evidence_refs_to_restore_projection(&mut tree, &evidence_edges);
    let control_invariant = task_graph_projection_control_invariant_report(&restore_value, &tree);
    if control_invariant["status"].as_str() != Some("passed") {
        set_required_task_refs_graph_validation(
            restore,
            "blocked",
            "task_graph_projection_control_invariant_mismatch",
        );
        restore.insert(
            "task_graph_projection_validation".to_string(),
            json!({
                "projection_kind": TASK_GRAPH_STARTUP_PROJECTION_VERSION,
                "status": "fallback_to_execctl_ledger",
                "validation_state": "fallback_to_execctl_ledger",
                "projection_source": "execctl_ledger_fallback",
                "source_truth_tables": ["ami.task_nodes", "ami.task_events"],
                "truth_claim": false,
                "generated_at_epoch_ms": generated_at_epoch_ms,
                "bounds": task_graph_projection_bounds_json(),
                "sql_counts": counts,
                "reason": "control_invariant_mismatch",
                "control_invariant": control_invariant,
            }),
        );
        return Ok(());
    }
    let tree_summary = task_graph_projection_summary(&tree);
    let ledger_summary = task_graph_projection_ledger_summary(&ledger);
    restore.insert("project_task_tree".to_string(), tree);
    restore.insert(
        "project_task_tree_summary".to_string(),
        tree_summary.map(Value::String).unwrap_or(Value::Null),
    );
    restore.insert("project_task_ledger".to_string(), ledger);
    restore.insert(
        "project_task_ledger_summary".to_string(),
        ledger_summary.map(Value::String).unwrap_or(Value::Null),
    );
    let mut validation = validation;
    if let Some(validation_object) = validation.as_object_mut() {
        validation_object.insert("control_invariant".to_string(), control_invariant);
    }
    let has_required_task_refs = restore
        .get("required_task_refs")
        .and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
    set_required_task_refs_graph_validation(
        restore,
        if has_required_task_refs { "valid" } else { "not_required" },
        if has_required_task_refs {
            "ordered_required_task_refs_match_current_graph_native_nodes_and_have_task_events"
        } else {
            "no_structured_required_task_refs_to_validate"
        },
    );
    restore.insert("task_graph_projection_validation".to_string(), validation);
    Ok(())
}

fn overlay_execctl_active_lease(bundle: &mut Value, active_lease: Option<&ExecCtlTaskLeaseRecord>) {
    let Some(restore) = bundle
        .get_mut("working_state_restore")
        .and_then(Value::as_object_mut)
    else {
        return;
    };
    let Some(lease) = active_lease else {
        return;
    };
    let session_id = restore
        .get("session_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let owner_state = if lease.owner_session_id.as_deref() == Some(session_id) {
        "same_session_owner"
    } else {
        "previous_session_owner"
    };
    let (current_thread_id, thread_binding_state) =
        match crate::thread_binding::current_thread_id_result() {
            Ok(Some(current_thread_id)) => {
                let state = match lease.owner_thread_id.as_deref() {
                    Some(owner_thread_id) if owner_thread_id == current_thread_id => {
                        "same_thread_owner"
                    }
                    Some(_) => "different_thread_owner",
                    None => "lease_owner_thread_unbound",
                };
                (Some(current_thread_id), state)
            }
            Ok(None) => (None, "current_thread_binding_unavailable"),
            Err(_) => (None, "current_thread_binding_invalid"),
        };
    let lease_value = json!({
        "lease_version": "execctl-active-lease-v1",
        "lease_id": lease.lease_id.to_string(),
        "agent_scope": lease.agent_scope,
        "lease_state": lease.lease_state,
        "owner_session_id": lease.owner_session_id,
        "owner_thread_id": lease.owner_thread_id,
        "lease_owner_state": owner_state,
        "lease_owner_state_scope": "owner_session_id_vs_restore_session_id",
        "lease_thread_binding_state": thread_binding_state,
        "current_thread_id": current_thread_id,
        "source_snapshot_id": lease.source_snapshot_id.map(|value| value.to_string()),
        "source_event_id": lease.source_event_id,
        "source_kind": lease.source_kind,
        "headline": lease.headline,
        "next_step": lease.next_step,
        "local_path": lease.local_path,
        "acquired_at_epoch_ms": lease.acquired_at_epoch_ms,
        "heartbeat_at_epoch_ms": lease.heartbeat_at_epoch_ms,
        "expires_at_epoch_ms": lease.expires_at_epoch_ms,
        "created_at_epoch_ms": lease.created_at_epoch_ms,
        "updated_at_epoch_ms": lease.updated_at_epoch_ms,
        "storage_lane": "ami.execctl_task_leases",
    });
    restore.insert("execctl_active_lease".to_string(), lease_value.clone());
    if let Some(owner_thread_id) = lease
        .owner_thread_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        restore.insert("thread_id".to_string(), json!(owner_thread_id));
    } else {
        // An authoritative lease row without a thread owner must not inherit a stale
        // thread ID from the selected restore event.
        restore.insert("thread_id".to_string(), Value::Null);
    }
    if let Some(summary) = summarize_execctl_active_lease(&lease_value) {
        restore.insert("execctl_active_lease_summary".to_string(), json!(summary));
    }
}

fn overlay_client_budget_guard(bundle: &mut Value, client_budget_guard: &Value) {
    let Some(restore) = bundle
        .get_mut("working_state_restore")
        .and_then(Value::as_object_mut)
    else {
        return;
    };
    restore.insert(
        "client_budget_guard".to_string(),
        client_budget_guard.clone(),
    );
    let current_goal = restore["current_goal"]
        .as_str()
        .unwrap_or("ещё нет данных")
        .to_string();
    let next_step = restore["next_step"]
        .as_str()
        .unwrap_or("ещё нет данных")
        .to_string();
    let contract = restore
        .get("execctl_resume_contract")
        .cloned()
        .unwrap_or(Value::Null);
    let startup_next_action = build_startup_next_action(
        &current_goal,
        &next_step,
        &contract,
        client_budget_guard,
        restore["project"]["code"].as_str(),
        restore["namespace"]["code"].as_str(),
        restore["project"]["repo_root"].as_str(),
    );
    let startup_next_action_summary = summarize_startup_next_action(&startup_next_action);
    restore.insert("startup_next_action".to_string(), startup_next_action);
    if let Some(summary) = startup_next_action_summary {
        restore.insert("startup_next_action_summary".to_string(), json!(summary));
    }
}

fn default_client_budget_guard() -> Value {
    json!({
        "source": "dashboard_current_session_budget_guard_v2",
        "status": "unknown",
        "status_label": "нет данных",
        "should_rotate_chat_now": false,
        "should_rotate_chat_soon": false,
        "full_turn_savings_proven": false,
        "note": "client-budget guard ещё не materialized"
    })
}

fn fallback_client_budget_guard_from_error(error: &str) -> Value {
    let mut guard = default_client_budget_guard();
    if let Some(node) = guard.as_object_mut() {
        node.insert("status".to_string(), json!("unknown"));
        node.insert(
            "note".to_string(),
            json!(format!("client-budget guard не materialized: {error}")),
        );
    }
    guard
}

fn build_durable_project_task_ledger(
    project: &Value,
    namespace: &Value,
    entries: &[ExecCtlTaskLedgerEntryRecord],
    authoritative_event_id: &str,
    pending_return_queue: &Value,
) -> Value {
    let project_code = project["code"].as_str().unwrap_or_default();
    let namespace_code = namespace["code"].as_str().unwrap_or_default();
    let pending_event_ids = pending_return_queue
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["authoritative_event_id"].as_str())
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    let mut serialized_entries = Vec::new();

    for entry in entries {
        let task_role = if !authoritative_event_id.is_empty()
            && entry.source_event_id == authoritative_event_id
        {
            "active"
        } else if pending_event_ids
            .iter()
            .any(|value| value == &entry.source_event_id)
        {
            "pending_return"
        } else {
            "historical_handoff"
        };
        let task_state = match task_role {
            "active" => "active",
            "pending_return" => "suspended",
            _ => "superseded",
        };
        let resume_state = match task_role {
            "active" => "active",
            "pending_return" => "pending_return",
            _ => "historical_only",
        };
        serialized_entries.push(json!({
            "ledger_entry_id": entry.ledger_entry_id.to_string(),
            "task_id": format!("task::{}", entry.source_event_id),
            "headline": entry.headline,
            "next_step": entry.next_step,
            "summary": entry.summary,
            "task_role": task_role,
            "task_state": task_state,
            "resume_state": resume_state,
            "authoritative_event_id": entry.source_event_id,
            "recorded_at_epoch_ms": entry.recorded_at_epoch_ms,
            "created_at_epoch_ms": entry.created_at_epoch_ms,
            "event_kind": entry.event_kind,
            "source_kind": entry.source_kind,
            "source_snapshot_id": entry.source_snapshot_id.map(|value| value.to_string()),
            "agent_scope": entry.agent_scope,
            "session_id": entry.session_id,
            "thread_id": entry.thread_id,
            "active_files": entry.active_files,
            "open_questions": entry.open_questions,
            "materialized_notes": entry.materialized_notes,
            "pending_return_queue": entry.pending_return_queue,
            "local_path": entry.local_path,
        }));
    }

    let open_tasks_count = serialized_entries
        .iter()
        .filter(|entry| {
            matches!(
                entry["task_role"].as_str().unwrap_or_default(),
                "active" | "pending_return"
            )
        })
        .count();
    let historical_handoffs_count = serialized_entries
        .iter()
        .filter(|entry| entry["task_role"].as_str() == Some("historical_handoff"))
        .count();

    json!({
        "ledger_version": PROJECT_TASK_LEDGER_VERSION,
        "project_code": project_code,
        "namespace_code": namespace_code,
        "entries_count": serialized_entries.len(),
        "open_tasks_count": open_tasks_count,
        "historical_handoffs_count": historical_handoffs_count,
        "persistence_state": "durable_postgres",
        "storage_lane": "ami.execctl_task_ledger_entries",
        "entries": serialized_entries,
    })
}

fn build_execctl_resume_contract(
    project_task_tree: &Value,
    pending_return_queue: &Value,
    required_task_set: &[String],
) -> Value {
    let nodes = project_task_tree["nodes"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let active_task = nodes
        .iter()
        .find(|item| item["task_role"].as_str() == Some("active"))
        .cloned()
        .unwrap_or(Value::Null);
    let required_return_task = nodes
        .iter()
        .find(|item| {
            item["task_role"].as_str() == Some("pending_return")
                && is_meaningful_pending_return_headline(
                    item["headline"].as_str().unwrap_or_default(),
                )
        })
        .cloned()
        .or_else(|| {
            pending_return_queue
                .as_array()
                .and_then(|items| {
                    items.iter().find(|item| {
                        is_meaningful_pending_return_headline(
                            item["headline"].as_str().unwrap_or_default(),
                        )
                    })
                })
                .cloned()
        })
        .unwrap_or(Value::Null);
    let pending_return_count = nodes
        .iter()
        .filter(|item| item["task_role"].as_str() == Some("pending_return"))
        .count();
    let required_task_set_count = required_task_set.len();
    let resume_state = if required_return_task.is_null() {
        "clear"
    } else {
        "return_required"
    };
    json!({
        "contract_version": "execctl-resume-contract-v1",
        "resume_state": resume_state,
        "no_silent_drop": true,
        "pending_return_count": pending_return_count,
        "active_task": active_task,
        "required_return_task": required_return_task,
        "required_task_set_count": required_task_set_count,
        "required_task_set": required_task_set,
    })
}

fn summarize_execctl_resume_contract(value: &Value) -> Option<String> {
    if value["resume_state"].as_str() == Some("clear") {
        return Some("clear".to_string());
    }
    let required = &value["required_return_task"];
    let headline = required["headline"]
        .as_str()
        .filter(|item| !item.is_empty())
        .unwrap_or("ещё нет данных");
    let count = value["pending_return_count"]
        .as_u64()
        .map(|count| count.to_string())
        .unwrap_or_else(|| "?".to_string());
    let required_task_set_count = value["required_task_set_count"].as_u64().or_else(|| {
        value["required_task_set"]
            .as_array()
            .map(|items| items.len() as u64)
    });
    let mut summary = format!(
        "return_required({count}): {}",
        collapse_human_text(headline, 72)
    );
    if let Some(required_task_set_count) = required_task_set_count.filter(|count| *count > 0) {
        summary.push_str(&format!(" + required_task_set({required_task_set_count})"));
    }
    Some(summary)
}

pub(crate) fn build_rotate_chat_action_bundle(
    project_code: Option<&str>,
    namespace_code: Option<&str>,
    repo_root: Option<&str>,
    preserves_return_obligation: bool,
    recommended_headline: Option<&str>,
    recommended_next_step: Option<&str>,
) -> Value {
    build_rotate_chat_action_bundle_for_stage(
        project_code,
        namespace_code,
        repo_root,
        preserves_return_obligation,
        recommended_headline,
        recommended_next_step,
        HostContextCompactionStage::Inactive,
    )
}

pub(crate) fn build_rotate_chat_action_bundle_for_stage(
    project_code: Option<&str>,
    namespace_code: Option<&str>,
    repo_root: Option<&str>,
    preserves_return_obligation: bool,
    recommended_headline: Option<&str>,
    recommended_next_step: Option<&str>,
    host_context_compaction_stage: HostContextCompactionStage,
) -> Value {
    build_rotate_chat_action_bundle_for_stage_with_preference(
        project_code,
        namespace_code,
        repo_root,
        preserves_return_obligation,
        recommended_headline,
        recommended_next_step,
        host_context_compaction_stage,
        true,
    )
}

pub(crate) fn build_rotate_chat_action_bundle_for_stage_with_preference(
    project_code: Option<&str>,
    namespace_code: Option<&str>,
    repo_root: Option<&str>,
    preserves_return_obligation: bool,
    recommended_headline: Option<&str>,
    recommended_next_step: Option<&str>,
    host_context_compaction_stage: HostContextCompactionStage,
    prefer_same_thread_host_control_primary: bool,
) -> Value {
    let (thread_id, thread_binding_conflict) =
        match crate::thread_binding::current_thread_id_result() {
            Ok(thread_id) => (thread_id, None),
            Err(error) => (None, Some(error.to_string())),
        };
    build_rotate_chat_action_bundle_for_stage_with_preference_and_primary_command(
        project_code,
        namespace_code,
        repo_root,
        preserves_return_obligation,
        recommended_headline,
        recommended_next_step,
        host_context_compaction_stage,
        prefer_same_thread_host_control_primary,
        thread_id.as_deref(),
        None,
        thread_binding_conflict.as_deref(),
    )
}

pub(crate) fn build_rotate_chat_action_bundle_for_stage_with_preference_and_primary_command(
    project_code: Option<&str>,
    namespace_code: Option<&str>,
    repo_root: Option<&str>,
    preserves_return_obligation: bool,
    recommended_headline: Option<&str>,
    recommended_next_step: Option<&str>,
    host_context_compaction_stage: HostContextCompactionStage,
    prefer_same_thread_host_control_primary: bool,
    thread_id: Option<&str>,
    primary_command_id: Option<&str>,
    thread_binding_conflict: Option<&str>,
) -> Value {
    let project_code = project_code.filter(|value| !value.is_empty());
    let namespace_code = namespace_code.filter(|value| !value.is_empty());
    let repo_root = repo_root.filter(|value| !value.is_empty());
    let recommended_headline = recommended_headline
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let recommended_next_step = recommended_next_step
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let mut missing_inputs = Vec::new();
    if project_code.is_none() {
        missing_inputs.push("project_code");
    }
    if namespace_code.is_none() {
        missing_inputs.push("namespace_code");
    }
    if repo_root.is_none() {
        missing_inputs.push("repo_root");
    }
    if thread_binding_conflict.is_some() {
        missing_inputs.push("thread_id_conflict");
    }
    let project_arg = project_code.unwrap_or("<project_code_required>");
    let namespace_arg = namespace_code.unwrap_or("<namespace_code_required>");
    let repo_root_arg = repo_root.unwrap_or("<repo_root_required>");
    let handoff_command = build_workspace_aware_handoff_command(
        project_code,
        namespace_code,
        repo_root,
        recommended_headline,
        recommended_next_step,
    );
    let startup_command = build_workspace_aware_startup_command(
        project_code,
        namespace_code,
        repo_root,
        "live_continuity_startup",
        true,
    );
    let rotate_helper_command =
        build_workspace_aware_rotate_helper_command(project_code, namespace_code, repo_root);
    let host_current_thread_control =
        build_host_current_thread_control_surface_for_thread_and_stage_with_primary_command(
            thread_id,
            if host_context_compaction_stage == HostContextCompactionStage::Inactive {
                HostContextCompactionStage::Inactive
            } else {
                host_context_compaction_stage
            },
            primary_command_id,
        );
    let mut host_current_thread_control = host_current_thread_control;
    if let Some(conflict) = thread_binding_conflict
        && let Some(root) = host_current_thread_control.as_object_mut()
    {
        root.insert(
            "thread_binding_state".to_string(),
            json!("conflicting_thread_identity_aliases"),
        );
        root.insert("thread_binding_error".to_string(), json!(conflict));
        root.insert("automation_ready".to_string(), json!(false));
        if let Some(external_uri_launch) = root
            .get_mut("external_uri_launch")
            .and_then(Value::as_object_mut)
        {
            external_uri_launch.insert(
                "verification_state".to_string(),
                json!("thread_binding_conflict"),
            );
            external_uri_launch.insert("platform_launch_command".to_string(), Value::Null);
            external_uri_launch.insert("uri".to_string(), Value::Null);
            external_uri_launch.insert("route_path".to_string(), Value::Null);
        }
    }
    let host_current_thread_control_launch_command = if prefer_same_thread_host_control_primary {
        build_host_current_thread_control_observe_launch_command(
            project_code,
            namespace_code,
            repo_root,
            &host_current_thread_control,
        )
    } else {
        None
    };
    let same_thread_host_control_primary = host_current_thread_control_launch_command.is_some();
    let (primary_command_kind, primary_command) =
        if let Some(command) = host_current_thread_control_launch_command.clone() {
            (
                Some("same_thread_host_control_launch_command"),
                Some(command),
            )
        } else if let Some(command) = rotate_helper_command.clone() {
            (Some("rotate_helper_command"), Some(command))
        } else {
            (None, None)
        };
    let copy_paste_ready =
        primary_command.is_some() || (rotate_helper_command.is_some() && startup_command.is_some());
    let order = if same_thread_host_control_primary {
        json!([
            "run_same_thread_host_control",
            "confirm_surface_effect",
            "fallback_rotate_chat"
        ])
    } else {
        json!([
            "run_rotate_helper",
            "open_fresh_chat",
            "run_continuity_startup"
        ])
    };
    let delivery_surface_order = if same_thread_host_control_primary {
        json!([
            "run_same_thread_host_control",
            "confirm_surface_effect",
            "fallback_rotate_chat"
        ])
    } else {
        json!([
            "run_rotate_helper",
            "open_delivery_surface",
            "run_continuity_startup"
        ])
    };
    let open_delivery_surface_summary = if same_thread_host_control_primary {
        "если same-thread compact control не снизил burn, открой новую чистую рабочую поверхность клиента вручную"
    } else {
        "после rotate helper открой новую чистую рабочую поверхность клиента вручную"
    };
    json!({
        "bundle_version": "rotate-chat-action-bundle-v1",
        "ready_for_automation": missing_inputs.is_empty(),
        "missing_inputs": missing_inputs,
        "preserves_return_obligation": preserves_return_obligation,
        "host_current_thread_control": host_current_thread_control,
        "thread_binding_state": if thread_binding_conflict.is_some() {
            "conflicting_thread_identity_aliases"
        } else if thread_id.is_some() {
            "current_thread_bound"
        } else {
            "current_thread_unbound"
        },
        "thread_binding_error": thread_binding_conflict,
        "recommended_handoff": {
            "available": recommended_headline.is_some() && recommended_next_step.is_some(),
            "headline": recommended_headline,
            "next_step": recommended_next_step,
        },
        "operator_flow": {
            "copy_paste_ready": copy_paste_ready,
            "primary_command_kind": primary_command_kind,
            "primary_command": primary_command,
            "host_current_thread_control_launch_command":
                host_current_thread_control_launch_command,
            "rotate_helper_command": rotate_helper_command,
            "handoff_command": handoff_command,
            "open_fresh_chat_summary": open_delivery_surface_summary,
            "open_delivery_surface_summary": open_delivery_surface_summary,
            "startup_command": startup_command,
        },
        "order": order,
        "delivery_surface_order": delivery_surface_order,
        "run_same_thread_host_control": {
            "subcommand": "observe client-budget-host-control-launch",
            "argv_template": if let Some(thread_id) =
                host_current_thread_control["thread_id"].as_str()
            {
                json!([
                    "amai",
                    "observe",
                    "client-budget-host-control-launch",
                    "--thread-id",
                    thread_id,
                    "--command-id",
                    host_current_thread_control["command_id"].as_str().unwrap_or("<command_id_required>"),
                    "--project",
                    project_arg,
                    "--namespace",
                    namespace_arg,
                    "--repo-root",
                    repo_root_arg
                ])
            } else {
                Value::Null
            },
            "project": project_code,
            "namespace": namespace_code,
            "repo_root": repo_root,
            "thread_id": host_current_thread_control["thread_id"].as_str(),
            "command_id": host_current_thread_control["command_id"].as_str(),
            "preferred_before_rotate": same_thread_host_control_primary
        },
        "confirm_surface_effect": {
            "action_kind": "confirm_host_current_thread_control_feedback",
            "required": same_thread_host_control_primary,
            "summary": if same_thread_host_control_primary {
                "после запуска compact surface отметь, открылся ли он и помог ли уменьшить regrowth/burn"
            } else {
                "same-thread compact confirmation не требуется"
            }
        },
        "run_rotate_helper": {
            "subcommand": "continuity rotate-chat",
            "argv_template": [
                "amai",
                "continuity",
                "rotate-chat",
                "--project",
                project_arg,
                "--namespace",
                namespace_arg,
                "--repo-root",
                repo_root_arg
            ],
            "project": project_code,
            "namespace": namespace_code,
            "repo_root": repo_root,
            "captures_handoff": true,
            "prints_startup_command": true
        },
        "fallback_rotate_chat": {
            "available": rotate_helper_command.is_some(),
            "summary": "если same-thread compact window не помог, fallback — continuity rotate-chat и fresh continuity startup",
            "rotate_helper_command": rotate_helper_command,
            "startup_command": startup_command
        },
        "capture_continuity_handoff": {
            "subcommand": "continuity handoff",
            "argv_template": [
                "amai",
                "continuity",
                "handoff",
                "--project",
                project_arg,
                "--namespace",
                namespace_arg,
                "--headline",
                "<headline_required>",
                "--next-step",
                "<next_step_required>",
                "--promote-active-workline"
            ],
            "project": project_code,
            "namespace": namespace_code,
            "requires_caller_supplied": ["headline", "next_step"],
            "details_file_optional": true
        },
        "open_fresh_chat": {
            "action_kind": "open_fresh_client_chat",
            "required": true
        },
        "open_delivery_surface": {
            "action_kind": "open_fresh_client_chat",
            "required": true
        },
        "run_continuity_startup": {
            "subcommand": "continuity startup",
            "argv_template": [
                "amai",
                "continuity",
                "startup",
                "--project",
                project_arg,
                "--namespace",
                namespace_arg,
                "--repo-root",
                repo_root_arg,
                "--token-source-kind",
                "live_continuity_startup",
                "--json"
            ],
            "project": project_code,
            "namespace": namespace_code,
            "repo_root": repo_root,
            "token_source_kind": "live_continuity_startup"
        }
    })
}

pub(crate) fn build_wait_for_global_client_budget_action_bundle(
    project_code: Option<&str>,
    namespace_code: Option<&str>,
    repo_root: Option<&str>,
    preserves_return_obligation: bool,
    recommended_headline: Option<&str>,
    recommended_next_step: Option<&str>,
) -> Value {
    let project_code = project_code.filter(|value| !value.is_empty());
    let namespace_code = namespace_code.filter(|value| !value.is_empty());
    let repo_root = repo_root.filter(|value| !value.is_empty());
    let recommended_headline = recommended_headline
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let recommended_next_step = recommended_next_step
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let mut missing_inputs = Vec::new();
    if project_code.is_none() {
        missing_inputs.push("project_code");
    }
    if namespace_code.is_none() {
        missing_inputs.push("namespace_code");
    }
    if repo_root.is_none() {
        missing_inputs.push("repo_root");
    }
    let project_arg = project_code.unwrap_or("<project_code_required>");
    let namespace_arg = namespace_code.unwrap_or("<namespace_code_required>");
    let repo_root_arg = repo_root.unwrap_or("<repo_root_required>");
    let handoff_command = build_workspace_aware_handoff_command(
        project_code,
        namespace_code,
        repo_root,
        recommended_headline,
        recommended_next_step,
    );
    let startup_command = match (project_code, namespace_code, repo_root) {
        (Some(project), Some(namespace), Some(root)) => Some(shell_join_command(&[
            "amai",
            "continuity",
            "startup",
            "--project",
            project,
            "--namespace",
            namespace,
            "--repo-root",
            root,
            "--token-source-kind",
            "live_continuity_startup",
            "--json",
        ])),
        _ => None,
    };
    json!({
        "bundle_version": "wait-client-budget-action-bundle-v1",
        "ready_for_automation": missing_inputs.is_empty(),
        "missing_inputs": missing_inputs,
        "preserves_return_obligation": preserves_return_obligation,
        "budget_source": build_global_client_limit_source_contract(),
        "recommended_handoff": {
            "available": recommended_headline.is_some() && recommended_next_step.is_some(),
            "headline": recommended_headline,
            "next_step": recommended_next_step,
        },
        "operator_flow": {
            "copy_paste_ready": handoff_command.is_some() && startup_command.is_some(),
            "handoff_command": handoff_command,
            "wait_summary": "не отвечай содержательно, пока не восстановится окно клиентского лимита",
            "resume_after_recovery_summary": "после восстановления лимита снова проверь continuity startup или client-budget guard перед следующим substantive reply",
            "startup_after_recovery_command": startup_command,
        },
        "order": [
            "capture_continuity_handoff",
            "wait_for_budget_recovery",
            "recheck_after_recovery"
        ],
        "capture_continuity_handoff": {
            "subcommand": "continuity handoff",
            "argv_template": [
                "amai",
                "continuity",
                "handoff",
                "--project",
                project_arg,
                "--namespace",
                namespace_arg,
                "--headline",
                "<headline_required>",
                "--next-step",
                "<next_step_required>",
                "--promote-active-workline"
            ],
            "project": project_code,
            "namespace": namespace_code,
            "requires_caller_supplied": ["headline", "next_step"],
            "details_file_optional": true
        },
        "wait_for_budget_recovery": {
            "action_kind": "wait_for_global_client_budget_recovery",
            "required": true,
            "summary": "дождись нового окна клиентского лимита или снижения внешнего расхода"
        },
        "recheck_after_recovery": {
            "subcommand": "continuity startup",
            "argv_template": [
                "amai",
                "continuity",
                "startup",
                "--project",
                project_arg,
                "--namespace",
                namespace_arg,
                "--repo-root",
                repo_root_arg,
                "--token-source-kind",
                "live_continuity_startup",
                "--json"
            ],
            "project": project_code,
            "namespace": namespace_code,
            "repo_root": repo_root,
            "token_source_kind": "live_continuity_startup",
            "summary": "после восстановления лимита заново проверь continuity startup и только потом продолжай substantive reply"
        }
    })
}

fn build_startup_next_action(
    current_goal: &str,
    next_step: &str,
    contract: &Value,
    client_budget_guard: &Value,
    project_code: Option<&str>,
    namespace_code: Option<&str>,
    repo_root: Option<&str>,
) -> Value {
    let resume_state = contract["resume_state"].as_str().unwrap_or("clear");
    let no_silent_drop = contract["no_silent_drop"].as_bool().unwrap_or(true);
    let active_task = &contract["active_task"];
    let required_return_task = &contract["required_return_task"];
    let active_headline = active_task["headline"]
        .as_str()
        .filter(|value| !value.is_empty())
        .unwrap_or(current_goal);
    let active_next_step = active_task["next_step"]
        .as_str()
        .filter(|value| !value.is_empty())
        .unwrap_or(next_step);
    let required_headline = required_return_task["headline"]
        .as_str()
        .filter(|value| !value.is_empty());
    let required_next_step = required_return_task["next_step"]
        .as_str()
        .filter(|value| !value.is_empty());
    let required_task_set = extract_required_task_set_from_value(&contract["required_task_set"]);
    let required_task_set_summary = summarize_required_task_set(&required_task_set);
    let required_task_set_next_step = required_task_set.first().map(String::as_str);
    let has_required_task_set = !required_task_set.is_empty();
    let required_task_refs = contract["required_task_refs"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let required_task_refs_integrity = contract["required_task_refs_integrity"].clone();
    let required_task_refs_status = required_task_refs_integrity["status"]
        .as_str()
        .unwrap_or("unknown");
    let required_task_refs_graph_status = required_task_refs_integrity["graph_validation"]["status"]
        .as_str()
        .unwrap_or("not_checked");
    let _ = client_budget_guard;
    let _ = project_code;
    let _ = namespace_code;
    let _ = repo_root;
    if resume_state != "clear" && required_headline.is_some() {
        json!({
            "action_version": "startup-next-action-v1",
            "action_kind": "resume_required_return_task",
            "blocking": true,
            "reason": if required_task_refs_status == "blocked"
                || required_task_refs_graph_status == "blocked"
            {
                "required_return_task_refs_blocked"
            } else if !has_required_task_set && !required_task_refs.is_empty()
                && (required_task_refs_status != "resolved" || required_task_refs_graph_status != "valid")
            {
                "required_return_task_refs_unverified"
            } else {
                "execctl_return_required"
            },
            "resume_state": resume_state,
            "no_silent_drop": no_silent_drop,
            "headline": required_headline,
            "next_step": required_next_step,
            "required_task_set": required_task_set,
            "required_task_set_summary": required_task_set_summary,
            "required_task_refs": required_task_refs,
            "required_task_refs_integrity": required_task_refs_integrity,
        })
    } else if has_required_task_set {
        json!({
            "action_version": "startup-next-action-v1",
            "action_kind": "honor_required_task_set",
            "blocking": true,
            "reason": "required_task_set_present",
            "resume_state": resume_state,
            "no_silent_drop": no_silent_drop,
            "headline": active_headline,
            "next_step": required_task_set_next_step.unwrap_or(active_next_step),
            "required_task_set": required_task_set,
            "required_task_set_summary": required_task_set_summary,
            "required_task_refs": required_task_refs,
            "required_task_refs_integrity": required_task_refs_integrity,
        })
    } else {
        json!({
            "action_version": "startup-next-action-v1",
            "action_kind": "continue_active_workline",
            "blocking": false,
            "reason": "active_workline_restored",
            "resume_state": resume_state,
            "no_silent_drop": no_silent_drop,
            "headline": active_headline,
            "next_step": active_next_step,
            "required_task_set": required_task_set,
            "required_task_set_summary": required_task_set_summary,
            "required_task_refs": required_task_refs,
            "required_task_refs_integrity": required_task_refs_integrity,
        })
    }
}

fn summarize_startup_next_action(value: &Value) -> Option<String> {
    let action_kind = value["action_kind"]
        .as_str()
        .filter(|item| !item.is_empty())?;
    let headline = value["headline"]
        .as_str()
        .filter(|item| !item.is_empty())
        .unwrap_or("ещё нет данных");
    let mut summary = format!("{action_kind}: {}", collapse_human_text(headline, 72));
    if action_kind == "honor_required_task_set"
        && let Some(task_summary) = value["required_task_set_summary"]
            .as_str()
            .filter(|item| !item.is_empty())
    {
        summary.push_str(&format!(" ({})", collapse_human_text(task_summary, 72)));
    }
    Some(summary)
}

fn normalize_next_step_hint(value: &str) -> String {
    let mut normalized = value.trim().to_string();
    for _ in 0..3 {
        let mut stripped = false;
        for label in [
            "Ближайший обязательный следующий шаг:",
            "Ближайший обязательный следующий шаг был такой:",
            "Следующий обязательный следующий шаг:",
            "Следующий обязательный шаг:",
            "Nearest mandatory next step:",
        ] {
            if let Some(rest) = normalized.strip_prefix(label) {
                normalized = rest
                    .trim_start_matches(|ch: char| ch == ':' || ch == '-' || ch.is_whitespace())
                    .trim()
                    .to_string();
                stripped = true;
                break;
            }
        }
        if !stripped {
            break;
        }
    }
    normalized
        .trim_end_matches(['`', '"', '\'', '«', '»', '|'])
        .trim()
        .to_string()
}

fn summarize_details(details: &str, headline: &str, next_step: &str) -> String {
    let trimmed = details.trim();
    if trimmed.is_empty() {
        format!("{headline}. Дальше: {next_step}.")
    } else {
        let collapsed = trimmed.split_whitespace().collect::<Vec<_>>().join(" ");
        if collapsed.chars().count() > 260 {
            format!("{}...", collapsed.chars().take(260).collect::<String>())
        } else {
            collapsed
        }
    }
}

fn extract_paths_from_text(text: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for token in text.split_whitespace() {
        let cleaned = token
            .trim_matches(|ch: char| {
                matches!(
                    ch,
                    '(' | ')' | '[' | ']' | '"' | '\'' | ',' | ';' | '`' | '|'
                )
            })
            .trim_end_matches(['.', ':', '`', '|']);
        if cleaned.starts_with("/home/") {
            push_unique(&mut paths, cleaned.to_string());
        } else if let Some(start) = cleaned.find("/home/") {
            push_unique(&mut paths, cleaned[start..].to_string());
        }
        if paths.len() >= MAX_ACTIVE_FILES {
            break;
        }
    }
    paths
}

fn extract_first_question(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| line.ends_with('?'))
        .map(ToOwned::to_owned)
}

fn derive_open_questions(text: &str) -> Vec<String> {
    let mut questions = Vec::new();
    let trimmed = text.trim();
    if looks_like_question(trimmed) {
        push_unique(&mut questions, trimmed.to_string());
    }
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if looks_like_question(line) {
            push_unique(&mut questions, line.to_string());
        }
        if questions.len() >= MAX_OPEN_QUESTIONS {
            break;
        }
    }
    questions
}

fn extract_materialized_notes(text: &str) -> Vec<String> {
    let mut notes = Vec::new();
    let lines = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();
    let mut saw_bullets = false;
    for line in &lines {
        if let Some(rest) = line.strip_prefix("- ") {
            push_unique(&mut notes, rest.trim().to_string());
            saw_bullets = true;
        }
        if notes.len() >= MAX_MATERIALIZED_NOTES {
            break;
        }
    }
    if saw_bullets {
        return notes;
    }
    for line in lines {
        if is_section_heading(line) || looks_like_question(line) {
            continue;
        }
        let chars = line.chars().count();
        if (16..=220).contains(&chars) {
            push_unique(&mut notes, line.to_string());
        }
        if notes.len() >= MAX_MATERIALIZED_NOTES {
            break;
        }
    }
    notes
}

fn extract_required_task_set(text: &str) -> Vec<String> {
    let mut tasks = Vec::new();
    let mut in_section = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if in_section {
                break;
            }
            continue;
        }
        let lower = trimmed.to_lowercase();
        let is_header = trimmed.ends_with(':')
            && [
                "задач",
                "обязател",
                "нужно",
                "требует",
                "todo",
                "tasks",
                "must",
                "pending",
                "не выполнен",
                "не закрыт",
            ]
            .iter()
            .any(|needle| lower.contains(needle));
        if is_header {
            in_section = true;
            continue;
        }
        if trimmed.starts_with("- [x]")
            || trimmed.starts_with("* [x]")
            || trimmed.starts_with("• [x]")
        {
            continue;
        }
        if trimmed.starts_with("- [ ]")
            || trimmed.starts_with("* [ ]")
            || trimmed.starts_with("• [ ]")
        {
            push_unique(&mut tasks, clean_task_line(trimmed));
            continue;
        }
        if in_section
            && (trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("• "))
        {
            push_unique(&mut tasks, clean_task_line(trimmed));
        }
    }
    tasks.truncate(MAX_REQUIRED_TASK_SET);
    tasks
}

fn extract_required_task_set_from_event(event: &Value) -> Vec<String> {
    let mut tasks = Vec::new();
    if let Some(items) = event["required_task_set"].as_array() {
        for item in items {
            if let Some(value) = item
                .as_str()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                push_unique(&mut tasks, value.to_string());
            }
        }
    }
    tasks.truncate(MAX_REQUIRED_TASK_SET);
    tasks
}

fn extract_required_task_set_from_value(value: &Value) -> Vec<String> {
    let mut tasks = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            if let Some(value) = item
                .as_str()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                push_unique(&mut tasks, value.to_string());
            }
        }
    }
    tasks.truncate(MAX_REQUIRED_TASK_SET);
    tasks
}

fn summarize_required_task_set(tasks: &[String]) -> Option<String> {
    if tasks.is_empty() {
        return None;
    }
    let first = collapse_human_text(&tasks[0], 64);
    if tasks.len() == 1 {
        Some(first)
    } else {
        Some(format!("{} задач(и): {first}", tasks.len()))
    }
}

fn clean_task_line(line: &str) -> String {
    let trimmed = line
        .trim_start_matches("- [ ]")
        .trim_start_matches("* [ ]")
        .trim_start_matches("• [ ]")
        .trim_start_matches("- ")
        .trim_start_matches("* ")
        .trim_start_matches("• ")
        .trim();
    trimmed.trim_end_matches(['.', ';', ':']).trim().to_string()
}

fn looks_like_question(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.ends_with('?') {
        return true;
    }
    if is_section_heading(trimmed) || trimmed.chars().count() > 180 {
        return false;
    }
    let lower = trimmed.to_lowercase();
    [
        "почему ",
        "зачем ",
        "как ",
        "где ",
        "когда ",
        "что ",
        "можно ли ",
        "нужно ли ",
        "what ",
        "why ",
        "how ",
        "where ",
        "when ",
        "can ",
    ]
    .iter()
    .any(|needle| lower.starts_with(needle))
}

fn is_section_heading(value: &str) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty() && trimmed.ends_with(':') && !trimmed.ends_with("?:")
}

fn collect_unique_strings(target: &mut Vec<String>, value: &Value) {
    let Some(items) = value.as_array() else {
        return;
    };
    for item in items {
        if let Some(text) = item.as_str().filter(|text| !text.is_empty()) {
            push_unique(target, text.to_string());
        }
    }
}

fn collect_active_files(target: &mut Vec<String>, value: &Value) {
    let Some(items) = value.as_array() else {
        return;
    };
    for item in items {
        if let Some(text) = item
            .as_str()
            .map(normalize_recorded_path)
            .filter(|text| !text.is_empty())
        {
            push_unique(target, text);
        }
    }
}

fn collect_open_questions(target: &mut Vec<String>, value: &Value) {
    let Some(items) = value.as_array() else {
        return;
    };
    for item in items {
        if let Some(text) = item.as_str().map(str::trim).filter(|text| !text.is_empty())
            && looks_like_question(text)
            && !text.contains('\n')
            && text.chars().count() <= 180
        {
            push_unique(target, text.to_string());
        }
    }
}

fn normalize_recorded_path(value: &str) -> String {
    value
        .trim()
        .trim_matches(|ch: char| {
            matches!(
                ch,
                '(' | ')' | '[' | ']' | '"' | '\'' | ',' | ';' | '`' | '|'
            )
        })
        .trim_end_matches(['.', ':', '`', '|'])
        .trim()
        .to_string()
}

fn collect_materialized_notes(target: &mut Vec<String>, value: &Value) {
    let Some(items) = value.as_array() else {
        return;
    };
    for item in items {
        if let Some(text) = item.as_str().map(str::trim).filter(|text| !text.is_empty())
            && !is_section_heading(text)
            && !looks_like_question(text)
            && !text.contains('\n')
            && (16..=220).contains(&text.chars().count())
        {
            push_unique(target, text.to_string());
        }
    }
}

fn push_unique(target: &mut Vec<String>, value: String) {
    if !target.iter().any(|existing| existing == &value) {
        target.push(value);
    }
}

fn print_string_list(label: &str, value: &Value, limit: usize) {
    let Some(items) = value.as_array() else {
        return;
    };
    if items.is_empty() {
        return;
    }
    let rendered = items
        .iter()
        .filter_map(Value::as_str)
        .take(limit)
        .collect::<Vec<_>>()
        .join(" | ");
    if !rendered.is_empty() {
        println!("{label}: {rendered}");
    }
}

fn print_recent_actions(label: &str, value: &Value, limit: usize) {
    let Some(items) = value.as_array() else {
        return;
    };
    let rendered = items
        .iter()
        .take(limit)
        .filter_map(|item| {
            let headline = item["headline"].as_str().unwrap_or_default();
            let summary = item["summary"].as_str().unwrap_or_default();
            if headline.is_empty() && summary.is_empty() {
                None
            } else if !headline.is_empty() {
                Some(headline.to_string())
            } else {
                Some(collapse_human_text(summary, 120))
            }
        })
        .collect::<Vec<_>>()
        .join(" || ");
    if !rendered.is_empty() {
        println!("{label}: {rendered}");
    }
}

fn collapse_human_text(text: &str, max_chars: usize) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= max_chars {
        collapsed
    } else {
        collapsed.chars().take(max_chars).collect::<String>() + "..."
    }
}

fn human_duration_ms(duration_ms: u64) -> String {
    let duration_secs = duration_ms / 1000;
    let hours = duration_secs / 3600;
    let minutes = (duration_secs % 3600) / 60;
    if hours > 0 {
        format!("{hours} ч. {minutes} мин.")
    } else if minutes > 0 {
        format!("{minutes} мин.")
    } else {
        format!("{} сек.", duration_secs)
    }
}

fn now_epoch_ms() -> Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock before unix epoch")?
        .as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use crate::postgres;
    use proptest::prelude::*;
    use serde_json::json;
    use std::sync::OnceLock;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use uuid::Uuid;

    static ENV_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

    async fn env_lock() -> tokio::sync::MutexGuard<'static, ()> {
        ENV_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .lock()
            .await
    }

    fn env_lock_sync() -> tokio::sync::MutexGuard<'static, ()> {
        ENV_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .blocking_lock()
    }

    struct FakeSnapshotSpec<'a> {
        project_code: &'a str,
        namespace_code: &'a str,
        agent_scope: &'a str,
        session_id: &'a str,
        event_kind: &'a str,
        headline: &'a str,
        next_step_hint: &'a str,
        summary: &'a str,
        offset: i64,
    }

    fn graph_projection_test_project() -> ProjectRecord {
        ProjectRecord {
            project_id: Uuid::new_v4(),
            code: "amai".to_string(),
            display_name: "Amai".to_string(),
            repo_root: "/home/art/agent-memory-index".to_string(),
            visibility_scope: "project_shared".to_string(),
            updated_at: String::new(),
        }
    }

    fn graph_projection_test_namespace() -> NamespaceRecord {
        NamespaceRecord {
            namespace_id: Uuid::new_v4(),
            code: "continuity".to_string(),
            display_name: "Continuity".to_string(),
            retrieval_mode: "local_strict".to_string(),
        }
    }

    fn graph_projection_restore(active_event_id: &str, current_tree: Value) -> Value {
        json!({
            "project": {
                "code": "amai",
                "display_name": "Amai",
                "repo_root": "/home/art/agent-memory-index"
            },
            "namespace": {
                "code": "continuity",
                "display_name": "Continuity"
            },
            "current_goal": "Graph startup projection",
            "next_step": "Continue active graph work.",
            "execctl_active_lease": {
                "source_event_id": active_event_id,
                "lease_owner_state": "same_session_owner"
            },
            "project_task_tree": current_tree,
            "pending_return_queue": [],
            "required_task_set": [],
            "client_budget_guard": {
                "status": "ok",
                "should_rotate_chat_now": false,
                "should_rotate_chat_soon": false
            }
        })
    }

    fn graph_projection_record(
        event_id: &str,
        task_role: &str,
        lifecycle_state: &str,
        execution_state: &str,
        event_count: i64,
        status_payload: Value,
    ) -> postgres::TaskGraphRestoreProjectionNodeRecord {
        postgres::TaskGraphRestoreProjectionNodeRecord {
            task_node: postgres::TaskNodeRecord {
                task_node_id: Uuid::new_v4(),
                workspace_code: "default".to_string(),
                project_code: "amai".to_string(),
                namespace_code: Some("continuity".to_string()),
                parent_task_node_id: None,
                memory_item_id: None,
                task_key: Some(event_id.to_string()),
                task_role: task_role.to_string(),
                headline: format!("{task_role} {event_id}"),
                summary: Some(format!("{task_role} summary")),
                next_step: Some(format!("{task_role} next step")),
                execution_state: execution_state.to_string(),
                lifecycle_state: lifecycle_state.to_string(),
                confidence: Some(1.0),
                current_score: None,
                reopened_count: 0,
                child_count: 0,
                closed_child_count: 0,
                pending_return_count: status_payload["pending_return_queue"]
                    .as_array()
                    .map(|items| items.len() as i32)
                    .unwrap_or(0),
                source_event_ids: json!([event_id]),
                artifact_refs: json!([]),
                evidence_span: json!({"event_id": event_id}),
                candidate_class: "memory".to_string(),
                derivation_kind: "extract".to_string(),
                source_kind: Some("continuity_handoff".to_string()),
                hot_path_write_eligible: true,
                background_consolidation_recommended: false,
                status_payload,
                metadata: json!({}),
                opened_at_epoch_ms: Some(1),
                closed_at_epoch_ms: None,
                archived_at_epoch_ms: None,
            },
            event_count,
            latest_event_kind: Some("created".to_string()),
            latest_event_recorded_at_epoch_ms: Some(1),
        }
    }

    #[test]
    fn task_graph_projection_attaches_only_current_evidence_as_usable_refs() {
        let task_node_id = Uuid::new_v4();
        let current_edge = postgres::TaskEvidenceEdgeRecord {
            task_evidence_edge_id: Uuid::new_v4(),
            workspace_code: "ws".to_string(),
            project_code: "project".to_string(),
            namespace_code: "continuity".to_string(),
            task_node_id,
            evidence_node_id: Uuid::new_v4(),
            entity_kind: "memory_item".to_string(),
            entity_id: Uuid::new_v4(),
            expected_entity_revision: "rev-2".to_string(),
            current_entity_revision: Some("rev-2".to_string()),
            freshness_state: "current".to_string(),
            relation_kind: "supports".to_string(),
            edge_state: "active".to_string(),
            trust_state: "verified".to_string(),
            source_kind: "automatic_evidence_graph".to_string(),
            source_event_id: "auto-link-current".to_string(),
            evidence: json!({"materialization":"automatic"}),
            source_event_ids: json!([]),
            artifact_refs: json!([]),
            message_refs: json!([]),
            evidence_span: json!({}),
            derivation_kind: "extract".to_string(),
            schema_version: "task-evidence-edge-envelope-v1".to_string(),
            recorded_at_epoch_ms: None,
            created_at: "2026-10-23T00:00:00Z".to_string(),
        };
        let stale_edge = postgres::TaskEvidenceEdgeRecord {
            task_evidence_edge_id: Uuid::new_v4(),
            workspace_code: "ws".to_string(),
            project_code: "project".to_string(),
            namespace_code: "continuity".to_string(),
            task_node_id,
            evidence_node_id: Uuid::new_v4(),
            entity_kind: "code_symbol".to_string(),
            entity_id: Uuid::new_v4(),
            expected_entity_revision: "old-revision".to_string(),
            current_entity_revision: Some("new-revision".to_string()),
            freshness_state: "stale".to_string(),
            relation_kind: "context_for".to_string(),
            edge_state: "proposed".to_string(),
            trust_state: "proposed".to_string(),
            source_kind: "automatic_evidence_graph".to_string(),
            source_event_id: "auto-link-stale".to_string(),
            evidence: json!({}),
            source_event_ids: json!([]),
            artifact_refs: json!([]),
            message_refs: json!([]),
            evidence_span: json!({}),
            derivation_kind: "extract".to_string(),
            schema_version: "task-evidence-edge-envelope-v1".to_string(),
            recorded_at_epoch_ms: None,
            created_at: "2026-10-23T00:00:01Z".to_string(),
        };
        let excluded_edge = postgres::TaskEvidenceEdgeRecord {
            task_evidence_edge_id: Uuid::new_v4(),
            workspace_code: "ws".to_string(),
            project_code: "project".to_string(),
            namespace_code: "continuity".to_string(),
            task_node_id,
            evidence_node_id: Uuid::new_v4(),
            entity_kind: "memory_item".to_string(),
            entity_id: Uuid::new_v4(),
            expected_entity_revision: "quarantined-revision".to_string(),
            current_entity_revision: Some("quarantined-revision".to_string()),
            freshness_state: "current".to_string(),
            relation_kind: "supports".to_string(),
            edge_state: "active".to_string(),
            trust_state: "quarantined".to_string(),
            source_kind: "automatic_evidence_graph".to_string(),
            source_event_id: "auto-link-quarantined".to_string(),
            evidence: json!({}),
            source_event_ids: json!([]),
            artifact_refs: json!([]),
            message_refs: json!([]),
            evidence_span: json!({}),
            derivation_kind: "extract".to_string(),
            schema_version: "task-evidence-edge-envelope-v1".to_string(),
            recorded_at_epoch_ms: None,
            created_at: "2026-10-23T00:00:02Z".to_string(),
        };
        let mut tree = json!({
            "nodes": [
                {"task_id": task_node_id.to_string(), "sql_task_node_id": task_node_id.to_string()}
            ]
        });
        attach_task_evidence_refs_to_restore_projection(
            &mut tree,
            &[current_edge, stale_edge, excluded_edge],
        );
        assert_eq!(
            tree["nodes"][0]["evidence_refs"].as_array().unwrap().len(),
            1
        );
        assert_eq!(
            tree["nodes"][0]["stale_evidence_refs"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            tree["nodes"][0]["evidence_summary"]["current_count"],
            json!(1)
        );
        assert_eq!(
            tree["nodes"][0]["evidence_summary"]["stale_count"],
            json!(1)
        );
        assert_eq!(
            tree["nodes"][0]["excluded_evidence_refs"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            tree["nodes"][0]["evidence_summary"]["excluded_count"],
            json!(1)
        );
        assert_eq!(
            tree["nodes"][0]["excluded_evidence_refs"][0]["usable_for_restore"],
            json!(false)
        );
        assert_eq!(tree["evidence_graph"]["excluded_refs_count"], json!(1));
        assert_eq!(
            tree["nodes"][0]["evidence_refs"][0]["eligible_for_authoritative_use"],
            json!(true)
        );
        assert_eq!(
            tree["nodes"][0]["stale_evidence_refs"][0]["usable_for_restore"],
            json!(false)
        );
        assert_eq!(tree["evidence_graph"]["truth_claim"], json!(false));
    }

    #[test]
    fn task_graph_projection_blocks_legacy_active_mirror_node() {
        let project = graph_projection_test_project();
        let namespace = graph_projection_test_namespace();
        let restore = graph_projection_restore(
            "event-active",
            json!({
                "nodes": [
                    {
                        "task_id": "task::event-active",
                        "task_role": "active",
                        "headline": "ExecCtl active"
                    }
                ],
                "edges": []
            }),
        );
        let records = vec![graph_projection_record(
            "event-active",
            "historical",
            "hot",
            "active",
            1,
            json!({"pending_return_queue": []}),
        )];
        let counts = json!({
            "sql_nodes_total": 1,
            "sql_events_total": 1,
            "hot_historical_sql_nodes_count": 1,
            "hot_open_sql_nodes_count": 0,
            "closed_sql_nodes_count": 0,
            "archived_sql_nodes_count": 0
        });

        assert_eq!(
            task_graph_projection_blocking_reason(&restore, &records, &counts).as_deref(),
            Some("active_task_node_is_legacy_mirror_not_graph_native")
        );
        assert!(
            build_task_graph_restore_projection(
                &project, &namespace, &restore, &records, &counts, 42,
            )
            .is_none()
        );
    }

    #[test]
    fn task_graph_projection_blocks_legacy_hot_historical_population() {
        let restore = graph_projection_restore(
            "event-active",
            json!({
                "nodes": [
                    {
                        "task_id": "task::event-active",
                        "task_role": "active",
                        "headline": "ExecCtl active"
                    }
                ],
                "edges": []
            }),
        );
        let records = vec![
            graph_projection_record(
                "event-active",
                "workline",
                "hot",
                "active",
                1,
                json!({"pending_return_queue": []}),
            ),
            graph_projection_record(
                "event-legacy",
                "historical",
                "hot",
                "blocked",
                1,
                json!({"pending_return_queue": []}),
            ),
        ];
        let counts = json!({
            "sql_nodes_total": 2,
            "sql_events_total": 2,
            "hot_historical_sql_nodes_count": 1,
            "hot_open_sql_nodes_count": 1,
            "closed_sql_nodes_count": 0,
            "archived_sql_nodes_count": 0
        });

        assert_eq!(
            task_graph_projection_blocking_reason(&restore, &records, &counts).as_deref(),
            Some("legacy_hot_historical_nodes_present")
        );
    }

    #[test]
    fn task_graph_projection_blocks_missing_active_source_event_id() {
        let mut restore = graph_projection_restore(
            "event-active",
            json!({
                "nodes": [
                    {
                        "task_id": "task::event-active",
                        "task_role": "active",
                        "headline": "ExecCtl active"
                    }
                ],
                "edges": []
            }),
        );
        restore["execctl_active_lease"] = json!({
            "lease_owner_state": "same_session_owner"
        });
        let records = vec![graph_projection_record(
            "event-active",
            "workline",
            "hot",
            "active",
            1,
            json!({"pending_return_queue": []}),
        )];
        let counts = json!({
            "sql_nodes_total": 1,
            "sql_events_total": 1,
            "hot_historical_sql_nodes_count": 0,
            "hot_open_sql_nodes_count": 1,
            "closed_sql_nodes_count": 0,
            "archived_sql_nodes_count": 0
        });

        assert_eq!(
            task_graph_projection_blocking_reason(&restore, &records, &counts).as_deref(),
            Some("missing_active_source_event_id")
        );
    }

    #[test]
    fn task_graph_restore_active_source_event_id_preserves_lineage_handoff_over_context_pack() {
        let mut restore = graph_projection_restore(
            "ctx-live-1",
            json!({
                "nodes": [],
                "edges": []
            }),
        );
        restore["state_lineage"] = json!({
            "authoritative_event_id": "handoff-1",
            "authoritative_source_kind": "continuity_handoff"
        });
        restore["execctl_active_lease"]["source_kind"] = json!("context_pack");

        assert_eq!(
            task_graph_restore_active_source_event_id(&restore),
            Some("handoff-1".to_string())
        );
    }

    #[test]
    fn task_graph_projection_blocks_ambiguous_active_task_nodes() {
        let restore = graph_projection_restore(
            "event-active",
            json!({
                "nodes": [
                    {
                        "task_id": "task::event-active",
                        "task_role": "active",
                        "headline": "ExecCtl active"
                    }
                ],
                "edges": []
            }),
        );
        let records = vec![
            graph_projection_record(
                "event-active",
                "workline",
                "hot",
                "active",
                1,
                json!({"pending_return_queue": []}),
            ),
            graph_projection_record(
                "event-active",
                "proposal",
                "hot",
                "proposed",
                1,
                json!({"pending_return_queue": []}),
            ),
        ];
        let counts = json!({
            "sql_nodes_total": 2,
            "sql_events_total": 2,
            "hot_historical_sql_nodes_count": 0,
            "hot_open_sql_nodes_count": 2,
            "closed_sql_nodes_count": 0,
            "archived_sql_nodes_count": 0
        });

        assert_eq!(
            task_graph_projection_blocking_reason(&restore, &records, &counts).as_deref(),
            Some("ambiguous_active_task_nodes_for_current_lease")
        );
    }

    #[test]
    fn task_graph_projection_blocks_active_task_node_without_events() {
        let restore = graph_projection_restore(
            "event-active",
            json!({
                "nodes": [
                    {
                        "task_id": "task::event-active",
                        "task_role": "active",
                        "headline": "ExecCtl active"
                    }
                ],
                "edges": []
            }),
        );
        let records = vec![graph_projection_record(
            "event-active",
            "workline",
            "hot",
            "active",
            0,
            json!({"pending_return_queue": []}),
        )];
        let counts = json!({
            "sql_nodes_total": 1,
            "sql_events_total": 0,
            "hot_historical_sql_nodes_count": 0,
            "hot_open_sql_nodes_count": 1,
            "closed_sql_nodes_count": 0,
            "archived_sql_nodes_count": 0
        });

        assert_eq!(
            task_graph_projection_blocking_reason(&restore, &records, &counts).as_deref(),
            Some("active_task_node_has_no_task_events")
        );
    }

    #[test]
    fn task_graph_projection_builds_clean_graph_native_shadow_without_truth_claim() {
        let project = graph_projection_test_project();
        let namespace = graph_projection_test_namespace();
        let restore = graph_projection_restore(
            "event-active",
            json!({
                "nodes": [
                    {
                        "task_id": "task::event-active",
                        "task_role": "active",
                        "headline": "ExecCtl active"
                    }
                ],
                "edges": []
            }),
        );
        let active_record = graph_projection_record(
            "event-active",
            "workline",
            "hot",
            "active",
            1,
            json!({"pending_return_queue": []}),
        );
        let active_task_node_id = active_record.task_node.task_node_id;
        let mut child_record = graph_projection_record(
            "event-open",
            "proposal",
            "hot",
            "proposed",
            1,
            json!({"pending_return_queue": []}),
        );
        child_record.task_node.parent_task_node_id = Some(active_task_node_id);
        let child_task_node_id = child_record.task_node.task_node_id;
        let records = vec![
            active_record,
            child_record,
            graph_projection_record(
                "event-closed",
                "workline",
                "closed",
                "done",
                1,
                json!({"pending_return_queue": []}),
            ),
        ];
        let counts = json!({
            "sql_nodes_total": 3,
            "sql_events_total": 3,
            "sql_edges_total": 2,
            "all_sql_edges_total": 2,
            "hot_historical_sql_nodes_count": 0,
            "hot_open_sql_nodes_count": 2,
            "closed_sql_nodes_count": 1,
            "archived_sql_nodes_count": 0
        });
        let verified_edge = postgres::TaskNodeEdgeRecord {
            task_node_edge_id: Uuid::from_u128(900),
            workspace_code: "workspace-test".to_string(),
            project_code: project.code.clone(),
            namespace_code: namespace.code.clone(),
            source_task_node_id: active_task_node_id,
            target_task_node_id: child_task_node_id,
            edge_kind: "depends_on".to_string(),
            edge_state: "active".to_string(),
            trust_state: "verified".to_string(),
            validity_basis: "explicit".to_string(),
            score: Some(0.95),
            evidence: json!({"reason":"explicit task dependency"}),
            source_kind: Some("task_graph_test".to_string()),
            source_event_ids: json!(["edge-event-900"]),
            artifact_refs: json!([]),
            message_refs: json!([]),
            evidence_span: json!({"test":true}),
            derivation_kind: "operator_write".to_string(),
            schema_version: "task-node-edge-envelope-v1".to_string(),
            recorded_at_epoch_ms: Some(42),
            valid_from_epoch_ms: Some(42),
            valid_to_epoch_ms: None,
        };
        let mut proposed_edge = verified_edge.clone();
        proposed_edge.task_node_edge_id = Uuid::from_u128(901);
        proposed_edge.edge_kind = "supports".to_string();
        proposed_edge.edge_state = "proposed".to_string();
        proposed_edge.trust_state = "proposed".to_string();
        proposed_edge.score = Some(0.6);
        let persisted_edges = vec![verified_edge, proposed_edge];

        let (tree, ledger, validation) = build_task_graph_restore_projection_with_edges(
            &project,
            &namespace,
            &restore,
            &records,
            &persisted_edges,
            &counts,
            42,
        )
        .expect("clean graph projection");
        assert_eq!(validation["truth_claim"], json!(false));
        assert_eq!(tree["validation_state"], json!("valid"));
        assert_eq!(tree["nodes_total"], json!(3));
        assert_eq!(tree["nodes"][0]["node_type"], json!("projection_root"));
        assert_eq!(tree["nodes"][0]["task_id"], tree["root_task_id"]);
        assert_eq!(tree["synthetic_nodes_count"], json!(1));
        let node_ids = tree["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|node| node["task_id"].as_str())
            .collect::<BTreeSet<_>>();
        assert_eq!(node_ids.len(), tree["nodes"].as_array().unwrap().len());
        for edge in tree["edges"].as_array().unwrap() {
            assert!(node_ids.contains(edge["from_task_id"].as_str().unwrap()));
            assert!(node_ids.contains(edge["to_task_id"].as_str().unwrap()));
        }
        assert!(tree["edges"].as_array().unwrap().iter().any(|edge| {
            edge["from_task_id"] == json!(active_task_node_id.to_string())
                && edge["to_task_id"] == json!(child_task_node_id.to_string())
                && edge["relation"] == json!("parent_of")
                && edge["edge_source"] == json!("ami.task_nodes.parent_task_node_id")
                && edge["projection_only"] == json!(false)
        }));
        assert!(tree["edges"].as_array().unwrap().iter().any(|edge| {
            edge["from_task_id"] == json!(active_task_node_id.to_string())
                && edge["to_task_id"] == json!(child_task_node_id.to_string())
                && edge["relation"] == json!("depends_on")
                && edge["edge_source"] == json!("ami.task_node_edges")
                && edge["trust_state"] == json!("verified")
                && edge["eligible_for_authoritative_traversal"] == json!(true)
                && edge["projection_only"] == json!(false)
        }));
        assert!(tree["edges"].as_array().unwrap().iter().any(|edge| {
            edge["from_task_id"] == json!(active_task_node_id.to_string())
                && edge["to_task_id"] == json!(child_task_node_id.to_string())
                && edge["relation"] == json!("supports")
                && edge["edge_source"] == json!("ami.task_node_edges")
                && edge["trust_state"] == json!("proposed")
                && edge["eligible_for_authoritative_traversal"] == json!(false)
                && edge["projection_only"] == json!(false)
        }));
        assert_eq!(tree["sql_edges_total"], json!(2));
        assert_eq!(tree["persisted_task_node_edges_preview_count"], json!(2));
        assert_eq!(tree["edge_preview_limited"], json!(false));
        assert_eq!(ledger["entries_preview_count"], json!(3));
        assert_eq!(tree["nodes_total_source"], json!("sql_total"));
        assert_eq!(tree["open_siblings_count"], json!(1));
        assert_eq!(tree["recently_closed_count"], json!(1));
        assert_eq!(ledger["entries_count_source"], json!("sql_total"));
        assert_eq!(
            task_graph_projection_control_invariant_report(&restore, &tree)["status"],
            json!("passed")
        );
    }

    #[test]
    fn task_graph_projection_ignores_excluded_legacy_historical_debt_after_reconcile() {
        let project = graph_projection_test_project();
        let namespace = graph_projection_test_namespace();
        let restore = graph_projection_restore(
            "event-active",
            json!({
                "nodes": [
                    {
                        "task_id": "task::event-active",
                        "task_role": "active",
                        "headline": "ExecCtl active"
                    }
                ],
                "edges": []
            }),
        );
        let records = vec![graph_projection_record(
            "event-active",
            "workline",
            "hot",
            "active",
            1,
            json!({"pending_return_queue": []}),
        )];
        let counts = json!({
            "sql_nodes_total": 1,
            "all_sql_nodes_total": 3,
            "projection_excluded_sql_nodes_count": 2,
            "deprecated_sql_nodes_count": 2,
            "quarantined_sql_nodes_count": 0,
            "sql_events_total": 1,
            "all_sql_events_total": 3,
            "hot_historical_sql_nodes_count": 0,
            "hot_open_sql_nodes_count": 1,
            "closed_sql_nodes_count": 0,
            "archived_sql_nodes_count": 0
        });

        assert_eq!(
            task_graph_projection_blocking_reason(&restore, &records, &counts),
            None
        );
        let (tree, ledger, validation) = build_task_graph_restore_projection(
            &project, &namespace, &restore, &records, &counts, 42,
        )
        .expect("clean graph projection after legacy reconcile");
        assert_eq!(validation["truth_claim"], json!(false));
        assert_eq!(tree["nodes_total"], json!(1));
        assert_eq!(validation["all_sql_nodes_total"], json!(3));
        assert_eq!(validation["all_sql_events_total"], json!(3));
        assert_eq!(validation["projection_excluded_sql_nodes_count"], json!(2));
        assert_eq!(validation["deprecated_sql_nodes_count"], json!(2));
        assert_eq!(validation["quarantined_sql_nodes_count"], json!(0));
        assert_eq!(
            validation["warnings"]["projection_preview_limited"],
            json!(false)
        );
        assert_eq!(ledger["entries_count"], json!(1));
    }

    #[test]
    fn task_graph_projection_keeps_validated_state_when_only_compact_preview_is_limited() {
        let project = graph_projection_test_project();
        let namespace = graph_projection_test_namespace();
        let restore = graph_projection_restore(
            "event-active",
            json!({
                "nodes": [
                    {
                        "task_id": "task::event-active",
                        "task_role": "active",
                        "headline": "ExecCtl active"
                    }
                ],
                "edges": []
            }),
        );
        let mut records = vec![graph_projection_record(
            "event-active",
            "workline",
            "hot",
            "active",
            1,
            json!({"pending_return_queue": []}),
        )];
        for index in 0..7 {
            records.push(graph_projection_record(
                &format!("event-open-{index}"),
                "child",
                "hot",
                "active",
                1,
                json!({"pending_return_queue": []}),
            ));
        }
        let counts = json!({
            "sql_nodes_total": 8,
            "all_sql_nodes_total": 8,
            "projection_excluded_sql_nodes_count": 0,
            "deprecated_sql_nodes_count": 0,
            "quarantined_sql_nodes_count": 0,
            "sql_events_total": 8,
            "all_sql_events_total": 8,
            "hot_historical_sql_nodes_count": 0,
            "hot_open_sql_nodes_count": 8,
            "closed_sql_nodes_count": 0,
            "archived_sql_nodes_count": 0
        });

        assert_eq!(
            task_graph_projection_blocking_reason(&restore, &records, &counts),
            None
        );
        let (tree, ledger, validation) = build_task_graph_restore_projection(
            &project, &namespace, &restore, &records, &counts, 42,
        )
        .expect("graph projection stays valid when only compact preview limits fire");
        assert_eq!(validation["status"], json!("valid"));
        assert_eq!(
            validation["warnings"]["legacy_hot_historical_sql_nodes_count"],
            json!(0)
        );
        assert_eq!(validation["all_sql_nodes_total"], json!(8));
        assert_eq!(validation["all_sql_events_total"], json!(8));
        assert_eq!(validation["projection_excluded_sql_nodes_count"], json!(0));
        assert_eq!(validation["deprecated_sql_nodes_count"], json!(0));
        assert_eq!(validation["quarantined_sql_nodes_count"], json!(0));
        assert_eq!(
            validation["warnings"]["projection_preview_limited"],
            json!(true)
        );
        assert_eq!(validation["warnings"]["open_preview_limited"], json!(true));
        assert_eq!(tree["preview_limited"], json!(true));
        assert_eq!(ledger["preview_limited"], json!(true));
        assert_eq!(tree["nodes_total"], json!(8));
        assert_eq!(tree["nodes_preview_count"], json!(8));
        assert_eq!(tree["sql_nodes_preview_count"], json!(7));
        assert_eq!(tree["synthetic_nodes_count"], json!(1));
        assert_eq!(
            task_graph_projection_control_invariant_report(&restore, &tree)["status"],
            json!("passed")
        );
    }

    #[test]
    fn project_task_projection_summaries_surface_excluded_legacy_debt() {
        let tree = json!({
            "projection_source": "graph_first_sql_validated",
            "open_siblings_count": 13,
            "recently_closed_count": 2,
            "archive_candidates_count": 1,
            "nodes": [
                {"task_role": "active", "headline": "Current active line"},
                {"task_role": "pending_return", "headline": "Pending line"}
            ],
            "validation": {
                "status": "valid",
                "projection_source": "graph_first_sql_validated",
                "projection_excluded_sql_nodes_count": 2396,
                "deprecated_sql_nodes_count": 2396,
                "quarantined_sql_nodes_count": 0
            }
        });
        let ledger = json!({
            "projection_source": "graph_first_sql_validated",
            "open_entries_count": 13,
            "pending_return_entries_count": 0,
            "recently_closed_entries_count": 2,
            "archive_candidate_entries_count": 1,
            "entries": [
                {"task_role": "active", "headline": "Current active line"},
                {"task_role": "historical_handoff", "headline": "Older line"}
            ],
            "validation": {
                "status": "valid",
                "projection_source": "graph_first_sql_validated",
                "projection_excluded_sql_nodes_count": 2396,
                "deprecated_sql_nodes_count": 2396,
                "quarantined_sql_nodes_count": 0
            }
        });

        assert_eq!(
            summarize_project_task_tree(&tree).as_deref(),
            Some(
                "active: Current active line; pending_return(1): Pending line; excluded_legacy(2396 deprecated)"
            )
        );
        assert_eq!(
            summarize_project_task_ledger(&ledger).as_deref(),
            Some(
                "active: Current active line; pending_return(0); historical_handoffs(1); excluded_legacy(2396 deprecated)"
            )
        );
        assert_eq!(
            task_graph_projection_summary(&tree).as_deref(),
            Some(
                "active: Current active line; open(13); recently_closed(2); archive_candidates(1); excluded_legacy(2396 deprecated)"
            )
        );
        assert_eq!(
            task_graph_projection_ledger_summary(&ledger).as_deref(),
            Some(
                "active: Current active line; open(13); pending_return(0); recently_closed(2); archive_candidates(1); excluded_legacy(2396 deprecated)"
            )
        );
    }

    #[test]
    fn task_graph_projection_control_invariant_detects_required_return_mismatch() {
        let restore = graph_projection_restore(
            "event-active",
            json!({
                "nodes": [
                    {
                        "task_id": "task::event-active",
                        "task_role": "active",
                        "headline": "ExecCtl active"
                    },
                    {
                        "task_id": "task::event-pending",
                        "task_role": "pending_return",
                        "headline": "Pending return",
                        "next_step": "Resume pending branch."
                    }
                ],
                "edges": []
            }),
        );
        let projected_tree = json!({
            "nodes": [
                {
                    "task_id": "task::event-active",
                    "task_role": "active",
                    "headline": "Graph active"
                }
            ],
            "edges": []
        });

        let report = task_graph_projection_control_invariant_report(&restore, &projected_tree);
        assert_eq!(report["status"], json!("failed"));
        assert_eq!(
            report["current_execctl_signature"]["pending_return_count"],
            json!(1)
        );
        assert_eq!(
            report["projected_graph_signature"]["pending_return_count"],
            json!(0)
        );
    }

    #[test]
    fn task_graph_projection_control_invariant_detects_active_event_id_mismatch() {
        let restore = graph_projection_restore(
            "event-active",
            json!({
                "nodes": [
                    {
                        "task_id": "task::event-active",
                        "task_role": "active",
                        "headline": "ExecCtl active"
                    }
                ],
                "edges": []
            }),
        );
        let projected_tree = json!({
            "nodes": [
                {
                    "task_id": "task::event-active",
                    "task_role": "active",
                    "headline": "Graph active",
                    "authoritative_event_id": "event-stale"
                }
            ],
            "edges": []
        });

        let report = task_graph_projection_control_invariant_report(&restore, &projected_tree);
        assert_eq!(report["status"], json!("failed"));
        assert_eq!(
            report["current_execctl_signature"]["active_source_event_id"],
            json!("event-active")
        );
        assert_eq!(
            report["projected_graph_signature"]["active_source_event_id"],
            json!("event-stale")
        );
    }

    #[test]
    fn derive_open_questions_marks_human_questions() {
        let questions = derive_open_questions("Почему dashboard не показывает нужный файл?");
        assert_eq!(questions.len(), 1);
        assert!(questions[0].contains("Почему"));
    }

    #[test]
    fn derive_open_questions_ignores_section_headers() {
        let questions = derive_open_questions("Почему это важно:");
        assert!(questions.is_empty());
    }

    #[test]
    fn extract_paths_from_text_collects_local_files() {
        let paths = extract_paths_from_text(
            "Смотрели /home/art/Art/README.md и [token]( /home/art/agent-memory-index/src/token_budget.rs ).",
        );
        assert!(
            paths
                .iter()
                .any(|path| path.contains("/home/art/Art/README.md"))
        );
        assert!(
            paths
                .iter()
                .any(|path| path.contains("/home/art/agent-memory-index/src/token_budget.rs"))
        );
    }

    #[test]
    fn extract_active_files_from_context_pack_falls_back_to_cache_reuse_reference() {
        let payload = json!({
            "retrieval": {
                "exact_documents": [],
                "symbol_hits": [],
                "lexical_chunks": [],
                "semantic_chunks": []
            },
            "cache_reuse_reference": {
                "state": "same_thread_context_pack_replay",
                "active_files": [
                    "docs/continuity.md",
                    "src/lib.rs"
                ]
            }
        });

        let active_files = extract_active_files_from_context_pack(&payload);

        assert_eq!(
            active_files,
            vec!["docs/continuity.md".to_string(), "src/lib.rs".to_string()]
        );
    }

    #[test]
    fn compact_reply_budget_contract_tightens_after_host_compaction() {
        let contract = build_client_reply_budget_contract_with_target(
            ClientReplyBudgetMode::CompactHighSignal,
            60,
            HostContextCompactionStage::Preserve,
            false,
            false,
        );
        assert_eq!(
            contract["host_context_compaction_preserve_active"],
            json!(true)
        );
        assert_eq!(contract["host_context_compaction_stage"], json!("preserve"));
        assert_eq!(
            contract["must_protect_recent_host_compaction_gain"],
            json!(true)
        );
        assert_eq!(
            contract["must_minimize_nonessential_progress_updates"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_broad_exploration_without_user_request"],
            json!(true)
        );
        assert_eq!(
            contract["must_prefer_single_batched_tool_read_when_exploring"],
            json!(true)
        );
        assert_eq!(contract["max_tool_roundtrips_soft"], json!(2));
        assert_eq!(contract["max_bullets_soft"], json!(1));
        assert_eq!(contract["max_sentences_soft"], json!(2));
        assert_eq!(
            contract["host_context_compaction_preserve_strict_active"],
            json!(false)
        );
        assert_eq!(contract["must_avoid_commentary_only_updates"], json!(false));
    }

    #[test]
    fn compact_reply_budget_contract_tightens_before_host_compaction_under_target_pressure() {
        let contract = build_client_reply_budget_contract_with_target(
            ClientReplyBudgetMode::CompactHighSignal,
            60,
            HostContextCompactionStage::Inactive,
            true,
            false,
        );
        assert_eq!(
            contract["host_context_compaction_target_pressure_active"],
            json!(true)
        );
        assert_eq!(
            contract["host_context_compaction_inactive_target_pressure_active"],
            json!(true)
        );
        assert_eq!(contract["must_avoid_commentary_only_updates"], json!(true));
        assert_eq!(
            contract["must_batch_all_tool_reads_before_reply"],
            json!(true)
        );
        assert_eq!(
            contract["must_wait_for_meaningful_result_before_progress_reply"],
            json!(true)
        );
        assert_eq!(
            contract["must_require_material_delta_before_next_reply"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_progress_reply_when_only_guard_changed"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_new_tool_turn_without_specific_delta_goal"],
            json!(true)
        );
        assert_eq!(contract["max_tool_roundtrips_soft"], json!(0));
        assert_eq!(contract["max_bullets_soft"], json!(1));
        assert_eq!(contract["max_sentences_soft"], json!(2));
    }

    #[test]
    fn compact_reply_budget_contract_marks_pure_burn_before_host_compaction_under_target_pressure()
    {
        let contract = build_client_reply_budget_contract_with_target(
            ClientReplyBudgetMode::CompactHighSignal,
            60,
            HostContextCompactionStage::Inactive,
            true,
            true,
        );
        assert_eq!(contract["current_live_turn_no_amai_activity"], json!(true));
        assert_eq!(contract["same_meter_pure_burn_turn_active"], json!(true));
        assert_eq!(
            contract["must_require_material_delta_before_next_reply"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_progress_reply_when_only_guard_changed"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_new_tool_turn_without_specific_delta_goal"],
            json!(true)
        );
        assert_eq!(contract["max_tool_roundtrips_soft"], json!(0));
        assert_eq!(contract["max_bullets_soft"], json!(0));
        assert_eq!(contract["max_sentences_soft"], json!(1));
        assert!(
            contract["summary"]
                .as_str()
                .expect("summary")
                .contains("no_amai_activity_in_current_live_turn")
        );
    }

    #[test]
    fn compact_reply_budget_contract_tightens_preserve_stage_under_target_pressure() {
        let contract = build_client_reply_budget_contract_with_target(
            ClientReplyBudgetMode::CompactHighSignal,
            60,
            HostContextCompactionStage::Preserve,
            true,
            false,
        );
        assert_eq!(
            contract["host_context_compaction_target_pressure_active"],
            json!(true)
        );
        assert_eq!(
            contract["host_context_compaction_preserve_strict_active"],
            json!(true)
        );
        assert_eq!(contract["must_avoid_commentary_only_updates"], json!(true));
        assert_eq!(
            contract["must_batch_all_tool_reads_before_reply"],
            json!(true)
        );
        assert_eq!(
            contract["must_wait_for_meaningful_result_before_progress_reply"],
            json!(true)
        );
        assert_eq!(contract["max_tool_roundtrips_soft"], json!(1));
        assert_eq!(contract["max_bullets_soft"], json!(0));
        assert_eq!(contract["max_sentences_soft"], json!(1));
    }

    #[test]
    fn compact_reply_budget_contract_enters_critical_regrowth_stage_after_host_rebound() {
        let contract = build_client_reply_budget_contract_with_target(
            ClientReplyBudgetMode::CompactHighSignal,
            60,
            HostContextCompactionStage::CriticalRegrowth,
            true,
            false,
        );
        assert_eq!(
            contract["host_context_compaction_stage"],
            json!("critical_regrowth")
        );
        assert_eq!(
            contract["host_context_compaction_critical_regrowth_active"],
            json!(true)
        );
        assert_eq!(contract["must_avoid_commentary_only_updates"], json!(true));
        assert_eq!(
            contract["must_batch_all_tool_reads_before_reply"],
            json!(true)
        );
        assert_eq!(
            contract["must_reuse_latest_live_diagnostics_before_reread"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_repeated_live_guard_polls_without_new_delta"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_serial_same_thread_host_control_retries_without_effect_delta"],
            json!(true)
        );
        assert_eq!(
            contract["must_prefer_single_same_thread_control_then_measure"],
            json!(true)
        );
        assert_eq!(
            contract["must_require_material_delta_before_next_reply"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_progress_reply_when_only_guard_changed"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_new_tool_turn_without_specific_delta_goal"],
            json!(true)
        );
        assert_eq!(contract["max_tool_roundtrips_soft"], json!(0));
        assert_eq!(contract["max_bullets_soft"], json!(0));
        assert_eq!(contract["max_sentences_soft"], json!(1));
    }

    #[test]
    fn compact_reply_budget_contract_keeps_one_roundtrip_for_critical_regrowth_without_target_pressure()
     {
        let contract = build_client_reply_budget_contract_with_target(
            ClientReplyBudgetMode::CompactHighSignal,
            60,
            HostContextCompactionStage::CriticalRegrowth,
            false,
            false,
        );
        assert_eq!(
            contract["must_require_material_delta_before_next_reply"],
            json!(false)
        );
        assert_eq!(
            contract["must_avoid_progress_reply_when_only_guard_changed"],
            json!(false)
        );
        assert_eq!(
            contract["must_avoid_new_tool_turn_without_specific_delta_goal"],
            json!(false)
        );
        assert_eq!(contract["max_tool_roundtrips_soft"], json!(1));
    }

    #[test]
    fn compact_reply_budget_contract_marks_pure_burn_turn_in_critical_regrowth() {
        let contract = build_client_reply_budget_contract_with_target(
            ClientReplyBudgetMode::CompactHighSignal,
            60,
            HostContextCompactionStage::CriticalRegrowth,
            true,
            true,
        );
        assert_eq!(contract["current_live_turn_no_amai_activity"], json!(true));
        assert_eq!(contract["same_meter_pure_burn_turn_active"], json!(true));
        assert_eq!(
            contract["must_require_material_delta_before_next_reply"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_progress_reply_when_only_guard_changed"],
            json!(true)
        );
        assert_eq!(
            contract["must_avoid_new_tool_turn_without_specific_delta_goal"],
            json!(true)
        );
        assert_eq!(contract["max_tool_roundtrips_soft"], json!(0));
        assert!(
            contract["summary"]
                .as_str()
                .expect("summary")
                .contains("no_amai_activity_in_current_live_turn")
        );
    }

    #[test]
    fn normalize_recorded_path_trims_trailing_markup() {
        assert_eq!(
            normalize_recorded_path("/home/art/Art/scripts/tools/amai_art_continuity_refresh.sh`"),
            "/home/art/Art/scripts/tools/amai_art_continuity_refresh.sh"
        );
    }

    #[test]
    fn extract_materialized_notes_prefers_bullets() {
        let notes = extract_materialized_notes(
            "Сделан слой.\n- Первый важный результат.\n- Второй важный результат.\nПочему так?\n",
        );
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[0], "Первый важный результат.");
    }

    #[test]
    fn extract_materialized_notes_ignores_headings_without_bullets() {
        let notes = extract_materialized_notes(
            "Что сделано:\nTemporal import теперь получает compact summary upstream.\nПочему это важно:\nОтветы стали короче.\n",
        );
        assert_eq!(notes.len(), 2);
        assert_eq!(
            notes[0],
            "Temporal import теперь получает compact summary upstream."
        );
    }

    #[test]
    fn extract_required_task_set_prefers_checkbox_tasks() {
        let tasks = extract_required_task_set(
            "Задачи:\n- [ ] Починить забывание задач\n- [x] Не трогать готовые контуры\n- [ ] Добавить обязательный список\n",
        );
        assert_eq!(
            tasks,
            vec![
                "Починить забывание задач".to_string(),
                "Добавить обязательный список".to_string()
            ]
        );
    }

    #[test]
    fn compose_restore_bundle_filters_noisy_multiline_open_questions() {
        let noisy = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Amai upstream thread-index enrich materialized",
            next_step_hint: "Сделать auto-injection restore pack прямо в chat-start prompt.",
            summary: "Materialized upstream temporal continuity enrich-path.",
            offset: 3,
        });
        let clean = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "retrieval_context_pack",
                    "headline": "Рабочий запрос: startup restore pack",
                    "next_step_hint": "Проверить новую чистую рабочую поверхность.",
                    "summary": "Проверили startup restore pack.",
                    "recorded_at_epoch_ms": 4,
                    "open_questions": [
                        "Как сделать auto-injection без дополнительного helper-обхода?",
                        "Materialized upstream temporal continuity enrich-path.\n\nЧто сделано:\n- шумный блок"
                    ],
                    "materialized_notes": [
                        "Materialized upstream temporal continuity enrich-path.",
                        "Что сделано:"
                    ]
                }
            }),
            created_at_epoch_ms: 4,
        };

        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[clean, noisy],
        );
        let open_questions = bundle["working_state_restore"]["open_questions"]
            .as_array()
            .expect("open questions array");
        assert_eq!(open_questions.len(), 1);
        assert_eq!(
            open_questions[0],
            json!("Как сделать auto-injection без дополнительного helper-обхода?")
        );
    }

    #[test]
    fn select_relevant_events_prefers_exact_agent_scope() {
        let exact = fake_snapshot("art", "continuity", "art::primary", "session-a", "exact", 2);
        let shared = fake_snapshot("art", "continuity", "shared", "session-b", "shared", 1);
        let selected = select_relevant_events(
            vec![exact.clone(), shared],
            "art",
            "continuity",
            "art::primary",
        );
        assert_eq!(selected.len(), 1);
        assert_eq!(
            selected[0].payload["working_state_event"]["headline"],
            json!("exact")
        );
    }

    #[test]
    fn select_relevant_events_does_not_mix_other_agent_scope_when_shared_missing() {
        let foreign = fake_snapshot(
            "art",
            "continuity",
            "art::secondary",
            "session-b",
            "foreign",
            1,
        );
        let selected = select_relevant_events(vec![foreign], "art", "continuity", "art::primary");
        assert!(selected.is_empty());
    }

    #[test]
    fn select_relevant_events_fail_closed_when_latest_session_id_missing() {
        let missing = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::primary",
            session_id: "",
            event_kind: "retrieval_context_pack",
            headline: "latest-without-session",
            next_step_hint: "",
            summary: "",
            offset: 5,
        });
        let older = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::primary",
            session_id: "",
            event_kind: "retrieval_context_pack",
            headline: "older-without-session",
            next_step_hint: "",
            summary: "",
            offset: 4,
        });
        let selected = select_relevant_events(
            vec![missing.clone(), older],
            "art",
            "continuity",
            "art::primary",
        );
        assert_eq!(selected.len(), 1);
        assert_eq!(
            selected[0].payload["working_state_event"]["headline"],
            json!("latest-without-session")
        );
    }

    #[test]
    fn select_relevant_events_keeps_previous_handoff_when_latest_session_has_only_context_pack() {
        let latest_context_pack = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::primary",
            session_id: "session-b",
            event_kind: "retrieval_context_pack",
            headline: "latest-context-pack",
            next_step_hint: "Inspect retrieval evidence.",
            summary: "Latest exact-scope session only has retrieval traffic.",
            offset: 5,
        });
        let previous_handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::primary",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "previous-handoff",
            next_step_hint: "Keep the active workline authoritative.",
            summary: "Previous session established the current workline.",
            offset: 4,
        });

        let selected = select_relevant_events(
            vec![latest_context_pack.clone(), previous_handoff.clone()],
            "art",
            "continuity",
            "art::primary",
        );

        assert_eq!(selected.len(), 2);
        assert_eq!(
            selected[0].payload["working_state_event"]["headline"],
            json!("latest-context-pack")
        );
        assert_eq!(
            selected[1].payload["working_state_event"]["headline"],
            json!("previous-handoff")
        );
    }

    #[test]
    fn compose_restore_bundle_ignores_meta_continuity_handoff() {
        let meta = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Continuity restored and reported for new clean work surface",
            next_step_hint: "Ждать указание пользователя",
            summary: "Пользователь спросил, на чём остановились",
            offset: 3,
        });
        let real = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Amai startup restore pack enriched and committed",
            next_step_hint: "Сделать auto-injection restore pack прямо в chat-start prompt.",
            summary: "Materialized working-state recovery contour.",
            offset: 2,
        });
        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[meta, real],
        );
        assert_eq!(
            bundle["working_state_restore"]["current_goal"],
            json!("Amai startup restore pack enriched and committed")
        );
    }

    #[test]
    fn compose_restore_bundle_tracks_execution_states_and_lineage() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let latest_handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Authoritative handoff",
            next_step_hint: "Ship the next change.",
            summary: "Materialized authoritative result.",
            offset: base,
        });
        let older_handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Older handoff",
            next_step_hint: "Do older thing.",
            summary: "Superseded result.",
            offset: base - 1,
        });
        let retrieval = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "retrieval_context_pack",
            headline: "Рабочий запрос: current context",
            next_step_hint: "Inspect file.",
            summary: "Attempted retrieval.",
            offset: base - 2,
        });
        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[latest_handoff, older_handoff, retrieval],
        );
        let restore = &bundle["working_state_restore"];
        assert_eq!(restore["next_step_state"], json!("planned"));
        assert_eq!(
            restore["state_lineage"]["authoritative_event_kind"],
            json!("continuity_handoff")
        );
        assert_eq!(
            restore["state_lineage"]["lineage_model_version"],
            json!("lineage-v2")
        );
        assert_eq!(restore["action_state_counts"]["succeeded"], json!(1));
        assert_eq!(restore["action_state_counts"]["superseded"], json!(1));
        assert_eq!(
            restore["recent_actions"][0]["execution_state"],
            json!("succeeded")
        );
        assert_eq!(
            restore["recent_actions"][1]["execution_state"],
            json!("superseded")
        );
        assert_eq!(
            restore["recent_actions"][2]["execution_state"],
            json!("attempted")
        );
        let edges = restore["state_lineage"]["edges"].as_array().expect("edges");
        assert_eq!(edges.len(), 2);
        assert!(edges.iter().any(|edge| {
            edge["from_event_id"]
                .as_str()
                .is_some_and(|value| value.starts_with("Older handoff-"))
                && edge["relation"] == json!("superseded_by")
        }));
        assert!(edges.iter().any(|edge| {
            edge["from_event_id"]
                .as_str()
                .is_some_and(|value| value.starts_with("Рабочий запрос: current context-"))
                && edge["relation"] == json!("supports")
        }));
    }

    #[test]
    fn restore_snapshot_matches_latest_relevant_events_accepts_current_snapshot() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let latest_handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Project relocation contour",
            next_step_hint: "Dovetail runtime auto-start guarantees.",
            summary: "Relocation contour materialized.",
            offset: base,
        });
        let older_handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Same-meter spend control",
            next_step_hint: "Materialize live assistant generation source.",
            summary: "Older handoff.",
            offset: base - 1,
        });
        let events = vec![latest_handoff, older_handoff];
        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &events,
        );

        assert!(restore_snapshot_matches_latest_relevant_events(
            &bundle, &events
        ));
    }

    #[test]
    fn restore_snapshot_matches_latest_relevant_events_rejects_latest_event_drift() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let older_handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Same-meter spend control",
            next_step_hint: "Materialize live assistant generation source.",
            summary: "Older handoff.",
            offset: base - 1,
        });
        let stale_bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            std::slice::from_ref(&older_handoff),
        );
        let latest_handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Project relocation contour",
            next_step_hint: "Dovetail runtime auto-start guarantees.",
            summary: "Relocation contour materialized.",
            offset: base,
        });
        let events = vec![latest_handoff, older_handoff];

        assert!(!restore_snapshot_matches_latest_relevant_events(
            &stale_bundle,
            &events
        ));
    }

    #[test]
    fn restore_snapshot_matches_latest_relevant_events_rejects_authoritative_drift() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let retrieval = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "retrieval_context_pack",
            headline: "Inspect startup state",
            next_step_hint: "Check restore bundle.",
            summary: "Retrieved current state.",
            offset: base,
        });
        let older_handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Same-meter spend control",
            next_step_hint: "Materialize live assistant generation source.",
            summary: "Older handoff.",
            offset: base - 1,
        });
        let stale_bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[retrieval.clone(), older_handoff.clone()],
        );
        let newer_handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Project relocation contour",
            next_step_hint: "Dovetail runtime auto-start guarantees.",
            summary: "Relocation contour materialized.",
            offset: base,
        });
        let events = vec![retrieval, newer_handoff, older_handoff];

        assert!(!restore_snapshot_matches_latest_relevant_events(
            &stale_bundle,
            &events
        ));
    }

    #[test]
    fn restore_snapshot_matches_latest_relevant_events_rejects_empty_event_set() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let latest_handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Project relocation contour",
            next_step_hint: "Dovetail runtime auto-start guarantees.",
            summary: "Relocation contour materialized.",
            offset: base,
        });
        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[latest_handoff],
        );

        assert!(!restore_snapshot_matches_latest_relevant_events(
            &bundle,
            &[]
        ));
    }

    #[test]
    fn derive_pending_return_queue_captures_interrupted_previous_line() {
        let restore = json!({
            "working_state_restore": {
                "current_goal": "Same-meter spend control",
                "next_step": "Materialize live assistant generation source.",
                "pending_return_queue": [
                    {
                        "headline": "Older suspended line",
                        "next_step": "Return there later.",
                        "queued_at_epoch_ms": 5,
                        "resume_state": "pending_return"
                    }
                ],
                "state_lineage": {
                    "authoritative_event_id": "event-123",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/home/art/agent-memory-index"
                }
            }
        });
        let queue = derive_pending_return_queue(
            Some(&restore["working_state_restore"]),
            "Project relocation contour",
            "Document automatic startup behavior.",
            42,
            false,
            &[],
            &[],
        );
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[0]["headline"], json!("Same-meter spend control"));
        assert_eq!(
            queue[0]["next_step"],
            json!("Materialize live assistant generation source.")
        );
        assert_eq!(
            queue[0]["queued_reason"],
            json!("interrupted_by_new_handoff")
        );
        assert_eq!(queue[0]["resume_state"], json!("pending_return"));
        assert_eq!(queue[0]["authoritative_event_id"], json!("event-123"));
        assert_eq!(queue[1]["headline"], json!("Older suspended line"));
    }

    #[test]
    fn restore_snapshot_matches_latest_relevant_events_rejects_focus_or_source_drift() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let retrieval = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "retrieval-1",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "retrieval_context_pack",
                    "source_kind": "context_pack",
                    "headline": "Рабочий запрос: Continuity snapshot",
                    "summary": "Continuity snapshot Найдено: документов 1, символов 0, lexical chunks 0, semantic chunks 0.",
                    "recorded_at_epoch_ms": base,
                    "active_files": [".amai-continuity/bootstrap/continuity-snapshot.md"],
                    "visible_projects": ["art"],
                    "query": "Continuity snapshot",
                    "current_hypothesis": "Вероятный рабочий контекст сейчас лежит в: .amai-continuity/bootstrap/continuity-snapshot.md",
                    "last_results_summary": "Найдено: документов 1, символов 0, lexical chunks 0, semantic chunks 0."
                }
            }),
            created_at_epoch_ms: base,
        };
        let handoff = fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code: "art",
            namespace_code: "continuity",
            agent_scope: "art::continuity::default",
            session_id: "session-a",
            event_kind: "continuity_handoff",
            headline: "Amai continuity migration proof",
            next_step_hint: "Убедиться, что startup summary и retrieval уже живут без project .codex",
            summary: "Relocation contour materialized.",
            offset: base + 1,
        });
        let events = vec![handoff.clone(), retrieval.clone()];
        let mut bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &events,
        );
        bundle["working_state_restore"]["current_focus"] = Value::Null;
        bundle["working_state_restore"]["source_summary"] = Value::Null;

        assert!(!restore_snapshot_matches_latest_relevant_events(
            &bundle, &events
        ));
    }

    #[test]
    fn derive_pending_return_queue_skips_placeholder_previous_line() {
        let restore = json!({
            "working_state_restore": {
                "current_goal": "ещё нет данных",
                "next_step": "ещё нет данных",
                "pending_return_queue": [],
                "state_lineage": {
                    "authoritative_event_id": "event-123",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/home/art/agent-memory-index"
                }
            }
        });
        let queue = derive_pending_return_queue(
            Some(&restore["working_state_restore"]),
            "Project relocation contour",
            "Document automatic startup behavior.",
            42,
            false,
            &[],
            &[],
        );
        assert!(queue.is_empty());
    }

    #[test]
    fn derive_pending_return_queue_skips_generic_continue_workline_placeholder() {
        let restore = json!({
            "working_state_restore": {
                "current_goal": "Продолжить активную рабочую линию",
                "next_step": "продолжить работу в новой рабочей поверхности через continuity startup",
                "pending_return_queue": [],
                "state_lineage": {
                    "authoritative_event_id": "event-123",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/home/art/agent-memory-index"
                }
            }
        });
        let queue = derive_pending_return_queue(
            Some(&restore["working_state_restore"]),
            "Project relocation contour",
            "Document automatic startup behavior.",
            42,
            false,
            &[],
            &[],
        );
        assert!(queue.is_empty());
    }

    #[test]
    fn derive_pending_return_queue_can_resolve_current_goal_without_requeue() {
        let restore = json!({
            "working_state_restore": {
                "current_goal": "Amai continuity migration proof",
                "next_step": "Убедиться, что startup summary и retrieval уже живут без project .codex",
                "pending_return_queue": [
                    {
                        "headline": "Older suspended line",
                        "next_step": "Return there later.",
                        "queued_at_epoch_ms": 5,
                        "resume_state": "pending_return"
                    }
                ],
                "state_lineage": {
                    "authoritative_event_id": "event-123",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/home/art/agent-memory-index"
                }
            }
        });
        let queue = derive_pending_return_queue(
            Some(&restore["working_state_restore"]),
            "Art continuity proof contour green on source-current startup gate",
            "Resume the next pending-return contour now that Art startup/migration proofs and client-budget gate semantics are green at commit 30feca3.",
            42,
            true,
            &[],
            &[],
        );
        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0]["headline"], json!("Older suspended line"));
    }

    #[test]
    fn derive_pending_return_queue_prunes_explicitly_resolved_headlines() {
        let restore = json!({
            "working_state_restore": {
                "current_goal": "Current active line",
                "next_step": "Continue active work.",
                "pending_return_queue": [
                    {
                        "headline": "Amai continuity migration proof",
                        "next_step": "Убедиться, что startup summary и retrieval уже живут без project .codex",
                        "queued_at_epoch_ms": 5,
                        "resume_state": "pending_return"
                    },
                    {
                        "headline": "Soft rotate recommendation no longer hard-blocks replies",
                        "next_step": "Verify startup summary and retrieval keep advisory rotate as note-only without falling back to project .codex",
                        "queued_at_epoch_ms": 4,
                        "resume_state": "pending_return"
                    }
                ],
                "state_lineage": {
                    "authoritative_event_id": "event-123",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/home/art/agent-memory-index"
                }
            }
        });
        let resolved = vec![
            "Amai continuity migration proof".to_string(),
            "Soft rotate recommendation no longer hard-blocks replies".to_string(),
        ];
        let queue = derive_pending_return_queue(
            Some(&restore["working_state_restore"]),
            "ExecCtl stale pending-return closure semantics materialized",
            "Recheck Art startup queue after explicit resolve path.",
            42,
            false,
            &resolved,
            &[],
        );
        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0]["headline"], json!("Current active line"));
    }

    #[test]
    fn derive_pending_return_queue_prunes_explicitly_resolved_task_ids() {
        let restore = json!({
            "working_state_restore": {
                "current_goal": "Current active line",
                "next_step": "Continue active work.",
                "pending_return_queue": [
                    {
                        "task_id": "task::event-111",
                        "headline": "Amai continuity migration proof",
                        "next_step": "Убедиться, что startup summary и retrieval уже живут без project .codex",
                        "queued_at_epoch_ms": 5,
                        "resume_state": "pending_return",
                        "authoritative_event_id": "event-111"
                    }
                ],
                "state_lineage": {
                    "authoritative_event_id": "event-123",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/home/art/agent-memory-index"
                }
            }
        });
        let resolved_task_ids = vec!["task::event-111".to_string()];
        let queue = derive_pending_return_queue(
            Some(&restore["working_state_restore"]),
            "ExecCtl stale pending-return closure semantics materialized",
            "Recheck Art startup queue after explicit resolve path.",
            42,
            false,
            &[],
            &resolved_task_ids,
        );
        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0]["task_id"], json!("task::event-123"));
        assert_eq!(queue[0]["headline"], json!("Current active line"));
    }

    #[test]
    fn derive_pending_return_queue_prunes_only_matching_duplicate_headline_task_id() {
        let restore = json!({
            "working_state_restore": {
                "current_goal": "Current active line",
                "next_step": "Continue active work.",
                "pending_return_queue": [
                    {
                        "task_id": "task::event-111",
                        "headline": "Shared headline",
                        "next_step": "First incarnation.",
                        "queued_at_epoch_ms": 7,
                        "resume_state": "pending_return",
                        "authoritative_event_id": "event-111"
                    },
                    {
                        "task_id": "task::event-222",
                        "headline": "Shared headline",
                        "next_step": "Second incarnation.",
                        "queued_at_epoch_ms": 6,
                        "resume_state": "pending_return",
                        "authoritative_event_id": "event-222"
                    },
                    {
                        "task_id": "task::event-333",
                        "headline": "Different suspended line",
                        "next_step": "Keep this too.",
                        "queued_at_epoch_ms": 5,
                        "resume_state": "pending_return",
                        "authoritative_event_id": "event-333"
                    }
                ],
                "state_lineage": {
                    "authoritative_event_id": "event-999",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/home/art/agent-memory-index"
                }
            }
        });
        let resolved_task_ids = vec!["event-222".to_string()];
        let queue = derive_pending_return_queue(
            Some(&restore["working_state_restore"]),
            "New active line",
            "Verify identity-based cleanup.",
            42,
            false,
            &[],
            &resolved_task_ids,
        );
        assert_eq!(queue.len(), 3);
        assert_eq!(queue[0]["task_id"], json!("task::event-999"));
        let shared = queue
            .iter()
            .filter(|item| item["headline"] == json!("Shared headline"))
            .collect::<Vec<_>>();
        assert_eq!(shared.len(), 1);
        assert_eq!(shared[0]["task_id"], json!("task::event-111"));
        assert!(
            queue
                .iter()
                .all(|item| item["task_id"] != json!("task::event-222"))
        );
    }

    #[test]
    fn derive_pending_return_queue_skips_requeue_when_current_goal_resolved_by_task_id() {
        let restore = json!({
            "working_state_restore": {
                "current_goal": "Identity-based resolved current line",
                "next_step": "Close this line before switching.",
                "pending_return_queue": [
                    {
                        "task_id": "task::event-111",
                        "headline": "Older suspended line",
                        "next_step": "Return there later.",
                        "queued_at_epoch_ms": 5,
                        "resume_state": "pending_return",
                        "authoritative_event_id": "event-111"
                    }
                ],
                "state_lineage": {
                    "authoritative_event_id": "event-123",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/home/art/agent-memory-index"
                }
            }
        });
        let resolved_task_ids = vec!["task::event-123".to_string()];
        let queue = derive_pending_return_queue(
            Some(&restore["working_state_restore"]),
            "New active line",
            "Do not requeue the resolved current line.",
            42,
            false,
            &[],
            &resolved_task_ids,
        );
        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0]["task_id"], json!("task::event-111"));
        assert!(
            queue
                .iter()
                .all(|item| item["headline"] != json!("Identity-based resolved current line"))
        );
    }

    #[test]
    fn derive_pending_return_queue_promotes_unique_pending_return_headline_without_duplication() {
        let restore = json!({
            "working_state_restore": {
                "current_goal": "Final skeptic review",
                "next_step": "Read blockers and decide whether close is allowed.",
                "pending_return_queue": [
                    {
                        "task_id": "task::event-111",
                        "headline": "Security/truth review",
                        "next_step": "Run security/truth/provenance-only review.",
                        "queued_at_epoch_ms": 7,
                        "resume_state": "pending_return",
                        "authoritative_event_id": "event-111"
                    },
                    {
                        "task_id": "task::event-222",
                        "headline": "Statistical honesty hardening",
                        "next_step": "Finish benchmark honesty hardening.",
                        "queued_at_epoch_ms": 6,
                        "resume_state": "pending_return",
                        "authoritative_event_id": "event-222"
                    }
                ],
                "state_lineage": {
                    "authoritative_event_id": "event-999",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/home/art/agent-memory-index"
                }
            }
        });
        let queue = derive_pending_return_queue(
            Some(&restore["working_state_restore"]),
            "Security/truth review",
            "Record the observed security verdict and then hand control back.",
            42,
            false,
            &[],
            &[],
        );
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[0]["task_id"], json!("task::event-999"));
        assert_eq!(queue[0]["headline"], json!("Final skeptic review"));
        assert_eq!(queue[1]["task_id"], json!("task::event-222"));
        assert_eq!(queue[1]["headline"], json!("Statistical honesty hardening"));
        assert!(
            queue
                .iter()
                .all(|item| item["headline"] != json!("Security/truth review"))
        );
    }

    #[test]
    fn derive_pending_return_queue_resumes_exact_duplicate_pending_return_branch_only_once() {
        let restore = json!({
            "working_state_restore": {
                "current_goal": "Interrupt two",
                "next_step": "Suspend the current branch.",
                "pending_return_queue": [
                    {
                        "task_id": "task::event-111",
                        "headline": "Shared headline",
                        "next_step": "First incarnation.",
                        "queued_at_epoch_ms": 7,
                        "resume_state": "pending_return",
                        "authoritative_event_id": "event-111"
                    },
                    {
                        "task_id": "task::event-222",
                        "headline": "Shared headline",
                        "next_step": "Second incarnation.",
                        "queued_at_epoch_ms": 6,
                        "resume_state": "pending_return",
                        "authoritative_event_id": "event-222"
                    },
                    {
                        "task_id": "task::event-333",
                        "headline": "Older pending line",
                        "next_step": "Keep this pending.",
                        "queued_at_epoch_ms": 5,
                        "resume_state": "pending_return",
                        "authoritative_event_id": "event-333"
                    }
                ],
                "state_lineage": {
                    "authoritative_event_id": "event-999",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/home/art/agent-memory-index"
                }
            }
        });
        let queue = derive_pending_return_queue(
            Some(&restore["working_state_restore"]),
            "Shared headline",
            "Second incarnation.",
            42,
            false,
            &[],
            &[],
        );
        assert_eq!(queue.len(), 3);
        assert_eq!(queue[0]["task_id"], json!("task::event-999"));
        assert_eq!(queue[0]["headline"], json!("Interrupt two"));
        let shared = queue
            .iter()
            .filter(|item| item["headline"] == json!("Shared headline"))
            .collect::<Vec<_>>();
        assert_eq!(shared.len(), 1);
        assert_eq!(shared[0]["task_id"], json!("task::event-111"));
    }

    #[test]
    fn compose_restore_bundle_surfaces_pending_return_queue() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let latest_handoff = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "handoff-1",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "continuity_handoff",
                    "headline": "Project relocation contour",
                    "next_step_hint": "Dovetail runtime auto-start guarantees.",
                    "summary": "Relocation contour materialized.",
                    "recorded_at_epoch_ms": base,
                    "pending_return_queue": [
                        {
                            "headline": "Same-meter spend control",
                            "next_step": "Materialize live assistant generation source.",
                            "queued_at_epoch_ms": base - 1,
                            "resume_state": "pending_return",
                            "queued_reason": "interrupted_by_new_handoff"
                        }
                    ]
                }
            }),
            created_at_epoch_ms: base,
        };
        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[latest_handoff],
        );
        let restore = &bundle["working_state_restore"];
        assert_eq!(restore["execctl_resume_state"], json!("return_required"));
        assert_eq!(
            restore["execctl_resume_contract"]["resume_state"],
            json!("return_required")
        );
        assert_eq!(
            restore["pending_return_queue"][0]["headline"],
            json!("Same-meter spend control")
        );
        assert!(
            restore["pending_return_summary"]
                .as_str()
                .is_some_and(|value| value.contains("Same-meter spend control"))
        );
        assert!(
            restore["execctl_resume_contract_summary"]
                .as_str()
                .is_some_and(|value| value.contains("return_required(1)"))
        );
        assert_eq!(
            restore["startup_next_action"]["action_kind"],
            json!("resume_required_return_task")
        );
        assert_eq!(
            restore["startup_next_action"]["headline"],
            json!("Same-meter spend control")
        );
        assert!(
            restore["startup_next_action_summary"]
                .as_str()
                .is_some_and(|value| value.contains("resume_required_return_task"))
        );
        assert_eq!(
            restore["project_task_tree"]["tree_version"],
            json!("project-task-tree-v1")
        );
        assert_eq!(restore["project_task_tree"]["open_tasks_count"], json!(2));
        assert_eq!(
            restore["project_task_tree"]["nodes"][0]["task_role"],
            json!("active")
        );
        assert_eq!(
            restore["project_task_tree"]["nodes"][1]["task_role"],
            json!("pending_return")
        );
        assert!(
            restore["project_task_tree_summary"]
                .as_str()
                .is_some_and(|value| value.contains("pending_return(1)"))
        );
        assert_eq!(
            restore["project_task_ledger"]["ledger_version"],
            json!("project-task-ledger-v2")
        );
        assert_eq!(restore["project_task_ledger"]["open_tasks_count"], json!(2));
        assert_eq!(
            restore["project_task_ledger"]["historical_handoffs_count"],
            json!(0)
        );
        assert_eq!(
            restore["project_task_ledger"]["persistence_state"],
            json!("restore_side_only")
        );
        assert_eq!(
            restore["project_task_ledger"]["entries"][0]["task_role"],
            json!("active")
        );
        assert!(
            restore["project_task_ledger_summary"]
                .as_str()
                .is_some_and(|value| value.contains("historical_handoffs(0)"))
        );
    }

    #[test]
    fn compose_restore_bundle_surfaces_required_task_set_as_startup_action() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let latest_handoff = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "handoff-2",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "continuity_handoff",
                    "headline": "UI cleanup required",
                    "next_step_hint": "Close all pending UI gaps.",
                    "summary": "User asked for multi-task UI fixes.",
                    "recorded_at_epoch_ms": base,
                    "required_task_set": [
                        "Fix card A",
                        "Fix card B"
                    ],
                    "pending_return_queue": []
                }
            }),
            created_at_epoch_ms: base,
        };
        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[latest_handoff],
        );
        let restore = &bundle["working_state_restore"];
        assert_eq!(
            restore["required_task_set"],
            json!(["Fix card A", "Fix card B"])
        );
        assert_eq!(
            restore["startup_next_action"]["action_kind"],
            json!("honor_required_task_set")
        );
        assert!(
            restore["startup_next_action"]["blocking"]
                .as_bool()
                .unwrap_or(false)
        );
    }

    #[test]
    fn compose_restore_bundle_drops_placeholder_pending_return_queue() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let latest_handoff = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "handoff-1",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "continuity_handoff",
                    "headline": "Project relocation contour",
                    "next_step_hint": "Dovetail runtime auto-start guarantees.",
                    "summary": "Relocation contour materialized.",
                    "recorded_at_epoch_ms": base,
                    "pending_return_queue": [
                        {
                            "headline": "ещё нет данных",
                            "next_step": "ещё нет данных",
                            "queued_at_epoch_ms": base - 1,
                            "resume_state": "pending_return",
                            "queued_reason": "interrupted_by_new_handoff"
                        }
                    ]
                }
            }),
            created_at_epoch_ms: base,
        };
        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[latest_handoff],
        );
        let restore = &bundle["working_state_restore"];
        assert_eq!(restore["execctl_resume_state"], json!("clear"));
        assert_eq!(
            restore["execctl_resume_contract"]["resume_state"],
            json!("clear")
        );
        assert_eq!(restore["pending_return_queue"], json!([]));
        assert_eq!(restore["pending_return_summary"], Value::Null);
        assert_eq!(restore["execctl_resume_contract_summary"], json!("clear"));
        assert_eq!(
            restore["startup_next_action"]["action_kind"],
            json!("continue_active_workline")
        );
    }

    #[test]
    fn compose_restore_bundle_derives_current_focus_and_source_summary() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let retrieval_event = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "retrieval-1",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "retrieval_context_pack",
                    "source_kind": "context_pack",
                    "headline": "Рабочий запрос: Continuity snapshot",
                    "summary": "Continuity snapshot Найдено: документов 1, символов 0, lexical chunks 0, semantic chunks 0.",
                    "recorded_at_epoch_ms": base - 100,
                    "active_files": [".amai-continuity/bootstrap/continuity-snapshot.md"],
                    "visible_projects": ["art"],
                    "query": "Continuity snapshot",
                    "current_hypothesis": "Вероятный рабочий контекст сейчас лежит в: .amai-continuity/bootstrap/continuity-snapshot.md",
                    "last_results_summary": "Найдено: документов 1, символов 0, lexical chunks 0, semantic chunks 0.",
                    "decision_trace": {
                        "included": [
                            {
                                "label": "точные совпадения",
                                "summary": "Нашлись точные document/path совпадения внутри видимого контура."
                            }
                        ]
                    }
                }
            }),
            created_at_epoch_ms: base - 100,
        };
        let latest_handoff = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "handoff-1",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "continuity_handoff",
                    "source_kind": "continuity_handoff",
                    "headline": "Amai continuity migration proof",
                    "next_step_hint": "Убедиться, что startup summary и retrieval уже живут без project .codex",
                    "summary": "Relocation contour materialized.",
                    "recorded_at_epoch_ms": base,
                    "local_path": "/tmp/live-handoff.md",
                    "pending_return_queue": []
                }
            }),
            created_at_epoch_ms: base,
        };
        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[latest_handoff, retrieval_event],
        );
        let restore = &bundle["working_state_restore"];
        assert_eq!(
            restore["current_focus"],
            json!(
                "Сейчас основной фокус: .amai-continuity/bootstrap/continuity-snapshot.md по запросу «Continuity snapshot»."
            )
        );
        assert!(restore["source_summary"].as_str().is_some_and(|value| {
            value.contains("Источник истины: continuity_handoff (/tmp/live-handoff.md).")
        }));
        assert!(
            restore["source_summary"]
                .as_str()
                .is_some_and(|value| value.contains("Главный подтверждающий артефакт: .amai-continuity/bootstrap/continuity-snapshot.md."))
        );
    }

    #[test]
    fn overlay_durable_project_task_ledger_prefers_postgres_entries() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let latest_handoff = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "handoff-1",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "continuity_handoff",
                    "headline": "Project relocation contour",
                    "next_step_hint": "Dovetail runtime auto-start guarantees.",
                    "summary": "Relocation contour materialized.",
                    "recorded_at_epoch_ms": base,
                    "pending_return_queue": [
                        {
                            "headline": "Same-meter spend control",
                            "next_step": "Materialize live assistant generation source.",
                            "queued_at_epoch_ms": base - 1,
                            "resume_state": "pending_return",
                            "queued_reason": "interrupted_by_new_handoff"
                        }
                    ]
                }
            }),
            created_at_epoch_ms: base,
        };
        let mut bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[latest_handoff],
        );
        let durable_entries = vec![ExecCtlTaskLedgerEntryRecord {
            ledger_entry_id: Uuid::new_v4(),
            source_snapshot_id: Some(Uuid::new_v4()),
            source_event_id: "handoff-1".to_string(),
            event_kind: "continuity_handoff".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            session_id: Some("session-a".to_string()),
            thread_id: None,
            headline: "Project relocation contour".to_string(),
            next_step: "Dovetail runtime auto-start guarantees.".to_string(),
            summary: "Relocation contour materialized.".to_string(),
            active_files: json!(["/home/art/agent-memory-index/src/continuity.rs"]),
            open_questions: json!(["How to enforce auto-start?"]),
            materialized_notes: json!(["Relocation contour materialized."]),
            pending_return_queue: json!([
                {
                    "headline": "Same-meter spend control",
                    "next_step": "Materialize live assistant generation source.",
                    "queued_at_epoch_ms": base - 1,
                    "resume_state": "pending_return",
                    "queued_reason": "interrupted_by_new_handoff"
                }
            ]),
            local_path: Some(
                "/home/art/agent-memory-index/.amai-continuity/live-handoff/HANDOFF.md".to_string(),
            ),
            recorded_at_epoch_ms: base,
            created_at_epoch_ms: base,
        }];

        overlay_durable_project_task_ledger(
            &mut bundle,
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &durable_entries,
        );
        let restore = &bundle["working_state_restore"];
        assert_eq!(
            restore["project_task_ledger"]["ledger_version"],
            json!("project-task-ledger-v2")
        );
        assert_eq!(
            restore["project_task_ledger"]["persistence_state"],
            json!("durable_postgres")
        );
        assert_eq!(
            restore["project_task_ledger"]["storage_lane"],
            json!("ami.execctl_task_ledger_entries")
        );
        assert!(
            restore["project_task_ledger"]["entries"][0]["source_snapshot_id"]
                .as_str()
                .is_some()
        );
        assert_eq!(
            restore["project_task_ledger"]["entries"][0]["task_role"],
            json!("active")
        );
    }

    #[test]
    fn overlay_execctl_active_lease_surfaces_current_owner() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let latest_handoff = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "handoff-1",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "continuity_handoff",
                    "headline": "Project relocation contour",
                    "next_step_hint": "Dovetail runtime auto-start guarantees.",
                    "summary": "Relocation contour materialized.",
                    "recorded_at_epoch_ms": base
                }
            }),
            created_at_epoch_ms: base,
        };
        let mut bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[latest_handoff],
        );
        let lease = ExecCtlTaskLeaseRecord {
            lease_id: Uuid::new_v4(),
            source_snapshot_id: Some(Uuid::new_v4()),
            source_event_id: "handoff-1".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            owner_session_id: Some("session-a".to_string()),
            owner_thread_id: Some("thread-a".to_string()),
            lease_state: "active".to_string(),
            headline: "Project relocation contour".to_string(),
            next_step: "Dovetail runtime auto-start guarantees.".to_string(),
            local_path: Some("/tmp/HANDOFF.md".to_string()),
            acquired_at_epoch_ms: base,
            heartbeat_at_epoch_ms: base,
            expires_at_epoch_ms: base + 30_000,
            created_at_epoch_ms: base,
            updated_at_epoch_ms: base,
        };

        overlay_execctl_active_lease(&mut bundle, Some(&lease));
        let restore = &bundle["working_state_restore"];
        assert_eq!(
            restore["execctl_active_lease"]["lease_owner_state"],
            json!("same_session_owner")
        );
        assert_eq!(
            restore["execctl_active_lease"]["headline"],
            json!("Project relocation contour")
        );
        assert_eq!(
            restore["execctl_active_lease"]["storage_lane"],
            json!("ami.execctl_task_leases")
        );
        assert_eq!(restore["thread_id"], json!("thread-a"));
        assert!(
            restore["execctl_active_lease_summary"]
                .as_str()
                .is_some_and(|value| value.contains("same_session_owner"))
        );
    }

    #[test]
    fn startup_same_thread_lease_refresh_candidate_prefers_active_task_identity() {
        let restore = json!({
            "working_state_restore": {
                "thread_id": "thread-a",
                "current_goal": "Less precise fallback goal",
                "next_step": "less precise fallback next step",
                "state_lineage": {
                    "authoritative_event_id": "handoff-1",
                    "authoritative_source_kind": "continuity_handoff",
                    "authoritative_local_path": "/tmp/HANDOFF.md"
                },
                "project_task_tree": {
                    "nodes": [
                        {
                            "task_role": "active",
                            "authoritative_event_id": "handoff-1",
                            "source_kind": "continuity_handoff",
                            "headline": "ExecCtl foundation hardening",
                            "next_step": "Stress interrupted handoff transitions."
                        }
                    ]
                },
                "project_task_ledger": {
                    "entries": []
                }
            }
        });

        let candidate =
            execctl_startup_same_thread_lease_refresh_candidate(&restore, Some("thread-a"))
                .expect("candidate");
        assert_eq!(candidate.source_event_id, "handoff-1");
        assert_eq!(candidate.source_kind, "continuity_handoff");
        assert_eq!(candidate.headline, "ExecCtl foundation hardening");
        assert_eq!(
            candidate.next_step,
            "Stress interrupted handoff transitions."
        );
        assert_eq!(candidate.local_path.as_deref(), Some("/tmp/HANDOFF.md"));
    }

    #[test]
    fn startup_same_thread_lease_refresh_candidate_accepts_rebind_to_new_thread() {
        let restore = json!({
            "working_state_restore": {
                "thread_id": "thread-b",
                "current_goal": "ExecCtl foundation hardening",
                "next_step": "Stress interrupted handoff transitions.",
                "state_lineage": {
                    "authoritative_event_id": "handoff-1",
                    "authoritative_source_kind": "continuity_handoff"
                },
                "project_task_tree": {
                    "nodes": [
                        {
                            "task_role": "active",
                            "authoritative_event_id": "handoff-1",
                            "headline": "ExecCtl foundation hardening",
                            "next_step": "Stress interrupted handoff transitions."
                        }
                    ]
                },
                "project_task_ledger": {
                    "entries": []
                }
            }
        });

        let candidate =
            execctl_startup_same_thread_lease_refresh_candidate(&restore, Some("thread-a"))
                .expect("candidate");
        assert_eq!(candidate.source_event_id, "handoff-1");
        assert_eq!(candidate.headline, "ExecCtl foundation hardening");
        assert_eq!(
            candidate.next_step,
            "Stress interrupted handoff transitions."
        );
    }

    #[test]
    fn startup_same_thread_lease_refresh_candidate_falls_back_to_state_lineage() {
        let restore = json!({
            "working_state_restore": {
                "thread_id": "thread-a",
                "current_goal": "ExecCtl foundation hardening",
                "next_step": "Stress interrupted handoff transitions.",
                "state_lineage": {
                    "authoritative_event_id": "handoff-2",
                    "authoritative_source_kind": "continuity_handoff",
                    "authoritative_local_path": "/tmp/FALLBACK.md"
                },
                "project_task_tree": {
                    "nodes": [
                        {
                            "task_role": "active",
                            "headline": "ExecCtl foundation hardening",
                            "next_step": "Stress interrupted handoff transitions."
                        }
                    ]
                },
                "project_task_ledger": {
                    "entries": [
                        {
                            "task_role": "active",
                            "local_path": "/tmp/LEDGER.md"
                        }
                    ]
                }
            }
        });

        let candidate =
            execctl_startup_same_thread_lease_refresh_candidate(&restore, Some("thread-a"))
                .expect("candidate");
        assert_eq!(candidate.source_event_id, "handoff-2");
        assert_eq!(candidate.source_kind, "continuity_handoff");
        assert_eq!(candidate.local_path.as_deref(), Some("/tmp/FALLBACK.md"));
    }

    #[test]
    fn startup_same_thread_lease_refresh_candidate_preserves_lineage_handoff_over_context_pack() {
        let restore = json!({
            "working_state_restore": {
                "thread_id": "thread-a",
                "current_goal": "Roadmap query line",
                "next_step": "Stay on the roadmap workline.",
                "state_lineage": {
                    "authoritative_event_id": "handoff-2",
                    "authoritative_source_kind": "continuity_handoff",
                    "authoritative_local_path": "/tmp/FALLBACK.md"
                },
                "execctl_active_lease": {
                    "source_event_id": "ctx-live-1",
                    "source_kind": "context_pack"
                },
                "project_task_tree": {
                    "nodes": [
                        {
                            "task_role": "active",
                            "authoritative_event_id": "ctx-live-1",
                            "source_kind": "context_pack",
                            "headline": "Continuity contamination regression proof after preserve-path hardening",
                            "next_step": "Retry the proof line."
                        }
                    ]
                },
                "project_task_ledger": {
                    "entries": [
                        {
                            "task_role": "active",
                            "local_path": "/tmp/LEDGER.md"
                        }
                    ]
                }
            }
        });

        let candidate =
            execctl_startup_same_thread_lease_refresh_candidate(&restore, Some("thread-a"))
                .expect("candidate");
        assert_eq!(candidate.source_event_id, "handoff-2");
        assert_eq!(candidate.source_kind, "continuity_handoff");
        assert_eq!(candidate.headline, "Roadmap query line");
        assert_eq!(candidate.next_step, "Stay on the roadmap workline.");
        assert_eq!(candidate.local_path.as_deref(), Some("/tmp/FALLBACK.md"));
    }

    #[test]
    fn compose_restore_bundle_infers_recent_thread_id_when_latest_events_are_blank() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let latest_blank = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "handoff-blank",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "thread_id": "",
                    "event_kind": "continuity_handoff",
                    "source_kind": "continuity_handoff",
                    "headline": "Latest handoff without thread binding",
                    "next_step_hint": "Keep the same line alive.",
                    "summary": "Blank thread id.",
                    "recorded_at_epoch_ms": base + 2
                }
            }),
            created_at_epoch_ms: base + 2,
        };
        let previous_blank = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "handoff-blank-2",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "thread_id": "",
                    "event_kind": "continuity_handoff",
                    "source_kind": "continuity_handoff",
                    "headline": "Still blank",
                    "next_step_hint": "Still the same line.",
                    "summary": "Blank thread id again.",
                    "recorded_at_epoch_ms": base + 1
                }
            }),
            created_at_epoch_ms: base + 1,
        };
        let earlier_bound = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "ctx-thread",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "thread_id": "thread-a",
                    "event_kind": "retrieval_context_pack",
                    "source_kind": "context_pack",
                    "headline": "Thread-bound context pack",
                    "next_step_hint": "Keep the same line alive.",
                    "summary": "Thread-bound event.",
                    "recorded_at_epoch_ms": base
                }
            }),
            created_at_epoch_ms: base,
        };

        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[latest_blank, previous_blank, earlier_bound],
        );

        assert_eq!(
            bundle["working_state_restore"]["thread_id"],
            json!("thread-a")
        );
    }

    #[test]
    fn compose_restore_bundle_keeps_thread_id_empty_when_recent_history_is_ambiguous() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let latest_blank = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "handoff-blank",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "thread_id": "",
                    "event_kind": "continuity_handoff",
                    "source_kind": "continuity_handoff",
                    "headline": "Latest handoff without thread binding",
                    "next_step_hint": "Keep the same line alive.",
                    "summary": "Blank thread id.",
                    "recorded_at_epoch_ms": base + 2
                }
            }),
            created_at_epoch_ms: base + 2,
        };
        let bound_a = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "ctx-thread-a",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "thread_id": "thread-a",
                    "event_kind": "retrieval_context_pack",
                    "source_kind": "context_pack",
                    "headline": "Thread A",
                    "next_step_hint": "Keep the same line alive.",
                    "summary": "Thread-bound event A.",
                    "recorded_at_epoch_ms": base + 1
                }
            }),
            created_at_epoch_ms: base + 1,
        };
        let bound_b = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "ctx-thread-b",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "thread_id": "thread-b",
                    "event_kind": "retrieval_context_pack",
                    "source_kind": "context_pack",
                    "headline": "Thread B",
                    "next_step_hint": "Keep the same line alive.",
                    "summary": "Thread-bound event B.",
                    "recorded_at_epoch_ms": base
                }
            }),
            created_at_epoch_ms: base,
        };

        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[latest_blank, bound_a, bound_b],
        );

        assert_eq!(bundle["working_state_restore"]["thread_id"], Value::Null);
    }

    #[test]
    fn execctl_same_thread_lease_refresh_required_for_missing_lease() {
        assert!(execctl_same_thread_lease_refresh_required(
            None,
            Some("thread-a"),
            10_000,
            5_000
        ));
    }

    #[test]
    fn execctl_foreign_thread_handoff_conflict_detects_foreign_owner() {
        let lease = ExecCtlTaskLeaseRecord {
            lease_id: Uuid::new_v4(),
            source_snapshot_id: None,
            source_event_id: "handoff-1".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            owner_session_id: Some("session-a".to_string()),
            owner_thread_id: Some("thread-b".to_string()),
            lease_state: "active".to_string(),
            headline: "Live line".to_string(),
            next_step: "Keep going.".to_string(),
            local_path: None,
            acquired_at_epoch_ms: 1_000,
            heartbeat_at_epoch_ms: 9_500,
            expires_at_epoch_ms: 20_000,
            created_at_epoch_ms: 1_000,
            updated_at_epoch_ms: 9_500,
        };

        let conflict =
            execctl_foreign_thread_handoff_conflict(Some(&lease), Some("thread-a"), None)
                .expect("conflict");
        assert_eq!(conflict.owner_thread_id.as_deref(), Some("thread-b"));
        assert_eq!(conflict.current_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(conflict.source_event_id, "handoff-1");
        assert_eq!(conflict.headline, "Live line");
        assert_eq!(conflict.owner_binding_source, "execctl_active_lease");
    }

    #[test]
    fn execctl_foreign_thread_handoff_conflict_ignores_same_thread_only() {
        let lease = ExecCtlTaskLeaseRecord {
            lease_id: Uuid::new_v4(),
            source_snapshot_id: None,
            source_event_id: "handoff-1".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            owner_session_id: Some("session-a".to_string()),
            owner_thread_id: Some("thread-a".to_string()),
            lease_state: "active".to_string(),
            headline: "Live line".to_string(),
            next_step: "Keep going.".to_string(),
            local_path: None,
            acquired_at_epoch_ms: 1_000,
            heartbeat_at_epoch_ms: 9_500,
            expires_at_epoch_ms: 20_000,
            created_at_epoch_ms: 1_000,
            updated_at_epoch_ms: 9_500,
        };

        assert!(
            execctl_foreign_thread_handoff_conflict(Some(&lease), Some("thread-a"), None).is_none()
        );
    }

    #[test]
    fn execctl_foreign_thread_handoff_conflict_blocks_missing_binding_for_owned_lease() {
        let lease = ExecCtlTaskLeaseRecord {
            lease_id: Uuid::new_v4(),
            source_snapshot_id: None,
            source_event_id: "handoff-1".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            owner_session_id: Some("session-a".to_string()),
            owner_thread_id: Some("thread-a".to_string()),
            lease_state: "active".to_string(),
            headline: "Live line".to_string(),
            next_step: "Keep going.".to_string(),
            local_path: None,
            acquired_at_epoch_ms: 1_000,
            heartbeat_at_epoch_ms: 9_500,
            expires_at_epoch_ms: 20_000,
            created_at_epoch_ms: 1_000,
            updated_at_epoch_ms: 9_500,
        };

        let conflict = execctl_foreign_thread_handoff_conflict(Some(&lease), None, None)
            .expect("missing thread binding must block");
        assert_eq!(conflict.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(conflict.current_thread_id, None);
        assert_eq!(conflict.source_event_id, "handoff-1");
        assert_eq!(conflict.headline, "Live line");
        assert_eq!(conflict.owner_binding_source, "execctl_active_lease");
    }

    #[test]
    fn execctl_foreign_thread_handoff_conflict_uses_restore_thread_hint_when_lease_owner_missing() {
        let lease = ExecCtlTaskLeaseRecord {
            lease_id: Uuid::new_v4(),
            source_snapshot_id: None,
            source_event_id: "handoff-1".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            owner_session_id: Some("session-a".to_string()),
            owner_thread_id: None,
            lease_state: "active".to_string(),
            headline: "Live line".to_string(),
            next_step: "Keep going.".to_string(),
            local_path: None,
            acquired_at_epoch_ms: 1_000,
            heartbeat_at_epoch_ms: 9_500,
            expires_at_epoch_ms: 20_000,
            created_at_epoch_ms: 1_000,
            updated_at_epoch_ms: 9_500,
        };
        let restore = json!({
            "working_state_restore": {
                "thread_id": "thread-a",
                "execctl_active_lease": {
                    "source_event_id": "handoff-1"
                }
            }
        });

        assert!(
            execctl_foreign_thread_handoff_conflict(
                Some(&lease),
                Some("thread-a"),
                Some(&restore),
            )
            .is_none()
        );

        let conflict =
            execctl_foreign_thread_handoff_conflict(Some(&lease), Some("thread-b"), Some(&restore))
                .expect("restore-thread mismatch must block");
        assert_eq!(conflict.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(conflict.current_thread_id.as_deref(), Some("thread-b"));
        assert_eq!(conflict.owner_binding_source, "working_state_restore");
    }

    #[test]
    fn execctl_foreign_thread_handoff_conflict_fail_closes_when_lease_owner_missing_and_restore_thread_unavailable()
     {
        let lease = ExecCtlTaskLeaseRecord {
            lease_id: Uuid::new_v4(),
            source_snapshot_id: None,
            source_event_id: "handoff-1".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            owner_session_id: Some("session-a".to_string()),
            owner_thread_id: None,
            lease_state: "active".to_string(),
            headline: "Live line".to_string(),
            next_step: "Keep going.".to_string(),
            local_path: None,
            acquired_at_epoch_ms: 1_000,
            heartbeat_at_epoch_ms: 9_500,
            expires_at_epoch_ms: 20_000,
            created_at_epoch_ms: 1_000,
            updated_at_epoch_ms: 9_500,
        };
        let restore = json!({
            "working_state_restore": {
                "thread_id": "",
                "execctl_active_lease": {
                    "source_event_id": "handoff-1"
                }
            }
        });

        let conflict =
            execctl_foreign_thread_handoff_conflict(Some(&lease), Some("thread-b"), Some(&restore))
                .expect("missing thread ownership proof must block");
        assert_eq!(conflict.owner_thread_id, None);
        assert_eq!(conflict.current_thread_id.as_deref(), Some("thread-b"));
        assert_eq!(conflict.owner_binding_source, "missing");
    }

    #[test]
    fn execctl_same_thread_lease_refresh_required_rebinds_foreign_owner() {
        let lease = ExecCtlTaskLeaseRecord {
            lease_id: Uuid::new_v4(),
            source_snapshot_id: None,
            source_event_id: "handoff-1".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            owner_session_id: Some("session-a".to_string()),
            owner_thread_id: Some("thread-b".to_string()),
            lease_state: "active".to_string(),
            headline: "Live".to_string(),
            next_step: "Keep going.".to_string(),
            local_path: None,
            acquired_at_epoch_ms: 1_000,
            heartbeat_at_epoch_ms: 9_500,
            expires_at_epoch_ms: 20_000,
            created_at_epoch_ms: 1_000,
            updated_at_epoch_ms: 9_500,
        };

        assert!(execctl_same_thread_lease_refresh_required(
            Some(&lease),
            Some("thread-a"),
            10_000,
            5_000
        ));
    }

    #[test]
    fn execctl_same_thread_lease_refresh_required_waits_while_heartbeat_is_fresh() {
        let lease = ExecCtlTaskLeaseRecord {
            lease_id: Uuid::new_v4(),
            source_snapshot_id: None,
            source_event_id: "handoff-1".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            owner_session_id: Some("session-a".to_string()),
            owner_thread_id: Some("thread-a".to_string()),
            lease_state: "active".to_string(),
            headline: "Live".to_string(),
            next_step: "Keep going.".to_string(),
            local_path: None,
            acquired_at_epoch_ms: 1_000,
            heartbeat_at_epoch_ms: 9_500,
            expires_at_epoch_ms: 20_000,
            created_at_epoch_ms: 1_000,
            updated_at_epoch_ms: 9_500,
        };

        assert!(!execctl_same_thread_lease_refresh_required(
            Some(&lease),
            Some("thread-a"),
            10_000,
            5_000
        ));
    }

    #[test]
    fn execctl_same_thread_lease_refresh_required_triggers_on_stale_heartbeat() {
        let lease = ExecCtlTaskLeaseRecord {
            lease_id: Uuid::new_v4(),
            source_snapshot_id: None,
            source_event_id: "handoff-1".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            owner_session_id: Some("session-a".to_string()),
            owner_thread_id: Some("thread-a".to_string()),
            lease_state: "active".to_string(),
            headline: "Live".to_string(),
            next_step: "Keep going.".to_string(),
            local_path: None,
            acquired_at_epoch_ms: 1_000,
            heartbeat_at_epoch_ms: 4_000,
            expires_at_epoch_ms: 20_000,
            created_at_epoch_ms: 1_000,
            updated_at_epoch_ms: 4_000,
        };

        assert!(execctl_same_thread_lease_refresh_required(
            Some(&lease),
            Some("thread-a"),
            10_000,
            5_000
        ));
    }

    #[test]
    fn execctl_same_thread_lease_refresh_required_triggers_when_expiry_is_near() {
        let lease = ExecCtlTaskLeaseRecord {
            lease_id: Uuid::new_v4(),
            source_snapshot_id: None,
            source_event_id: "handoff-1".to_string(),
            source_kind: "continuity_handoff".to_string(),
            agent_scope: "art::continuity::default".to_string(),
            owner_session_id: Some("session-a".to_string()),
            owner_thread_id: Some("thread-a".to_string()),
            lease_state: "active".to_string(),
            headline: "Live".to_string(),
            next_step: "Keep going.".to_string(),
            local_path: None,
            acquired_at_epoch_ms: 1_000,
            heartbeat_at_epoch_ms: 9_500,
            expires_at_epoch_ms: 12_000,
            created_at_epoch_ms: 1_000,
            updated_at_epoch_ms: 9_500,
        };

        assert!(execctl_same_thread_lease_refresh_required(
            Some(&lease),
            Some("thread-a"),
            10_000,
            5_000
        ));
    }

    #[test]
    fn compose_restore_bundle_merges_workspace_graphs_from_recent_actions() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let retrieval_a = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "retrieval-a",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "retrieval_context_pack",
                    "source_kind": "context_pack",
                    "headline": "Graph A",
                    "summary": "Graph A",
                    "recorded_at_epoch_ms": base,
                    "workspace_graph": {
                        "workspace_graph_model_version": "workspace-graph-v10",
                        "artifact_lineage_model_version": "artifact-lineage-v1",
                        "lineage_model_version": "lineage-v2",
                        "truth_ranking": ["continuity_handoff"],
                        "scope_signature": "scope-a",
                        "visible_projects": [{"project_code":"art","namespace_code":"continuity"}],
                        "source_context_pack_ids": ["ctx-a"],
                        "nodes": [
                            {"node_id":"file:art:continuity:src/lib.rs","node_type":"file"}
                        ],
                        "edges": [
                            {"from_node_id":"context_pack:ctx-a","to_node_id":"file:art:continuity:src/lib.rs","relation":"retrieved_exact_document"}
                        ]
                    }
                }
            }),
            created_at_epoch_ms: base,
        };
        let retrieval_b = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "retrieval-b",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "retrieval_context_pack",
                    "source_kind": "context_pack",
                    "headline": "Graph B",
                    "summary": "Graph B",
                    "recorded_at_epoch_ms": base - 1,
                    "workspace_graph": {
                        "workspace_graph_model_version": "workspace-graph-v10",
                        "artifact_lineage_model_version": "artifact-lineage-v1",
                        "lineage_model_version": "lineage-v2",
                        "truth_ranking": ["continuity_handoff"],
                        "scope_signature": "scope-b",
                        "visible_projects": [{"project_code":"art","namespace_code":"continuity"}],
                        "source_context_pack_ids": ["ctx-b"],
                        "nodes": [
                            {"node_id":"file:art:continuity:src/lib.rs","node_type":"file"},
                            {"node_id":"symbol:art:continuity:src/lib.rs:alpha:1","node_type":"symbol"}
                        ],
                        "edges": [
                            {"from_node_id":"file:art:continuity:src/lib.rs","to_node_id":"symbol:art:continuity:src/lib.rs:alpha:1","relation":"contains_symbol"}
                        ]
                    }
                }
            }),
            created_at_epoch_ms: base - 1,
        };
        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[retrieval_a, retrieval_b],
        );
        let graph = &bundle["working_state_restore"]["workspace_graph"];
        assert_eq!(
            graph["source_context_pack_ids"].as_array().unwrap().len(),
            2
        );
        assert_eq!(graph["scope_signatures"].as_array().unwrap().len(), 2);
        assert_eq!(graph["summary"]["node_counts"]["file"], json!(1));
        assert_eq!(graph["summary"]["node_counts"]["symbol"], json!(1));
        assert_eq!(graph["summary"]["edge_count"], json!(2));
    }

    #[test]
    fn compose_restore_bundle_carries_recent_decision_trace_summary() {
        let base = now_epoch_ms().unwrap_or(1_000_000) as i64;
        let retrieval = ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": "retrieval-decision",
                    "project": { "code": "art" },
                    "namespace": { "code": "continuity" },
                    "agent_scope": "art::continuity::default",
                    "session_id": "session-a",
                    "event_kind": "retrieval_context_pack",
                    "source_kind": "context_pack",
                    "headline": "Рабочий запрос: current context",
                    "summary": "Attempted retrieval.",
                    "query": "shared_runtime_marker",
                    "recorded_at_epoch_ms": base,
                    "decision_trace": {
                        "scope": {
                            "project_code": "art",
                            "namespace_code": "continuity",
                            "effective_retrieval_mode": "local_strict"
                        },
                        "selection_priority": ["exact_documents", "lexical_chunks"],
                        "included": [
                            {"strategy":"exact_documents","count":1,"reason":"Exact hit"}
                        ],
                        "not_included": [
                            {"strategy":"semantic_chunks","reason":"abstained"}
                        ],
                        "semantic_guard": {"abstained": true}
                    }
                }
            }),
            created_at_epoch_ms: base,
        };
        let bundle = compose_restore_bundle(
            &json!({"code":"art"}),
            &json!({"code":"continuity"}),
            &[retrieval],
        );
        let restore = &bundle["working_state_restore"];
        assert_eq!(
            restore["latest_decision_trace"]["scope"]["effective_retrieval_mode"],
            json!("local_strict")
        );
        assert_eq!(
            restore["latest_decision_trace"]["included"][0]["strategy"],
            json!("exact_documents")
        );
        assert_eq!(
            restore["included_reasons_summary"],
            json!("точные совпадения (1) — Exact hit")
        );
        assert_eq!(
            restore["excluded_reasons_summary"],
            json!("смысловые фрагменты — abstained")
        );
        assert_eq!(
            restore["recent_decision_traces"].as_array().map(Vec::len),
            Some(1)
        );
    }

    #[test]
    fn degradation_proof_report_marks_core_working_state_scenarios_pass() {
        let report = degradation_proof_report(now_epoch_ms().unwrap_or(2_000_000)).expect("report");
        let scenarios = report["degradation_verification"]["scenarios"]
            .as_array()
            .expect("scenarios");
        assert_eq!(scenarios.len(), 5);
        assert!(
            scenarios
                .iter()
                .all(|scenario| scenario["status"].as_str() == Some("pass"))
        );
        assert!(scenarios.iter().any(|scenario| {
            scenario["class_key"].as_str() == Some("cross_agent_scope")
                && scenario["details"]["foreign_only_selected_count"] == json!(0)
        }));
        assert!(scenarios.iter().any(|scenario| {
            scenario["class_key"].as_str() == Some("corrupt_scope_metadata")
                && scenario["details"]["corrupt_project_selected_count"] == json!(0)
        }));
        assert!(scenarios.iter().any(|scenario| {
            scenario["class_key"].as_str() == Some("partial_refresh")
                && scenario["details"]["restore_confidence"] == json!("preliminary")
        }));
        assert!(scenarios.iter().any(|scenario| {
            scenario["class_key"].as_str() == Some("stale_handoff")
                && scenario["details"]["restore_freshness_state"] == json!("stale")
        }));
    }

    #[test]
    fn rotate_chat_action_bundle_exposes_canonical_handoff_and_startup_commands() {
        let _no_hermes_thread = ScopedEnvVar::unset(crate::thread_binding::HERMES_SESSION_ID_ENV);
        let bundle = super::build_rotate_chat_action_bundle(
            Some("amai"),
            Some("continuity"),
            Some("/tmp/amai"),
            true,
            Some("Same-meter spend control"),
            Some("Materialize live assistant generation source."),
        );
        assert_eq!(
            bundle["bundle_version"],
            json!("rotate-chat-action-bundle-v1")
        );
        assert_eq!(bundle["ready_for_automation"], json!(true));
        assert_eq!(bundle["preserves_return_obligation"], json!(true));
        assert_eq!(
            bundle["host_current_thread_control"]["control_kind"],
            json!("thread_overlay_open_current")
        );
        assert_eq!(
            bundle["host_current_thread_control"]["command_id"],
            json!("thread-overlay-open-current")
        );
        assert_eq!(
            bundle["host_current_thread_control"]["automation_ready"],
            json!(false)
        );
        assert_eq!(
            bundle["capture_continuity_handoff"]["argv_template"][0],
            json!("amai")
        );
        assert_eq!(
            bundle["run_rotate_helper"]["argv_template"][2],
            json!("rotate-chat")
        );
        assert_eq!(
            bundle["capture_continuity_handoff"]["argv_template"][2],
            json!("handoff")
        );
        assert_eq!(
            bundle["run_continuity_startup"]["argv_template"][2],
            json!("startup")
        );
        assert_eq!(
            bundle["run_continuity_startup"]["token_source_kind"],
            json!("live_continuity_startup")
        );
        assert!(
            bundle["operator_flow"]["startup_command"]
                .as_str()
                .unwrap_or_default()
                .contains("--runtime-state-json")
        );
        assert_eq!(
            bundle["recommended_handoff"]["headline"],
            json!("Same-meter spend control")
        );
        assert_eq!(
            bundle["recommended_handoff"]["next_step"],
            json!("Materialize live assistant generation source.")
        );
        assert_eq!(bundle["operator_flow"]["copy_paste_ready"], json!(true));
        assert_eq!(
            bundle["operator_flow"]["primary_command_kind"],
            json!("rotate_helper_command")
        );
        assert!(
            bundle["operator_flow"]["primary_command"]
                .as_str()
                .unwrap_or_default()
                .contains("rotate-chat")
        );
        assert!(
            bundle["operator_flow"]["rotate_helper_command"]
                .as_str()
                .unwrap_or_default()
                .contains("rotate-chat")
        );
        assert!(
            bundle["operator_flow"]["handoff_command"]
                .as_str()
                .unwrap_or_default()
                .contains("--headline")
        );
        assert_eq!(
            bundle["operator_flow"]["open_delivery_surface_summary"],
            bundle["operator_flow"]["open_fresh_chat_summary"]
        );
        assert_eq!(bundle["open_delivery_surface"], bundle["open_fresh_chat"]);
        assert!(
            bundle["operator_flow"]["open_delivery_surface_summary"]
                .as_str()
                .unwrap_or_default()
                .contains("новую чистую рабочую поверхность")
        );
    }

    #[test]
    fn host_current_thread_control_surface_for_thread_exposes_vscode_uri_launch() {
        let surface =
            super::build_host_current_thread_control_surface_for_thread(Some("thread-current"));
        assert_eq!(surface["command_id"], json!("thread-overlay-open-current"));
        assert_eq!(surface["thread_id"], json!("thread-current"));
        assert_eq!(surface["button_label"], json!("Open thread overlay"));
        assert_eq!(
            surface["external_uri_launch"]["launch_surface_kind"],
            json!("vscode_extension_uri_route")
        );
        assert_eq!(
            surface["external_uri_launch"]["uri"],
            json!("vscode://openai.chatgpt/thread-overlay/thread-current")
        );
        if cfg!(target_os = "linux") {
            assert_eq!(surface["automation_ready"], json!(true));
            assert_eq!(
                surface["external_uri_launch"]["observe_api_launch_available"],
                json!(true)
            );
            assert_eq!(
                surface["external_uri_launch"]["observe_api_launch_path"],
                json!("/api/client-budget-host-control-launch")
            );
            assert_eq!(
                surface["external_uri_launch"]["verification_state"],
                json!("route_resolved_launch_command_available")
            );
            assert!(
                surface["external_uri_launch"]["platform_launch_command"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("xdg-open")
            );
        }
        let alternates = surface["alternate_controls"]
            .as_array()
            .expect("alternate controls");
        assert_eq!(alternates.len(), 1);
        assert_eq!(
            alternates[0]["command_id"],
            json!("hotkey-window-open-current")
        );
        assert_eq!(alternates[0]["button_label"], json!("Open compact window"));
        assert_eq!(
            alternates[0]["external_uri_launch"]["uri"],
            json!("vscode://openai.chatgpt/hotkey-window/thread/thread-current")
        );
    }

    #[test]
    fn host_current_thread_control_surface_surfaces_thread_alias_conflict() {
        let _platform_thread = ScopedEnvVar::set(
            crate::thread_binding::PLATFORM_THREAD_ID_ENV,
            "platform-thread",
        );
        let _legacy_thread = ScopedEnvVar::set(
            crate::thread_binding::LEGACY_CODEX_THREAD_ID_ENV,
            "legacy-thread",
        );
        let surface = super::build_host_current_thread_control_surface_for_stage(
            super::HostContextCompactionStage::Preserve,
        );
        assert_eq!(
            surface["thread_binding_state"],
            json!("conflicting_thread_identity_aliases")
        );
        assert_eq!(surface["automation_ready"], json!(false));
        assert_eq!(
            surface["external_uri_launch"]["verification_state"],
            json!("thread_binding_conflict")
        );
        assert!(
            surface["thread_binding_error"]
                .as_str()
                .unwrap_or_default()
                .contains("conflicting thread identity aliases")
        );
    }

    #[test]
    fn host_current_thread_control_surface_for_preserve_stage_prefers_compact_window() {
        let surface = super::build_host_current_thread_control_surface_for_thread_and_stage(
            Some("thread-current"),
            super::HostContextCompactionStage::Preserve,
        );
        assert_eq!(surface["command_id"], json!("hotkey-window-open-current"));
        assert_eq!(surface["button_label"], json!("Open compact window"));
        assert_eq!(surface["host_context_compaction_stage"], json!("preserve"));
        assert_eq!(
            surface["selection_reason"],
            json!("protect_recent_host_compaction_gain")
        );
        let alternates = surface["alternate_controls"]
            .as_array()
            .expect("alternate controls");
        assert_eq!(alternates.len(), 1);
        assert_eq!(
            alternates[0]["command_id"],
            json!("thread-overlay-open-current")
        );
        assert_eq!(alternates[0]["button_label"], json!("Open thread overlay"));
    }

    #[test]
    fn host_current_thread_control_surface_for_critical_regrowth_can_try_overlay_first() {
        let surface =
            super::build_host_current_thread_control_surface_for_thread_and_stage_with_primary_command(
                Some("thread-current"),
                super::HostContextCompactionStage::CriticalRegrowth,
                Some("thread-overlay-open-current"),
            );
        assert_eq!(surface["command_id"], json!("thread-overlay-open-current"));
        assert_eq!(surface["button_label"], json!("Open thread overlay"));
        assert_eq!(
            surface["selection_reason"],
            json!("critical_regrowth_try_overlay")
        );
        let alternates = surface["alternate_controls"]
            .as_array()
            .expect("alternate controls");
        assert_eq!(alternates.len(), 1);
        assert_eq!(
            alternates[0]["command_id"],
            json!("hotkey-window-open-current")
        );
    }

    #[test]
    fn rotate_chat_action_bundle_for_preserve_stage_prefers_compact_window_host_control() {
        let bundle = super::build_rotate_chat_action_bundle_for_stage(
            Some("amai"),
            Some("continuity"),
            Some("/tmp/amai"),
            true,
            Some("Same-meter spend control"),
            Some("Protect compacted host surface first."),
            super::HostContextCompactionStage::Preserve,
        );
        assert_eq!(
            bundle["host_current_thread_control"]["command_id"],
            json!("hotkey-window-open-current")
        );
        assert_eq!(
            bundle["host_current_thread_control"]["button_label"],
            json!("Open compact window")
        );
        let alternates = bundle["host_current_thread_control"]["alternate_controls"]
            .as_array()
            .expect("alternate controls");
        assert_eq!(alternates.len(), 1);
        assert_eq!(
            alternates[0]["command_id"],
            json!("thread-overlay-open-current")
        );
    }

    #[test]
    fn rotate_chat_action_bundle_with_explicit_thread_prefers_same_thread_primary_command() {
        let bundle =
            super::build_rotate_chat_action_bundle_for_stage_with_preference_and_primary_command(
                Some("amai"),
                Some("continuity"),
                Some("/tmp/amai"),
                true,
                Some("Same-meter spend control"),
                Some("Protect compacted host surface first."),
                super::HostContextCompactionStage::Preserve,
                true,
                Some("thread-current"),
                Some(super::HOST_CURRENT_THREAD_COMPACT_WINDOW_COMMAND_ID),
                None,
            );
        assert_eq!(
            bundle["host_current_thread_control"]["thread_id"],
            json!("thread-current")
        );
        assert_eq!(
            bundle["operator_flow"]["primary_command_kind"],
            json!("same_thread_host_control_launch_command")
        );
        assert!(
            bundle["operator_flow"]["host_current_thread_control_launch_command"]
                .as_str()
                .unwrap_or_default()
                .contains("--thread-id")
        );
        assert!(
            bundle["operator_flow"]["host_current_thread_control_launch_command"]
                .as_str()
                .unwrap_or_default()
                .contains("thread-current")
        );
    }

    #[test]
    fn rotate_chat_action_bundle_with_same_thread_disabled_falls_back_to_rotate_helper() {
        let bundle =
            super::build_rotate_chat_action_bundle_for_stage_with_preference_and_primary_command(
                Some("amai"),
                Some("continuity"),
                Some("/tmp/amai"),
                true,
                Some("Same-meter spend control"),
                Some("Fallback to rotate helper."),
                super::HostContextCompactionStage::Preserve,
                false,
                Some("thread-current"),
                Some(super::HOST_CURRENT_THREAD_COMPACT_WINDOW_COMMAND_ID),
                None,
            );
        assert_eq!(
            bundle["operator_flow"]["primary_command_kind"],
            json!("rotate_helper_command")
        );
        assert!(
            bundle["operator_flow"]["primary_command"]
                .as_str()
                .unwrap_or_default()
                .contains("rotate-chat")
        );
        assert!(bundle["operator_flow"]["host_current_thread_control_launch_command"].is_null());
        assert_eq!(
            bundle["order"],
            json!([
                "run_rotate_helper",
                "open_fresh_chat",
                "run_continuity_startup"
            ])
        );
    }

    #[test]
    fn rotate_chat_action_bundle_surfaces_thread_binding_conflict_without_same_thread_automation() {
        let bundle =
            super::build_rotate_chat_action_bundle_for_stage_with_preference_and_primary_command(
                Some("amai"),
                Some("continuity"),
                Some("/tmp/amai"),
                true,
                Some("Same-meter spend control"),
                Some("Fallback to rotate helper."),
                super::HostContextCompactionStage::Preserve,
                true,
                None,
                Some(super::HOST_CURRENT_THREAD_COMPACT_WINDOW_COMMAND_ID),
                Some("conflicting thread identity aliases"),
            );
        assert_eq!(
            bundle["thread_binding_state"],
            json!("conflicting_thread_identity_aliases")
        );
        assert_eq!(
            bundle["host_current_thread_control"]["thread_binding_state"],
            json!("conflicting_thread_identity_aliases")
        );
        assert_eq!(
            bundle["host_current_thread_control"]["automation_ready"],
            json!(false)
        );
        assert_eq!(
            bundle["operator_flow"]["primary_command_kind"],
            json!("rotate_helper_command")
        );
        assert!(
            bundle["missing_inputs"]
                .as_array()
                .expect("missing inputs")
                .contains(&json!("thread_id_conflict"))
        );
    }

    #[test]
    fn host_current_thread_control_observe_launch_command_is_copy_pasteable() {
        let surface = super::build_host_current_thread_control_surface_for_thread_and_stage(
            Some("thread-current"),
            super::HostContextCompactionStage::Preserve,
        );
        let command = super::build_host_current_thread_control_observe_launch_command(
            Some("amai"),
            Some("continuity"),
            Some("/tmp/amai"),
            &surface,
        )
        .expect("observe launch command");
        assert!(command.contains("observe"));
        assert!(command.contains("ctl-launch"));
        assert!(command.contains("--thread-id"));
        assert!(command.contains("thread-current"));
        assert!(command.contains("--compact-window"));
    }

    #[test]
    fn host_current_thread_control_feedback_kind_normalization_is_strict() {
        assert_eq!(
            super::normalize_host_current_thread_control_feedback_kind("requested"),
            Some("requested")
        );
        assert_eq!(
            super::normalize_host_current_thread_control_feedback_kind("opened"),
            Some("opened")
        );
        assert_eq!(
            super::normalize_host_current_thread_control_feedback_kind("failed"),
            Some("failed")
        );
        assert_eq!(
            super::normalize_host_current_thread_control_feedback_kind("launched"),
            None
        );
    }

    #[test]
    fn host_current_thread_control_feedback_notice_text_is_human_readable() {
        assert!(
            super::host_current_thread_control_feedback_notice_text_for_command("requested", None)
                .contains("отметь")
        );
        assert!(
            super::host_current_thread_control_feedback_notice_text_for_command("opened", None)
                .contains("открылся")
        );
        assert!(
            super::host_current_thread_control_feedback_notice_text_for_command("failed", None)
                .contains("не открылся")
        );
        assert!(
            super::host_current_thread_control_feedback_notice_text_for_command(
                "opened",
                Some("hotkey-window-open-current"),
            )
            .contains("compact window")
        );
    }

    #[test]
    fn wait_for_global_client_budget_action_bundle_exposes_recovery_guidance() {
        let bundle = super::build_wait_for_global_client_budget_action_bundle(
            Some("amai"),
            Some("continuity"),
            Some("/tmp/amai"),
            true,
            Some("Same-meter spend control"),
            Some("Materialize live assistant generation source."),
        );
        assert_eq!(
            bundle["bundle_version"],
            json!("wait-client-budget-action-bundle-v1")
        );
        assert_eq!(bundle["preserves_return_obligation"], json!(true));
        assert_eq!(
            bundle["wait_for_budget_recovery"]["action_kind"],
            json!("wait_for_global_client_budget_recovery")
        );
        assert_eq!(
            bundle["budget_source"]["source_kind"],
            json!(super::GLOBAL_CLIENT_LIMIT_SOURCE_KIND)
        );
        assert_eq!(
            bundle["budget_source"]["truly_global_source_materialized"],
            json!(false)
        );
        assert!(
            bundle["budget_source"]["summary"]
                .as_str()
                .unwrap_or_default()
                .contains("последнее observed значение client limits")
        );
        assert!(
            bundle["operator_flow"]["wait_summary"]
                .as_str()
                .unwrap_or_default()
                .contains("не отвечай содержательно")
        );
        assert!(
            bundle["operator_flow"]["startup_after_recovery_command"]
                .as_str()
                .unwrap_or_default()
                .contains("continuity")
        );
    }

    #[test]
    fn build_client_budget_blocking_reply_contract_supports_wait_mode() {
        let contract = super::build_client_budget_blocking_reply_contract(
            super::ClientBudgetBlockingReplyMode::WaitForGlobalBudgetRecovery,
        );
        assert_eq!(
            contract["response_kind"],
            json!(super::CLIENT_BUDGET_WAIT_BLOCKING_REPLY_RESPONSE_KIND)
        );
        assert_eq!(contract["active"], json!(true));
        assert_eq!(
            contract["template"],
            json!(super::CLIENT_BUDGET_WAIT_BLOCKING_REPLY_TEMPLATE)
        );
    }

    #[test]
    fn client_budget_guard_blocks_reply_ignores_rotate_soon_advisory() {
        let guard = json!({
            "reply_execution_gate": {
                "action_kind": "rotate_chat_for_client_budget",
                "blocking": false,
                "must_rotate_before_reply": false
            },
            "should_rotate_chat_now": false,
            "should_rotate_chat_soon": true
        });
        assert!(!super::client_budget_guard_requires_rotate_before_reply(
            &guard
        ));
        assert!(!super::client_budget_guard_blocks_reply(&guard));
    }

    #[test]
    fn client_budget_guard_blocks_reply_ignores_rotate_now_advisory() {
        let guard = json!({
            "reply_execution_gate": {
                "action_kind": "rotate_chat_for_client_budget",
                "blocking": false,
                "must_rotate_before_reply": false
            },
            "should_rotate_chat_now": true,
            "should_rotate_chat_soon": true
        });
        assert!(!super::client_budget_guard_requires_rotate_before_reply(
            &guard
        ));
        assert!(!super::client_budget_guard_blocks_reply(&guard));
    }

    #[test]
    fn client_budget_guard_keeps_same_meter_pure_burn_tool_pressure_advisory() {
        let guard = json!({
            "reply_execution_gate": {
                "action_kind": "compact_current_thread_for_client_budget",
                "blocking": false,
                "must_rotate_before_reply": false,
                "must_wait_for_budget_recovery_before_reply": false,
                "same_meter_pure_burn_turn_active": true,
                "must_avoid_new_tool_turn_without_specific_delta_goal": true,
                "max_tool_roundtrips_soft": 0
            }
        });
        assert!(!super::client_budget_guard_blocks_expensive_tool_turn(
            &guard
        ));
        assert!(!super::client_budget_guard_blocks_reply(&guard));
    }

    #[test]
    fn client_budget_guard_keeps_zero_roundtrip_tool_pressure_advisory_without_pure_burn() {
        let guard = json!({
            "reply_execution_gate": {
                "action_kind": "compact_current_thread_for_client_budget",
                "blocking": false,
                "must_rotate_before_reply": false,
                "must_wait_for_budget_recovery_before_reply": false,
                "same_meter_pure_burn_turn_active": false,
                "must_avoid_new_tool_turn_without_specific_delta_goal": true,
                "max_tool_roundtrips_soft": 0
            }
        });
        assert!(!super::client_budget_guard_blocks_expensive_tool_turn(
            &guard
        ));
    }

    #[test]
    fn client_budget_guard_keeps_non_zero_roundtrip_tool_pressure_advisory() {
        let guard = json!({
            "reply_execution_gate": {
                "action_kind": "compact_current_thread_for_client_budget",
                "blocking": false,
                "must_rotate_before_reply": false,
                "must_wait_for_budget_recovery_before_reply": false,
                "same_meter_pure_burn_turn_active": false,
                "must_avoid_new_tool_turn_without_specific_delta_goal": true,
                "max_tool_roundtrips_soft": 1
            }
        });
        assert!(!super::client_budget_guard_blocks_expensive_tool_turn(
            &guard
        ));
    }

    #[test]
    fn build_startup_next_action_keeps_global_budget_wait_as_advisory() {
        let contract = json!({
            "resume_state": "return_required",
            "no_silent_drop": true,
            "active_task": {
                "headline": "Same-meter spend control",
                "next_step": "Materialize live assistant generation source."
            },
            "required_return_task": {
                "headline": "",
                "next_step": ""
            }
        });
        let client_budget_guard = json!({
            "status_label": "глобальный лимит клиента почти исчерпан",
            "note": "global client budget is almost exhausted",
            "reply_execution_gate": {
                "action_kind": "wait_for_global_client_budget_recovery",
                "blocking": true
            }
        });

        let action = super::build_startup_next_action(
            "Same-meter spend control",
            "Materialize live assistant generation source.",
            &contract,
            &client_budget_guard,
            Some("amai"),
            Some("continuity"),
            Some("/tmp/amai"),
        );
        assert_eq!(action["action_kind"], json!("continue_active_workline"));
        assert_eq!(action["blocking"], json!(false));
    }

    #[test]
    fn build_execctl_resume_contract_ignores_generic_continue_workline_placeholder() {
        let project_task_tree = json!({
            "nodes": [
                {
                    "task_role": "active",
                    "headline": "Current active line",
                    "next_step": "Do real work."
                },
                {
                    "task_role": "pending_return",
                    "headline": "Продолжить активную рабочую линию",
                    "next_step": "продолжить работу в новой рабочей поверхности через continuity startup",
                    "resume_state": "pending_return"
                }
            ]
        });
        let pending_return_queue = json!([
            {
                "headline": "Продолжить активную рабочую линию",
                "next_step": "продолжить работу в новой рабочей поверхности через continuity startup",
                "resume_state": "pending_return"
            }
        ]);
        let contract =
            super::build_execctl_resume_contract(&project_task_tree, &pending_return_queue, &[]);
        assert_eq!(contract["resume_state"], json!("clear"));
        assert_eq!(contract["required_return_task"], Value::Null);
    }

    #[test]
    fn summarize_execctl_resume_contract_does_not_mask_missing_counts_as_zero() {
        let summary = super::summarize_execctl_resume_contract(&json!({
            "resume_state": "return_required",
            "required_return_task": {
                "headline": "Pending line",
                "next_step": "Close drift."
            }
        }))
        .expect("summary");

        assert_eq!(summary, "return_required(?): Pending line");
    }

    #[test]
    fn summarize_execctl_resume_contract_recovers_required_task_set_count_from_array() {
        let summary = super::summarize_execctl_resume_contract(&json!({
            "resume_state": "return_required",
            "pending_return_count": 1,
            "required_return_task": {
                "headline": "Pending line",
                "next_step": "Close drift."
            },
            "required_task_set": [
                "Fix card A",
                "Fix card B"
            ]
        }))
        .expect("summary");

        assert_eq!(
            summary,
            "return_required(1): Pending line + required_task_set(2)"
        );
    }

    #[test]
    fn build_startup_next_action_does_not_block_on_rotate_soon_advisory() {
        let contract = json!({
            "resume_state": "return_required",
            "no_silent_drop": true,
            "active_task": {
                "headline": "Same-meter spend control",
                "next_step": "Materialize live assistant generation source."
            },
            "required_return_task": {
                "headline": "Same-meter spend control",
                "next_step": "Materialize live assistant generation source."
            }
        });
        let client_budget_guard = json!({
            "status_label": "новый чат рекомендован",
            "note": "soft rotate recommendation only",
            "reply_execution_gate": {
                "action_kind": "rotate_chat_for_client_budget",
                "blocking": false,
                "must_rotate_before_reply": false
            },
            "should_rotate_chat_now": false,
            "should_rotate_chat_soon": true
        });

        let action = super::build_startup_next_action(
            "Same-meter spend control",
            "Materialize live assistant generation source.",
            &contract,
            &client_budget_guard,
            Some("amai"),
            Some("continuity"),
            Some("/tmp/amai"),
        );

        assert_eq!(action["action_kind"], json!("resume_required_return_task"));
        assert_eq!(action["blocking"], json!(true));
    }

    #[test]
    fn fallback_client_budget_guard_uses_dashboard_live_source() {
        let guard = fallback_client_budget_guard_from_error("test drift");
        assert_eq!(
            guard["source"],
            json!("dashboard_current_session_budget_guard_v2")
        );
        assert_eq!(guard["status"], json!("unknown"));
        assert!(
            guard["note"]
                .as_str()
                .is_some_and(|value| value.contains("test drift"))
        );
    }

    proptest! {
        #[test]
        fn select_relevant_events_keeps_only_latest_exact_scope_session(
            shared_count in 0usize..6,
            foreign_count in 0usize..6,
            older_exact_same_session in 0usize..6,
            older_exact_other_session in 0usize..6,
        ) {
            let mut snapshots = Vec::new();
            let mut offset = 10_000_i64;
            snapshots.push(fake_snapshot("art", "continuity", "art::primary", "session-a", "latest-exact", offset));
            offset -= 1;
            for index in 0..older_exact_same_session {
                snapshots.push(fake_snapshot("art", "continuity", "art::primary", "session-a", &format!("exact-same-{index}"), offset));
                offset -= 1;
            }
            for index in 0..older_exact_other_session {
                snapshots.push(fake_snapshot("art", "continuity", "art::primary", "session-b", &format!("exact-other-{index}"), offset));
                offset -= 1;
            }
            for index in 0..shared_count {
                snapshots.push(fake_snapshot("art", "continuity", "shared", "session-shared", &format!("shared-{index}"), offset));
                offset -= 1;
            }
            for index in 0..foreign_count {
                snapshots.push(fake_snapshot("art", "continuity", "art::secondary", "session-foreign", &format!("foreign-{index}"), offset));
                offset -= 1;
            }

            let selected = select_relevant_events(snapshots, "art", "continuity", "art::primary");
            prop_assert!(!selected.is_empty());
            let all_exact_scope = selected.iter().all(|snapshot| {
                let event = &snapshot.payload["working_state_event"];
                event["project"]["code"].as_str() == Some("art")
                    && event["namespace"]["code"].as_str() == Some("continuity")
                    && event["agent_scope"].as_str() == Some("art::primary")
                    && event["session_id"].as_str() == Some("session-a")
            });
            prop_assert!(all_exact_scope);
        }

        #[test]
        fn select_relevant_events_falls_back_to_shared_scope_without_mixing_foreign(
            shared_count in 0usize..8,
            foreign_count in 0usize..8,
        ) {
            let mut snapshots = Vec::new();
            let mut offset = 20_000_i64;
            snapshots.push(fake_snapshot("art", "continuity", "shared", "session-shared", "latest-shared", offset));
            offset -= 1;
            for index in 0..shared_count {
                snapshots.push(fake_snapshot("art", "continuity", "shared", "session-shared", &format!("shared-{index}"), offset));
                offset -= 1;
            }
            for index in 0..foreign_count {
                snapshots.push(fake_snapshot("art", "continuity", "art::secondary", "session-foreign", &format!("foreign-{index}"), offset));
                offset -= 1;
            }

            let selected = select_relevant_events(snapshots, "art", "continuity", "art::primary");
            prop_assert!(!selected.is_empty());
            let all_shared_scope = selected.iter().all(|snapshot| {
                let event = &snapshot.payload["working_state_event"];
                matches!(event["agent_scope"].as_str(), Some("shared") | None | Some(""))
                    && event["session_id"].as_str() == Some("session-shared")
            });
            prop_assert!(all_shared_scope);
        }

        #[test]
        fn select_relevant_events_fail_closes_for_foreign_or_corrupt_scope_only(
            foreign_count in 1usize..10,
            corrupt_project_count in 0usize..6,
            corrupt_namespace_count in 0usize..6,
        ) {
            let mut snapshots = Vec::new();
            let mut offset = 30_000_i64;
            for index in 0..foreign_count {
                snapshots.push(fake_snapshot("art", "continuity", "art::secondary", "session-foreign", &format!("foreign-{index}"), offset));
                offset -= 1;
            }
            for index in 0..corrupt_project_count {
                snapshots.push(fake_snapshot("art-corrupt", "continuity", "art::primary", "session-corrupt-project", &format!("corrupt-project-{index}"), offset));
                offset -= 1;
            }
            for index in 0..corrupt_namespace_count {
                snapshots.push(fake_snapshot("art", "continuity-corrupt", "art::primary", "session-corrupt-namespace", &format!("corrupt-namespace-{index}"), offset));
                offset -= 1;
            }

            let selected = select_relevant_events(snapshots, "art", "continuity", "art::primary");
            prop_assert!(selected.is_empty());
        }

        #[test]
        fn select_relevant_events_with_empty_latest_session_returns_only_latest_exact(
            older_exact_count in 0usize..8,
            shared_count in 0usize..8,
        ) {
            let mut snapshots = Vec::new();
            let mut offset = 40_000_i64;
            snapshots.push(fake_snapshot("art", "continuity", "art::primary", "", "latest-empty-session", offset));
            offset -= 1;
            for index in 0..older_exact_count {
                snapshots.push(fake_snapshot("art", "continuity", "art::primary", "session-older", &format!("exact-{index}"), offset));
                offset -= 1;
            }
            for index in 0..shared_count {
                snapshots.push(fake_snapshot("art", "continuity", "shared", "session-shared", &format!("shared-{index}"), offset));
                offset -= 1;
            }

            let selected = select_relevant_events(snapshots, "art", "continuity", "art::primary");
            prop_assert_eq!(selected.len(), 1);
            prop_assert_eq!(
                selected[0].payload["working_state_event"]["headline"].as_str(),
                Some("latest-empty-session")
            );
        }
    }

    fn fake_snapshot(
        project_code: &str,
        namespace_code: &str,
        agent_scope: &str,
        session_id: &str,
        headline: &str,
        offset: i64,
    ) -> ObservabilitySnapshotRecord {
        fake_snapshot_with_kind(FakeSnapshotSpec {
            project_code,
            namespace_code,
            agent_scope,
            session_id,
            event_kind: "retrieval_context_pack",
            headline,
            next_step_hint: "",
            summary: "",
            offset,
        })
    }

    fn fake_snapshot_with_kind(spec: FakeSnapshotSpec<'_>) -> ObservabilitySnapshotRecord {
        ObservabilitySnapshotRecord {
            snapshot_id: Uuid::new_v4(),
            snapshot_kind: WORKING_STATE_EVENT_KIND.to_string(),
            payload: json!({
                "working_state_event": {
                    "event_id": format!("{}-{}", spec.headline, spec.offset),
                    "project": {
                        "code": spec.project_code,
                    },
                    "namespace": {
                        "code": spec.namespace_code,
                    },
                    "agent_scope": spec.agent_scope,
                    "session_id": spec.session_id,
                    "event_kind": spec.event_kind,
                    "source_kind": "test",
                    "headline": spec.headline,
                    "next_step_hint": spec.next_step_hint,
                    "summary": spec.summary,
                    "local_path": "/tmp/test",
                    "recorded_at_epoch_ms": spec.offset,
                }
            }),
            created_at_epoch_ms: spec.offset,
        }
    }

    #[test]
    fn resolved_thread_id_with_candidates_prefers_explicit_hint() {
        assert_eq!(
            resolved_thread_id_with_candidates(
                Some("thread-explicit"),
                Some("thread-env"),
                Some("thread-repo"),
            )
            .as_deref(),
            Some("thread-explicit")
        );
    }

    #[test]
    fn resolved_thread_id_with_candidates_falls_back_to_env_before_repo() {
        assert_eq!(
            resolved_thread_id_with_candidates(None, Some("thread-env"), Some("thread-repo"))
                .as_deref(),
            Some("thread-env")
        );
    }

    #[test]
    fn resolved_thread_id_with_candidates_uses_repo_hint_when_other_sources_missing() {
        assert_eq!(
            resolved_thread_id_with_candidates(None, None, Some("thread-repo")).as_deref(),
            Some("thread-repo")
        );
    }

    #[test]
    fn resolved_live_thread_id_with_candidates_ignores_repo_only_hint() {
        assert_eq!(
            resolved_live_thread_id_with_candidates(None, Some("thread-env")).as_deref(),
            Some("thread-env")
        );
        assert_eq!(resolved_live_thread_id_with_candidates(None, None), None);
    }

    #[tokio::test]
    async fn record_handoff_event_rejects_same_thread_competing_line_without_explicit_promotion() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("same_thread_competing_handoff_contract").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "same-thread competing handoff contract")
            .expect("handoff file");
        let _thread = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Keep the original thread active.",
            "Same-thread owner records the first handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect("first handoff");

        let error = super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A side review",
            "Keep the original thread active.",
            "Same-thread critic attempted to write a competing line without explicit promotion.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            false,
        )
        .await
        .expect_err("competing same-thread handoff must fail without explicit promotion");
        let error_text = format!("{error:#}");
        assert!(error_text.contains("same-thread same-scope write would replace active line"));
        assert!(error_text.contains("--promote-active-workline"));

        let handoff_count: i64 = client
            .query_one(
                r#"
                SELECT COUNT(*)
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'continuity_handoff'
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("handoff count")
            .get(0);
        assert_eq!(handoff_count, 1);

        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("lease lookup")
        .expect("active lease");
        assert_eq!(lease.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(lease.headline, "Thread A line");
    }

    #[tokio::test]
    async fn record_handoff_event_allows_same_thread_progress_without_explicit_promotion() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("same_thread_progress_without_promotion").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "same-thread progress handoff guard").expect("handoff file");
        let _thread = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Keep the original thread active.",
            "Same-thread owner records the first handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect("first handoff");

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Advance the active line without switching to another workline.",
            "Same-thread owner updates the same workline.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            false,
        )
        .await
        .expect("same-workline progress");
    }

    #[tokio::test]
    async fn record_handoff_event_normalizes_non_competing_requested_promotion_to_false() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("same_thread_requested_promotion_normalized").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "same-thread normalized promotion guard")
            .expect("handoff file");
        let _thread = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Keep the original thread active.",
            "Same-thread owner records the first handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect("first handoff");

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Advance the same workline without a competing redirect.",
            "Same-thread owner updates the same workline and should not persist a fake promotion.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect("same-workline progress with requested promotion");

        let latest_promote_active_workline: bool = client
            .query_one(
                r#"
                SELECT COALESCE(
                    (payload->'working_state_event'->>'promote_active_workline')::boolean,
                    false
                )
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'continuity_handoff'
                ORDER BY created_at DESC
                LIMIT 1
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("latest working_state handoff snapshot")
            .get(0);
        assert!(!latest_promote_active_workline);
    }

    #[tokio::test]
    async fn record_handoff_event_allows_same_thread_to_advance_active_line_with_explicit_promotion()
     {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("same_thread_handoff_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "same-thread handoff guard").expect("handoff file");
        let _thread = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        let _user_provenance = ScopedEnvVar::set(USER_REDIRECT_PROVENANCE_ENV, "unit:test");

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Keep the original thread active.",
            "Same-thread owner records the first handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect("first handoff");
        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A line v2",
            "Advance the same thread-owned line.",
            "promotion_contract: user_redirect\nSame-thread owner records the second handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect("second handoff");

        let handoff_count: i64 = client
            .query_one(
                r#"
                SELECT COUNT(*)
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'continuity_handoff'
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("handoff count")
            .get(0);
        assert_eq!(handoff_count, 2);

        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("lease lookup")
        .expect("active lease");
        assert_eq!(lease.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(lease.headline, "Thread A line v2");
    }

    #[tokio::test]
    async fn record_handoff_event_allows_same_thread_to_promote_competing_line_after_multi_stage_progress()
     {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("same_thread_multi_stage_promotion").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "same-thread multi-stage promotion guard")
            .expect("handoff file");
        let _thread = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        let _user_provenance = ScopedEnvVar::set(USER_REDIRECT_PROVENANCE_ENV, "unit:test");

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Keep the original thread active.",
            "Same-thread owner records the first handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect("first handoff");

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Advance the active line to stage two.",
            "Same-thread owner records the second handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            false,
        )
        .await
        .expect("second handoff");

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Advance the active line to stage three.",
            "Same-thread owner records the third handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            false,
        )
        .await
        .expect("third handoff");

        let error = super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A side review",
            "Advance the active line to stage three.",
            "Same-thread critic attempted to write a competing line without explicit promotion.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            false,
        )
        .await
        .expect_err("competing multi-stage handoff must fail without explicit promotion");
        let error_text = format!("{error:#}");
        assert!(error_text.contains("same-thread same-scope write would replace active line"));

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Thread A promoted side review",
            "Advance the active line to stage four.",
            "promotion_contract: user_redirect\nSame-thread owner explicitly promotes the competing line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect("promoted competing handoff");

        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("lease lookup")
        .expect("active lease");
        assert_eq!(lease.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(lease.headline, "Thread A promoted side review");

        let handoff_count: i64 = client
            .query_one(
                r#"
                SELECT COUNT(*)
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'continuity_handoff'
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("handoff count")
            .get(0);
        assert_eq!(handoff_count, 4);
    }

    #[tokio::test]
    async fn record_handoff_event_rejects_same_thread_competing_promotion_without_contract() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("same_thread_promotion_contract_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "same-thread promotion contract guard")
            .expect("handoff file");
        let _thread = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        let _operator_provenance = ScopedEnvVar::unset(OPERATOR_REDIRECT_PROVENANCE_ENV);
        let _user_provenance = ScopedEnvVar::unset(USER_REDIRECT_PROVENANCE_ENV);

        super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Main implementation line",
            "Keep the implementation line active.",
            "Primary workline handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect("first handoff");

        let error = super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Hostile review: semantic identity guard hardening",
            "Inspect code and report only material bypasses.",
            "Side-agent critic attempted to promote a review task with only the boolean flag.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect_err("competing same-thread promotion without contract must fail");
        let error_text = format!("{error:#}");
        assert!(error_text.contains("missing a valid promotion_contract"));
        assert!(error_text.contains("distinct AMAI_AGENT_SCOPE"));

        let invalid_error = super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Hostile review: typo contract",
            "Inspect code and report only material bypasses.",
            "promotion_contract: typo\nUnsupported promotion contract must not pass.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect_err("competing same-thread promotion with invalid contract must fail");
        let invalid_error_text = format!("{invalid_error:#}");
        assert!(invalid_error_text.contains("missing a valid promotion_contract"));
        assert!(invalid_error_text.contains("operator_redirect"));

        let operator_without_provenance_error = super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Operator redirect without provenance",
            "Attempt to promote without trusted operator provenance.",
            "promotion_contract: operator_redirect\nSynthetic redirects must carry provenance.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect_err("operator redirect without provenance must fail");
        let operator_without_provenance_error_text =
            format!("{operator_without_provenance_error:#}");
        assert!(
            operator_without_provenance_error_text.contains("missing a valid promotion_contract")
        );
        assert!(operator_without_provenance_error_text.contains(OPERATOR_REDIRECT_PROVENANCE_ENV));

        let user_without_provenance_error = super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Forged user redirect without provenance",
            "Attempt to promote without trusted user provenance.",
            "promotion_contract: user_redirect\nSide-agent redirects must not forge user provenance.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect_err("user redirect without provenance must fail");
        let user_without_provenance_error_text = format!("{user_without_provenance_error:#}");
        assert!(user_without_provenance_error_text.contains("missing a valid promotion_contract"));
        assert!(user_without_provenance_error_text.contains(USER_REDIRECT_PROVENANCE_ENV));

        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("lease lookup")
        .expect("active lease");
        assert_eq!(lease.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(lease.headline, "Main implementation line");
    }

    #[tokio::test]
    async fn record_handoff_event_rejects_conflicting_thread_identity_aliases() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("conflicting_thread_identity_alias_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "conflicting thread identity alias guard")
            .expect("handoff file");
        let _platform = ScopedEnvVar::set(
            crate::thread_binding::PLATFORM_THREAD_ID_ENV,
            "platform-thread",
        );
        let _legacy = ScopedEnvVar::set(
            crate::thread_binding::LEGACY_CODEX_THREAD_ID_ENV,
            "legacy-thread",
        );

        let error = super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Conflicting alias line",
            "Do not record when live thread identity is ambiguous.",
            "Primary workline handoff must fail closed before writing.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect_err("conflicting thread identity aliases must block handoff writes");
        let error_text = format!("{error:#}");
        assert!(error_text.contains("conflicting thread identity aliases"));
        assert!(error_text.contains(crate::thread_binding::PLATFORM_THREAD_ID_ENV));
        assert!(error_text.contains(crate::thread_binding::LEGACY_CODEX_THREAD_ID_ENV));
    }

    #[tokio::test]
    async fn record_handoff_event_rejects_conflicting_agent_scope_aliases() {
        let _guard = env_lock().await;
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("conflicting_agent_scope_alias_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "conflicting agent scope alias guard").expect("handoff file");
        let _thread = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        let _primary_scope = ScopedEnvVar::set("AMAI_AGENT_SCOPE", "scope-a");
        let _legacy_scope = ScopedEnvVar::set("CODEX_AGENT_SCOPE", "scope-b");

        let error = super::record_handoff_event_with_refresh_contract(
            &mut client,
            &project,
            &namespace,
            "Conflicting scope line",
            "Do not record when agent scope aliases disagree.",
            "Primary workline handoff must fail closed before scope lock.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
            true,
        )
        .await
        .expect_err("conflicting agent scope aliases must block handoff writes");
        let error_text = format!("{error:#}");
        assert!(error_text.contains("conflicting agent scope aliases"));
        assert!(error_text.contains("AMAI_AGENT_SCOPE"));
        assert!(error_text.contains("CODEX_AGENT_SCOPE"));
    }

    #[test]
    fn current_agent_scope_ignores_client_key_alias() {
        let _guard = env_lock_sync();
        let _no_agent_scope = ScopedEnvVar::unset("AMAI_AGENT_SCOPE");
        let _no_legacy_scope = ScopedEnvVar::unset("CODEX_AGENT_SCOPE");
        let _no_client_scope = ScopedEnvVar::unset("AMAI_CLIENT_SCOPE");
        let _client_key = ScopedEnvVar::set("AMAI_CLIENT_KEY", "codex");
        let resolved = super::current_agent_scope_for_result("amai", "continuity")
            .expect("client key must not poison default agent scope");
        assert_eq!(resolved, "amai::continuity::default");
    }

    #[test]
    fn current_agent_scope_prefers_explicit_scope_over_client_key() {
        let _guard = env_lock_sync();
        let _no_legacy_scope = ScopedEnvVar::unset("CODEX_AGENT_SCOPE");
        let _no_client_scope = ScopedEnvVar::unset("AMAI_CLIENT_SCOPE");
        let _client_key = ScopedEnvVar::set("AMAI_CLIENT_KEY", "codex");
        let _agent_scope = ScopedEnvVar::set("AMAI_AGENT_SCOPE", "explicit-scope");
        let resolved = super::current_agent_scope_for_result("amai", "continuity")
            .expect("explicit scope alias must remain authoritative");
        assert_eq!(resolved, "explicit-scope");
    }

    #[tokio::test]
    async fn record_handoff_event_rejects_foreign_thread_active_line_hijack() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("foreign_thread_handoff_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "foreign-thread handoff guard").expect("handoff file");

        let thread_a = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Keep the original thread active.",
            "Primary owner recorded the active line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("first handoff");
        drop(thread_a);

        let _thread_b = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-b");
        let error = super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Thread B hijack attempt",
            "Try to overwrite the active line from a foreign thread.",
            "Foreign thread attempted to record a new continuity handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect_err("foreign thread handoff must fail");
        let error_text = format!("{error:#}");
        assert!(error_text.contains("continuity handoff blocked"));
        assert!(error_text.contains("continuity startup"));
        assert!(error_text.contains("AMAI_AGENT_SCOPE"));

        let handoff_count: i64 = client
            .query_one(
                r#"
                SELECT COUNT(*)
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'continuity_handoff'
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("handoff count")
            .get(0);
        assert_eq!(handoff_count, 1);

        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("lease lookup")
        .expect("active lease");
        assert_eq!(lease.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(lease.headline, "Thread A line");
    }

    #[tokio::test]
    async fn record_handoff_event_rejects_missing_thread_binding_against_owned_active_line() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("missing_thread_handoff_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "missing-thread handoff guard").expect("handoff file");

        let thread_a = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Keep the original thread active.",
            "Primary owner recorded the active line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("first handoff");
        drop(thread_a);

        let _no_thread = ScopedEnvVar::unset("CODEX_THREAD_ID");
        let _no_hermes_thread = ScopedEnvVar::unset(crate::thread_binding::HERMES_SESSION_ID_ENV);
        let error = super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Threadless overwrite attempt",
            "Try to overwrite the active line without a live thread binding.",
            "No-thread writer attempted to record a new continuity handoff.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect_err("missing-thread handoff must fail");
        let error_text = format!("{error:#}");
        assert!(error_text.contains("continuity handoff blocked"));
        assert!(error_text.contains("current thread binding is missing"));

        let handoff_count: i64 = client
            .query_one(
                r#"
                SELECT COUNT(*)
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'continuity_handoff'
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("handoff count")
            .get(0);
        assert_eq!(handoff_count, 1);

        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("lease lookup")
        .expect("active lease");
        assert_eq!(lease.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(lease.headline, "Thread A line");
    }

    #[tokio::test]
    async fn record_handoff_event_rejects_foreign_thread_when_active_lease_lacks_thread_binding() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("threadless_active_lease_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "threadless active lease guard").expect("handoff file");

        let _no_thread = ScopedEnvVar::unset("CODEX_THREAD_ID");
        let _no_hermes_thread = ScopedEnvVar::unset(crate::thread_binding::HERMES_SESSION_ID_ENV);
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Threadless line",
            "Create an active lease without a durable thread binding.",
            "Threadless writer recorded the initial shared line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("threadless initial handoff");

        let _thread_b = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-b");
        let error = super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Foreign overwrite attempt",
            "Try to overwrite the threadless shared line from another thread.",
            "Foreign thread attempted to claim an unbound active lease.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect_err("foreign thread must not claim threadless shared lease");
        let error_text = format!("{error:#}");
        assert!(error_text.contains("continuity handoff blocked"));
        assert!(error_text.contains("no durable or restorable thread binding"));

        let handoff_count: i64 = client
            .query_one(
                r#"
                SELECT COUNT(*)
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'continuity_handoff'
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("handoff count")
            .get(0);
        assert_eq!(handoff_count, 1);

        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("lease lookup")
        .expect("active lease");
        assert_eq!(lease.owner_thread_id, None);
        assert_eq!(lease.headline, "Threadless line");
    }

    #[tokio::test]
    async fn record_handoff_semantic_replay_rejects_foreign_thread_rebind() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("foreign_thread_replay_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "foreign-thread replay guard").expect("handoff file");

        let thread_a = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Shared line",
            "Keep the active line stable.",
            "Primary owner recorded the shared continuity line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("first handoff");
        drop(thread_a);

        let _thread_b = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-b");
        let error = super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Shared line",
            "Keep the active line stable.",
            "Primary owner recorded the shared continuity line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect_err("foreign-thread semantic replay must fail");
        assert!(format!("{error:#}").contains("continuity handoff blocked"));

        let handoff_count: i64 = client
            .query_one(
                r#"
                SELECT COUNT(*)
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'continuity_handoff'
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("handoff count")
            .get(0);
        assert_eq!(handoff_count, 1);

        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("lease lookup")
        .expect("active lease");
        assert_eq!(lease.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(lease.headline, "Shared line");
    }

    #[tokio::test]
    async fn record_handoff_event_rejects_foreign_thread_when_previous_restore_is_last_owner_proof()
    {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("foreign_thread_restore_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "foreign-thread restore guard").expect("handoff file");

        let thread_a = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Shared line",
            "Keep the active line stable.",
            "Primary owner recorded the shared continuity line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("first handoff");
        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        client
            .execute(
                r#"
                UPDATE ami.execctl_task_leases
                   SET expires_at_epoch_ms = 0
                 WHERE project_id = $1
                   AND namespace_id = $2
                   AND agent_scope = $3
                "#,
                &[&project.project_id, &namespace.namespace_id, &agent_scope],
            )
            .await
            .expect("expire live lease");
        drop(thread_a);

        let _thread_b = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-b");
        let error = super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Shared line",
            "Keep the active line stable.",
            "Primary owner recorded the shared continuity line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect_err("foreign thread must not reuse restore ownership after live lease expiry");
        let error_text = format!("{error:#}");
        assert!(error_text.contains("continuity handoff blocked"));
        assert!(error_text.contains("latest restore"));

        let handoff_count: i64 = client
            .query_one(
                r#"
                SELECT COUNT(*)
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'continuity_handoff'
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("handoff count")
            .get(0);
        assert_eq!(handoff_count, 1);
    }

    #[tokio::test]
    async fn startup_refresh_rebinds_active_lease_to_new_thread_after_guard() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("startup_rebind_after_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "startup rebind after guard").expect("handoff file");

        let thread_a = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Keep the original thread active.",
            "Primary owner recorded the active line before startup rebind.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("first handoff");
        let restore =
            super::load_recent_restore_bundle_without_live_guard(&client, &project, &namespace)
                .await
                .expect("restore bundle");
        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let original_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("original lease lookup")
        .expect("original active lease");
        assert_eq!(original_lease.owner_thread_id.as_deref(), Some("thread-a"));
        let source_event_id = original_lease.source_event_id.clone();
        drop(thread_a);

        let _thread_b = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-b");
        let refreshed = super::refresh_same_thread_execctl_active_lease_for_startup(
            &client,
            &project,
            &namespace,
            restore.as_ref(),
        )
        .await
        .expect("startup refresh")
        .expect("refreshed restore");

        let refreshed_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("refreshed lease lookup")
        .expect("refreshed active lease");
        assert_eq!(refreshed_lease.owner_thread_id.as_deref(), Some("thread-b"));
        assert_eq!(refreshed_lease.source_event_id, source_event_id);
        assert_eq!(
            refreshed["working_state_restore"]["execctl_active_lease"]["owner_thread_id"],
            json!("thread-b")
        );
        assert_eq!(
            refreshed["working_state_restore"]["execctl_active_lease"]["source_event_id"],
            json!(source_event_id)
        );
    }

    #[tokio::test]
    async fn startup_refresh_does_not_rebind_without_live_thread_binding() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("startup_refresh_no_live_thread").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "startup refresh without live thread").expect("handoff file");

        let thread_a = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Keep the original thread active.",
            "Primary owner recorded the active line before startup refresh.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("first handoff");
        let restore =
            super::load_recent_restore_bundle_without_live_guard(&client, &project, &namespace)
                .await
                .expect("restore bundle");
        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let original_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("original lease lookup")
        .expect("original active lease");
        drop(thread_a);

        let _no_thread = ScopedEnvVar::unset("CODEX_THREAD_ID");
        let _no_hermes_thread = ScopedEnvVar::unset(crate::thread_binding::HERMES_SESSION_ID_ENV);
        let refreshed = super::refresh_same_thread_execctl_active_lease_for_startup(
            &client,
            &project,
            &namespace,
            restore.as_ref(),
        )
        .await
        .expect("startup refresh")
        .expect("refreshed restore");

        let refreshed_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("refreshed lease lookup")
        .expect("refreshed active lease");
        assert_eq!(refreshed_lease.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(
            refreshed_lease.source_event_id,
            original_lease.source_event_id
        );
        assert_eq!(
            refreshed["working_state_restore"]["execctl_active_lease"]["owner_thread_id"],
            json!("thread-a")
        );
    }

    #[tokio::test]
    async fn startup_refresh_rebinds_same_thread_context_pack_lease_back_to_handoff() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("startup_rebind_context_pack_to_handoff").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "startup rebind context pack").expect("handoff file");

        let _thread_a = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Roadmap query line",
            "Stay on the roadmap workline.",
            "Primary handoff must stay authoritative over context-pack proof traffic.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("initial handoff");
        let restore =
            super::load_recent_restore_bundle_without_live_guard(&client, &project, &namespace)
                .await
                .expect("restore load")
                .expect("restore bundle");
        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let original_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("original lease lookup")
        .expect("original active lease");
        let handoff_event_id = original_lease.source_event_id.clone();

        let mut contaminated_restore = restore.clone();
        contaminated_restore["working_state_restore"]["execctl_active_lease"] = json!({
            "source_event_id": "ctx-live-1",
            "source_kind": "context_pack",
            "lease_owner_state": "same_session_owner"
        });
        contaminated_restore["working_state_restore"]["project_task_tree"] = json!({
            "nodes": [
                {
                    "task_role": "active",
                    "authoritative_event_id": "ctx-live-1",
                    "source_kind": "context_pack",
                    "headline": "Continuity contamination regression proof after preserve-path hardening",
                    "next_step": "Retry the proof line."
                }
            ],
            "edges": []
        });
        postgres::upsert_execctl_task_lease(
            &client,
            &postgres::ExecCtlTaskLeaseInsert {
                project_id: project.project_id,
                namespace_id: namespace.namespace_id,
                agent_scope: &agent_scope,
                owner_session_id: original_lease.owner_session_id.as_deref(),
                owner_thread_id: Some("thread-a"),
                source_snapshot_id: None,
                source_event_id: "ctx-live-1",
                source_kind: "context_pack",
                lease_state: "active",
                headline: "Continuity contamination regression proof after preserve-path hardening",
                next_step: "Retry the proof line.",
                local_path: original_lease.local_path.as_deref(),
                acquired_at_epoch_ms: original_lease.acquired_at_epoch_ms,
                heartbeat_at_epoch_ms: original_lease.heartbeat_at_epoch_ms,
                expires_at_epoch_ms: original_lease.expires_at_epoch_ms,
            },
        )
        .await
        .expect("contaminated lease write");

        let refreshed = super::refresh_same_thread_execctl_active_lease_for_startup(
            &client,
            &project,
            &namespace,
            Some(&contaminated_restore),
        )
        .await
        .expect("startup refresh")
        .expect("refreshed restore");

        let refreshed_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("refreshed lease lookup")
        .expect("refreshed active lease");
        assert_eq!(refreshed_lease.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(refreshed_lease.source_event_id, handoff_event_id);
        assert_eq!(refreshed_lease.source_kind, "continuity_handoff");
        assert_eq!(
            refreshed["working_state_restore"]["execctl_active_lease"]["source_event_id"],
            json!(handoff_event_id)
        );
        assert_eq!(
            refreshed["working_state_restore"]["current_goal"],
            json!("Roadmap query line")
        );
    }

    #[tokio::test]
    async fn startup_refresh_does_not_rebind_threadless_lease_to_foreign_thread() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("startup_threadless_foreign_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "startup threadless foreign guard").expect("handoff file");

        let _no_thread = ScopedEnvVar::unset("CODEX_THREAD_ID");
        let _no_hermes_thread = ScopedEnvVar::unset(crate::thread_binding::HERMES_SESSION_ID_ENV);
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Threadless line",
            "Create an active lease without a durable thread binding.",
            "Threadless writer recorded the initial shared line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("threadless initial handoff");
        let restore =
            super::load_recent_restore_bundle_without_live_guard(&client, &project, &namespace)
                .await
                .expect("restore bundle");
        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let original_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("original lease lookup")
        .expect("original active lease");
        assert_eq!(original_lease.owner_thread_id, None);
        let source_event_id = original_lease.source_event_id.clone();

        let _thread_b = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-b");
        let refreshed = super::refresh_same_thread_execctl_active_lease_for_startup(
            &client,
            &project,
            &namespace,
            restore.as_ref(),
        )
        .await
        .expect("startup refresh")
        .expect("refreshed restore");

        let refreshed_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("refreshed lease lookup")
        .expect("refreshed active lease");
        assert_eq!(refreshed_lease.owner_thread_id, None);
        assert_eq!(refreshed_lease.source_event_id, source_event_id);
        assert!(
            refreshed["working_state_restore"]["execctl_active_lease"]["owner_thread_id"].is_null()
        );
    }

    #[tokio::test]
    async fn guard_maintenance_does_not_rebind_without_live_thread_binding() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("guard_maintenance_no_live_thread").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "guard maintenance without live thread")
            .expect("handoff file");

        let thread_a = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-a");
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Thread A line",
            "Keep the original thread active.",
            "Primary owner recorded the active line before guard maintenance.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("first handoff");
        let restore =
            super::load_recent_restore_bundle_without_live_guard(&client, &project, &namespace)
                .await
                .expect("restore bundle");
        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let original_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("original lease lookup")
        .expect("original active lease");
        drop(thread_a);

        let _no_thread = ScopedEnvVar::unset("CODEX_THREAD_ID");
        let _no_hermes_thread = ScopedEnvVar::unset(crate::thread_binding::HERMES_SESSION_ID_ENV);
        super::maintain_same_thread_execctl_active_lease_for_guard(&client, restore.as_ref(), None)
            .await
            .expect("guard maintenance");

        let maintained_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("maintained lease lookup")
        .expect("maintained active lease");
        assert_eq!(
            maintained_lease.owner_thread_id.as_deref(),
            Some("thread-a")
        );
        assert_eq!(
            maintained_lease.source_event_id,
            original_lease.source_event_id
        );
    }

    #[tokio::test]
    async fn guard_maintenance_does_not_rebind_threadless_lease_to_foreign_thread() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("guard_threadless_foreign_guard").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "guard threadless foreign guard").expect("handoff file");

        let _no_thread = ScopedEnvVar::unset("CODEX_THREAD_ID");
        let _no_hermes_thread = ScopedEnvVar::unset(crate::thread_binding::HERMES_SESSION_ID_ENV);
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Threadless line",
            "Create an active lease without a durable thread binding.",
            "Threadless writer recorded the initial shared line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("threadless initial handoff");
        let restore =
            super::load_recent_restore_bundle_without_live_guard(&client, &project, &namespace)
                .await
                .expect("restore bundle");
        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let original_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("original lease lookup")
        .expect("original active lease");
        assert_eq!(original_lease.owner_thread_id, None);
        let source_event_id = original_lease.source_event_id.clone();

        let _thread_b = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-b");
        super::maintain_same_thread_execctl_active_lease_for_guard(&client, restore.as_ref(), None)
            .await
            .expect("guard maintenance");

        let maintained_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("maintained lease lookup")
        .expect("maintained active lease");
        assert_eq!(maintained_lease.owner_thread_id, None);
        assert_eq!(maintained_lease.source_event_id, source_event_id);
    }

    #[tokio::test]
    async fn guard_maintenance_reloads_live_owner_after_scope_lock_wait() {
        let (cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("guard_lock_wait_owner_reload").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "guard lock wait owner reload").expect("handoff file");

        let _no_thread = ScopedEnvVar::unset("CODEX_THREAD_ID");
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Threadless line",
            "Create an active lease without a durable thread binding.",
            "Threadless writer recorded the initial shared line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("threadless initial handoff");
        let restore =
            super::load_recent_restore_bundle_without_live_guard(&client, &project, &namespace)
                .await
                .expect("restore bundle")
                .expect("restore");
        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let original_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("original lease lookup")
        .expect("original active lease");
        let advisory_lock_key =
            postgres::execctl_task_lease_advisory_lock_key(namespace.namespace_id, &agent_scope);
        let lock_holder = postgres::connect_admin(&cfg)
            .await
            .expect("lock holder postgres");
        let worker_client = postgres::connect_admin(&cfg)
            .await
            .expect("worker postgres");
        lock_holder
            .query_one("SELECT pg_advisory_lock($1)", &[&advisory_lock_key])
            .await
            .expect("acquire advisory lock");

        let restore_clone = restore.clone();
        let worker = tokio::spawn(async move {
            super::maintain_same_thread_execctl_active_lease_for_guard(
                &worker_client,
                Some(&restore_clone),
                Some("thread-b"),
            )
            .await
            .expect("guard maintenance")
        });

        tokio::time::sleep(Duration::from_millis(200)).await;
        postgres::upsert_execctl_task_lease(
            &lock_holder,
            &postgres::ExecCtlTaskLeaseInsert {
                project_id: project.project_id,
                namespace_id: namespace.namespace_id,
                agent_scope: &agent_scope,
                owner_session_id: Some("session-a"),
                owner_thread_id: Some("thread-a"),
                source_snapshot_id: original_lease.source_snapshot_id,
                source_event_id: original_lease.source_event_id.as_str(),
                source_kind: original_lease.source_kind.as_str(),
                lease_state: "active",
                headline: original_lease.headline.as_str(),
                next_step: original_lease.next_step.as_str(),
                local_path: original_lease.local_path.as_deref(),
                acquired_at_epoch_ms: original_lease.acquired_at_epoch_ms,
                heartbeat_at_epoch_ms: original_lease.heartbeat_at_epoch_ms.saturating_add(1),
                expires_at_epoch_ms: original_lease.expires_at_epoch_ms.saturating_add(1_000),
            },
        )
        .await
        .expect("advance live lease owner");
        assert!(
            lock_holder
                .query_one("SELECT pg_advisory_unlock($1)", &[&advisory_lock_key])
                .await
                .expect("release advisory lock")
                .get::<_, bool>(0)
        );

        worker.await.expect("worker join");
        let maintained_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("maintained lease lookup")
        .expect("maintained active lease");
        assert_eq!(
            maintained_lease.owner_thread_id.as_deref(),
            Some("thread-a")
        );
        assert_eq!(
            maintained_lease.source_event_id,
            original_lease.source_event_id
        );
    }

    #[tokio::test]
    async fn startup_refresh_reloads_live_source_event_after_scope_lock_wait() {
        let (cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("startup_lock_wait_source_reload").await;
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "startup lock wait source reload").expect("handoff file");

        let _no_thread = ScopedEnvVar::unset("CODEX_THREAD_ID");
        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Threadless line",
            "Create an active lease without a durable thread binding.",
            "Threadless writer recorded the initial shared line.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("threadless initial handoff");
        let restore =
            super::load_recent_restore_bundle_without_live_guard(&client, &project, &namespace)
                .await
                .expect("restore bundle")
                .expect("restore");
        let agent_scope = super::current_agent_scope_for(&project.code, &namespace.code);
        let original_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("original lease lookup")
        .expect("original active lease");
        let advisory_lock_key =
            postgres::execctl_task_lease_advisory_lock_key(namespace.namespace_id, &agent_scope);
        let lock_holder = postgres::connect_admin(&cfg)
            .await
            .expect("lock holder postgres");
        let worker_client = postgres::connect_admin(&cfg)
            .await
            .expect("worker postgres");
        lock_holder
            .query_one("SELECT pg_advisory_lock($1)", &[&advisory_lock_key])
            .await
            .expect("acquire advisory lock");

        let _thread_b = ScopedEnvVar::set("CODEX_THREAD_ID", "thread-b");
        let project_clone = project.clone();
        let namespace_clone = namespace.clone();
        let restore_clone = restore.clone();
        let worker = tokio::spawn(async move {
            super::refresh_same_thread_execctl_active_lease_for_startup(
                &worker_client,
                &project_clone,
                &namespace_clone,
                Some(&restore_clone),
            )
            .await
            .expect("startup refresh")
        });

        tokio::time::sleep(Duration::from_millis(200)).await;
        postgres::upsert_execctl_task_lease(
            &lock_holder,
            &postgres::ExecCtlTaskLeaseInsert {
                project_id: project.project_id,
                namespace_id: namespace.namespace_id,
                agent_scope: &agent_scope,
                owner_session_id: Some("session-a"),
                owner_thread_id: Some("thread-a"),
                source_snapshot_id: original_lease.source_snapshot_id,
                source_event_id: "event-new-after-lock",
                source_kind: original_lease.source_kind.as_str(),
                lease_state: "active",
                headline: "Newer live line",
                next_step: original_lease.next_step.as_str(),
                local_path: original_lease.local_path.as_deref(),
                acquired_at_epoch_ms: original_lease.acquired_at_epoch_ms.saturating_add(1),
                heartbeat_at_epoch_ms: original_lease.heartbeat_at_epoch_ms.saturating_add(1),
                expires_at_epoch_ms: original_lease.expires_at_epoch_ms.saturating_add(1_000),
            },
        )
        .await
        .expect("advance live lease source");
        assert!(
            lock_holder
                .query_one("SELECT pg_advisory_unlock($1)", &[&advisory_lock_key])
                .await
                .expect("release advisory lock")
                .get::<_, bool>(0)
        );

        let refreshed = worker
            .await
            .expect("worker join")
            .expect("refreshed bundle");
        let refreshed_lease = postgres::get_execctl_task_lease(
            &client,
            project.project_id,
            namespace.namespace_id,
            &agent_scope,
            0,
        )
        .await
        .expect("refreshed lease lookup")
        .expect("refreshed active lease");
        assert_eq!(refreshed_lease.owner_thread_id.as_deref(), Some("thread-a"));
        assert_eq!(refreshed_lease.source_event_id, "event-new-after-lock");
        assert_eq!(
            refreshed["working_state_restore"]["execctl_active_lease"]["source_event_id"],
            json!("event-new-after-lock")
        );
    }

    #[test]
    fn handoff_semantic_replay_matches_previous_restore_for_identical_state() {
        let previous_restore = json!({
            "working_state_restore": {
                "current_goal": "Same line",
                "next_step": "Replay same line twice.",
                "pending_return_queue": [],
                "active_files": [],
                "open_questions": [],
                "materialized_notes": [],
                "required_task_set": [],
                "current_hypothesis": null,
                "recent_actions": [
                    {
                        "event_kind": "continuity_handoff",
                        "headline": "Same line",
                        "execution_state": "succeeded"
                    }
                ],
                "state_lineage": {
                    "authoritative_event_id": "event-1",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/tmp/live-handoff.md",
                    "source_snapshot_id": "11111111-1111-1111-1111-111111111111"
                }
            }
        });

        assert!(super::handoff_semantic_replay_matches_previous_restore(
            Some(&previous_restore),
            "/tmp/live-handoff.md",
            "Same line",
            "Replay same line twice.",
            "",
            1_000,
            false,
            &[],
            &[],
        ));
    }

    #[test]
    fn context_pack_previous_handoff_binding_preserves_matching_continuity_handoff() {
        let previous_restore = json!({
            "working_state_restore": {
                "state_lineage": {
                    "authoritative_event_id": "event-1",
                    "authoritative_event_kind": "continuity_handoff",
                    "source_snapshot_id": "11111111-1111-1111-1111-111111111111"
                }
            }
        });
        let active_lease = test_execctl_task_lease_record(
            "event-1",
            "continuity_handoff",
            "active",
            Some("/tmp/lease-handoff.md"),
        );

        let binding = super::context_pack_previous_handoff_binding(
            Some(&previous_restore),
            Some(&active_lease),
        )
        .expect("binding");

        assert_eq!(binding.authoritative_event_id, "event-1");
        assert_eq!(
            binding.source_snapshot_id,
            Some(Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap())
        );
        assert_eq!(binding.local_path, "/tmp/lease-handoff.md");
    }

    #[test]
    fn context_pack_previous_handoff_binding_preserves_source_kind_only_handoff_lineage() {
        let previous_restore = json!({
            "working_state_restore": {
                "state_lineage": {
                    "authoritative_event_id": "event-1",
                    "authoritative_source_kind": "continuity_handoff",
                    "authoritative_local_path": "/tmp/restore-handoff.md"
                }
            }
        });
        let active_lease = test_execctl_task_lease_record(
            "event-1",
            "continuity_handoff",
            "active",
            Some("/tmp/lease-handoff.md"),
        );

        let binding = super::context_pack_previous_handoff_binding(
            Some(&previous_restore),
            Some(&active_lease),
        )
        .expect("source-kind-only lineage binding");

        assert_eq!(binding.authoritative_event_id, "event-1");
        assert_eq!(binding.local_path, "/tmp/restore-handoff.md");
    }

    #[test]
    fn context_pack_previous_handoff_binding_rejects_non_handoff_restore() {
        let previous_restore = json!({
            "working_state_restore": {
                "state_lineage": {
                    "authoritative_event_id": "event-1",
                    "authoritative_event_kind": "retrieval_context_pack",
                    "authoritative_local_path": "/tmp/restore.md"
                }
            }
        });
        let active_lease = test_execctl_task_lease_record(
            "event-1",
            "continuity_handoff",
            "active",
            Some("/tmp/lease-handoff.md"),
        );

        assert_eq!(
            super::context_pack_previous_handoff_binding(
                Some(&previous_restore),
                Some(&active_lease),
            ),
            None
        );
    }

    #[test]
    fn context_pack_previous_handoff_binding_preserves_matching_handoff_without_live_lease() {
        let previous_restore = json!({
            "working_state_restore": {
                "state_lineage": {
                    "authoritative_event_id": "event-1",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/tmp/restore.md"
                }
            }
        });
        let stale_lease = test_execctl_task_lease_record(
            "event-1",
            "continuity_handoff",
            "expired",
            Some("/tmp/lease-handoff.md"),
        );
        let binding_from_missing_lease =
            super::context_pack_previous_handoff_binding(Some(&previous_restore), None)
                .expect("binding without live lease");
        let binding_from_expired_matching_lease = super::context_pack_previous_handoff_binding(
            Some(&previous_restore),
            Some(&stale_lease),
        )
        .expect("binding from matching expired lease");

        assert_eq!(binding_from_missing_lease.authoritative_event_id, "event-1");
        assert_eq!(
            binding_from_expired_matching_lease.authoritative_event_id,
            "event-1"
        );
        assert_eq!(
            binding_from_expired_matching_lease.local_path,
            "/tmp/restore.md"
        );
    }

    #[test]
    fn context_pack_previous_handoff_binding_rejects_mismatched_foreign_lease() {
        let previous_restore = json!({
            "working_state_restore": {
                "state_lineage": {
                    "authoritative_event_id": "event-1",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/tmp/restore.md"
                }
            }
        });
        let mismatched_lease = test_execctl_task_lease_record(
            "event-2",
            "continuity_handoff",
            "active",
            Some("/tmp/lease-handoff.md"),
        );
        let foreign_kind_lease =
            test_execctl_task_lease_record("event-1", "context_pack", "active", None);

        assert_eq!(
            super::context_pack_previous_handoff_binding(
                Some(&previous_restore),
                Some(&mismatched_lease),
            ),
            None
        );
        assert_eq!(
            super::context_pack_previous_handoff_binding(
                Some(&previous_restore),
                Some(&foreign_kind_lease),
            ),
            None
        );
    }

    #[test]
    fn semantic_handoff_replay_authoritative_event_keeps_identity_fields() {
        let restore = json!({
            "current_goal": "Same line",
            "next_step": "Replay same line twice.",
            "agent_scope": "amai::continuity::default",
            "thread_id": "thread-a",
            "session_id": "session-a",
            "turn_id": "turn-a",
            "active_files": [],
            "visible_projects": [],
            "query": "Q",
            "query_type": "question",
            "current_hypothesis": null,
            "rejected_hypotheses": [],
            "open_questions": [],
            "materialized_notes": [],
            "pending_return_queue": [],
            "client_budget_target_percent": 90,
            "last_command": "continuity handoff",
            "last_results_summary": "Same line replay.",
            "recent_actions": [
                {
                    "summary": "Same line replay."
                }
            ]
        });

        let authoritative_event = super::semantic_handoff_replay_authoritative_event(
            &restore,
            "event-1",
            "/tmp/live-handoff.md",
            1_000,
        );

        assert_eq!(
            authoritative_event["agent_scope"],
            json!("amai::continuity::default")
        );
        assert_eq!(authoritative_event["thread_id"], json!("thread-a"));
        assert_eq!(authoritative_event["session_id"], json!("session-a"));
        assert_eq!(authoritative_event["turn_id"], json!("turn-a"));
    }

    #[test]
    fn refresh_restore_identity_value_preserves_handoff_owner_over_context_pack() {
        let authoritative_event = json!({
            "event_kind": "continuity_handoff",
            "source_kind": "continuity_handoff",
            "thread_id": "thread-a",
            "session_id": "session-a",
            "agent_scope": "amai::continuity::default"
        });
        let latest_event = json!({
            "event_kind": "retrieval_context_pack",
            "source_kind": "context_pack",
            "thread_id": "thread-b",
            "session_id": "session-b",
            "agent_scope": "amai::continuity::default"
        });
        let restore = json!({
            "thread_id": "thread-a",
            "session_id": "session-a",
            "agent_scope": "amai::continuity::default"
        });

        assert_eq!(
            super::refresh_restore_identity_value(
                &authoritative_event,
                &latest_event,
                &restore,
                "thread_id",
            ),
            json!("thread-a")
        );
        assert_eq!(
            super::refresh_restore_identity_value(
                &authoritative_event,
                &latest_event,
                &restore,
                "session_id",
            ),
            json!("session-a")
        );
    }

    #[test]
    fn refresh_restore_identity_value_uses_latest_event_outside_preserve_path() {
        let authoritative_event = json!({
            "event_kind": "retrieval_context_pack",
            "source_kind": "context_pack",
            "thread_id": "thread-old",
            "session_id": "session-old",
            "agent_scope": "amai::continuity::default"
        });
        let latest_event = json!({
            "event_kind": "retrieval_context_pack",
            "source_kind": "context_pack",
            "thread_id": "thread-new",
            "session_id": "session-new",
            "agent_scope": "amai::continuity::default"
        });
        let restore = json!({
            "thread_id": "thread-restore",
            "session_id": "session-restore",
            "agent_scope": "amai::continuity::default"
        });

        assert_eq!(
            super::refresh_restore_identity_value(
                &authoritative_event,
                &latest_event,
                &restore,
                "thread_id",
            ),
            json!("thread-new")
        );
    }

    #[test]
    fn handoff_semantic_replay_rejects_materialized_note_drift() {
        let previous_restore = json!({
            "working_state_restore": {
                "current_goal": "Same line",
                "next_step": "Replay same line twice.",
                "pending_return_queue": [],
                "active_files": [],
                "open_questions": [],
                "materialized_notes": [],
                "required_task_set": [],
                "current_hypothesis": null,
                "recent_actions": [
                    {
                        "event_kind": "continuity_handoff",
                        "headline": "Same line",
                        "execution_state": "succeeded"
                    }
                ],
                "state_lineage": {
                    "authoritative_event_id": "event-1",
                    "authoritative_event_kind": "continuity_handoff",
                    "authoritative_local_path": "/tmp/live-handoff.md"
                }
            }
        });

        assert!(!super::handoff_semantic_replay_matches_previous_restore(
            Some(&previous_restore),
            "/tmp/live-handoff.md",
            "Same line",
            "Replay same line twice.",
            "Reviewed src/continuity.rs.",
            1_000,
            false,
            &[],
            &[],
        ));
    }

    fn load_working_state_test_env() {
        if let Ok(env_text) =
            std::fs::read_to_string(".env").or_else(|_| std::fs::read_to_string(".env.example"))
        {
            for line in env_text.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                let Some((key, value)) = trimmed.split_once('=') else {
                    continue;
                };
                if std::env::var_os(key.trim()).is_none() {
                    unsafe {
                        std::env::set_var(key.trim(), value.trim_matches('\"'));
                    }
                }
            }
        }
    }

    struct ScopedEnvVar {
        key: &'static str,
        previous: Option<String>,
    }

    impl ScopedEnvVar {
        fn set(key: &'static str, value: &str) -> Self {
            let previous = std::env::var(key).ok();
            unsafe {
                std::env::set_var(key, value);
            }
            Self { key, previous }
        }

        fn unset(key: &'static str) -> Self {
            let previous = std::env::var(key).ok();
            unsafe {
                std::env::remove_var(key);
            }
            Self { key, previous }
        }
    }

    impl Drop for ScopedEnvVar {
        fn drop(&mut self) {
            unsafe {
                if let Some(previous) = self.previous.as_deref() {
                    std::env::set_var(self.key, previous);
                } else {
                    std::env::remove_var(self.key);
                }
            }
        }
    }

    fn test_execctl_task_lease_record(
        source_event_id: &str,
        source_kind: &str,
        lease_state: &str,
        local_path: Option<&str>,
    ) -> ExecCtlTaskLeaseRecord {
        ExecCtlTaskLeaseRecord {
            lease_id: Uuid::nil(),
            source_snapshot_id: Some(
                Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap(),
            ),
            source_event_id: source_event_id.to_string(),
            source_kind: source_kind.to_string(),
            agent_scope: "amai::continuity::default".to_string(),
            owner_session_id: Some("session-1".to_string()),
            owner_thread_id: Some("thread-1".to_string()),
            lease_state: lease_state.to_string(),
            headline: "Active line".to_string(),
            next_step: "Continue active line.".to_string(),
            local_path: local_path.map(ToOwned::to_owned),
            acquired_at_epoch_ms: 1,
            heartbeat_at_epoch_ms: 2,
            expires_at_epoch_ms: 3,
            created_at_epoch_ms: 1,
            updated_at_epoch_ms: 2,
        }
    }

    async fn setup_working_state_test_scope(
        label: &str,
    ) -> (AppConfig, Client, ProjectRecord, NamespaceRecord, String) {
        load_working_state_test_env();

        let cfg = AppConfig::from_env().expect("config");
        let client = postgres::connect_admin(&cfg).await.expect("postgres");
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("unix epoch")
            .as_nanos();
        let workspace_code = format!("{label}_ws_{suffix}");
        let project_code = format!("{label}_proj_{suffix}");
        let repo_root = format!("/tmp/{project_code}");
        std::fs::create_dir_all(&repo_root).expect("repo root");

        postgres::ensure_workspace(
            &client,
            &workspace_code,
            "Working State Test Workspace",
            "active",
        )
        .await
        .expect("workspace");
        let project = postgres::upsert_project(
            &client,
            &project_code,
            "Working State Test Project",
            &repo_root,
            Some("main"),
            &workspace_code,
            "project_shared",
            "local_strict",
        )
        .await
        .expect("project");
        let namespace = postgres::get_namespace_by_code(&client, project.project_id, "default")
            .await
            .expect("default namespace");
        (cfg, client, project, namespace, repo_root)
    }

    #[tokio::test]
    async fn mirror_handoff_into_commitment_graph_creates_workline_and_reconciles_legacy_mirrors() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("graph_first_handoff_reconcile").await;
        let legacy_event_id = format!("event:legacy-mirror:{}", Uuid::new_v4());
        let legacy_path = format!("{repo_root}/legacy-handoff.md");
        std::fs::write(&legacy_path, "legacy handoff").expect("legacy handoff file");
        let legacy_task = postgres::create_task_node(
            &client,
            &project.code,
            &namespace.code,
            &postgres::TaskNodeInsert {
                parent_task_node_id: None,
                memory_item_id: None,
                task_key: Some(&legacy_event_id),
                task_role: Some("historical"),
                headline: "Legacy continuity mirror",
                summary: Some("legacy summary"),
                next_step: Some("legacy next step"),
                execution_state: Some("active"),
                lifecycle_state: Some("hot"),
                confidence: Some(1.0),
                current_score: None,
                reopened_count: Some(0),
                child_count: Some(0),
                closed_child_count: Some(0),
                pending_return_count: Some(0),
                source_event_ids: Some(&json!([legacy_event_id.clone()])),
                artifact_refs: Some(&json!([format!("file://{legacy_path}")])),
                evidence_span: Some(&json!({"event_id": legacy_event_id})),
                derivation_kind: Some("extract"),
                status_payload: &json!({
                    "source_kind": "continuity_handoff",
                    "source_event_id": legacy_event_id,
                    "pending_return_queue": []
                }),
                metadata: &json!({
                    "materialized_from": "execctl_task_ledger_entry",
                    "local_path": legacy_path
                }),
                opened_at_epoch_ms: Some(1_000),
                closed_at_epoch_ms: None,
                archived_at_epoch_ms: None,
            },
        )
        .await
        .expect("legacy task node");
        postgres::create_task_event(
            &client,
            &project.code,
            &namespace.code,
            &postgres::TaskEventInsert {
                task_node_id: legacy_task.task_node_id,
                source_snapshot_id: None,
                source_event_id: Some(&legacy_event_id),
                event_kind: "created",
                prior_execution_state: None,
                next_execution_state: Some("active"),
                prior_lifecycle_state: None,
                next_lifecycle_state: Some("hot"),
                source_kind: Some("continuity_handoff"),
                artifact_refs: Some(&json!([format!("file://{legacy_path}")])),
                message_refs: Some(&json!([])),
                evidence_span: Some(
                    &json!({"event_id": legacy_event_id, "kind": "continuity_handoff"}),
                ),
                derivation_kind: Some("raw_capture"),
                schema_version: Some("task-event-envelope-v1"),
                event_payload: &json!({"source_kind": "continuity_handoff"}),
                recorded_at_epoch_ms: Some(1_001),
            },
        )
        .await
        .expect("legacy created event");
        client
            .execute(
                "UPDATE ami.task_nodes SET source_kind = NULL WHERE task_node_id = $1",
                &[&legacy_task.task_node_id],
            )
            .await
            .expect("legacy source_kind nullified to simulate old mirror rows");

        let current_event_id = format!("event:graph-native:{}", Uuid::new_v4());
        let current_path = format!("{repo_root}/current-handoff.md");
        std::fs::write(&current_path, "current handoff").expect("current handoff file");
        let snapshot_payload = json!({
            "working_state_event": {
                "project": { "code": project.code.clone() },
                "namespace": { "code": namespace.code.clone() },
                "agent_scope": "amai::continuity::default",
                "session_id": "session-graph-native",
                "event_kind": "continuity_handoff",
                "source_kind": "continuity_handoff",
                "headline": "Graph-native current line",
                "summary": "current summary",
                "recorded_at_epoch_ms": 2_000
            }
        });
        let snapshot_id = postgres::insert_observability_snapshot(
            &client,
            WORKING_STATE_EVENT_KIND,
            &snapshot_payload,
        )
        .await
        .expect("snapshot");

        super::mirror_handoff_into_commitment_graph(
            &mut client,
            &project,
            &namespace,
            &current_event_id,
            snapshot_id,
            "amai::continuity::default",
            "session-graph-native",
            Some("thread-graph-native"),
            "Graph-native current line",
            "Continue truthful startup promotion.",
            "current summary",
            &current_path,
            &json!([]),
            2_000,
        )
        .await
        .expect("mirror handoff");

        let current_task = postgres::find_task_node_by_task_key(
            &client,
            project.project_id,
            namespace.namespace_id,
            &current_event_id,
        )
        .await
        .expect("current task lookup")
        .expect("current task node");
        assert_eq!(current_task.task_role, "workline");
        assert_eq!(current_task.lifecycle_state, "hot");
        assert_eq!(current_task.execution_state, "active");
        assert_eq!(
            current_task.source_kind.as_deref(),
            Some("continuity_handoff")
        );

        let reconciled_legacy = postgres::get_task_node(&client, legacy_task.task_node_id)
            .await
            .expect("refreshed legacy task");
        assert_eq!(reconciled_legacy.lifecycle_state, "deprecated");
        assert_eq!(reconciled_legacy.execution_state, "superseded");
        assert_eq!(
            reconciled_legacy.status_payload["reconciled_legacy_mirror"],
            json!(true)
        );

        let legacy_reconcile_event = client
            .query_one(
                r#"
                SELECT event_kind, source_kind, next_lifecycle_state
                FROM ami.task_events
                WHERE task_node_id = $1
                ORDER BY recorded_at_epoch_ms DESC NULLS LAST, created_at DESC
                LIMIT 1
                "#,
                &[&legacy_task.task_node_id],
            )
            .await
            .expect("legacy reconcile event");
        assert_eq!(legacy_reconcile_event.get::<_, String>(0), "superseded");
        assert_eq!(
            legacy_reconcile_event
                .get::<_, Option<String>>(1)
                .as_deref(),
            Some("continuity_handoff_reconcile")
        );
        assert_eq!(
            legacy_reconcile_event
                .get::<_, Option<String>>(2)
                .as_deref(),
            Some("deprecated")
        );

        let projection_nodes = postgres::list_task_graph_restore_projection_nodes(
            &client,
            project.project_id,
            namespace.namespace_id,
            16,
        )
        .await
        .expect("projection nodes");
        assert_eq!(projection_nodes.len(), 1);
        assert_eq!(
            projection_nodes[0].task_node.task_key.as_deref(),
            Some(current_event_id.as_str())
        );

        let counts = postgres::task_graph_restore_projection_counts(
            &client,
            project.project_id,
            namespace.namespace_id,
        )
        .await
        .expect("projection counts");
        assert_eq!(counts["sql_nodes_total"], json!(1));
        assert_eq!(counts["all_sql_nodes_total"], json!(2));
        assert_eq!(counts["projection_excluded_sql_nodes_count"], json!(1));
        assert_eq!(counts["deprecated_sql_nodes_count"], json!(1));
        assert_eq!(counts["hot_historical_sql_nodes_count"], json!(0));
    }

    #[tokio::test]
    async fn task_graph_projection_promotes_current_legacy_mirror_to_workline() {
        let (_cfg, mut client, project, namespace, repo_root) =
            setup_working_state_test_scope("graph_first_current_mirror_promote").await;
        let current_event_id = format!("event:current-mirror:{}", Uuid::new_v4());
        let promotion_source_event_id = format!("continuity_handoff_promotion:{current_event_id}");
        let current_path = format!("{repo_root}/current-handoff.md");
        std::fs::write(&current_path, "current handoff").expect("current handoff file");
        let legacy_task = postgres::create_task_node(
            &client,
            &project.code,
            &namespace.code,
            &postgres::TaskNodeInsert {
                parent_task_node_id: None,
                memory_item_id: None,
                task_key: Some(&current_event_id),
                task_role: Some("historical"),
                headline: "Legacy current mirror",
                summary: Some("legacy summary"),
                next_step: Some("legacy next step"),
                execution_state: Some("active"),
                lifecycle_state: Some("hot"),
                confidence: Some(1.0),
                current_score: None,
                reopened_count: Some(0),
                child_count: Some(0),
                closed_child_count: Some(0),
                pending_return_count: Some(0),
                source_event_ids: Some(&json!([current_event_id.clone()])),
                artifact_refs: Some(&json!([format!("file://{current_path}")])),
                evidence_span: Some(&json!({"event_id": current_event_id.clone()})),
                derivation_kind: Some("extract"),
                status_payload: &json!({
                    "source_kind": "continuity_handoff",
                    "source_event_id": current_event_id.clone(),
                    "pending_return_queue": []
                }),
                metadata: &json!({
                    "materialized_from": "execctl_task_ledger_entry",
                    "local_path": current_path.clone()
                }),
                opened_at_epoch_ms: Some(1_000),
                closed_at_epoch_ms: None,
                archived_at_epoch_ms: None,
            },
        )
        .await
        .expect("legacy task node");
        postgres::create_task_event(
            &client,
            &project.code,
            &namespace.code,
            &postgres::TaskEventInsert {
                task_node_id: legacy_task.task_node_id,
                source_snapshot_id: None,
                source_event_id: Some(&current_event_id),
                event_kind: "created",
                prior_execution_state: None,
                next_execution_state: Some("active"),
                prior_lifecycle_state: None,
                next_lifecycle_state: Some("hot"),
                source_kind: Some("continuity_handoff"),
                artifact_refs: Some(&json!([format!("file://{current_path}")])),
                message_refs: Some(&json!([])),
                evidence_span: Some(
                    &json!({"event_id": current_event_id.clone(), "kind": "continuity_handoff"}),
                ),
                derivation_kind: Some("raw_capture"),
                schema_version: Some("task-event-envelope-v1"),
                event_payload: &json!({"source_kind": "continuity_handoff"}),
                recorded_at_epoch_ms: Some(1_001),
            },
        )
        .await
        .expect("legacy created event");

        let snapshot_payload = json!({
            "working_state_event": {
                "project": { "code": project.code.clone() },
                "namespace": { "code": namespace.code.clone() },
                "agent_scope": "amai::continuity::default",
                "session_id": "session-current-mirror-promote",
                "event_kind": "continuity_handoff",
                "source_kind": "continuity_handoff",
                "headline": "Legacy current mirror",
                "summary": "legacy summary",
                "recorded_at_epoch_ms": 2_000
            }
        });
        let snapshot_id = postgres::insert_observability_snapshot(
            &client,
            WORKING_STATE_EVENT_KIND,
            &snapshot_payload,
        )
        .await
        .expect("snapshot");

        super::mirror_handoff_into_commitment_graph(
            &mut client,
            &project,
            &namespace,
            &current_event_id,
            snapshot_id,
            "amai::continuity::default",
            "session-current-mirror-promote",
            Some("thread-current-mirror-promote"),
            "Legacy current mirror",
            "Continue truthful startup promotion.",
            "legacy summary",
            &current_path,
            &json!([]),
            2_000,
        )
        .await
        .expect("promote legacy current mirror");

        let promoted_task = postgres::find_task_node_by_task_key(
            &client,
            project.project_id,
            namespace.namespace_id,
            &current_event_id,
        )
        .await
        .expect("promoted task lookup")
        .expect("promoted task node");
        assert_eq!(promoted_task.task_role, "workline");
        assert_eq!(promoted_task.lifecycle_state, "hot");
        assert_eq!(promoted_task.execution_state, "active");
        assert_eq!(
            promoted_task.source_kind.as_deref(),
            Some("continuity_handoff")
        );
        assert_eq!(
            promoted_task.status_payload["promoted_from_legacy_mirror"],
            json!(true)
        );

        let task_node_count: i64 = client
            .query_one(
                r#"
                SELECT count(*)::bigint
                FROM ami.task_nodes
                WHERE project_id = $1
                  AND namespace_id = $2
                  AND task_key = $3
                "#,
                &[
                    &project.project_id,
                    &namespace.namespace_id,
                    &current_event_id,
                ],
            )
            .await
            .expect("task node count")
            .get(0);
        assert_eq!(task_node_count, 1);

        let latest_event = client
            .query_one(
                r#"
                SELECT event_kind, source_kind, source_event_id
                FROM ami.task_events
                WHERE task_node_id = $1
                ORDER BY recorded_at_epoch_ms DESC NULLS LAST, created_at DESC
                LIMIT 1
                "#,
                &[&promoted_task.task_node_id],
            )
            .await
            .expect("latest task event");
        assert_eq!(latest_event.get::<_, String>(0), "state_change");
        assert_eq!(
            latest_event.get::<_, Option<String>>(1).as_deref(),
            Some("continuity_handoff_promotion")
        );
        assert_eq!(
            latest_event.get::<_, Option<String>>(2).as_deref(),
            Some(promotion_source_event_id.as_str())
        );

        let projection_nodes = postgres::list_task_graph_restore_projection_nodes(
            &client,
            project.project_id,
            namespace.namespace_id,
            16,
        )
        .await
        .expect("projection nodes");
        assert_eq!(projection_nodes.len(), 1);
        assert_eq!(
            projection_nodes[0].task_node.task_key.as_deref(),
            Some(current_event_id.as_str())
        );
        assert_eq!(projection_nodes[0].event_count, 2);
        assert_eq!(
            projection_nodes[0].latest_event_kind.as_deref(),
            Some("state_change")
        );

        let counts = postgres::task_graph_restore_projection_counts(
            &client,
            project.project_id,
            namespace.namespace_id,
        )
        .await
        .expect("projection counts");
        assert_eq!(counts["sql_nodes_total"], json!(1));
        assert_eq!(counts["all_sql_nodes_total"], json!(1));
        assert_eq!(counts["sql_events_total"], json!(2));
        assert_eq!(counts["all_sql_events_total"], json!(2));
        assert_eq!(counts["projection_excluded_sql_nodes_count"], json!(0));
        assert_eq!(counts["deprecated_sql_nodes_count"], json!(0));
        assert_eq!(counts["hot_historical_sql_nodes_count"], json!(0));
    }

    fn mutable_restore_pack_test_bundle(
        project: &ProjectRecord,
        namespace: &NamespaceRecord,
        repo_root: &str,
        event_id: &str,
        current_goal: &str,
        captured_at_epoch_ms: i64,
    ) -> Value {
        let handoff_path = format!("{repo_root}/MUTABLE_RESTORE_PACK.md");
        let restore = json!({
            "project": {
                "code": project.code.clone(),
                "visibility_scope": "project_shared"
            },
            "namespace": {
                "code": namespace.code.clone(),
                "retrieval_mode": "local_strict"
            },
            "agent_scope": "proof::mutable-restore-pack",
            "session_id": "session-mutable-restore-pack",
            "thread_id": "thread-mutable-restore-pack",
            "visible_projects": [{"project_code": project.code.clone(), "repo_root": repo_root}],
            "current_goal": current_goal,
            "next_step": "Keep derived restore pack aligned with mutable source snapshot.",
            "restore_confidence": "durable",
            "restore_freshness_state": "fresh",
            "captured_at_epoch_ms": captured_at_epoch_ms,
            "source_summary": "Source snapshot replay proof.",
            "latest_decision_trace": {"scope": "project_shared"},
            "state_lineage": {
                "authoritative_event_id": event_id,
                "authoritative_event_kind": "continuity_handoff",
                "authoritative_source_kind": "continuity_handoff",
                "authoritative_local_path": handoff_path,
            },
            "recent_actions": [{
                "event_id": event_id,
                "event_kind": "continuity_handoff",
                "headline": current_goal,
                "summary": "Mutable source replay proof.",
                "execution_state": "succeeded",
                "recorded_at_epoch_ms": captured_at_epoch_ms,
                "authoritative": true,
                "local_path": handoff_path,
            }],
            "pending_return_queue": [],
            "project_task_tree": {
                "nodes": [{
                    "task_id": "task::mutable-restore-pack",
                    "headline": current_goal,
                    "next_step": "Keep derived restore pack aligned with mutable source snapshot.",
                    "task_state": "active",
                    "resume_state": "active",
                    "task_role": "active",
                    "source_kind": "continuity_handoff",
                }]
            },
            "project_task_ledger": {"entries": []},
            "active_files": [handoff_path],
            "open_questions": [],
            "rejected_hypotheses": [],
        });
        let workspace_restore_pack = super::build_workspace_restore_pack(&restore);
        json!({
            "working_state_restore": restore,
            "workspace_restore_pack": workspace_restore_pack
        })
    }

    #[tokio::test]
    async fn record_handoff_event_materializes_workspace_restore_pack() {
        load_working_state_test_env();

        let cfg = AppConfig::from_env().expect("config");
        let mut client = postgres::connect_admin(&cfg).await.expect("postgres");
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("unix epoch")
            .as_nanos();
        let workspace_code = format!("restore_pack_ws_{suffix}");
        let project_code = format!("restore_pack_proj_{suffix}");
        let repo_root = format!("/tmp/{project_code}");
        std::fs::create_dir_all(&repo_root).expect("repo root");
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "restore pack test handoff").expect("handoff file");
        let _thread = ScopedEnvVar::set("CODEX_THREAD_ID", "restore-pack-thread");

        postgres::ensure_workspace(&client, &workspace_code, "Restore Pack Workspace", "active")
            .await
            .expect("workspace");
        let project = postgres::upsert_project(
            &client,
            &project_code,
            "Restore Pack Project",
            &repo_root,
            Some("main"),
            &workspace_code,
            "project_shared",
            "local_strict",
        )
        .await
        .expect("project");
        let namespace = postgres::get_namespace_by_code(&client, project.project_id, "default")
            .await
            .expect("default namespace");

        record_handoff_event(
            &mut client,
            &project,
            &namespace,
            "Restore pack runtime proof",
            "Verify workspace restore pack materialization.",
            "Reviewed /tmp/runtime-proof.md and confirmed restore pack should be durable.",
            false,
            &[],
            &[],
            &handoff_path,
        )
        .await
        .expect("record handoff");

        let row = client
            .query_one(
                r#"
                SELECT
                    pack_kind,
                    source_kind,
                    payload,
                    source_event_ids,
                    artifact_refs,
                    message_refs,
                    evidence_span
                FROM ami.restore_packs
                WHERE project_id = $1
                  AND namespace_id = $2
                ORDER BY created_at DESC, restore_pack_id DESC
                LIMIT 1
                "#,
                &[&project.project_id, &namespace.namespace_id],
            )
            .await
            .expect("restore pack row");
        assert_eq!(row.get::<_, String>(0), "workspace_restore_pack");
        assert_eq!(
            row.get::<_, Option<String>>(1).as_deref(),
            Some("working_state_restore_runtime")
        );
        let payload: Value = row.get(2);
        assert_eq!(
            payload["pack_version"],
            json!(WORKSPACE_RESTORE_PACK_VERSION)
        );
        assert_eq!(payload["current_goal"], json!("Restore pack runtime proof"));
        assert!(payload["active_commitments"].is_array());
        assert!(payload["active_constraints"].is_array());
        assert!(payload["important_artifacts"].is_array());
        assert_eq!(
            payload["procedural_restore_policy"]["raw_procedural_archive_forbidden"],
            json!(true)
        );
        let source_event_ids: Value = row.get(3);
        let artifact_refs: Value = row.get(4);
        let message_refs: Value = row.get(5);
        let evidence_span: Value = row.get(6);
        assert!(
            source_event_ids
                .as_array()
                .is_some_and(|items| !items.is_empty())
        );
        assert!(artifact_refs.as_array().is_some_and(|items| {
            items
                .iter()
                .any(|item| item.as_str() == Some(format!("file://{handoff_path}").as_str()))
        }));
        assert!(
            message_refs
                .as_array()
                .is_some_and(|items| !items.is_empty())
        );
        assert_eq!(evidence_span["kind"], json!("working_state_restore"));
    }

    #[tokio::test]
    async fn materialize_restore_pack_refreshes_newer_mutable_source_snapshot_without_downgrade() {
        let (_cfg, client, project, namespace, repo_root) =
            setup_working_state_test_scope("mutable_restore_pack_replay").await;
        let event_id = format!("event:mutable-restore-pack:{}", Uuid::new_v4());

        let first_bundle = mutable_restore_pack_test_bundle(
            &project,
            &namespace,
            &repo_root,
            &event_id,
            "Mutable restore pack v1",
            100,
        );
        let first_payload = super::persisted_restore_snapshot_payload(&first_bundle);
        let source_snapshot_id = postgres::insert_observability_snapshot(
            &client,
            WORKING_STATE_RESTORE_KIND,
            &first_payload,
        )
        .await
        .expect("first mutable restore snapshot");
        super::materialize_restore_pack(
            &client,
            &project,
            &namespace,
            &first_bundle,
            source_snapshot_id,
        )
        .await
        .expect("first restore pack materialization");

        let second_bundle = mutable_restore_pack_test_bundle(
            &project,
            &namespace,
            &repo_root,
            &event_id,
            "Mutable restore pack v2",
            200,
        );
        let second_payload = super::persisted_restore_snapshot_payload(&second_bundle);
        let second_snapshot_id = postgres::insert_observability_snapshot(
            &client,
            WORKING_STATE_RESTORE_KIND,
            &second_payload,
        )
        .await
        .expect("newer mutable restore snapshot");
        assert_eq!(second_snapshot_id, source_snapshot_id);
        super::materialize_restore_pack(
            &client,
            &project,
            &namespace,
            &second_bundle,
            source_snapshot_id,
        )
        .await
        .expect("newer restore pack refresh");

        let older_bundle = mutable_restore_pack_test_bundle(
            &project,
            &namespace,
            &repo_root,
            &event_id,
            "Mutable restore pack older replay",
            50,
        );
        super::materialize_restore_pack(
            &client,
            &project,
            &namespace,
            &older_bundle,
            source_snapshot_id,
        )
        .await
        .expect("older restore pack replay preserves newer row");

        let row = client
            .query_one(
                r#"
                SELECT COUNT(*) OVER(), payload, captured_at_epoch_ms
                FROM ami.restore_packs
                WHERE project_id = $1
                  AND namespace_id = $2
                  AND pack_kind = 'workspace_restore_pack'
                  AND source_snapshot_id = $3
                LIMIT 1
                "#,
                &[
                    &project.project_id,
                    &namespace.namespace_id,
                    &source_snapshot_id,
                ],
            )
            .await
            .expect("mutable restore pack row");
        let count: i64 = row.get(0);
        let payload: Value = row.get(1);
        let captured_at_epoch_ms: Option<i64> = row.get(2);
        assert_eq!(count, 1);
        assert_eq!(payload["current_goal"], json!("Mutable restore pack v2"));
        assert_eq!(captured_at_epoch_ms, Some(200));
    }

    #[tokio::test]
    async fn force_refresh_restore_snapshot_outcome_unknown_after_write_still_materializes_restore_pack()
     {
        load_working_state_test_env();

        let cfg = AppConfig::from_env().expect("config");
        let mut client = postgres::connect_admin(&cfg).await.expect("postgres");
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("unix epoch")
            .as_nanos();
        let workspace_code = format!("restore_pack_unknown_ws_{suffix}");
        let project_code = format!("restore_pack_unknown_proj_{suffix}");
        let repo_root = format!("/tmp/{project_code}");
        std::fs::create_dir_all(&repo_root).expect("repo root");
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "restore pack unknown outcome test").expect("handoff file");

        postgres::ensure_workspace(
            &client,
            &workspace_code,
            "Restore Pack Unknown Workspace",
            "active",
        )
        .await
        .expect("workspace");
        let project = postgres::upsert_project(
            &client,
            &project_code,
            "Restore Pack Unknown Project",
            &repo_root,
            Some("main"),
            &workspace_code,
            "project_shared",
            "local_strict",
        )
        .await
        .expect("project");
        let namespace = postgres::get_namespace_by_code(&client, project.project_id, "default")
            .await
            .expect("default namespace");

        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Unknown outcome restore proof",
            "Reconcile restore pack after ambiguous insert.",
            "Reviewed outcome_unknown_after_write path for working_state_restore.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("record handoff without refresh");

        let initial_restore_pack_count: i64 = client
            .query_one(
                r#"
                SELECT COUNT(*)
                FROM ami.restore_packs
                WHERE project_id = $1
                  AND namespace_id = $2
                "#,
                &[&project.project_id, &namespace.namespace_id],
            )
            .await
            .expect("initial restore pack count")
            .get(0);
        assert_eq!(initial_restore_pack_count, 0);

        unsafe {
            std::env::set_var(
                "AMAI_TEST_FORCE_OBSERVABILITY_INSERT_FAILURE",
                "outcome_unknown_after_write:08006",
            );
        }
        let refreshed = super::force_refresh_restore_snapshot(&client, &project, &namespace)
            .await
            .expect("force refresh after ambiguous insert");
        unsafe {
            std::env::remove_var("AMAI_TEST_FORCE_OBSERVABILITY_INSERT_FAILURE");
        }
        let refreshed = refreshed.expect("refreshed restore bundle");

        let snapshot_row = client
            .query_one(
                r#"
                SELECT snapshot_id
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_restore'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                ORDER BY captured_at_epoch_ms DESC NULLS LAST, last_seen_at DESC, snapshot_id DESC
                LIMIT 1
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("restore snapshot row");
        let snapshot_id: Uuid = snapshot_row.get(0);

        let restore_pack_row = client
            .query_one(
                r#"
                SELECT payload, source_snapshot_id
                FROM ami.restore_packs
                WHERE project_id = $1
                  AND namespace_id = $2
                ORDER BY created_at DESC, restore_pack_id DESC
                LIMIT 1
                "#,
                &[&project.project_id, &namespace.namespace_id],
            )
            .await
            .expect("restore pack row");
        let payload: Value = restore_pack_row.get(0);
        let source_snapshot_id: Option<Uuid> = restore_pack_row.get(1);
        assert_eq!(
            payload["current_goal"],
            refreshed["workspace_restore_pack"]["current_goal"]
        );
        assert_eq!(source_snapshot_id, Some(snapshot_id));
    }

    #[tokio::test]
    async fn force_refresh_restore_snapshot_outcome_unknown_restore_pack_create_still_completes() {
        load_working_state_test_env();

        let cfg = AppConfig::from_env().expect("config");
        let mut client = postgres::connect_admin(&cfg).await.expect("postgres");
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("unix epoch")
            .as_nanos();
        let workspace_code = format!("restore_pack_create_unknown_ws_{suffix}");
        let project_code = format!("restore_pack_create_unknown_proj_{suffix}");
        let repo_root = format!("/tmp/{project_code}");
        std::fs::create_dir_all(&repo_root).expect("repo root");
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "restore pack create unknown outcome test")
            .expect("handoff file");

        postgres::ensure_workspace(
            &client,
            &workspace_code,
            "Restore Pack Create Unknown Workspace",
            "active",
        )
        .await
        .expect("workspace");
        let project = postgres::upsert_project(
            &client,
            &project_code,
            "Restore Pack Create Unknown Project",
            &repo_root,
            Some("main"),
            &workspace_code,
            "project_shared",
            "local_strict",
        )
        .await
        .expect("project");
        let namespace = postgres::get_namespace_by_code(&client, project.project_id, "default")
            .await
            .expect("default namespace");

        super::record_handoff_event_with_refresh(
            &mut client,
            &project,
            &namespace,
            "Unknown restore-pack create outcome proof",
            "Reconcile restore-pack after ambiguous create.",
            "Reviewed outcome_unknown_after_write path for workspace_restore_pack.",
            false,
            &[],
            &[],
            &handoff_path,
            None,
            false,
        )
        .await
        .expect("record handoff without refresh");

        unsafe {
            std::env::set_var(
                "AMAI_TEST_FORCE_RESTORE_PACK_CREATE_FAILURE",
                "outcome_unknown_after_write",
            );
        }
        let refreshed = super::force_refresh_restore_snapshot(&client, &project, &namespace)
            .await
            .expect("force refresh after ambiguous restore-pack create");
        unsafe {
            std::env::remove_var("AMAI_TEST_FORCE_RESTORE_PACK_CREATE_FAILURE");
        }
        let refreshed = refreshed.expect("refreshed restore bundle");

        let snapshot_row = client
            .query_one(
                r#"
                SELECT snapshot_id
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_restore'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                ORDER BY captured_at_epoch_ms DESC NULLS LAST, last_seen_at DESC, snapshot_id DESC
                LIMIT 1
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("restore snapshot row");
        let snapshot_id: Uuid = snapshot_row.get(0);

        let restore_pack_row = client
            .query_one(
                r#"
                SELECT payload, source_snapshot_id
                FROM ami.restore_packs
                WHERE project_id = $1
                  AND namespace_id = $2
                ORDER BY created_at DESC, restore_pack_id DESC
                LIMIT 1
                "#,
                &[&project.project_id, &namespace.namespace_id],
            )
            .await
            .expect("restore pack row");
        let payload: Value = restore_pack_row.get(0);
        let source_snapshot_id: Option<Uuid> = restore_pack_row.get(1);
        assert_eq!(
            payload["current_goal"],
            refreshed["workspace_restore_pack"]["current_goal"]
        );
        assert_eq!(source_snapshot_id, Some(snapshot_id));
    }

    #[tokio::test]
    async fn record_client_budget_target_event_reports_degraded_refresh_after_primary_write() {
        let (_cfg, client, project, namespace, _repo_root) =
            setup_working_state_test_scope("client_budget_target_degraded_refresh").await;

        unsafe {
            std::env::set_var(
                "AMAI_TEST_FORCE_RESTORE_PACK_CREATE_FAILURE",
                "before_write",
            );
        }
        let write_status =
            super::record_client_budget_target_event(&client, &project, &namespace, 80)
                .await
                .expect("record client budget target event");
        unsafe {
            std::env::remove_var("AMAI_TEST_FORCE_RESTORE_PACK_CREATE_FAILURE");
        }

        assert!(write_status.is_degraded());
        assert!(write_status.primary_write_persisted);
        assert_eq!(write_status.restore_refresh_status, "degraded");
        assert!(
            write_status.warning.as_deref().is_some_and(
                |value| value.contains("client_budget_target.refresh_restore_snapshot")
            )
        );

        let row = client
            .query_one(
                r#"
                SELECT payload
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'client_budget_target_update'
                ORDER BY captured_at_epoch_ms DESC NULLS LAST, last_seen_at DESC, snapshot_id DESC
                LIMIT 1
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("client budget target event row");
        let payload: Value = row.get(0);
        assert_eq!(
            payload["working_state_event"]["client_budget_target_percent"],
            json!(80)
        );
    }

    #[tokio::test]
    async fn record_context_pack_event_reports_degraded_refresh_after_primary_write() {
        let (_cfg, client, project, namespace, repo_root) =
            setup_working_state_test_scope("context_pack_degraded_refresh").await;
        let payload = json!({
            "project": {
                "code": project.code,
                "display_name": project.display_name,
                "repo_root": repo_root,
            },
            "namespace": {
                "code": namespace.code,
                "display_name": namespace.display_name,
            },
            "query": "restore pack degraded context pack proof",
            "context_pack_id": "ctx-pack-proof",
            "effective_retrieval_mode": "lexical",
            "retrieval_runtime": {
                "total_ms": 12,
                "cache_hit": false
            },
            "retrieval": {
                "exact_documents": [],
                "symbol_hits": [],
                "lexical_chunks": [],
                "semantic_chunks": [],
                "memory_cards": []
            }
        });

        unsafe {
            std::env::set_var(
                "AMAI_TEST_FORCE_RESTORE_PACK_CREATE_FAILURE",
                "before_write",
            );
        }
        let write_status =
            super::record_context_pack_event(&client, &payload, "verify_context_pack")
                .await
                .expect("record context pack event");
        unsafe {
            std::env::remove_var("AMAI_TEST_FORCE_RESTORE_PACK_CREATE_FAILURE");
        }

        assert!(write_status.is_degraded());
        assert!(
            write_status
                .warning
                .as_deref()
                .is_some_and(|value| value.contains("context_pack.refresh_restore_snapshot"))
        );

        let row = client
            .query_one(
                r#"
                SELECT payload
                FROM ami.observability_snapshots
                WHERE snapshot_kind = 'working_state_event'
                  AND scope_project_code = $1
                  AND scope_namespace_code = $2
                  AND payload->'working_state_event'->>'event_kind' = 'retrieval_context_pack'
                ORDER BY captured_at_epoch_ms DESC NULLS LAST, last_seen_at DESC, snapshot_id DESC
                LIMIT 1
                "#,
                &[&project.code, &namespace.code],
            )
            .await
            .expect("context pack event row");
        let persisted_payload: Value = row.get(0);
        assert_eq!(
            persisted_payload["working_state_event"]["source_kind"],
            json!("context_pack")
        );
    }

    #[tokio::test]
    async fn record_handoff_event_surfaces_compact_restore_execution_card() {
        load_working_state_test_env();

        unsafe {
            std::env::set_var("AMAI_RESTORE_EXECUTION_CARD_RUNTIME", "codex");
            std::env::set_var("AMAI_RESTORE_EXECUTION_CARD_MODEL", "gpt-5");
            std::env::set_var("AMAI_RESTORE_EXECUTION_CARD_TOOL", "exec_command");
        }

        let cfg = AppConfig::from_env().expect("config");
        let mut client = postgres::connect_admin(&cfg).await.expect("postgres");
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("unix epoch")
            .as_nanos();
        let workspace_code = format!("restore_card_ws_{suffix}");
        let project_code = format!("restore_card_proj_{suffix}");
        let repo_root = format!("/tmp/{project_code}");
        std::fs::create_dir_all(&repo_root).expect("repo root");
        let handoff_path = format!("{repo_root}/HANDOFF.md");
        std::fs::write(&handoff_path, "restore execution card test handoff").expect("handoff file");

        postgres::ensure_workspace(&client, &workspace_code, "Restore Card Workspace", "active")
            .await
            .expect("workspace");
        let project = postgres::upsert_project(
            &client,
            &project_code,
            "Restore Card Project",
            &repo_root,
            Some("main"),
            &workspace_code,
            "project_shared",
            "local_strict",
        )
        .await
        .expect("project");
        let namespace = postgres::get_namespace_by_code(&client, project.project_id, "default")
            .await
            .expect("default namespace");

        let skill = postgres::create_skill_card_candidate(
            &client,
            &project.code,
            &namespace.code,
            &format!("restore_execution_skill_{suffix}"),
            1,
            "Restore Continuity Card",
            "Restore continuity for current step",
            &["restore continuity".to_string()],
            &["continuity fresh".to_string()],
            &[
                "inspect startup gate".to_string(),
                "confirm required return task".to_string(),
            ],
            &["required return cleared".to_string()],
            &["continuity stale".to_string()],
            Some("safe resume"),
            "project_private",
            "project",
            &["codex".to_string()],
            &["gpt-5".to_string()],
            &["exec_command".to_string()],
            &["continuity".to_string(), "restore".to_string()],
            &[format!("event:restore-card:{suffix}")],
            &[format!("artifact://restore-card/{suffix}")],
            &json!({
                "skill_change_summary": {
                    "changed_by": "test",
                    "change_reason": "seed restore execution card"
                }
            }),
            None,
            Some("extract"),
        )
        .await
        .expect("skill");

        let message_refs = json!([format!("thread:restore-card:{suffix}")]);
        postgres::create_skill_evidence_bundle(
            &client,
            skill.skill_card_id,
            None,
            None,
            "trace",
            Some("restore card evidence"),
            &[format!("event:restore-card:evidence:{suffix}")],
            &[format!("artifact://restore-card/evidence/{suffix}")],
            Some("manual_proof"),
            Some(&message_refs),
            Some(&json!({"kind":"bundle","context":"continuity"})),
            Some("extract"),
            Some("skill-evidence-bundle-envelope-v1"),
        )
        .await
        .expect("evidence");
        postgres::record_skill_trigger_match(
            &client,
            skill.skill_card_id,
            None,
            None,
            "project_task",
            "restore continuity",
            true,
            Some("trigger matched"),
            Some("manual_trigger"),
            Some(&json!([format!("event:restore-card:trigger:{suffix}")])),
            Some(&json!([format!(
                "artifact://restore-card/trigger/{suffix}"
            )])),
            Some(&message_refs),
            Some(&json!({"kind":"trigger","context":"continuity"})),
            Some("extract"),
            Some("skill-trigger-match-envelope-v1"),
        )
        .await
        .expect("trigger");
        postgres::record_skill_trial_run(
            &client,
            skill.skill_card_id,
            None,
            None,
            "shadow",
            Some("restore card shadow"),
            Some("codex"),
            Some("gpt-5"),
            Some("exec_command"),
            true,
            false,
            "success",
            Some("shadow success"),
            Some("manual_shadow"),
            Some(&json!([format!("event:restore-card:shadow:{suffix}")])),
            Some(&json!([format!("artifact://restore-card/shadow/{suffix}")])),
            Some(&message_refs),
            Some(&json!({"kind":"shadow","context":"continuity"})),
            Some("extract"),
            Some("skill-trial-run-envelope-v1"),
        )
        .await
        .expect("shadow run");
        postgres::record_skill_eval(
            &client,
            skill.skill_card_id,
            None,
            None,
            "promote_shadow",
            "manual_eval",
            true,
            true,
            true,
            0.0,
            Some("promote to shadow"),
            Some("manual_eval"),
            Some(&json!([format!("event:restore-card:eval-shadow:{suffix}")])),
            Some(&json!([format!(
                "artifact://restore-card/eval-shadow/{suffix}"
            )])),
            Some(&message_refs),
            Some(&json!({"kind":"eval","phase":"shadow"})),
            Some("extract"),
            Some("skill-eval-envelope-v1"),
        )
        .await
        .expect("promote shadow");
        postgres::record_skill_trial_run(
            &client,
            skill.skill_card_id,
            None,
            None,
            "trial",
            Some("restore card trial"),
            Some("codex"),
            Some("gpt-5"),
            Some("exec_command"),
            true,
            true,
            "success",
            Some("trial success"),
            Some("manual_trial"),
            Some(&json!([format!("event:restore-card:trial:{suffix}")])),
            Some(&json!([format!("artifact://restore-card/trial/{suffix}")])),
            Some(&message_refs),
            Some(&json!({"kind":"trial","context":"continuity"})),
            Some("extract"),
            Some("skill-trial-run-envelope-v1"),
        )
        .await
        .expect("trial run");
        postgres::record_skill_eval(
            &client,
            skill.skill_card_id,
            None,
            None,
            "promote_trial",
            "manual_eval",
            true,
            true,
            true,
            0.8,
            Some("promote to trial"),
            Some("manual_eval"),
            Some(&json!([format!("event:restore-card:eval:{suffix}")])),
            Some(&json!([format!("artifact://restore-card/eval/{suffix}")])),
            Some(&message_refs),
            Some(&json!({"kind":"eval","phase":"trial"})),
            Some("extract"),
            Some("skill-eval-envelope-v1"),
        )
        .await
        .expect("promote trial");

        record_handoff_event(
            &mut client,
            &project,
            &namespace,
            "Restore continuity for current step",
            "Restore continuity safely via compact execution card.",
            "Reviewed restore path and need compact execution card.",
            false,
            &[],
            &[],
            &handoff_path,
        )
        .await
        .expect("record handoff");

        let row = client
            .query_one(
                r#"
                SELECT payload
                FROM ami.restore_packs
                WHERE project_id = $1
                  AND namespace_id = $2
                ORDER BY created_at DESC, restore_pack_id DESC
                LIMIT 1
                "#,
                &[&project.project_id, &namespace.namespace_id],
            )
            .await
            .expect("restore pack row");
        let payload: Value = row.get(0);
        assert_eq!(
            payload["relevant_procedures"][0]["card"]["skill_title"],
            json!("Restore Continuity Card")
        );
        assert_eq!(
            payload["relevant_procedures"][0]["card"]["skill_execution_steps"][0],
            json!("inspect startup gate")
        );
        assert_eq!(
            payload["relevant_procedures"][0]["binding"]["model"],
            json!("gpt-5")
        );
        assert_eq!(
            payload["relevant_procedures"][0]["binding"]["runtime"],
            json!("codex")
        );
        assert_eq!(
            payload["relevant_procedures"][0]["binding"]["tool"],
            json!("exec_command")
        );
        assert_eq!(
            payload["relevant_procedures"][0]["card"]["skill_trust_state"],
            json!("trial")
        );
        assert!(
            payload["relevant_procedures"][0]["summary"]
                .as_str()
                .is_some_and(|value| value.contains("Restore Continuity Card"))
        );
    }

    #[test]
    fn build_workspace_restore_pack_surfaces_full_acceptance_buckets() {
        let restore = json!({
            "project": {
                "code": "amai",
                "visibility_scope": "project_shared"
            },
            "namespace": {
                "code": "continuity",
                "retrieval_mode": "local_strict"
            },
            "agent_scope": "amai::continuity::default",
            "thread_id": "thread-acceptance",
            "visible_projects": ["amai"],
            "latest_decision_trace": {
                "scope": {
                    "project_code": "amai",
                    "namespace_code": "continuity",
                    "effective_retrieval_mode": "local_strict",
                    "visible_projects_total": 1
                }
            },
            "state_lineage": {
                "authoritative_source_kind": "continuity_handoff",
                "authoritative_local_path": "/tmp/acceptance/HANDOFF.md"
            },
            "project_task_tree": {
                "nodes": [
                    {
                        "task_id": "task::active",
                        "task_role": "active",
                        "task_state": "active",
                        "resume_state": "active",
                        "headline": "Workspace restore acceptance line",
                        "next_step": "Verify the full restore pack."
                    },
                    {
                        "task_id": "task::waiting",
                        "task_role": "active",
                        "task_state": "waiting_external",
                        "resume_state": "waiting_external",
                        "headline": "Waiting on evaluator approval",
                        "next_step": "Resume after approval arrives."
                    },
                    {
                        "task_id": "task::review",
                        "task_role": "active",
                        "task_state": "in_review",
                        "resume_state": "in_review",
                        "headline": "Review restore wording",
                        "next_step": "Approve prompt summary wording."
                    }
                ]
            },
            "project_task_ledger": {
                "entries": [
                    {
                        "task_id": "task::active",
                        "task_role": "active",
                        "task_state": "active",
                        "resume_state": "active",
                        "headline": "Workspace restore acceptance line",
                        "next_step": "Verify the full restore pack.",
                        "recorded_at_epoch_ms": 100
                    },
                    {
                        "task_id": "task::waiting",
                        "task_role": "active",
                        "task_state": "waiting_external",
                        "resume_state": "waiting_external",
                        "headline": "Waiting on evaluator approval",
                        "next_step": "Resume after approval arrives.",
                        "recorded_at_epoch_ms": 90
                    },
                    {
                        "task_id": "task::closed",
                        "task_role": "historical_handoff",
                        "task_state": "resolved",
                        "resume_state": "historical_only",
                        "headline": "Closed restore rehearsal",
                        "next_step": "None",
                        "recorded_at_epoch_ms": 80,
                        "source_kind": "continuity_handoff"
                    }
                ]
            },
            "pending_return_queue": [
                {
                    "task_id": "task::paused",
                    "headline": "Paused compare branch",
                    "next_step": "Return after acceptance proof.",
                    "queued_reason": "interrupted_by_new_handoff",
                    "resume_state": "pending_return",
                    "queued_at_epoch_ms": 95
                }
            ],
            "source_summary": "Workspace restore pack now combines task truth and restore truth.",
            "current_hypothesis": "One pack should surface the current working picture.",
            "materialized_notes": [
                "Acceptance note one",
                "Acceptance note two"
            ],
            "recent_actions": [
                {
                    "headline": "Recorded live handoff",
                    "summary": "Captured latest execution line.",
                    "event_kind": "continuity_handoff",
                    "execution_state": "succeeded",
                    "recorded_at_epoch_ms": 110,
                    "authoritative": true,
                    "local_path": "/tmp/acceptance/action-1.md"
                },
                {
                    "headline": "Ran restore check",
                    "summary": "Verified startup and restore surfaces.",
                    "event_kind": "restore_check",
                    "execution_state": "succeeded",
                    "recorded_at_epoch_ms": 111,
                    "authoritative": false
                }
            ],
            "recent_decision_traces": [
                {
                    "decision": "keep_compact_execution_card",
                    "recorded_at_epoch_ms": 112
                }
            ],
            "execctl_resume_contract": {
                "resume_state": "return_required"
            },
            "execctl_resume_contract_summary": "return_required(1): Paused compare branch",
            "required_return_task": {
                "headline": "Paused compare branch",
                "next_step": "Return after acceptance proof."
            },
            "startup_next_action": {
                "action_kind": "resume_required_return_task",
                "blocking": true
            },
            "startup_next_action_summary": "resume_required_return_task: Paused compare branch",
            "client_budget_guard": {
                "status": "critical",
                "status_label": "compact_now",
                "reply_execution_gate": {
                    "action_kind": "compact_current_thread_for_client_budget"
                }
            },
            "skill_execution_card_summary": "Restore Continuity Card [trial] -> inspect startup gate",
            "skill_execution_card": {
                "skill_title": "Restore Continuity Card",
                "skill_trust_state": "trial",
                "skill_execution_steps": [
                    "inspect startup gate",
                    "confirm startup next action"
                ],
                "skill_runtime_constraints": ["codex"],
                "skill_model_constraints": ["gpt-5"],
                "skill_tool_constraints": ["exec_command"],
                "skill_context_constraints": ["continuity", "restore"]
            },
            "skill_execution_card_binding": {
                "runtime": "codex",
                "model": "gpt-5",
                "tool": "exec_command"
            },
            "active_files": [
                "/tmp/acceptance/current.rs"
            ],
            "open_questions": [
                "Should startup pack show more than one paused branch?"
            ],
            "rejected_hypotheses": [
                "Do not emit raw procedural archive."
            ],
            "excluded_reasons_summary": "memory_cards — no extra factual summary was relevant."
        });

        let pack = super::build_workspace_restore_pack(&restore);

        assert_eq!(
            pack["active_commitments"][0]["headline"],
            json!("Workspace restore acceptance line")
        );
        assert_eq!(
            pack["blocked_waiting_items"].as_array().map(|v| v.len()),
            Some(2)
        );
        assert_eq!(
            pack["blocked_waiting_items"][0]["headline"],
            json!("Waiting on evaluator approval")
        );
        assert_eq!(
            pack["paused_branches"][0]["headline"],
            json!("Paused compare branch")
        );
        assert_eq!(
            pack["recently_closed"][0]["headline"],
            json!("Closed restore rehearsal")
        );
        assert_eq!(
            pack["relevant_semantic_facts"].as_array().map(|v| v.len()),
            Some(4)
        );
        assert_eq!(
            pack["recent_episodic_traces"].as_array().map(|v| v.len()),
            Some(3)
        );
        assert_eq!(
            pack["active_constraints"].as_array().map(|v| v.len()),
            Some(4)
        );
        assert_eq!(
            pack["active_constraints"][3]["constraint_kind"],
            json!("procedural_binding")
        );
        assert_eq!(
            pack["permission_summary"]["namespace_retrieval_mode"],
            json!("local_strict")
        );
        assert_eq!(
            pack["important_artifacts"].as_array().map(|v| v.len()),
            Some(3)
        );
        assert_eq!(
            pack["unresolved_conflicts"].as_array().map(|v| v.len()),
            Some(3)
        );
        assert_eq!(
            pack["relevant_procedures"][0]["procedure_kind"],
            json!("compact_execution_card")
        );
        assert_eq!(
            pack["relevant_procedures"][0]["raw_procedural_archive_included"],
            json!(false)
        );
        assert_eq!(
            pack["relevant_procedures"][0]["binding"]["tool"],
            json!("exec_command")
        );
        assert_eq!(
            pack["procedural_restore_policy"]["materialized_surface"],
            json!("compact_execution_card")
        );
        assert_eq!(
            pack["procedural_restore_policy"]["raw_procedural_archive_forbidden"],
            json!(true)
        );
        assert_eq!(
            pack["summary"],
            json!(
                "active(1); blocked(2); paused(1); facts(4); constraints(4); artifacts(3); procedures(1); editor(1)"
            )
        );
    }

    #[test]
    fn build_workspace_restore_pack_handles_malformed_surface_fail_closed() {
        let restore = json!({
            "project": "broken-project",
            "namespace": 7,
            "visible_projects": "amai",
            "latest_decision_trace": {"scope": "broken"},
            "state_lineage": {"authoritative_source_kind": 9},
            "project_task_tree": {"nodes": "broken"},
            "project_task_ledger": {"entries": "broken"},
            "pending_return_queue": "broken",
            "recent_actions": "broken",
            "recent_decision_traces": "broken",
            "execctl_resume_contract": "broken",
            "startup_next_action": "broken",
            "client_budget_guard": "broken",
            "skill_execution_card": "broken",
            "skill_execution_card_summary": "raw note must not be treated as a card",
            "active_files": "broken",
            "open_questions": "broken",
            "rejected_hypotheses": "broken",
            "excluded_reasons_summary": "",
            "materialized_notes": "broken"
        });

        let pack = super::build_workspace_restore_pack(&restore);

        assert_eq!(pack["active_commitments"], json!([]));
        assert_eq!(pack["blocked_waiting_items"], json!([]));
        assert_eq!(pack["paused_branches"], json!([]));
        assert_eq!(pack["recent_episodic_traces"], json!([]));
        assert_eq!(pack["active_constraints"], json!([]));
        assert_eq!(pack["relevant_procedures"], json!([]));
        assert_eq!(
            pack["procedural_restore_policy"]["materialized_surface"],
            json!("none")
        );
        assert_eq!(
            pack["procedural_restore_policy"]["raw_procedural_archive_forbidden"],
            json!(true)
        );
        assert_eq!(
            pack["permission_summary"]["visible_projects_count"],
            json!(0)
        );
        assert!(pack["summary"].is_null());
    }

    #[test]
    fn build_workspace_restore_pack_does_not_surface_raw_procedural_note_without_card() {
        let restore = json!({
            "project": {"code": "amai", "visibility_scope": "project_shared"},
            "namespace": {"code": "continuity", "retrieval_mode": "local_strict"},
            "visible_projects": ["amai"],
            "latest_decision_trace": {"scope": {"project_code": "amai"}},
            "state_lineage": {"authoritative_source_kind": "continuity_handoff"},
            "skill_execution_card_summary": "Long procedural note masquerading as summary",
            "skill_execution_card": Value::Null
        });

        let pack = super::build_workspace_restore_pack(&restore);

        assert_eq!(pack["relevant_procedures"], json!([]));
        assert_eq!(
            pack["procedural_restore_policy"]["materialized_surface"],
            json!("none")
        );
    }

    #[test]
    fn persisted_restore_snapshot_payload_compacts_project_task_ledger_and_strips_runtime_derived_fields()
     {
        let mut entries = vec![
            json!({
                "task_role": "active",
                "headline": "Current active line"
            }),
            json!({
                "task_role": "pending_return",
                "headline": "Pending line"
            }),
        ];
        for idx in 0..7 {
            entries.push(json!({
                "task_role": "historical_handoff",
                "headline": format!("Historical line {idx}")
            }));
        }
        let bundle = json!({
            "working_state_restore": {
                "state_lineage": {
                    "authoritative_event_id": "event-restore-1"
                },
                "project_task_ledger": {
                    "ledger_version": "project-task-ledger-v2",
                    "open_tasks_count": 2,
                    "historical_handoffs_count": 7,
                    "entries": entries
                },
                "workspace_restore_pack": {
                    "pack_version": WORKSPACE_RESTORE_PACK_VERSION
                },
                "workspace_restore_pack_summary": "runtime-only pack",
                "skill_execution_card": {
                    "card_version": "restore-execution-card-v1"
                },
                "skill_execution_card_summary": "runtime-only card",
                "skill_execution_card_binding": {
                    "tool": "exec_command"
                }
            }
        });

        let payload = super::persisted_restore_snapshot_payload(&bundle);
        let restore = &payload["working_state_restore"];
        let entries = restore["project_task_ledger"]["entries"]
            .as_array()
            .expect("compacted ledger entries");

        assert_eq!(
            restore["project_task_ledger"]["historical_handoffs_count"],
            json!(7)
        );
        assert_eq!(
            restore["project_task_ledger"]["full_shape_preserved_in_working_state_restore"],
            json!(false)
        );
        assert_eq!(entries.len(), 7);
        assert_eq!(entries[0]["task_role"], json!("active"));
        assert_eq!(entries[1]["task_role"], json!("pending_return"));
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry["task_role"] == json!("historical_handoff"))
                .count(),
            MAX_PERSISTED_PROJECT_TASK_LEDGER_HISTORICAL_ENTRIES
        );
        assert!(restore.get("workspace_restore_pack").is_none());
        assert!(restore.get("workspace_restore_pack_summary").is_none());
        assert!(restore.get("skill_execution_card").is_none());
        assert!(restore.get("skill_execution_card_summary").is_none());
        assert!(restore.get("skill_execution_card_binding").is_none());
        assert_eq!(
            payload["_observability"]["source_event_id"],
            json!("event-restore-1")
        );
        assert_eq!(
            payload["_observability"]["source_kind"],
            json!("working_state_restore_runtime")
        );
    }

    #[test]
    fn persisted_restore_snapshot_payload_skips_observability_source_event_without_authoritative_id()
     {
        let bundle = json!({
            "working_state_restore": {
                "state_lineage": {},
                "project_task_ledger": {
                    "ledger_version": "project-task-ledger-v2",
                    "open_tasks_count": 0,
                    "historical_handoffs_count": 0,
                    "entries": []
                }
            }
        });

        let payload = super::persisted_restore_snapshot_payload(&bundle);
        assert!(payload.get("_observability").is_none());
    }

    #[test]
    fn agent_scope_env_keys_include_trusted_mcp_principal_fallback() {
        assert_eq!(
            super::ENV_AGENT_SCOPE_KEYS.last(),
            Some(&"AMAI_AGENT_CODE"),
            "MCP continuity must not collapse all client principals into the shared default scope"
        );
    }
}

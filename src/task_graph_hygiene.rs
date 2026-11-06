//! Гигиена графа задач: «исторические» узлы (task_role='historical') рождаются из каждого
//! session-end handoff и раньше никогда не закрывались — в боевой БД они составляли 97% графа
//! (тысячи вечных `active` корней). Старые исторические узлы без возвратов и потомков переводятся
//! в done/archived штатным событием `archived` (append-only след остаётся, узел не удаляется).

use anyhow::Result;
use serde::Serialize;
use serde_json::json;
use tokio_postgres::Client;
use uuid::Uuid;

use crate::postgres::{TaskEventInsert, create_task_event};

/// Возраст (по updated_at), после которого неактивный исторический узел архивируется.
pub const HISTORICAL_NODE_ARCHIVE_AFTER_DAYS: f64 = 14.0;

#[derive(Debug, Clone, Default, Serialize)]
pub struct TaskGraphHygieneReport {
    pub candidates: u64,
    pub archived: u64,
    pub failed: u64,
}

pub async fn archive_stale_historical_nodes(
    client: &Client,
    max_nodes: i64,
    apply: bool,
) -> Result<TaskGraphHygieneReport> {
    let rows = client
        .query(
            r#"
            SELECT tn.task_node_id, p.code, n.code, tn.execution_state, tn.lifecycle_state
            FROM ami.task_nodes tn
            JOIN ami.projects p ON p.project_id = tn.project_id
            JOIN ami.namespaces n ON n.namespace_id = tn.namespace_id
            WHERE tn.task_role = 'historical'
              AND tn.execution_state IN ('active', 'blocked')
              AND tn.lifecycle_state = 'hot'
              AND tn.pending_return_count = 0
              AND tn.child_count = 0
              AND tn.updated_at < now() - ($2::float8 * interval '1 day')
            ORDER BY tn.updated_at
            LIMIT $1
            "#,
            &[&max_nodes, &HISTORICAL_NODE_ARCHIVE_AFTER_DAYS],
        )
        .await?;
    let mut report = TaskGraphHygieneReport {
        candidates: rows.len() as u64,
        ..Default::default()
    };
    if !apply {
        return Ok(report);
    }
    for row in rows {
        let task_node_id: Uuid = row.get(0);
        let project_code: String = row.get(1);
        let namespace_code: String = row.get(2);
        let prior_execution_state: String = row.get(3);
        let prior_lifecycle_state: String = row.get(4);
        let source_event_id = format!("task_graph_hygiene:{task_node_id}");
        let payload = json!({
            "reason": "stale historical node archived (no pending returns, no children)",
            "archive_after_days": HISTORICAL_NODE_ARCHIVE_AFTER_DAYS,
        });
        let record = TaskEventInsert {
            task_node_id,
            source_snapshot_id: None,
            source_event_id: Some(&source_event_id),
            event_kind: "archived",
            prior_execution_state: Some(&prior_execution_state),
            next_execution_state: Some("done"),
            prior_lifecycle_state: Some(&prior_lifecycle_state),
            next_lifecycle_state: Some("archived"),
            source_kind: Some("task_graph_hygiene"),
            artifact_refs: None,
            message_refs: None,
            evidence_span: None,
            derivation_kind: None,
            schema_version: None,
            event_payload: &payload,
            recorded_at_epoch_ms: None,
        };
        match create_task_event(client, &project_code, &namespace_code, &record).await {
            Ok(_) => report.archived += 1,
            Err(error) => {
                report.failed += 1;
                eprintln!("task graph hygiene: node {task_node_id} skipped: {error:#}");
            }
        }
    }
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

    /// Пишет в БД → только против amai_test (scripts/test_isolated.sh task_graph_hygiene).
    #[tokio::test]
    async fn archives_only_stale_historical_nodes_without_obligations() {
        let Ok(cfg) = AppConfig::from_env() else {
            return;
        };
        if !cfg.postgres_dsn.ends_with("/amai_test") {
            eprintln!("task_graph_hygiene test skipped: DSN is not amai_test");
            return;
        }
        let client = connect_admin(&cfg).await.unwrap();
        bootstrap_schema(&client, &cfg).await.unwrap();
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let ws = format!("hyg_ws_{suffix}");
        let code = format!("hyg_proj_{suffix}");
        let root = format!("/tmp/{code}");
        std::fs::create_dir_all(&root).unwrap();
        ensure_workspace(&client, &ws, "Hygiene test", "active")
            .await
            .unwrap();
        upsert_project(
            &client,
            &code,
            "Hygiene test",
            &root,
            Some("main"),
            &ws,
            "project_shared",
            "local_strict",
        )
        .await
        .unwrap();
        let project = get_project_by_code(&client, &code).await.unwrap();
        let ns = ensure_namespace(
            &client,
            project.project_id,
            "continuity",
            None,
            "local_strict",
        )
        .await
        .unwrap();

        async fn node(
            client: &Client,
            project_id: Uuid,
            namespace_id: Uuid,
            headline: &str,
            role: &str,
            pending_returns: i32,
            age_days: i64,
        ) -> Uuid {
            client
                .query_one(
                    r#"
                    INSERT INTO ami.task_nodes
                        (workspace_id, project_id, namespace_id, headline, task_role,
                         execution_state, lifecycle_state, pending_return_count, updated_at)
                    SELECT p.workspace_id, p.project_id, $2, $3, $4, 'active', 'hot', $5,
                           now() - ($6::bigint * interval '1 day')
                    FROM ami.projects p WHERE p.project_id = $1
                    RETURNING task_node_id
                    "#,
                    &[
                        &project_id,
                        &namespace_id,
                        &headline,
                        &role,
                        &pending_returns,
                        &age_days,
                    ],
                )
                .await
                .unwrap()
                .get(0)
        }
        let (p, n) = (project.project_id, ns.namespace_id);
        let stale = node(&client, p, n, "Session old end", "historical", 0, 20).await;
        let with_return = node(
            &client,
            p,
            n,
            "Session old with return",
            "historical",
            1,
            20,
        )
        .await;
        let recent = node(&client, p, n, "Session recent", "historical", 0, 2).await;
        let workline = node(&client, p, n, "Real workline", "workline", 0, 20).await;

        // dry-run ничего не меняет
        let dry = archive_stale_historical_nodes(&client, 10_000, false)
            .await
            .unwrap();
        assert!(dry.candidates >= 1);
        assert_eq!(dry.archived, 0);

        let applied = archive_stale_historical_nodes(&client, 10_000, true)
            .await
            .unwrap();
        assert!(applied.archived >= 1);
        assert_eq!(applied.failed, 0);

        let state = |id: Uuid| {
            let client = &client;
            async move {
                let row = client
                    .query_one(
                        "SELECT execution_state, lifecycle_state FROM ami.task_nodes WHERE task_node_id = $1",
                        &[&id],
                    )
                    .await
                    .unwrap();
                (row.get::<_, String>(0), row.get::<_, String>(1))
            }
        };
        assert_eq!(
            state(stale).await,
            ("done".to_string(), "archived".to_string())
        );
        assert_eq!(
            state(with_return).await,
            ("active".to_string(), "hot".to_string())
        );
        assert_eq!(
            state(recent).await,
            ("active".to_string(), "hot".to_string())
        );
        assert_eq!(
            state(workline).await,
            ("active".to_string(), "hot".to_string())
        );
        let events: i64 = client
            .query_one(
                "SELECT count(*) FROM ami.task_events WHERE task_node_id = $1 AND event_kind = 'archived' AND source_kind = 'task_graph_hygiene'",
                &[&stale],
            )
            .await
            .unwrap()
            .get(0);
        assert_eq!(events, 1);

        // идемпотентность
        let again = archive_stale_historical_nodes(&client, 10_000, true)
            .await
            .unwrap();
        assert_eq!(again.archived, 0);
    }
}

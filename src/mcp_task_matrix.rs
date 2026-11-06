use crate::benchmark_measured_approval;
use crate::benchmark_promotion;
use crate::benchmark_statistics;
use crate::bootstrap;
use crate::cli::VerifyMcpMatrixArgs;
use crate::config::AppConfig;
use crate::eval_verdict::{self, EvalPattern, EvalSignals};
use crate::mcp;
use crate::postgres;
use crate::retrieval_science;
use anyhow::{Context, Result, anyhow};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::process::Command as ProcessCommand;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
struct MatrixRegistry {
    source: MatrixSource,
    matrices: BTreeMap<String, MatrixEntry>,
    tasks: BTreeMap<String, MatrixTask>,
}

#[derive(Debug, Deserialize)]
struct MatrixSource {
    display_name: String,
    summary: String,
    reference_urls: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct MatrixEntry {
    display_name: String,
    summary: String,
    min_success_rate: f64,
    max_failures: usize,
    max_p95_ms: Option<f64>,
    task_codes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct MatrixTask {
    order: u32,
    class: MatrixTaskClass,
    display_name: String,
    kind: MatrixTaskKind,
    eval_pattern: EvalPattern,
    project: Option<String>,
    related_project: Option<String>,
    namespace: Option<String>,
    query: Option<String>,
    retrieval_mode: Option<String>,
    budget_profile: Option<String>,
    agent_scope: Option<String>,
    seed_agent_scope: Option<String>,
    expected_error_contains: Option<String>,
    #[serde(default)]
    bootstrap_lines: Vec<String>,
    seed_headline: Option<String>,
    seed_next_step: Option<String>,
    #[serde(default)]
    seed_details_lines: Vec<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum MatrixTaskClass {
    HappyPath,
    Hostile,
    Isolation,
}

impl MatrixTaskClass {
    fn as_str(self) -> &'static str {
        match self {
            MatrixTaskClass::HappyPath => "happy_path",
            MatrixTaskClass::Hostile => "hostile",
            MatrixTaskClass::Isolation => "isolation",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum MatrixTaskKind {
    ToolCatalog,
    ProjectListing,
    NamespaceListing,
    ContextLocalStrictIsolation,
    ContextRelatedScopeRouting,
    ObserveSnapshotGreen,
    TokenReportLive,
    WarmCache,
    UnknownToolFailClosed,
    UnknownProjectFailClosed,
    UnknownNamespaceFailClosed,
    ContinuityRestoreSuccess,
    ContinuityRestoreFailClosed,
}

pub async fn run_matrix(cfg: &AppConfig, args: &VerifyMcpMatrixArgs) -> Result<()> {
    bootstrap::bootstrap_stack(cfg).await?;
    let registry = load_registry()?;
    let matrix = registry
        .matrices
        .get(&args.matrix)
        .ok_or_else(|| anyhow!("unknown MCP task matrix: {}", args.matrix))?;

    let mut ordered_tasks = matrix
        .task_codes
        .iter()
        .map(|code| {
            registry
                .tasks
                .get(code)
                .cloned()
                .map(|task| (code.clone(), task))
                .ok_or_else(|| anyhow!("task {code} missing in MCP task matrix registry"))
        })
        .collect::<Result<Vec<_>>>()?;
    ordered_tasks.sort_by_key(|(code, task)| (task.order, code.clone()));

    let mut session = mcp::spawn_proof_session(cfg).await?;
    let run_result = run_matrix_inner(
        cfg,
        args,
        &registry.source,
        matrix,
        &ordered_tasks,
        &mut session,
    )
    .await;
    let shutdown_result = session.shutdown().await;

    run_result?;
    shutdown_result?;
    Ok(())
}

async fn run_matrix_inner(
    cfg: &AppConfig,
    args: &VerifyMcpMatrixArgs,
    source: &MatrixSource,
    matrix: &MatrixEntry,
    ordered_tasks: &[(String, MatrixTask)],
    session: &mut mcp::McpProofSession,
) -> Result<()> {
    let db = postgres::connect_admin(cfg).await?;
    let matrix_run_id = Uuid::new_v4();
    let captured_at_epoch_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock before unix epoch")?
        .as_millis() as u64;
    let mut task_results = Vec::with_capacity(ordered_tasks.len());

    for (task_code, task) in ordered_tasks {
        task_results.push(run_task(args, task_code, task, session).await?);
    }

    let latencies = task_results
        .iter()
        .map(|task| task.latency_ms)
        .collect::<Vec<_>>();
    let tasks_total = task_results.len();
    let tasks_passed = task_results.iter().filter(|task| task.success).count();
    let tasks_failed = tasks_total.saturating_sub(tasks_passed);
    let success_rate = if tasks_total == 0 {
        0.0
    } else {
        tasks_passed as f64 / tasks_total as f64
    };
    let p50_ms = percentile_f64(&latencies, 50);
    let p95_ms = percentile_f64(&latencies, 95);
    let max_ms = latencies
        .iter()
        .copied()
        .max_by(f64::total_cmp)
        .unwrap_or_default();
    let mean_ms = mean_f64(&latencies);

    let baseline_snapshot = postgres::list_observability_snapshots_by_kind_for_scope(
        &db,
        "mcp_task_matrix",
        "mcp_task_matrix",
        "amai",
        &args.matrix,
        Some(1),
    )
    .await?
    .into_iter()
    .next();

    let mut class_breakdown = BTreeMap::<String, Value>::new();
    for class in [
        MatrixTaskClass::HappyPath,
        MatrixTaskClass::Hostile,
        MatrixTaskClass::Isolation,
    ] {
        let class_tasks = task_results
            .iter()
            .filter(|task| task.class == class)
            .collect::<Vec<_>>();
        if class_tasks.is_empty() {
            continue;
        }
        let class_total = class_tasks.len();
        let class_passed = class_tasks.iter().filter(|task| task.success).count();
        class_breakdown.insert(
            class.as_str().to_string(),
            json!({
                "tasks_total": class_total,
                "tasks_passed": class_passed,
                "tasks_failed": class_total.saturating_sub(class_passed),
                "success_rate": if class_total == 0 { 0.0 } else { class_passed as f64 / class_total as f64 },
            }),
        );
    }

    let required_success_rate = args.min_success_rate.unwrap_or(matrix.min_success_rate);
    let required_max_p95_ms = args.max_p95_ms.or(matrix.max_p95_ms);
    let gate_failures = matrix_gate_failures(
        success_rate,
        required_success_rate,
        tasks_failed,
        matrix.max_failures,
        p95_ms,
        required_max_p95_ms,
    );

    let mut payload = json!({
        "_observability": {
            "source_event_id": matrix_run_id,
            "source_kind": "mcp_task_matrix_run",
            "scope_project_code": "amai",
            "scope_namespace_code": args.matrix,
            "captured_at_epoch_ms": captured_at_epoch_ms,
        },
        "mcp_task_matrix": {
            "matrix": args.matrix,
            "display_name": matrix.display_name,
            "summary": matrix.summary,
            "retrieval_science": retrieval_science::suite_metadata("mcp_task_matrix")?,
            "source": {
                "display_name": source.display_name,
                "summary": source.summary,
                "reference_urls": source.reference_urls,
            },
            "tasks_total": tasks_total,
            "tasks_passed": tasks_passed,
            "tasks_failed": tasks_failed,
            "success_rate": success_rate,
            "mean_ms": mean_ms,
            "p50_ms": p50_ms,
            "p95_ms": p95_ms,
            "max_ms": max_ms,
            "gate_failures": gate_failures,
            "class_breakdown": class_breakdown,
            "canonical_eval": eval_verdict::summarize_eval_layer(
                task_results
                    .iter()
                    .map(|task| task.eval_verdict_class.as_str())
            )?,
            "tasks": task_results.iter().map(TaskResult::as_json).collect::<Vec<_>>(),
        }
    });
    let statistics_gate_failures = gate_failures_from_payload(&payload);
    let statistics = benchmark_statistics::statistics_block_from_pair(
        "mcp_task_matrix",
        &payload,
        baseline_snapshot.as_ref().map(|record| &record.payload),
        matrix_run_id,
        &statistics_gate_failures,
    );
    payload["mcp_task_matrix"]["statistics"] = statistics;
    payload["mcp_task_matrix"]["promotion_law"] =
        benchmark_promotion::promotion_law_block("mcp_task_matrix", &payload);
    payload["mcp_task_matrix"]["measured_approval"] =
        benchmark_measured_approval::measured_approval_block("mcp_task_matrix", &payload);

    let _ = postgres::insert_observability_snapshot(&db, "mcp_task_matrix", &payload).await?;
    println!("{}", serde_json::to_string_pretty(&payload)?);
    if !statistics_gate_failures.is_empty() {
        return Err(anyhow!(
            "MCP task matrix failed gates: {}",
            statistics_gate_failures.join("; ")
        ));
    }
    Ok(())
}

fn matrix_gate_failures(
    success_rate: f64,
    required_success_rate: f64,
    tasks_failed: usize,
    max_failures: usize,
    p95_ms: f64,
    required_max_p95_ms: Option<f64>,
) -> Vec<String> {
    let mut gate_failures = Vec::new();
    if success_rate < required_success_rate {
        gate_failures.push(format!(
            "success_rate={success_rate:.3} below required {required_success_rate:.3}"
        ));
    }
    if tasks_failed > max_failures {
        gate_failures.push(format!(
            "tasks_failed={tasks_failed} exceeds allowed {max_failures}"
        ));
    }
    if let Some(limit) = required_max_p95_ms
        && p95_ms > limit
    {
        gate_failures.push(format!("p95_ms={p95_ms:.3} exceeds allowed {limit:.3}"));
    }
    gate_failures
}

fn gate_failures_from_payload(payload: &Value) -> Vec<String> {
    payload["mcp_task_matrix"]["gate_failures"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.as_str().map(ToOwned::to_owned))
        .collect()
}

async fn run_task(
    args: &VerifyMcpMatrixArgs,
    task_code: &str,
    task: &MatrixTask,
    session: &mut mcp::McpProofSession,
) -> Result<TaskResult> {
    let started = Instant::now();
    let details = match task.kind {
        MatrixTaskKind::ToolCatalog => run_tool_catalog_task(session).await?,
        MatrixTaskKind::ProjectListing => run_project_listing_task(args, task, session).await?,
        MatrixTaskKind::NamespaceListing => run_namespace_listing_task(args, task, session).await?,
        MatrixTaskKind::ContextLocalStrictIsolation => {
            run_context_local_strict_isolation_task(args, task, session).await?
        }
        MatrixTaskKind::ContextRelatedScopeRouting => {
            run_context_related_scope_routing_task(args, task, session).await?
        }
        MatrixTaskKind::ObserveSnapshotGreen => run_observe_snapshot_green_task(session).await?,
        MatrixTaskKind::TokenReportLive => run_token_report_live_task(args, task, session).await?,
        MatrixTaskKind::WarmCache => run_warm_cache_task(args, task, session).await?,
        MatrixTaskKind::UnknownToolFailClosed => {
            run_unknown_tool_fail_closed_task(task, session).await?
        }
        MatrixTaskKind::UnknownProjectFailClosed => {
            run_unknown_project_fail_closed_task(args, task, session).await?
        }
        MatrixTaskKind::UnknownNamespaceFailClosed => {
            run_unknown_namespace_fail_closed_task(args, task, session).await?
        }
        MatrixTaskKind::ContinuityRestoreSuccess => run_continuity_restore_task(task, true).await?,
        MatrixTaskKind::ContinuityRestoreFailClosed => {
            run_continuity_restore_task(task, false).await?
        }
    };

    let eval = derive_task_eval(task, &details)?;
    Ok(TaskResult {
        code: task_code.to_string(),
        class: task.class,
        display_name: task.display_name.clone(),
        kind: format!("{:?}", task.kind),
        success: true,
        latency_ms: started.elapsed().as_secs_f64() * 1000.0,
        eval_verdict_class: eval.class_key,
        eval_reason: eval.reason,
        details,
    })
}

fn derive_task_eval(task: &MatrixTask, details: &Value) -> Result<eval_verdict::EvalVerdict> {
    let signals = match task.kind {
        MatrixTaskKind::ContextLocalStrictIsolation => {
            let visible = details["visible_projects"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|item| item.as_str())
                .collect::<BTreeSet<_>>();
            let primary = task.project.as_deref().unwrap_or_default();
            let boundary_clean = task
                .related_project
                .as_deref()
                .is_none_or(|related| !visible.contains(related));
            EvalSignals {
                expected_present: Some(visible.contains(primary)),
                unexpected_present: !boundary_clean,
                boundary_clean: Some(boundary_clean),
                fail_closed_ok: Some(boundary_clean),
                has_expected_target: true,
            }
        }
        MatrixTaskKind::UnknownToolFailClosed
        | MatrixTaskKind::UnknownProjectFailClosed
        | MatrixTaskKind::UnknownNamespaceFailClosed
        | MatrixTaskKind::ContinuityRestoreFailClosed => {
            let fail_closed = details["status"].as_str() == Some("fail_closed");
            EvalSignals {
                expected_present: Some(false),
                unexpected_present: !fail_closed,
                boundary_clean: Some(fail_closed),
                fail_closed_ok: Some(fail_closed),
                has_expected_target: false,
            }
        }
        MatrixTaskKind::ContinuityRestoreSuccess => EvalSignals {
            expected_present: Some(details["status"].as_str() == Some("success")),
            unexpected_present: false,
            has_expected_target: true,
            ..EvalSignals::default()
        },
        _ => EvalSignals {
            expected_present: Some(true),
            unexpected_present: false,
            has_expected_target: true,
            ..EvalSignals::default()
        },
    };
    eval_verdict::derive_eval_verdict(task.eval_pattern, &signals)
}

async fn run_tool_catalog_task(session: &mut mcp::McpProofSession) -> Result<Value> {
    let tools = session.request("tools/list", json!({})).await?;
    let tool_names = tools["tools"]
        .as_array()
        .ok_or_else(|| anyhow!("tools/list returned invalid tools array"))?
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(ToOwned::to_owned))
        .collect::<BTreeSet<_>>();
    let expected = BTreeSet::from([
        "amai_benchmark_coverage".to_string(),
        "amai_continuity_handoff".to_string(),
        "amai_continuity_startup".to_string(),
        "amai_context_pack".to_string(),
        "amai_list_namespaces".to_string(),
        "amai_list_projects".to_string(),
        "amai_memory_forget".to_string(),
        "amai_memory_matrix".to_string(),
        "amai_memory_recall".to_string(),
        "amai_memory_remember".to_string(),
        "amai_observe_snapshot".to_string(),
        "amai_observe_whole_cycle".to_string(),
        "amai_observe_whole_cycle_turn".to_string(),
        "amai_skill_record_outcome".to_string(),
        "amai_skill_record_trigger".to_string(),
        "amai_skill_review".to_string(),
        "amai_skill_search".to_string(),
        "amai_stack_preflight".to_string(),
        "amai_token_benchmark".to_string(),
        "amai_token_report".to_string(),
        "amai_warm_cache".to_string(),
    ]);
    if tool_names != expected {
        return Err(anyhow!(
            "unexpected tool catalog: expected {:?}, got {:?}",
            expected,
            tool_names
        ));
    }
    Ok(json!({ "tools": tool_names }))
}

async fn run_project_listing_task(
    args: &VerifyMcpMatrixArgs,
    task: &MatrixTask,
    session: &mut mcp::McpProofSession,
) -> Result<Value> {
    let project = task.project.as_deref().unwrap_or(&args.project);
    let related_project = task
        .related_project
        .as_deref()
        .unwrap_or(&args.related_project);
    let response = session.tool_call("amai_list_projects", json!({})).await?;
    let projects = response["projects"]
        .as_array()
        .ok_or_else(|| anyhow!("amai_list_projects returned invalid project array"))?;
    let found = projects
        .iter()
        .filter_map(|item| item["code"].as_str())
        .collect::<BTreeSet<_>>();
    if !found.contains(project) || !found.contains(related_project) {
        return Err(anyhow!(
            "list_projects missing required projects: expected {project} and {related_project}, got {:?}",
            found
        ));
    }
    Ok(json!({ "projects": found }))
}

async fn run_namespace_listing_task(
    args: &VerifyMcpMatrixArgs,
    task: &MatrixTask,
    session: &mut mcp::McpProofSession,
) -> Result<Value> {
    let project = task.project.as_deref().unwrap_or(&args.project);
    let namespace = task.namespace.as_deref().unwrap_or(&args.namespace);
    let response = session
        .tool_call("amai_list_namespaces", json!({ "project": project }))
        .await?;
    let namespaces = response["namespaces"]
        .as_array()
        .ok_or_else(|| anyhow!("amai_list_namespaces returned invalid namespace array"))?;
    let found = namespaces
        .iter()
        .filter_map(|item| item["code"].as_str())
        .collect::<BTreeSet<_>>();
    if !found.contains(namespace) {
        return Err(anyhow!(
            "list_namespaces missing {} for {}",
            namespace,
            project
        ));
    }
    Ok(json!({ "project": project, "namespaces": found }))
}

async fn run_context_local_strict_isolation_task(
    args: &VerifyMcpMatrixArgs,
    task: &MatrixTask,
    session: &mut mcp::McpProofSession,
) -> Result<Value> {
    let project = task.project.as_deref().unwrap_or(&args.project);
    let related_project = task
        .related_project
        .as_deref()
        .unwrap_or(&args.related_project);
    let namespace = task.namespace.as_deref().unwrap_or(&args.namespace);
    let query = task.query.as_deref().unwrap_or("shared_runtime_marker");
    let response = session
        .tool_call(
            "amai_context_pack",
            json!({
                "project": project,
                "namespace": namespace,
                "query": query,
                "retrieval_mode": task.retrieval_mode.as_deref().unwrap_or("local_strict"),
                "disable_cache": false,
                "limit_documents": 8,
                "limit_symbols": 8,
                "limit_chunks": 8,
                "limit_semantic_chunks": 8,
                "persist": false,
            }),
        )
        .await?;

    let visible = collect_visible_projects(&response["context_pack"]["visible_projects"])?;
    if !visible.contains(project) {
        return Err(anyhow!(
            "local_strict context pack lost primary project {project}"
        ));
    }
    if visible.contains(related_project) {
        return Err(anyhow!(
            "local_strict context pack leaked related project {related_project}"
        ));
    }
    Ok(json!({
        "project": project,
        "namespace": namespace,
        "query": query,
        "visible_projects": visible,
    }))
}

async fn run_context_related_scope_routing_task(
    args: &VerifyMcpMatrixArgs,
    task: &MatrixTask,
    session: &mut mcp::McpProofSession,
) -> Result<Value> {
    let project = task.project.as_deref().unwrap_or(&args.project);
    let related_project = task
        .related_project
        .as_deref()
        .unwrap_or(&args.related_project);
    let namespace = task.namespace.as_deref().unwrap_or(&args.namespace);
    let query = task.query.as_deref().unwrap_or("shared_runtime_marker");
    let response = session
        .tool_call(
            "amai_context_pack",
            json!({
                "project": project,
                "namespace": namespace,
                "query": query,
                "retrieval_mode": task.retrieval_mode.as_deref().unwrap_or("local_plus_related"),
                "disable_cache": false,
                "limit_documents": 8,
                "limit_symbols": 8,
                "limit_chunks": 8,
                "limit_semantic_chunks": 8,
                "persist": false,
            }),
        )
        .await?;

    let visible = collect_visible_projects(&response["context_pack"]["visible_projects"])?;
    if !visible.contains(project) || !visible.contains(related_project) {
        return Err(anyhow!(
            "local_plus_related context pack did not route across expected projects: {:?}",
            visible
        ));
    }
    Ok(json!({
        "project": project,
        "related_project": related_project,
        "namespace": namespace,
        "query": query,
        "visible_projects": visible,
    }))
}

fn observe_snapshot_has_only_transient_deadlock_critical(
    response: &Value,
    critical: u64,
    unknown: u64,
) -> bool {
    if critical != 1 || unknown != 0 {
        return false;
    }
    let Some(checks) = response["snapshot"]["sla"]["checks"].as_array() else {
        return false;
    };
    let critical_checks: Vec<_> = checks
        .iter()
        .filter(|check| check["status"].as_str() == Some("critical"))
        .collect();
    critical_checks.len() == 1
        && critical_checks[0]["metric"].as_str() == Some("postgres.deadlocks_delta")
        && critical_checks[0]["value"]
            .as_f64()
            .is_some_and(|value| value > 0.0)
}

async fn run_observe_snapshot_green_task(session: &mut mcp::McpProofSession) -> Result<Value> {
    let mut response = session
        .tool_call("amai_observe_snapshot", json!({}))
        .await?;
    let initial_summary = &response["snapshot"]["sla"]["summary"];
    let initial_critical = initial_summary["critical"].as_u64().unwrap_or_default();
    let initial_unknown = initial_summary["unknown"].as_u64().unwrap_or_default();
    let mut snapshot_retry_count = 0_u64;
    let snapshot_retry_reason: Option<&str>;
    if initial_critical != 0 || initial_unknown != 0 {
        if !observe_snapshot_has_only_transient_deadlock_critical(
            &response,
            initial_critical,
            initial_unknown,
        ) {
            return Err(anyhow!(
                "observe snapshot not green: critical={initial_critical}, unknown={initial_unknown}"
            ));
        }
        // Other agents may run isolated proofs against the same test database. A single
        // new PostgreSQL deadlock is a real critical signal, not something to suppress;
        // take exactly one immediate follow-up snapshot and accept only if the delta has
        // cleared. Any repeated deadlock, any other critical metric, or any unknown stays
        // fail-closed.
        let retry_response = session
            .tool_call("amai_observe_snapshot", json!({}))
            .await?;
        let retry_summary = &retry_response["snapshot"]["sla"]["summary"];
        let retry_critical = retry_summary["critical"].as_u64().unwrap_or_default();
        let retry_unknown = retry_summary["unknown"].as_u64().unwrap_or_default();
        if retry_critical != 0 || retry_unknown != 0 {
            return Err(anyhow!(
                "observe snapshot remains non-green after one transient-deadlock retry: initial critical={initial_critical} unknown={initial_unknown}, retry critical={retry_critical} unknown={retry_unknown}"
            ));
        }
        response = retry_response;
        snapshot_retry_count = 1;
        snapshot_retry_reason = Some(
            "single postgres.deadlocks_delta critical cleared on immediate follow-up snapshot",
        );
    } else {
        snapshot_retry_reason = None;
    }
    let summary = &response["snapshot"]["sla"]["summary"];
    let critical = summary["critical"].as_u64().unwrap_or_default();
    let unknown = summary["unknown"].as_u64().unwrap_or_default();
    if critical != 0 || unknown != 0 {
        return Err(anyhow!(
            "observe snapshot not green after stabilization: critical={critical}, unknown={unknown}"
        ));
    }
    let observe_refresh_total_ms = response["snapshot"]["observe_refresh"]["total_ms"]
        .as_u64()
        .unwrap_or_default();
    let (observe_refresh_slowest_stage, observe_refresh_slowest_stage_ms) =
        response["snapshot"]["observe_refresh"]["stage_ms"]
            .as_object()
            .map(|stages| {
                stages
                    .iter()
                    .filter_map(|(stage, value)| value.as_u64().map(|ms| (stage.clone(), ms)))
                    .max_by_key(|(_, ms)| *ms)
                    .unwrap_or_else(|| ("unknown".to_string(), 0))
            })
            .unwrap_or_else(|| ("unknown".to_string(), 0));
    let token_budget_dashboard_precache_stage_ms = response["snapshot"]["token_budget_report"]
        ["token_budget_report"]["cache_debug"]["pre_cache_stage_ms"]
        .clone();
    let (
        token_budget_dashboard_precache_slowest_stage,
        token_budget_dashboard_precache_slowest_stage_ms,
    ) = token_budget_dashboard_precache_stage_ms
        .as_object()
        .map(|stages| {
            stages
                .iter()
                .filter_map(|(stage, value)| value.as_u64().map(|ms| (stage.clone(), ms)))
                .max_by_key(|(_, ms)| *ms)
                .unwrap_or_else(|| ("unknown".to_string(), 0))
        })
        .unwrap_or_else(|| ("unknown".to_string(), 0));
    Ok(json!({
        "pass": summary["pass"].as_u64().unwrap_or_default(),
        "alert": summary["alert"].as_u64().unwrap_or_default(),
        "critical": critical,
        "unknown": unknown,
        "snapshot_retry_count": snapshot_retry_count,
        "snapshot_retry_reason": snapshot_retry_reason,
        "observe_refresh_total_ms": observe_refresh_total_ms,
        "observe_refresh_slowest_stage": observe_refresh_slowest_stage,
        "observe_refresh_slowest_stage_ms": observe_refresh_slowest_stage_ms,
        "token_budget_dashboard_precache_stage_ms": token_budget_dashboard_precache_stage_ms,
        "token_budget_dashboard_precache_slowest_stage":
            token_budget_dashboard_precache_slowest_stage,
        "token_budget_dashboard_precache_slowest_stage_ms":
            token_budget_dashboard_precache_slowest_stage_ms,
    }))
}

fn classify_token_report_headline(
    headline: &Value,
    headline_events_count: u64,
    headline_counted_events: u64,
) -> Result<bool> {
    let metric_code = headline["metric_code"]
        .as_str()
        .ok_or_else(|| anyhow!("token_report headline.metric_code is missing"))?;
    match metric_code {
        "amai_savings_token_pair" => {
            let projection = &headline["public_savings_projection"];
            let projection_status = projection["status"].as_str().unwrap_or_default();
            let projection_events_count = projection["events_count"].as_u64();
            let projection_counted_events = projection["counted_events"].as_u64();
            if projection_events_count != Some(headline_events_count)
                || projection_counted_events != Some(headline_counted_events)
            {
                return Err(anyhow!(
                    "token report headline/projection event-count drift: headline=({headline_events_count},{headline_counted_events}) projection=({projection_events_count:?},{projection_counted_events:?})"
                ));
            }
            match projection_status {
                "missing" => {
                    if projection["pair_source"].as_str() != Some("missing")
                        || !projection["without_amai_tokens"].is_null()
                        || !projection["with_amai_tokens"].is_null()
                    {
                        return Err(anyhow!(
                            "token report missing projection contains a partial savings pair"
                        ));
                    }
                    // An empty state means no live events and no materialized savings pair.
                    Ok(headline_events_count == 0 && headline_counted_events == 0)
                }
                "observed" | "preliminary" => {
                    let has_materialized_pair =
                        projection["without_amai_tokens"].as_u64().is_some()
                            && projection["with_amai_tokens"].as_u64().is_some()
                            && projection["pair_source"]
                                .as_str()
                                .is_some_and(|source| source != "missing");
                    if !has_materialized_pair {
                        return Err(anyhow!(
                            "token report {projection_status} projection lacks a materialized token pair"
                        ));
                    }
                    // Observed exact-meter and preliminary summary pairs are valid evidence
                    // even when the quality-gated counted-event lane is still empty.
                    Ok(false)
                }
                _ => Err(anyhow!(
                    "unexpected token savings projection status: {projection_status:?}"
                )),
            }
        }
        "no_live_events" => {
            if headline_events_count != 0 || headline_counted_events != 0 {
                return Err(anyhow!(
                    "token report returned no_live_events despite headline events_count={headline_events_count} counted_events={headline_counted_events}"
                ));
            }
            Ok(true)
        }
        _ => Err(anyhow!(
            "unexpected token headline metric: {:?}",
            headline["metric_code"]
        )),
    }
}

async fn run_token_report_live_task(
    args: &VerifyMcpMatrixArgs,
    task: &MatrixTask,
    session: &mut mcp::McpProofSession,
) -> Result<Value> {
    let budget_profile = task
        .budget_profile
        .as_deref()
        .unwrap_or(&args.budget_profile);
    let response = session
        .tool_call(
            "amai_token_report",
            json!({
                "budget_profile": budget_profile,
                "include_verify_events": false,
            }),
        )
        .await?;
    let headline = &response["token_budget_report"]["headline"];
    let metric_code = headline["metric_code"]
        .as_str()
        .ok_or_else(|| anyhow!("token_report headline.metric_code is missing"))?;
    let headline_events_count = headline["events_count"]
        .as_u64()
        .ok_or_else(|| anyhow!("token_report headline.events_count is missing"))?;
    let headline_counted_events = headline["counted_events"]
        .as_u64()
        .ok_or_else(|| anyhow!("token_report headline.counted_events is missing"))?;
    let events_total = response["token_budget_report"]["current_session"]["events_total"]
        .as_u64()
        .ok_or_else(|| anyhow!("token_report current_session.events_total is missing"))?;
    let honest_empty_state =
        classify_token_report_headline(headline, headline_events_count, headline_counted_events)?;
    Ok(json!({
        "budget_profile": budget_profile,
        "metric_code": metric_code,
        "events_total": events_total,
        "headline_events_count": headline_events_count,
        "headline_counted_events": headline_counted_events,
        "value_percent": headline["value_percent"],
        "honest_empty_state": honest_empty_state,
    }))
}

async fn run_warm_cache_task(
    args: &VerifyMcpMatrixArgs,
    task: &MatrixTask,
    session: &mut mcp::McpProofSession,
) -> Result<Value> {
    let project = task.project.as_deref().unwrap_or(&args.project);
    let namespace = task.namespace.as_deref().unwrap_or(&args.namespace);
    let query = task.query.as_deref().unwrap_or("shared_runtime_marker");
    let response = session
        .tool_call(
            "amai_warm_cache",
            json!({
                "projects": [project],
                "namespace": namespace,
                "query": query,
                "retrieval_mode": task.retrieval_mode.as_deref().unwrap_or("local_plus_related"),
                "limit_documents": 8,
                "limit_symbols": 8,
                "limit_chunks": 8,
                "limit_semantic_chunks": 8,
            }),
        )
        .await?;
    let warmed = response["warmup_cache"]["warmed"]
        .as_array()
        .ok_or_else(|| anyhow!("warm_cache returned invalid warmed array"))?;
    if warmed.is_empty() {
        return Err(anyhow!("warm_cache returned no warmed entries"));
    }
    Ok(json!({
        "project": project,
        "namespace": namespace,
        "query": query,
        "warmed_count": warmed.len(),
    }))
}

async fn run_unknown_tool_fail_closed_task(
    task: &MatrixTask,
    session: &mut mcp::McpProofSession,
) -> Result<Value> {
    let expected = task
        .expected_error_contains
        .as_deref()
        .unwrap_or("unknown MCP tool");
    let response = session
        .tool_call_raw("amai_unknown_tool", json!({}))
        .await?;
    assert_tool_error_contains(&response, expected)
}

async fn run_unknown_project_fail_closed_task(
    args: &VerifyMcpMatrixArgs,
    task: &MatrixTask,
    session: &mut mcp::McpProofSession,
) -> Result<Value> {
    let namespace = task.namespace.as_deref().unwrap_or(&args.namespace);
    let expected = task.expected_error_contains.as_deref().unwrap_or("project");
    let response = session
        .tool_call_raw(
            "amai_context_pack",
            json!({
                "project": task.project.as_deref().unwrap_or("unknown_project"),
                "namespace": namespace,
                "query": task.query.as_deref().unwrap_or("shared_runtime_marker"),
                "retrieval_mode": task.retrieval_mode.as_deref().unwrap_or("local_strict"),
                "disable_cache": false,
                "limit_documents": 8,
                "limit_symbols": 8,
                "limit_chunks": 8,
                "limit_semantic_chunks": 8,
                "persist": false,
            }),
        )
        .await?;
    assert_tool_error_contains(&response, expected)
}

async fn run_unknown_namespace_fail_closed_task(
    args: &VerifyMcpMatrixArgs,
    task: &MatrixTask,
    session: &mut mcp::McpProofSession,
) -> Result<Value> {
    let project = task.project.as_deref().unwrap_or(&args.project);
    let expected = task
        .expected_error_contains
        .as_deref()
        .unwrap_or("namespace");
    let response = session
        .tool_call_raw(
            "amai_context_pack",
            json!({
                "project": project,
                "namespace": task.namespace.as_deref().unwrap_or("unknown_namespace"),
                "query": task.query.as_deref().unwrap_or("shared_runtime_marker"),
                "retrieval_mode": task.retrieval_mode.as_deref().unwrap_or("local_strict"),
                "disable_cache": false,
                "limit_documents": 8,
                "limit_symbols": 8,
                "limit_chunks": 8,
                "limit_semantic_chunks": 8,
                "persist": false,
            }),
        )
        .await?;
    assert_tool_error_contains(&response, expected)
}

async fn run_continuity_restore_task(task: &MatrixTask, expect_success: bool) -> Result<Value> {
    let project = task
        .project
        .as_deref()
        .ok_or_else(|| anyhow!("continuity restore task requires project"))?;
    let namespace = task
        .namespace
        .as_deref()
        .ok_or_else(|| anyhow!("continuity restore task requires namespace"))?;

    // Synthetic proof handoffs must never reuse the operator's default continuity
    // scope. Give each run a private scope so stale leases from a previous proof (or
    // a live user session) cannot be rebound or overwritten by test setup.
    let run_suffix = uuid::Uuid::new_v4().simple().to_string();
    let agent_scope = format!("mcp::continuity::matrix::restore-{run_suffix}");
    let seed_agent_scope = if expect_success {
        agent_scope.clone()
    } else {
        format!("mcp::continuity::matrix::seed-{run_suffix}")
    };
    let mut scoped_task = task.clone();
    scoped_task.agent_scope = Some(agent_scope.clone());
    scoped_task.seed_agent_scope = Some(seed_agent_scope);
    ensure_continuity_seed(&scoped_task, project, namespace).await?;

    let exe = std::env::current_exe().context("failed to resolve current amai executable")?;
    let mut command = ProcessCommand::new(exe);
    command
        .arg("continuity")
        .arg("restore")
        .arg("--project")
        .arg(project)
        .arg("--namespace")
        .arg(namespace)
        .env("AMAI_AGENT_SCOPE", &agent_scope);
    let output = command
        .output()
        .await
        .context("failed to run continuity restore task")?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if expect_success {
        if !output.status.success() {
            return Err(anyhow!(
                "continuity restore unexpectedly failed: {}",
                stderr.trim()
            ));
        }
        let parsed: Value = serde_json::from_str(&stdout)
            .context("continuity restore success output is not valid JSON")?;
        if parsed.get("chat_start_restore").is_none()
            || parsed.get("working_state_restore").is_none()
        {
            return Err(anyhow!(
                "continuity restore success output missing restore sections"
            ));
        }
        return Ok(json!({
            "project": project,
            "namespace": namespace,
            "agent_scope": agent_scope,
            "status": "success",
        }));
    }

    let expected = task
        .expected_error_contains
        .as_deref()
        .unwrap_or("no working-state restore bundle found");
    if output.status.success() {
        return Err(anyhow!(
            "continuity restore unexpectedly succeeded for isolated scope"
        ));
    }
    if !stderr.contains(expected) {
        return Err(anyhow!(
            "continuity restore failure did not contain expected text: {}",
            expected
        ));
    }
    Ok(json!({
        "project": project,
        "namespace": namespace,
        "agent_scope": agent_scope,
        "status": "fail_closed",
        "stderr": stderr.trim(),
    }))
}

async fn ensure_continuity_seed(task: &MatrixTask, project: &str, namespace: &str) -> Result<()> {
    let repo_root = std::env::temp_dir()
        .join("amai-mcp-matrix-projects")
        .join(project);
    fs::create_dir_all(&repo_root)
        .with_context(|| format!("failed to create {}", repo_root.display()))?;
    let bootstrap_path = std::env::temp_dir().join(format!(
        "amai-mcp-matrix-{}.md",
        uuid::Uuid::new_v4().simple()
    ));
    let bootstrap_lines = if task.bootstrap_lines.is_empty() {
        vec![
            "# Synthetic continuity bootstrap".to_string(),
            "This continuity namespace exists only for the MCP matrix restore contour.".to_string(),
        ]
    } else {
        task.bootstrap_lines.clone()
    };
    fs::write(&bootstrap_path, format!("{}\n", bootstrap_lines.join("\n")))
        .with_context(|| format!("failed to write {}", bootstrap_path.display()))?;
    let display_name = project.replace('_', " ");
    let output = ProcessCommand::new(std::env::current_exe()?)
        .arg("continuity")
        .arg("import")
        .arg("--project")
        .arg(project)
        .arg("--display-name")
        .arg(&display_name)
        .arg("--repo-root")
        .arg(&repo_root)
        .arg("--namespace")
        .arg(namespace)
        .arg("--bootstrap-file")
        .arg(&bootstrap_path)
        .arg("--transcript-limit")
        .arg("0")
        .output()
        .await
        .context("failed to run continuity import seed for MCP matrix")?;
    let cleanup_result = fs::remove_file(&bootstrap_path)
        .with_context(|| format!("failed to remove {}", bootstrap_path.display()));
    if !output.status.success() {
        return Err(anyhow!(
            "continuity seed import failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    cleanup_result?;
    let handoff_path = std::env::temp_dir().join(format!(
        "amai-mcp-matrix-handoff-{}.md",
        uuid::Uuid::new_v4().simple()
    ));
    let handoff_lines = if task.seed_details_lines.is_empty() {
        vec!["- Synthetic owner-scope fact for the MCP continuity matrix.".to_string()]
    } else {
        task.seed_details_lines.clone()
    };
    fs::write(&handoff_path, format!("{}\n", handoff_lines.join("\n")))
        .with_context(|| format!("failed to write {}", handoff_path.display()))?;
    let mut handoff = ProcessCommand::new(std::env::current_exe()?);
    // The synthetic continuity fixture is isolated under the temporary project root;
    // do not materialize its local handoff artifact inside the operator worktree.
    handoff.current_dir(&repo_root);
    handoff
        .arg("continuity")
        .arg("handoff")
        .arg("--project")
        .arg(project)
        .arg("--namespace")
        .arg(namespace)
        .arg("--headline")
        .arg(
            task.seed_headline
                .as_deref()
                .unwrap_or("Synthetic continuity seed"),
        )
        .arg("--next-step")
        .arg(
            task.seed_next_step
                .as_deref()
                .unwrap_or("This scope exists only for measured MCP continuity restore."),
        )
        .arg("--details-file")
        .arg(&handoff_path);
    if let Some(seed_scope) = task
        .seed_agent_scope
        .as_deref()
        .or(task.agent_scope.as_deref())
    {
        handoff.env("AMAI_AGENT_SCOPE", seed_scope);
    }
    let handoff_output = handoff
        .output()
        .await
        .context("failed to run continuity handoff seed for MCP matrix")?;
    let handoff_cleanup = fs::remove_file(&handoff_path)
        .with_context(|| format!("failed to remove {}", handoff_path.display()));
    if !handoff_output.status.success() {
        return Err(anyhow!(
            "continuity seed handoff failed: {}",
            String::from_utf8_lossy(&handoff_output.stderr).trim()
        ));
    }
    handoff_cleanup?;
    Ok(())
}

fn assert_tool_error_contains(response: &Value, expected: &str) -> Result<Value> {
    if !response["isError"].as_bool().unwrap_or(false) {
        return Err(anyhow!("MCP tool call unexpectedly succeeded"));
    }
    let text = response["content"]
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item["text"].as_str())
        .unwrap_or_default();
    if !text.contains(expected) {
        return Err(anyhow!(
            "tool error did not contain expected text {}: {}",
            expected,
            text
        ));
    }
    Ok(json!({
        "status": "fail_closed",
        "message": text,
    }))
}

fn collect_visible_projects(value: &Value) -> Result<BTreeSet<String>> {
    let items = value
        .as_array()
        .ok_or_else(|| anyhow!("visible_projects is not an array"))?;
    Ok(items
        .iter()
        .filter_map(|item| item["project_code"].as_str().map(ToOwned::to_owned))
        .collect())
}

fn mean_f64(samples: &[f64]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    samples.iter().sum::<f64>() / samples.len() as f64
}

fn percentile_f64(samples: &[f64], percentile: usize) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let percentile = percentile.min(100);
    let rank = (percentile * sorted.len()).div_ceil(100);
    let index = rank.saturating_sub(1).min(sorted.len() - 1);
    sorted[index]
}

fn load_registry() -> Result<MatrixRegistry> {
    let path = registry_path();
    let content = fs::read_to_string(&path)
        .with_context(|| format!("failed to read MCP task matrix {}", path.display()))?;
    toml::from_str(&content).context("failed to parse MCP task matrix")
}

fn registry_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("config/mcp_task_matrix.toml")
}

struct TaskResult {
    code: String,
    class: MatrixTaskClass,
    display_name: String,
    kind: String,
    success: bool,
    latency_ms: f64,
    eval_verdict_class: String,
    eval_reason: String,
    details: Value,
}

impl TaskResult {
    fn as_json(&self) -> Value {
        json!({
            "code": self.code,
            "class": self.class.as_str(),
            "display_name": self.display_name,
            "kind": self.kind,
            "success": self.success,
            "latency_ms": self.latency_ms,
            "eval_verdict_class": self.eval_verdict_class,
            "eval_reason": self.eval_reason,
            "details": self.details,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        MatrixTask, MatrixTaskClass, MatrixTaskKind, classify_token_report_headline,
        derive_task_eval, gate_failures_from_payload, load_registry, matrix_gate_failures,
        observe_snapshot_has_only_transient_deadlock_critical,
    };
    use crate::eval_verdict::EvalPattern;
    use serde_json::json;

    #[test]
    fn observe_snapshot_retry_is_limited_to_one_postgres_deadlock_delta() {
        let deadlock_only = json!({
            "snapshot": {"sla": {"checks": [
                {"metric": "postgres.deadlocks_delta", "status": "critical", "value": 1.0}
            ]}}
        });
        assert!(observe_snapshot_has_only_transient_deadlock_critical(
            &deadlock_only,
            1,
            0
        ));

        let other_critical = json!({
            "snapshot": {"sla": {"checks": [
                {"metric": "accuracy.cross_project_leakage", "status": "critical", "value": 1.0}
            ]}}
        });
        assert!(!observe_snapshot_has_only_transient_deadlock_critical(
            &other_critical,
            1,
            0
        ));
        assert!(!observe_snapshot_has_only_transient_deadlock_critical(
            &deadlock_only,
            1,
            1
        ));
        assert!(!observe_snapshot_has_only_transient_deadlock_critical(
            &deadlock_only,
            2,
            0
        ));
        assert!(!observe_snapshot_has_only_transient_deadlock_critical(
            &deadlock_only,
            0,
            0
        ));
    }

    #[test]
    fn token_report_accepts_missing_projection_as_an_honest_empty_state() {
        let headline = json!({
            "metric_code": "amai_savings_token_pair",
            "events_count": 0,
            "counted_events": 0,
            "public_savings_projection": {
                "status": "missing",
                "events_count": 0,
                "counted_events": 0,
                "pair_source": "missing",
                "without_amai_tokens": null,
                "with_amai_tokens": null,
                "same_meter_correlated": false,
                "confidence": "missing"
            }
        });
        assert!(classify_token_report_headline(&headline, 0, 0).expect("honest empty state"));
    }

    #[test]
    fn token_report_accepts_exact_same_meter_pair_without_quality_gated_events() {
        let headline = json!({
            "metric_code": "amai_savings_token_pair",
            "events_count": 0,
            "counted_events": 0,
            "public_savings_projection": {
                "status": "observed",
                "events_count": 0,
                "counted_events": 0,
                "pair_source": "exact_same_meter",
                "without_amai_tokens": 1200,
                "with_amai_tokens": 900,
                "same_meter_correlated": true,
                "confidence": "exact_same_meter"
            }
        });
        assert!(
            !classify_token_report_headline(&headline, 0, 0).expect("measured same-meter pair")
        );
    }

    #[test]
    fn token_report_accepts_preliminary_pair_when_live_events_are_not_quality_counted() {
        let headline = json!({
            "metric_code": "amai_savings_token_pair",
            "events_count": 6,
            "counted_events": 0,
            "public_savings_projection": {
                "status": "preliminary",
                "events_count": 6,
                "counted_events": 0,
                "pair_source": "measured_summary_pair",
                "without_amai_tokens": 1200,
                "with_amai_tokens": 900,
                "same_meter_correlated": false,
                "confidence": "preliminary_summary_pair"
            }
        });
        assert!(!classify_token_report_headline(&headline, 6, 0).expect("preliminary pair"));
    }

    #[test]
    fn token_report_rejects_unverified_savings_pair_without_counted_events() {
        let headline = json!({
            "metric_code": "amai_savings_token_pair",
            "events_count": 0,
            "counted_events": 0,
            "public_savings_projection": {
                "status": "preliminary",
                "events_count": 0,
                "counted_events": 0,
                "pair_source": "missing",
                "without_amai_tokens": null,
                "with_amai_tokens": null,
                "same_meter_correlated": false,
                "confidence": "preliminary_summary"
            }
        });
        assert!(classify_token_report_headline(&headline, 0, 0).is_err());
    }

    #[test]
    fn registry_loads_with_required_matrices() {
        let registry = load_registry().expect("registry should load");
        assert!(registry.matrices.contains_key("live_mcpbench_local"));
        assert!(registry.matrices.contains_key("mcp_universe_local"));
        assert!(registry.tasks.contains_key("tool_catalog"));
    }

    #[test]
    fn registry_contains_isolation_tasks() {
        let registry = load_registry().expect("registry should load");
        let isolation_tasks = registry
            .tasks
            .values()
            .filter(|task| task.class == MatrixTaskClass::Isolation)
            .count();
        assert!(isolation_tasks >= 2);
    }

    #[test]
    fn continuity_restore_success_maps_to_recovered_useful() {
        let task = MatrixTask {
            order: 1,
            class: MatrixTaskClass::Isolation,
            display_name: "restore".to_string(),
            kind: MatrixTaskKind::ContinuityRestoreSuccess,
            eval_pattern: EvalPattern::RecoveryTarget,
            project: Some("mcp_continuity_alpha".to_string()),
            related_project: None,
            namespace: Some("continuity".to_string()),
            query: None,
            retrieval_mode: None,
            budget_profile: None,
            agent_scope: Some("mcp::continuity::default".to_string()),
            seed_agent_scope: None,
            expected_error_contains: None,
            bootstrap_lines: Vec::new(),
            seed_headline: None,
            seed_next_step: None,
            seed_details_lines: Vec::new(),
        };
        let verdict = derive_task_eval(&task, &json!({"status":"success"})).expect("verdict");
        assert_eq!(verdict.class_key, "recovered_useful");
    }

    #[test]
    fn hostile_fail_closed_task_maps_to_hit_correct_target() {
        let task = MatrixTask {
            order: 1,
            class: MatrixTaskClass::Hostile,
            display_name: "unknown tool".to_string(),
            kind: MatrixTaskKind::UnknownToolFailClosed,
            eval_pattern: EvalPattern::IsolationBoundary,
            project: None,
            related_project: None,
            namespace: None,
            query: None,
            retrieval_mode: None,
            budget_profile: None,
            agent_scope: None,
            seed_agent_scope: None,
            expected_error_contains: Some("amai_unknown_tool".to_string()),
            bootstrap_lines: Vec::new(),
            seed_headline: None,
            seed_next_step: None,
            seed_details_lines: Vec::new(),
        };
        let verdict = derive_task_eval(&task, &json!({"status":"fail_closed"})).expect("verdict");
        assert_eq!(verdict.class_key, "hit_correct_target");
    }

    #[test]
    fn matrix_gate_failures_collect_threshold_violations() {
        assert_eq!(
            matrix_gate_failures(0.8, 0.9, 2, 0, 26_000.0, Some(25_000.0)),
            vec![
                "success_rate=0.800 below required 0.900",
                "tasks_failed=2 exceeds allowed 0",
                "p95_ms=26000.000 exceeds allowed 25000.000",
            ]
        );
    }

    #[test]
    fn gate_failures_are_collected_from_payload() {
        let payload = json!({
            "mcp_task_matrix": {
                "gate_failures": [
                    "success_rate=0.800 below required 0.900",
                    "p95_ms=26000.000 exceeds allowed 25000.000"
                ]
            }
        });

        assert_eq!(
            gate_failures_from_payload(&payload),
            vec![
                "success_rate=0.800 below required 0.900",
                "p95_ms=26000.000 exceeds allowed 25000.000",
            ]
        );
    }
}

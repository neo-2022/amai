use super::*;
use crate::auto_memory_synthesizer;

pub(crate) async fn persist_periodic_auto_memory_extract(cfg: &AppConfig) -> Result<()> {
    let mut db = postgres::connect_admin(cfg).await?;
    postgres::bootstrap_schema(&db, cfg).await?;
    // Все (проект, namespace) с необработанными raw_fact-событиями, а не один жёстко заданный.
    for (project_code, namespace_code) in auto_memory_synthesizer::pending_scopes(&db).await? {
        let summary =
            auto_memory_synthesizer::run_auto_extract(&mut db, &project_code, &namespace_code, 25)
                .await?;
        if summary.created > 0 || summary.errors > 0 {
            eprintln!(
                "Amai auto memory extract [{project_code}/{namespace_code}]: scanned={} created={} skipped={} errors={}",
                summary.scanned, summary.created, summary.skipped_already_extracted, summary.errors
            );
        }
    }
    Ok(())
}

pub(crate) async fn persist_periodic_memory_consolidation(cfg: &AppConfig) -> Result<()> {
    let db = postgres::connect_admin(cfg).await?;
    postgres::bootstrap_schema(&db, cfg).await?;
    match crate::forgetting::run_memory_item_freshness_decay_sweep(&db).await {
        Ok(value) => {
            let updated = value["items_updated"].as_u64().unwrap_or(0);
            let decayed = value["items_score_decayed"].as_u64().unwrap_or(0);
            let review = value["items_marked_pending_review"].as_u64().unwrap_or(0);
            if updated > 0 {
                eprintln!(
                    "Amai memory-item freshness: updated={} decayed={} pending_review={} batch_limit_reached={}",
                    updated,
                    decayed,
                    review,
                    value["batch_limit_reached"].as_bool().unwrap_or(false)
                );
            }
        }
        Err(error) => eprintln!("Amai memory-item freshness decay failed: {error:#}"),
    }
    let report = crate::consolidator::run_consolidation_pass(&db).await?;
    // Гигиена графа задач: старые «исторические» узлы без возвратов/потомков → done/archived.
    match crate::task_graph_hygiene::archive_stale_historical_nodes(&db, 500, true).await {
        Ok(hygiene) if hygiene.archived > 0 || hygiene.failed > 0 => eprintln!(
            "Amai task graph hygiene: archived={} failed={}",
            hygiene.archived, hygiene.failed
        ),
        Ok(_) => {}
        Err(error) => eprintln!("Amai task graph hygiene failed: {error:#}"),
    }
    // Эпизодические сводки запускаются после отбора/консолидации исходных записей.
    // Ошибка суммаризации не должна останавливать остальной runtime; детали попадают в журнал.
    match crate::forgetting::run_episode_summarization_sweep(&db).await {
        Ok(summary_report) => {
            let created = summary_report["summaries_created"].as_u64().unwrap_or(0);
            let refreshed = summary_report["summaries_refreshed"].as_u64().unwrap_or(0);
            let retracted = summary_report["summaries_retracted_for_ineligible_sources"]
                .as_u64()
                .unwrap_or(0);
            let source_items = summary_report["source_items_summarized"]
                .as_u64()
                .unwrap_or(0);
            let considered = summary_report["scopes_considered"].as_u64().unwrap_or(0);
            let failures = summary_report["scope_failures"]
                .as_array()
                .map_or(0, Vec::len);
            let deferred = summary_report["oversized_groups_deferred"]
                .as_u64()
                .unwrap_or(0);
            if created > 0 || refreshed > 0 || retracted > 0 || failures > 0 || deferred > 0 {
                eprintln!(
                    "Amai episode summarization: scopes={} created={} refreshed={} retracted={} source_items={} oversized_deferred={} scope_failures={}",
                    considered, created, refreshed, retracted, source_items, deferred, failures
                );
                if failures > 0 {
                    eprintln!(
                        "Amai episode summarization scope failures: {}",
                        summary_report["scope_failures"]
                    );
                }
            }
        }
        Err(error) => eprintln!("Amai episode summarization sweep failed: {error:#}"),
    }
    // Векторный слой памяти: убрать векторы забытых карточек и проиндексировать новые.
    // Сбой вектора (модель, Qdrant) не должен ронять консолидацию — FTS-recall работает без него.
    match crate::memory_vectors::drop_inactive_card_points(cfg, &db).await {
        Ok(_) => {}
        Err(error) => eprintln!("memory vectors cleanup failed: {error:#}"),
    }
    match crate::memory_vectors::index_pending_cards(cfg, &db, 100).await {
        Ok(indexed) if indexed > 0 => eprintln!("Amai memory vectors: indexed {indexed} card(s)"),
        Ok(_) => {}
        Err(error) => eprintln!("memory vectors indexing failed: {error:#}"),
    }
    if report.duplicates_superseded > 0 || report.archived > 0 || report.items_compacted > 0 {
        eprintln!(
            "Amai memory consolidation: decayed={} duplicates_superseded={} archived={} flags_cleared={} items_compacted={}",
            report.decayed,
            report.duplicates_superseded,
            report.archived,
            report.marked_consolidated,
            report.items_compacted
        );
    }
    Ok(())
}

pub(crate) async fn persist_periodic_import_packet_quarantine_resolution(
    cfg: &AppConfig,
) -> Result<()> {
    let db = postgres::connect_admin(cfg).await?;
    postgres::bootstrap_schema(&db, cfg).await?;
    let summary = postgres::reconcile_import_packet_quarantines(&db, true, Some(64)).await?;
    if summary.released > 0 || summary.rejected > 0 {
        eprintln!(
            "Amai import packet quarantine resolver: released={}, rejected={}, held={}, scanned={}",
            summary.released, summary.rejected, summary.held, summary.scanned
        );
    }
    Ok(())
}

pub(crate) async fn run_periodic_snapshot_retention_cleanup(cfg: &AppConfig) -> Result<()> {
    maybe_cleanup_observability_snapshots(cfg).await
}

pub(crate) async fn run_periodic_artifact_cleanup() -> Result<()> {
    maybe_cleanup_local_artifacts().await
}

pub(crate) async fn serve_metrics(cfg: &AppConfig, bind: &str) -> Result<()> {
    let profile = load_profile()?;
    let bootstrap_db = postgres::connect_admin(cfg).await?;
    postgres::bootstrap_schema(&bootstrap_db, cfg).await?;
    let cache = Arc::new(RwLock::new(ObserveCache::default()));
    let addr: SocketAddr = bind
        .parse()
        .with_context(|| format!("invalid observe bind address: {bind}"))?;
    let app = Router::new()
        .route("/", get(dashboard_page_handler))
        .route("/dashboard", get(dashboard_page_handler))
        .route("/help/grafana-password", get(grafana_password_help_handler))
        .route("/brand/amai_mark.svg", get(brand_mark_handler))
        .route("/brand/amai_lockup.svg", get(brand_lockup_handler))
        .route("/favicon.ico", get(favicon_handler))
        .route("/api/dashboard", get(dashboard_api_handler))
        .route(
            "/api/dashboard-live-summary",
            get(dashboard_live_summary_api_handler),
        )
        .route(
            "/api/client-budget-live",
            get(client_budget_live_api_handler),
        )
        .route(
            "/api/active-agent-budget-live",
            get(active_agent_budget_live_api_handler),
        )
        .route(
            "/api/client-budget-snapshot-preview",
            get(client_budget_snapshot_preview_api_handler),
        )
        .route(
            "/api/client-budget-root-cause",
            get(client_budget_root_cause_api_handler),
        )
        .route(
            "/api/client-budget-gate",
            get(client_budget_gate_api_handler),
        )
        .route(
            "/api/client-limit-hourly-burn",
            get(client_limit_hourly_burn_api_handler),
        )
        .route(
            "/api/client-budget-target",
            post(client_budget_target_update_api_handler),
        )
        .route(
            "/api/remediation-bundles",
            get(remediation_bundles_api_handler),
        )
        .route(
            "/api/remediation-bundles/item",
            get(remediation_bundle_detail_api_handler),
        )
        .route(
            "/api/continuity-handoff",
            post(continuity_handoff_api_handler),
        )
        .route(
            "/api/client-budget-host-control-launch",
            post(client_budget_host_control_launch_api_handler),
        )
        .route(
            "/api/client-budget-host-control-feedback",
            post(client_budget_host_control_feedback_api_handler),
        )
        .route(
            "/api/agent-display-name",
            post(agent_display_name_update_api_handler),
        )
        .route("/api/snapshot", get(snapshot_api_handler))
        .route("/metrics", get(metrics_handler))
        .route("/healthz", get(healthz_handler))
        .with_state(ObserveState {
            dashboard_refresh_ms: profile.dashboard.refresh_ms,
            cfg: cfg.clone(),
            bind: bind.to_string(),
            cache: cache.clone(),
        });
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("failed to bind observe exporter on {bind}"))?;
    let base_url = human_dashboard_base_url(bind);
    println!("Amai human dashboard: {base_url}/");
    println!("Amai dashboard JSON: {base_url}/api/dashboard");
    println!("Amai live client budget JSON: {base_url}/api/client-budget-live");
    println!("Amai raw snapshot JSON: {base_url}/api/snapshot");
    println!("Amai health JSON: {base_url}/healthz");
    println!("Amai Prometheus metrics: {base_url}/metrics");
    let mut interrupt_signal =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())
            .context("failed to register observe SIGINT handler")?;
    let mut terminate_signal =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .context("failed to register observe SIGTERM handler")?;
    let shutdown_signal = async move {
        tokio::select! {
            _ = interrupt_signal.recv() => eprintln!("Amai observe received SIGINT; draining in-flight HTTP requests"),
            _ = terminate_signal.recv() => eprintln!("Amai observe received SIGTERM; draining in-flight HTTP requests"),
        }
    };
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal)
        .await
        .context("observe exporter stopped unexpectedly")
}

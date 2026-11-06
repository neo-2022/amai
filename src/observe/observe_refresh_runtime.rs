use super::*;

static OBSERVE_REFRESH_EXECUTION_GATE: std::sync::OnceLock<Arc<tokio::sync::Semaphore>> =
    std::sync::OnceLock::new();

fn observe_refresh_execution_gate() -> Arc<tokio::sync::Semaphore> {
    Arc::clone(
        OBSERVE_REFRESH_EXECUTION_GATE.get_or_init(|| Arc::new(tokio::sync::Semaphore::new(1))),
    )
}

pub(super) async fn metrics_handler(State(state): State<ObserveState>) -> impl IntoResponse {
    let snapshot = async {
        match cached_snapshot_with_meta(&state).await {
            Ok(snapshot) => Ok(snapshot),
            Err(_) => {
                refresh_observe_cache(
                    state.cache.clone(),
                    state.cfg.clone(),
                    state.bind.clone(),
                    state.dashboard_refresh_ms,
                )
                .await?;
                cached_snapshot_with_meta(&state).await
            }
        }
    }
    .await;
    match snapshot {
        Ok(snapshot) => {
            let body = render_prometheus_metrics(&snapshot);
            let headers = [(
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/plain; version=0.0.4; charset=utf-8"),
            )];
            (StatusCode::OK, headers, body).into_response()
        }
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("observe exporter failed to read cached snapshot: {error:#}"),
        )
            .into_response(),
    }
}

pub(super) async fn refresh_observe_cache(
    cache: Arc<RwLock<ObserveCache>>,
    cfg: AppConfig,
    bind: String,
    refresh_ms: u64,
) -> Result<()> {
    // Timeout is cooperative: a synchronous report/reconciliation phase may not yield long
    // enough for Tokio to cancel it. Never start a second full snapshot while the first task
    // still owns the execution permit, even if the stale-cache watchdog has fired.
    let refresh_execution_permit = match observe_refresh_execution_gate().try_acquire_owned() {
        Ok(permit) => permit,
        Err(_) => {
            let mut state = cache.write().await;
            if observe_refresh_stuck(&state) {
                state.last_error = Some(
                    "observe refresh exceeded its deadline; overlapping rebuild suppressed while the original builder remains active".to_string(),
                );
            }
            return Ok(());
        }
    };
    let started_epoch_ms = now_epoch_ms();
    {
        let mut state = cache.write().await;
        if state.refresh_in_progress {
            if !observe_refresh_stuck(&state) {
                return Ok(());
            }
            state.refresh_in_progress = false;
            state.last_error = Some(
                "previous observe refresh was declared stuck and recovered by watchdog".to_string(),
            );
        }
        state.last_refresh_started_epoch_ms = Some(started_epoch_ms);
        state.refresh_in_progress = true;
    }
    let cache_clone = cache.clone();
    let cfg_clone = cfg.clone();
    let bind_clone = bind.clone();
    let refresh_task = tokio::spawn(async move {
        // The permit lives until this task exits, including any synchronous CPU phase and
        // prewarm. A stale request can report degraded status, but cannot multiply the peak RSS.
        let _refresh_execution_permit = refresh_execution_permit;
        let started = Instant::now();
        let result =
            match tokio::time::timeout(Duration::from_millis(OBSERVE_REFRESH_TIMEOUT_MS), async {
                super::observe_runtime_support::observe_refresh_profile_event(
                    "build_snapshot",
                    "started",
                );
                let snapshot = build_snapshot(&cfg_clone, false).await?;
                super::observe_runtime_support::observe_refresh_profile_event(
                    "build_snapshot",
                    "completed",
                );
                super::observe_runtime_support::observe_refresh_profile_event(
                    "dashboard_build_payload",
                    "started",
                );
                let payload =
                    dashboard::build_payload(&cfg_clone, &snapshot, &bind_clone, refresh_ms)?;
                super::observe_runtime_support::observe_refresh_profile_event(
                    "dashboard_build_payload",
                    "completed",
                );
                Ok((snapshot, payload))
            })
            .await
            {
                Ok(result) => result,
                Err(_) => Err(anyhow!(
                    "observe refresh exceeded timeout of {} ms",
                    OBSERVE_REFRESH_TIMEOUT_MS
                )),
            };
        let elapsed_ms = started.elapsed().as_millis() as u64;
        let completed_epoch_ms = now_epoch_ms();
        let mut thread_id_to_prewarm = None;
        let outcome = {
            let mut state = cache_clone.write().await;
            if !owns_observe_refresh_generation(&state, started_epoch_ms) {
                // A watchdog may have started a replacement while this worker was stuck in a
                // synchronous CPU phase that could not observe the Tokio timeout. A stale worker
                // must never clear the replacement's in-progress flag or publish an old snapshot.
                super::observe_runtime_support::observe_refresh_profile_event(
                    "refresh_generation",
                    "stale_worker_discarded",
                );
                Ok(())
            } else {
                state.refresh_in_progress = false;
                match result {
                    Ok((snapshot, payload)) => {
                        state.last_refresh_completed_epoch_ms = Some(completed_epoch_ms);
                        state.last_refresh_duration_ms = Some(elapsed_ms);
                        state.snapshot = Some(snapshot);
                        state.dashboard_payload = Some(payload);
                        state.last_error = None;
                        thread_id_to_prewarm = match state.snapshot.as_ref() {
                            Some(value) => {
                                strict_auto_thread_binding_hint_from_snapshot(value.clone())
                            }
                            None => None,
                        };
                        Ok(())
                    }
                    Err(error) => {
                        state.last_refresh_duration_ms = Some(elapsed_ms);
                        state.last_error = Some(format!("{error:#}"));
                        Err(error)
                    }
                }
            }
        };
        if let Some(thread_id) = thread_id_to_prewarm
            && let Err(error) = prewarm_thread_bound_client_budget_surfaces_for_thread(
                cache_clone,
                &cfg_clone,
                &thread_id,
            )
            .await
        {
            eprintln!("refresh-triggered active thread prewarm failed: {error:#}");
        }
        outcome
    });
    match refresh_task.await {
        Ok(outcome) => outcome,
        Err(error) => {
            let error_message = format!("{error:#}");
            let error_message_for_task = error_message.clone();
            let cache_cleanup = cache.clone();
            tokio::spawn(async move {
                let mut state = cache_cleanup.write().await;
                if owns_observe_refresh_generation(&state, started_epoch_ms) {
                    state.refresh_in_progress = false;
                    state.last_error = Some(format!(
                        "observe refresh task aborted before completion: {error_message_for_task}"
                    ));
                }
            });
            Err(anyhow!("observe refresh task aborted: {error_message}"))
        }
    }
}

pub(super) async fn maybe_refresh_stale_observe_cache_for_healthz(
    state: &ObserveState,
) -> Result<()> {
    let should_refresh = {
        let cache = state.cache.read().await;
        let cache_stale = observe_cache_stale(&cache, state.dashboard_refresh_ms);
        let refresh_stuck = observe_refresh_stuck(&cache);
        cache_stale && (!cache.refresh_in_progress || refresh_stuck)
    };
    if !should_refresh {
        return Ok(());
    }
    // A health probe must never wait for the full dashboard snapshot build. Start the
    // stale-cache recovery in the background and return the current cache state immediately.
    let cache = state.cache.clone();
    let cfg = state.cfg.clone();
    let bind = state.bind.clone();
    let refresh_ms = state.dashboard_refresh_ms;
    tokio::spawn(async move {
        if let Err(error) = refresh_observe_cache(cache, cfg, bind, refresh_ms).await {
            eprintln!("observe healthz background refresh recovery failed: {error:#}");
        }
    });
    // Give the spawned task one scheduling opportunity to publish refresh_in_progress
    // so cold-start probes return the structured warming_up envelope instead of "cache not ready".
    tokio::task::yield_now().await;
    Ok(())
}

pub(super) fn owns_observe_refresh_generation(cache: &ObserveCache, started_epoch_ms: u64) -> bool {
    cache.refresh_in_progress && cache.last_refresh_started_epoch_ms == Some(started_epoch_ms)
}

pub(super) fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[cfg(test)]
mod refresh_execution_gate_tests {
    use super::*;

    #[test]
    fn observe_refresh_execution_gate_suppresses_overlapping_snapshot_builds() {
        let gate = observe_refresh_execution_gate();
        let first = Arc::clone(&gate)
            .try_acquire_owned()
            .expect("the refresh gate should be available before a build starts");
        assert!(
            Arc::clone(&gate).try_acquire_owned().is_err(),
            "a second heavy snapshot must not start while the first builder owns the gate"
        );
        drop(first);
        assert!(
            Arc::clone(&gate).try_acquire_owned().is_ok(),
            "the gate must reopen when the original builder exits"
        );
    }
}

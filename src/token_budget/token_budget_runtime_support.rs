use super::*;

const EMBEDDED_TOKEN_BUDGET_PROFILES_TOML: &str =
    include_str!("../../config/token_budget_profiles.toml");

pub(crate) fn load_config(repo_root: &Path) -> Result<TokenBudgetConfigFile> {
    let path = resolve_token_budget_config_path(repo_root);
    let canonical_config_path = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    if let Some((size_bytes, modified_epoch_ms)) = token_budget_config_file_signature(&path) {
        let cache = TOKEN_BUDGET_CONFIG_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Ok(guard) = cache.lock()
            && let Some(entry) = guard.get(&canonical_config_path)
            && entry.size_bytes == size_bytes
            && entry.modified_epoch_ms == modified_epoch_ms
        {
            return Ok(entry.config.clone());
        }
    }
    let raw = match fs::read_to_string(&path) {
        Ok(value) => value,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            EMBEDDED_TOKEN_BUDGET_PROFILES_TOML.to_string()
        }
        Err(error) => {
            return Err(error).with_context(|| format!("failed to read {}", path.display()));
        }
    };
    let config: TokenBudgetConfigFile =
        toml::from_str(&raw).with_context(|| format!("failed to parse {}", path.display()))?;
    if let Some((size_bytes, modified_epoch_ms)) = token_budget_config_file_signature(&path) {
        let cache = TOKEN_BUDGET_CONFIG_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Ok(mut guard) = cache.lock() {
            guard.insert(
                canonical_config_path,
                CachedTokenBudgetConfig {
                    size_bytes,
                    modified_epoch_ms,
                    config: config.clone(),
                },
            );
        }
    }
    Ok(config)
}

fn resolve_token_budget_config_path(repo_root: &Path) -> PathBuf {
    let project_local_path = repo_root.join(CONFIG_RELATIVE_PATH);
    if project_local_path.exists() {
        return project_local_path;
    }

    if let Ok(amai_repo_root) = config::discover_repo_root(None) {
        let shared_path = amai_repo_root.join(CONFIG_RELATIVE_PATH);
        if shared_path.exists() {
            return shared_path;
        }
    }

    project_local_path
}

fn token_budget_config_file_signature(path: &Path) -> Option<(u64, u64)> {
    let metadata = fs::metadata(path).ok()?;
    let size_bytes = metadata.len();
    let modified_epoch_ms = metadata
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_millis() as u64;
    Some((size_bytes, modified_epoch_ms))
}

pub(crate) fn resolve_profile(
    config: &TokenBudgetConfigFile,
    requested_profile: Option<&str>,
    repo_root: &Path,
) -> Result<ResolvedProfile> {
    let install_state_path = repo_root.join("state/install_state.json");
    let install_state_client = fs::read_to_string(&install_state_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|value| value["client_key"].as_str().map(ToOwned::to_owned));
    let requested_code = if let Some(requested) = requested_profile {
        requested.to_string()
    } else if let Ok(from_env) = std::env::var("AMAI_TOKEN_BUDGET_PROFILE") {
        from_env
    } else if let Some(client_key) = install_state_client {
        config
            .client_budget_overrides
            .get(&client_key)
            .cloned()
            .unwrap_or_else(|| config.default_profile.clone())
    } else {
        config.default_profile.clone()
    };
    let requested_code = requested_code.trim().to_string();
    if requested_code.is_empty() {
        return Err(anyhow!("token budget profile must not be empty"));
    }
    let profile_code = requested_code.clone();
    let profile = config
        .profiles
        .get(&profile_code)
        .ok_or_else(|| anyhow!("unknown token budget profile: {profile_code}"))?;
    let window_label = profile.window_label.trim().to_string();
    if window_label.is_empty() {
        return Err(anyhow!(
            "token budget profile {profile_code} must define a non-empty window_label"
        ));
    }
    Ok(ResolvedProfile {
        code: profile_code,
        requested_code,
        display_name: profile.display_name.clone(),
        description: profile.description.clone(),
        session_gap_minutes: profile.session_gap_minutes,
        window_mode: profile.window_mode,
        window_label,
        rolling_window_hours: profile.rolling_window_hours,
    })
}

pub(crate) fn resolve_public_savings_window_contract(
    config: &TokenBudgetConfigFile,
    repo_root: &Path,
) -> Result<PublicSavingsWindowContract> {
    let config_path = resolve_token_budget_config_path(repo_root);
    let resolved_hours = config.measurement.public_savings_window_hours;
    if !(1..=MAX_PUBLIC_SAVINGS_WINDOW_HOURS).contains(&resolved_hours) {
        return Err(anyhow!(
            "invalid public_savings_window_hours={}, expected 1..={}",
            resolved_hours,
            MAX_PUBLIC_SAVINGS_WINDOW_HOURS
        ));
    }
    let (hours, source) = match repo_config_public_savings_window_hours(&config_path)? {
        Some(hours) => {
            if hours != resolved_hours {
                return Err(anyhow!(
                    "resolved public_savings_window_hours mismatch for {}: explicit repo value={} resolved value={}",
                    config_path.display(),
                    hours,
                    resolved_hours
                ));
            }
            (hours, "repo_config")
        }
        None => (resolved_hours, "embedded_default"),
    };
    Ok(PublicSavingsWindowContract { hours, source })
}

fn repo_config_public_savings_window_hours(path: &Path) -> Result<Option<u64>> {
    if !path.exists() {
        return Ok(None);
    }
    let raw =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    let parsed: toml::Value =
        toml::from_str(&raw).with_context(|| format!("failed to parse {}", path.display()))?;
    let measurement = parsed
        .get("measurement")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| anyhow!("missing [measurement] table in {}", path.display()))?;
    let raw_hours = measurement
        .get("public_savings_window_hours")
        .and_then(toml::Value::as_integer)
        .ok_or_else(|| {
            anyhow!(
                "missing measurement.public_savings_window_hours in {}",
                path.display()
            )
        })?;
    let hours = u64::try_from(raw_hours).map_err(|_| {
        anyhow!(
            "measurement.public_savings_window_hours in {} must be a positive integer",
            path.display()
        )
    })?;
    Ok(Some(hours))
}

pub(crate) async fn load_events(
    db: &Client,
    include_verify_events: bool,
    limit: Option<i64>,
) -> Result<Vec<TokenBudgetEvent>> {
    let events = load_raw_events(
        db,
        dashboard_event_snapshot_kinds(include_verify_events),
        limit,
    )
    .await?;
    Ok(filter_dashboard_token_events(
        &events,
        include_verify_events,
    ))
}

pub(crate) fn dashboard_event_snapshot_kinds(
    include_verify_events: bool,
) -> &'static [&'static str] {
    if include_verify_events {
        &["token_budget_event", "token_benchmark"]
    } else {
        &["token_budget_event"]
    }
}

fn dashboard_token_events_profile_enabled() -> bool {
    std::env::var("AMAI_PROFILE_CONTINUITY")
        .map(|value| {
            let normalized = value.trim().to_ascii_lowercase();
            !normalized.is_empty() && normalized != "0" && normalized != "false"
        })
        .unwrap_or(false)
}

pub(super) fn dashboard_token_events_cache_write_allowed() -> bool {
    dashboard_token_events_cache_write_allowed_for_value(
        std::env::var("AMAI_OBSERVE_REFRESH_READ_ONLY")
            .ok()
            .as_deref(),
    )
}

fn dashboard_token_events_cache_write_allowed_for_value(read_only_value: Option<&str>) -> bool {
    !read_only_value.is_some_and(|value| value.trim() == "1")
}

#[cfg(test)]
mod dashboard_token_events_cache_write_guard_tests {
    use super::dashboard_token_events_cache_write_allowed_for_value;

    #[test]
    fn cache_write_guard_is_false_only_when_read_only_mode_is_enabled() {
        assert!(dashboard_token_events_cache_write_allowed_for_value(None));
        assert!(dashboard_token_events_cache_write_allowed_for_value(Some(
            "0"
        )));
        assert!(dashboard_token_events_cache_write_allowed_for_value(Some(
            "false"
        )));
        assert!(dashboard_token_events_cache_write_allowed_for_value(Some(
            "true"
        )));
        assert!(!dashboard_token_events_cache_write_allowed_for_value(Some(
            "1"
        )));
        assert!(!dashboard_token_events_cache_write_allowed_for_value(Some(
            " 1 "
        )));
    }
}

fn dashboard_token_events_profile(
    stage: &str,
    phase: &str,
    elapsed_ms: Option<u128>,
    details: &str,
) {
    if !dashboard_token_events_profile_enabled() {
        return;
    }
    match elapsed_ms {
        Some(elapsed_ms) => eprintln!(
            "[amai-continuity-profile] stage=dashboard_token_events.{stage} phase={phase} elapsed_ms={elapsed_ms} {details}"
        ),
        None => eprintln!(
            "[amai-continuity-profile] stage=dashboard_token_events.{stage} phase={phase} {details}"
        ),
    }
}

async fn load_raw_events(
    db: &Client,
    snapshot_kinds: &[&str],
    limit: Option<i64>,
) -> Result<Vec<TokenBudgetEvent>> {
    Ok(load_raw_events_with_row_count(db, snapshot_kinds, limit)
        .await?
        .0)
}

async fn load_raw_events_with_row_count(
    db: &Client,
    snapshot_kinds: &[&str],
    limit: Option<i64>,
) -> Result<(Vec<TokenBudgetEvent>, usize)> {
    let query_started = std::time::Instant::now();
    dashboard_token_events_profile(
        "raw_rows_query",
        "started",
        None,
        &format!(
            "snapshot_kinds={} limit={} mode=stream",
            snapshot_kinds.len(),
            limit.map_or_else(|| "none".to_string(), |value| value.to_string())
        ),
    );
    dashboard_token_events_profile("raw_rows_parse", "started", None, "mode=stream");
    let mut events = Vec::new();
    let mut parse_elapsed = std::time::Duration::ZERO;
    let row_count =
        postgres::visit_observability_snapshots_by_kinds(db, snapshot_kinds, limit, |row| {
            let parse_started = std::time::Instant::now();
            let parsed_event = parse_snapshot_event(&row);
            parse_elapsed += parse_started.elapsed();
            if let Some(event) = parsed_event? {
                events.push(event);
            }
            Ok(())
        })
        .await?;
    let total_elapsed = query_started.elapsed();
    let query_elapsed = total_elapsed.saturating_sub(parse_elapsed);
    dashboard_token_events_profile(
        "raw_rows_query",
        "completed",
        Some(query_elapsed.as_millis()),
        &format!("rows={row_count} mode=stream"),
    );
    dashboard_token_events_profile(
        "raw_rows_parse",
        "completed",
        Some(parse_elapsed.as_millis()),
        &format!("rows={row_count} events={} mode=stream", events.len()),
    );
    Ok((events, row_count))
}

async fn load_raw_events_with_summary(
    db: &Client,
    snapshot_kinds: &[&str],
) -> Result<(
    Vec<TokenBudgetEvent>,
    Vec<postgres::ObservabilitySnapshotKindSummary>,
)> {
    let query_started = std::time::Instant::now();
    dashboard_token_events_profile(
        "raw_rows_query",
        "started",
        None,
        &format!(
            "snapshot_kinds={} limit=none mode=stream-with-summary",
            snapshot_kinds.len()
        ),
    );
    dashboard_token_events_profile(
        "raw_rows_parse",
        "started",
        None,
        "mode=stream-with-summary",
    );
    let mut events = Vec::new();
    let mut parse_elapsed = std::time::Duration::ZERO;
    let (row_count, summary) =
        postgres::visit_token_event_snapshots_with_summary(db, snapshot_kinds, |row| {
            let parse_started = std::time::Instant::now();
            let parsed_event = parse_snapshot_event(&row);
            parse_elapsed += parse_started.elapsed();
            if let Some(event) = parsed_event? {
                events.push(event);
            }
            Ok(())
        })
        .await?;
    let total_elapsed = query_started.elapsed();
    let query_elapsed = total_elapsed.saturating_sub(parse_elapsed);
    dashboard_token_events_profile(
        "raw_rows_query",
        "completed",
        Some(query_elapsed.as_millis()),
        &format!("rows={row_count} mode=stream-with-summary"),
    );
    dashboard_token_events_profile(
        "raw_rows_parse",
        "completed",
        Some(parse_elapsed.as_millis()),
        &format!(
            "rows={row_count} events={} summary_kinds={} mode=stream-with-summary",
            events.len(),
            summary.len()
        ),
    );
    Ok((events, summary))
}

#[derive(Debug)]
struct DashboardTokenEventSnapshotChanged;

impl std::fmt::Display for DashboardTokenEventSnapshotChanged {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("token-event metadata changed while the payload snapshot was loading")
    }
}

impl std::error::Error for DashboardTokenEventSnapshotChanged {}

async fn load_recent_raw_events_with_summary(
    db: &Client,
    snapshot_kinds: &[&str],
    recent_limit: i64,
) -> Result<(
    Vec<TokenBudgetEvent>,
    usize,
    usize,
    Vec<postgres::ObservabilitySnapshotKindSummary>,
)> {
    let query_started = std::time::Instant::now();
    dashboard_token_events_profile(
        "raw_rows_query",
        "started",
        None,
        &format!(
            "snapshot_kinds={} recent_limit={} mode=stream-metadata-with-recent-payloads",
            snapshot_kinds.len(),
            recent_limit
        ),
    );
    let mut ranked_events = Vec::<(i64, TokenBudgetEvent)>::new();
    let mut parse_elapsed = std::time::Duration::ZERO;
    let (source_rows, recent_rows, summary) =
        postgres::visit_token_event_metadata_with_recent_payloads(
            db,
            snapshot_kinds,
            recent_limit,
            |row, rank| {
                let parse_started = std::time::Instant::now();
                let parsed_event = parse_snapshot_event(&row);
                parse_elapsed += parse_started.elapsed();
                if let Some(event) = parsed_event? {
                    ranked_events.push((rank, event));
                }
                Ok(())
            },
        )
        .await?;
    // Reconstitute the legacy ORDER BY created_at DESC source order before the subsequent
    // stable ascending sort, so same-timestamp follow-up attribution keeps its established input
    // behavior. The rank is bounded by recent_limit; the summary scan has no payload vector.
    ranked_events.sort_by_key(|(rank, _)| *rank);
    let events = ranked_events
        .into_iter()
        .map(|(_, event)| event)
        .collect::<Vec<_>>();
    let total_elapsed = query_started.elapsed();
    let query_elapsed = total_elapsed.saturating_sub(parse_elapsed);
    dashboard_token_events_profile(
        "raw_rows_query",
        "completed",
        Some(query_elapsed.as_millis()),
        &format!(
            "source_rows={source_rows} recent_payload_rows={recent_rows} mode=stream-metadata-with-recent-payloads"
        ),
    );
    dashboard_token_events_profile(
        "raw_rows_parse",
        "completed",
        Some(parse_elapsed.as_millis()),
        &format!(
            "source_rows={source_rows} recent_events={} summary_kinds={} mode=stream-metadata-with-recent-payloads",
            events.len(),
            summary.len()
        ),
    );
    Ok((events, recent_rows, source_rows, summary))
}

pub(crate) fn filter_dashboard_token_events(
    raw_events: &[TokenBudgetEvent],
    include_verify_events: bool,
) -> Vec<TokenBudgetEvent> {
    filter_shadowed_live_events(raw_events, |event| {
        include_traffic_class_in_report(&event.traffic_class, include_verify_events)
            && !live_event_is_engineering_runtime_contamination(event)
            && !live_event_has_invalid_runtime_contract(event)
    })
}

/// Filter a report-owned vector in place. This avoids retaining the raw history and a second
/// cloned survivor vector at once on the main dashboard path.
pub(crate) fn filter_dashboard_token_events_owned(
    raw_events: Vec<TokenBudgetEvent>,
    include_verify_events: bool,
) -> Vec<TokenBudgetEvent> {
    filter_shadowed_live_events_owned(raw_events, |event| {
        include_traffic_class_in_report(&event.traffic_class, include_verify_events)
            && !live_event_is_engineering_runtime_contamination(event)
            && !live_event_has_invalid_runtime_contract(event)
    })
}

pub(crate) fn filter_cached_dashboard_token_events(
    raw_events: std::sync::Arc<Vec<TokenBudgetEvent>>,
    include_verify_events: bool,
) -> Vec<TokenBudgetEvent> {
    match std::sync::Arc::try_unwrap(raw_events) {
        Ok(owned_events) => {
            filter_dashboard_token_events_owned(owned_events, include_verify_events)
        }
        // Read-only mode may retain an Arc in the process cache. Avoid cloning another full raw
        // vector in that case; produce just the admitted output from the borrowed cache instead.
        Err(shared_events) => {
            filter_dashboard_token_events(shared_events.as_slice(), include_verify_events)
        }
    }
}

/// Load a sorted, admitted, follow-up-reconciled event history. Same-signature active report
/// callers share the same Arc; the process registry stores only Weak references, so this does not
/// pin lifetime history once the final report releases it.
pub(crate) async fn load_dashboard_token_events_shared(
    db: &Client,
    repo_root: &Path,
    include_verify_events: bool,
    session_gap_ms: i64,
) -> Result<std::sync::Arc<Vec<TokenBudgetEvent>>> {
    let snapshot_kinds = dashboard_event_snapshot_kinds(include_verify_events);
    let summary_started = std::time::Instant::now();
    dashboard_token_events_profile(
        "snapshot_kind_summary",
        "started",
        None,
        &format!("snapshot_kinds={}", snapshot_kinds.len()),
    );
    let summary = postgres::summarize_observability_snapshots_by_kinds(db, snapshot_kinds).await?;
    dashboard_token_events_profile(
        "snapshot_kind_summary",
        "completed",
        Some(summary_started.elapsed().as_millis()),
        &format!("summary_rows={}", summary.len()),
    );
    load_dashboard_token_events_with_summary_shared(
        db,
        repo_root,
        include_verify_events,
        snapshot_kinds,
        &summary,
        session_gap_ms,
    )
    .await
}

pub(crate) async fn load_dashboard_token_events_with_summary_shared(
    db: &Client,
    repo_root: &Path,
    include_verify_events: bool,
    snapshot_kinds: &[&str],
    summary: &[postgres::ObservabilitySnapshotKindSummary],
    session_gap_ms: i64,
) -> Result<std::sync::Arc<Vec<TokenBudgetEvent>>> {
    let mut current_summary = summary.to_vec();
    let mut snapshot_change_retries = 0_u8;

    loop {
        let invalidation_epoch_ms = current_dashboard_token_events_invalidation_epoch_ms(repo_root);
        let signature = dashboard_token_events_signature(
            snapshot_kinds,
            &current_summary,
            invalidation_epoch_ms,
        );

        if let Some(events) =
            super::dashboard_event_cache_runtime::cached_dashboard_token_events_report_events(
                repo_root,
                snapshot_kinds,
                &signature,
                session_gap_ms,
            )
        {
            if current_dashboard_token_events_invalidation_epoch_ms(repo_root)
                == invalidation_epoch_ms
            {
                return Ok(events);
            }
            snapshot_change_retries = snapshot_change_retries.saturating_add(1);
            if snapshot_change_retries >= 3 {
                return Err(anyhow!(
                    "token-event invalidation changed during three cache lookups; refusing to return a stale report generation"
                ));
            }
            current_summary =
                postgres::summarize_observability_snapshots_by_kinds(db, snapshot_kinds).await?;
            continue;
        }

        let signature_started = std::time::Instant::now();
        dashboard_token_events_profile(
            "signature_and_cache_lookup",
            "started",
            None,
            &format!(
                "snapshot_kinds={} summary_rows={}",
                snapshot_kinds.len(),
                current_summary.len()
            ),
        );

        // The single-flight cell shares one normalization pass during initial loading. The weak
        // normalized-history cache lets active report builders share that Arc without pinning it
        // after their final reader exits.
        let load_cell = super::dashboard_event_cache_runtime::dashboard_token_events_load_cell(
            repo_root,
            snapshot_kinds,
            &signature,
            session_gap_ms,
        );
        let load_result = load_cell
            .get_or_try_init(|| async {
                let raw_events = if let Some(raw_events) =
                    cached_dashboard_token_events(repo_root, snapshot_kinds, &signature)
                {
                    dashboard_token_events_profile(
                        "signature_and_cache_lookup",
                        "cache_hit",
                        Some(signature_started.elapsed().as_millis()),
                        &format!("events={}", raw_events.len()),
                    );
                    update_cached_dashboard_token_events_summary(
                        repo_root,
                        snapshot_kinds,
                        &signature,
                        &current_summary,
                        raw_events.as_slice(),
                    );
                    raw_events
                } else {
                    dashboard_token_events_profile(
                        "signature_and_cache_lookup",
                        "cache_miss",
                        Some(signature_started.elapsed().as_millis()),
                        "",
                    );

                    // Content COUNT/MAX/fingerprint and event payloads must come from the same
                    // SQL statement snapshot. A separate fingerprint query followed by a payload
                    // query can straddle commits (including A→B→A changes) and cache generation B
                    // under generation A's signature.
                    let (raw_events, loaded_summary) =
                        load_raw_events_with_summary(db, snapshot_kinds).await?;
                    let loaded_signature = dashboard_token_events_signature(
                        snapshot_kinds,
                        &loaded_summary,
                        invalidation_epoch_ms,
                    );
                    let invalidation_after_load =
                        current_dashboard_token_events_invalidation_epoch_ms(repo_root);
                    if loaded_signature != signature
                        || invalidation_after_load != invalidation_epoch_ms
                    {
                        return Err(anyhow::Error::new(DashboardTokenEventSnapshotChanged));
                    }

                    let store_started = std::time::Instant::now();
                    dashboard_token_events_profile(
                        "cache_store",
                        "started",
                        None,
                        &format!("events={}", raw_events.len()),
                    );
                    let raw_events = store_dashboard_token_events(
                        repo_root,
                        snapshot_kinds,
                        &signature,
                        &loaded_summary,
                        raw_events,
                    );
                    dashboard_token_events_profile(
                        "cache_store",
                        "completed",
                        Some(store_started.elapsed().as_millis()),
                        &format!("events={}", raw_events.len()),
                    );
                    raw_events
                };

                let filtered =
                    filter_cached_dashboard_token_events(raw_events, include_verify_events);
                let mut sorted = filtered;
                sorted.sort_by_key(|event| event.created_at_epoch_ms);
                let reconciled = reconcile_followup_recovery_owned(sorted, session_gap_ms);
                Ok::<_, anyhow::Error>(std::sync::Arc::new(reconciled))
            })
            .await;

        let shared_events = match load_result {
            Ok(events) => std::sync::Arc::clone(events),
            Err(error)
                if error
                    .downcast_ref::<DashboardTokenEventSnapshotChanged>()
                    .is_some() =>
            {
                snapshot_change_retries = snapshot_change_retries.saturating_add(1);
                dashboard_token_events_profile(
                    "snapshot_consistency",
                    "retry",
                    None,
                    &format!("attempt={snapshot_change_retries}"),
                );
                if snapshot_change_retries >= 3 {
                    return Err(anyhow!(
                        "token-event source kept changing during three cache refresh attempts; refusing to cache/report a mixed generation"
                    ));
                }
                current_summary =
                    postgres::summarize_observability_snapshots_by_kinds(db, snapshot_kinds)
                        .await?;
                continue;
            }
            Err(error) => return Err(error),
        };

        if current_dashboard_token_events_invalidation_epoch_ms(repo_root) != invalidation_epoch_ms
        {
            snapshot_change_retries = snapshot_change_retries.saturating_add(1);
            dashboard_token_events_profile(
                "snapshot_consistency",
                "retry",
                None,
                &format!("invalidation_attempt={snapshot_change_retries}"),
            );
            if snapshot_change_retries >= 3 {
                return Err(anyhow!(
                    "token-event invalidation changed during three report normalizations; refusing to return a stale report generation"
                ));
            }
            current_summary =
                postgres::summarize_observability_snapshots_by_kinds(db, snapshot_kinds).await?;
            continue;
        }

        super::dashboard_event_cache_runtime::store_dashboard_token_events_report_events(
            repo_root,
            snapshot_kinds,
            &signature,
            session_gap_ms,
            &shared_events,
        );
        return Ok(shared_events);
    }
}

pub(crate) fn recent_current_session_slice_complete(
    events: &[TokenBudgetEvent],
    fetched_rows: usize,
    limit: i64,
    session_gap_ms: i64,
) -> bool {
    if fetched_rows == 0 {
        return true;
    }
    if (fetched_rows as i64) < limit {
        return true;
    }
    let Some(latest) = events.last() else {
        return false;
    };
    if !latest.session_id.trim().is_empty() {
        // A session ID is not guaranteed to form one contiguous block: current_session_events
        // deliberately selects every admitted event with the latest explicit ID, even when older
        // events with that ID are separated by other sessions. A different ID within this tail
        // therefore cannot prove the 512-row slice complete; fall back to the full exact history.
        return false;
    }
    let session_events = current_session_events(events, session_gap_ms);
    if session_events.is_empty() {
        return false;
    }
    if session_events.len() == events.len() {
        return false;
    }
    let boundary_index = events.len().saturating_sub(session_events.len() + 1);
    let Some(boundary_event) = events.get(boundary_index) else {
        return false;
    };
    let Some(session_start_event) = session_events.first() else {
        return false;
    };
    session_start_event
        .created_at_epoch_ms
        .saturating_sub(boundary_event.created_at_epoch_ms)
        > session_gap_ms
}

pub(crate) async fn load_dashboard_current_session_events(
    db: &Client,
    repo_root: &Path,
    include_verify_events: bool,
    session_gap_ms: i64,
) -> Result<std::sync::Arc<Vec<TokenBudgetEvent>>> {
    let snapshot_kinds = dashboard_event_snapshot_kinds(include_verify_events);
    let summary = postgres::summarize_observability_snapshots_by_kinds(db, snapshot_kinds).await?;
    let invalidation_epoch_ms = current_dashboard_token_events_invalidation_epoch_ms(repo_root);
    let signature =
        dashboard_token_events_signature(snapshot_kinds, &summary, invalidation_epoch_ms);
    if let Some(events) =
        cached_dashboard_current_session_events(repo_root, &signature, session_gap_ms)
    {
        return Ok(events);
    }
    if let Some(report_events) =
        super::dashboard_event_cache_runtime::cached_dashboard_token_events_report_events(
            repo_root,
            snapshot_kinds,
            &signature,
            session_gap_ms,
        )
    {
        let events = std::sync::Arc::new(current_session_events(&report_events, session_gap_ms));
        store_dashboard_current_session_events(
            repo_root,
            &signature,
            session_gap_ms,
            std::sync::Arc::clone(&events),
        );
        return Ok(events);
    }
    if let Some(raw_events) = cached_dashboard_token_events(repo_root, snapshot_kinds, &signature) {
        // Keep the raw Arc alive while the shared report loader looks it up: persistent mode
        // stores only a Weak reference, and the loader upgrades it into the normalized-history
        // single-flight so other active report builders can reuse the same filtered history.
        let report_events = load_dashboard_token_events_with_summary_shared(
            db,
            repo_root,
            include_verify_events,
            snapshot_kinds,
            &summary,
            session_gap_ms,
        )
        .await?;
        drop(raw_events);
        let events = std::sync::Arc::new(current_session_events(&report_events, session_gap_ms));
        store_dashboard_current_session_events(
            repo_root,
            &signature,
            session_gap_ms,
            std::sync::Arc::clone(&events),
        );
        return Ok(events);
    }
    // This statement computes the full source fingerprint and fetches only the newest bounded
    // payload slice from one MVCC snapshot. The summary returned here, not the preceding summary
    // query, owns the current-session cache signature.
    let (raw_recent_events, recent_payload_rows, _source_rows, recent_summary) =
        load_recent_raw_events_with_summary(
            db,
            snapshot_kinds,
            DASHBOARD_CURRENT_SESSION_RECENT_EVENTS_LIMIT,
        )
        .await?;
    let recent_invalidation_epoch_ms =
        current_dashboard_token_events_invalidation_epoch_ms(repo_root);
    let recent_signature = dashboard_token_events_signature(
        snapshot_kinds,
        &recent_summary,
        recent_invalidation_epoch_ms,
    );
    let source_generation_changed = recent_signature != signature;

    let mut recent_events =
        filter_dashboard_token_events(&raw_recent_events, include_verify_events);
    recent_events.sort_by_key(|event| event.created_at_epoch_ms);
    let recent_events = reconcile_followup_recovery_owned(recent_events, session_gap_ms);
    if !source_generation_changed
        && recent_current_session_slice_complete(
            &recent_events,
            recent_payload_rows,
            DASHBOARD_CURRENT_SESSION_RECENT_EVENTS_LIMIT,
            session_gap_ms,
        )
    {
        let events = std::sync::Arc::new(current_session_events(&recent_events, session_gap_ms));
        store_dashboard_current_session_events(
            repo_root,
            &recent_signature,
            session_gap_ms,
            std::sync::Arc::clone(&events),
        );
        return Ok(events);
    }

    // Either the source changed since the first signature check, or this recent slice cannot
    // prove the whole exact session. Load the full report history using the summary paired with
    // this statement snapshot; the shared loader rechecks its payload+fingerprint statement before
    // caching to reject another concurrent generation change.
    let report_events = load_dashboard_token_events_with_summary_shared(
        db,
        repo_root,
        include_verify_events,
        snapshot_kinds,
        &recent_summary,
        session_gap_ms,
    )
    .await?;
    let events = std::sync::Arc::new(current_session_events(&report_events, session_gap_ms));
    store_dashboard_current_session_events(
        repo_root,
        &recent_signature,
        session_gap_ms,
        std::sync::Arc::clone(&events),
    );
    Ok(events)
}

pub(crate) fn dashboard_token_events_signature(
    snapshot_kinds: &[&str],
    summary: &[postgres::ObservabilitySnapshotKindSummary],
    invalidation_epoch_ms: i64,
) -> String {
    let payload = json!({
        "snapshot_kinds": snapshot_kinds,
        "invalidation_epoch_ms": invalidation_epoch_ms,
        "summary": summary
            .iter()
            .map(|item| {
                json!({
                    "snapshot_kind": item.snapshot_kind,
                    "snapshots_count": item.snapshots_count,
                    "latest_created_at_epoch_ms": item.latest_created_at_epoch_ms,
                    "content_fingerprint": item.content_fingerprint,
                })
            })
            .collect::<Vec<_>>(),
    });
    hex_sha256(&serde_json::to_vec(&payload).unwrap_or_else(|_| payload.to_string().into_bytes()))
}

#[cfg(test)]
pub(crate) fn dashboard_token_events_signature_from_summary(
    snapshot_kinds: &[&str],
    summary: &[postgres::ObservabilitySnapshotKindSummary],
) -> String {
    dashboard_token_events_signature(snapshot_kinds, summary, 0)
}

pub(crate) fn dashboard_working_state_metadata_signature(
    summary: &[postgres::ObservabilitySnapshotKindSummary],
) -> String {
    let payload = json!({
        "summary": summary
            .iter()
            .map(|item| {
                json!({
                    "snapshot_kind": item.snapshot_kind,
                    "snapshots_count": item.snapshots_count,
                    "latest_created_at_epoch_ms": item.latest_created_at_epoch_ms,
                })
            })
            .collect::<Vec<_>>(),
    });
    hex_sha256(&serde_json::to_vec(&payload).unwrap_or_else(|_| payload.to_string().into_bytes()))
}

pub(crate) fn cached_dashboard_working_state_metadata(
    signature: &str,
) -> Option<BTreeMap<String, WorkingStateContextPackMeta>> {
    let cache = DASHBOARD_WORKING_STATE_METADATA_CACHE.get_or_init(|| Mutex::new(None));
    let guard = cache.lock().ok()?;
    let entry = guard.as_ref()?;
    if entry.signature == signature {
        Some(entry.metadata.clone())
    } else {
        None
    }
}

pub(crate) fn store_dashboard_working_state_metadata(
    signature: &str,
    metadata: &BTreeMap<String, WorkingStateContextPackMeta>,
) {
    let cache = DASHBOARD_WORKING_STATE_METADATA_CACHE.get_or_init(|| Mutex::new(None));
    let Some(mut guard) = cache.lock().ok() else {
        return;
    };
    *guard = Some(DashboardWorkingStateMetadataCache {
        signature: signature.to_string(),
        metadata: metadata.clone(),
    });
}

pub(crate) fn filter_context_pack_metadata(
    metadata: &BTreeMap<String, WorkingStateContextPackMeta>,
    context_pack_ids: &BTreeSet<String>,
) -> BTreeMap<String, WorkingStateContextPackMeta> {
    context_pack_ids
        .iter()
        .filter_map(|context_pack_id| {
            metadata
                .get(context_pack_id)
                .cloned()
                .map(|item| (context_pack_id.clone(), item))
        })
        .collect()
}

fn can_shadow_live_report_event(event: &TokenBudgetEvent) -> bool {
    if event.traffic_class == "live" {
        return false;
    }
    event.source_kind.starts_with("proof_")
        || event.source_kind.starts_with("verify_")
        || event.source_kind.starts_with("benchmark_")
        || event.payload_origin == "operator_source_kind_rewrite"
}

fn live_event_is_engineering_runtime_contamination(event: &TokenBudgetEvent) -> bool {
    if event.traffic_class != "live" {
        return false;
    }
    if event.source_kind.starts_with("live_proof_") {
        return true;
    }
    if event.source_kind.starts_with("live_matrix_turn_")
        || event.source_kind.starts_with("live_art_continuity_")
        || event.source_kind.starts_with("live_debug_art_probe")
    {
        return true;
    }
    if event.project.starts_with("proof_") || event.project.starts_with("proofshape_") {
        return true;
    }
    if event.project.starts_with("proof_shape_") {
        return true;
    }
    let thread_id = event.thread_id.as_deref().unwrap_or_default().trim();
    if thread_id.starts_with("proof-")
        || thread_id.starts_with("proof_")
        || thread_id.starts_with("matrix-live-turn-")
        || thread_id.starts_with("art-live-turn-")
        || thread_id.starts_with("art-debug-")
        || thread_id.starts_with("debug-art-")
    {
        return true;
    }
    let turn_id = event.turn_id.as_deref().unwrap_or_default().trim();
    turn_id.starts_with("turn-proof-")
        || turn_id.starts_with("turn_proof_")
        || turn_id.starts_with("turn-art-")
}

fn live_event_has_invalid_runtime_contract(event: &TokenBudgetEvent) -> bool {
    event.traffic_class == "live"
        && event.source_kind == "live_context_pack"
        && matches!(
            event.payload_origin.as_str(),
            "context_pack_token_budget_v6"
                | "context_pack_token_budget_v7"
                | "context_pack_token_budget_v8"
                | "context_pack_token_budget_v9"
                | "context_pack_token_budget_v10"
                | "context_pack_token_budget_v11"
                | "context_pack_token_budget_v13"
                | "context_pack_token_budget_v12"
        )
        && event.retrieval_scope_signature.is_none()
}

#[derive(Clone, Copy)]
struct JoinedEventKey<'a> {
    parts: [&'a str; 6],
    part_count: usize,
}

impl<'a> JoinedEventKey<'a> {
    fn live_usage(event: &'a TokenBudgetEvent) -> Option<Self> {
        if event.traffic_class != "live" {
            return None;
        }
        let event_id = event.event_id.trim();
        if event_id.is_empty() {
            return None;
        }
        Some(Self {
            parts: [
                &event.project,
                &event.namespace,
                &event.agent_scope,
                &event.measurement_scope,
                &event.source_kind,
                event_id,
            ],
            part_count: 6,
        })
    }

    fn shadow(event: &'a TokenBudgetEvent) -> Option<Self> {
        let correlation_id = event.correlation_id.trim();
        if correlation_id.is_empty() {
            return None;
        }
        Some(Self {
            parts: [
                &event.project,
                &event.namespace,
                &event.agent_scope,
                &event.measurement_scope,
                correlation_id,
                "",
            ],
            part_count: 5,
        })
    }

    fn joined_len(&self) -> usize {
        self.parts[..self.part_count]
            .iter()
            .map(|part| part.len())
            .sum::<usize>()
            .saturating_add(self.part_count.saturating_sub(1))
    }

    fn joined_bytes(self) -> JoinedEventKeyBytes<'a> {
        JoinedEventKeyBytes {
            key: self,
            part_index: 0,
            byte_index: 0,
        }
    }
}

struct JoinedEventKeyBytes<'a> {
    key: JoinedEventKey<'a>,
    part_index: usize,
    byte_index: usize,
}

impl Iterator for JoinedEventKeyBytes<'_> {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        while self.part_index < self.key.part_count {
            let bytes = self.key.parts[self.part_index].as_bytes();
            if self.byte_index < bytes.len() {
                let byte = bytes[self.byte_index];
                self.byte_index += 1;
                return Some(byte);
            }
            if self.part_index + 1 < self.key.part_count {
                self.part_index += 1;
                self.byte_index = 0;
                return Some(b':');
            }
            self.part_index = self.key.part_count;
        }
        None
    }
}

impl PartialEq for JoinedEventKey<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.joined_bytes().eq(other.joined_bytes())
    }
}

impl Eq for JoinedEventKey<'_> {}

impl std::hash::Hash for JoinedEventKey<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_usize(self.joined_len());
        for index in 0..self.part_count {
            if index > 0 {
                state.write(b":");
            }
            state.write(self.parts[index].as_bytes());
        }
    }
}

#[cfg(test)]
pub(crate) fn suppress_shadowed_live_events(events: &[TokenBudgetEvent]) -> Vec<TokenBudgetEvent> {
    filter_shadowed_live_events(events, |_| true)
}

type EventShadowMaps<'a> = (
    std::collections::HashMap<JoinedEventKey<'a>, usize>,
    std::collections::HashMap<JoinedEventKey<'a>, usize>,
);

fn dashboard_event_shadow_maps(events: &[TokenBudgetEvent]) -> EventShadowMaps<'_> {
    // Keys borrow fields already stored in events instead of allocating a formatted String
    // for every version index. JoinedEventKey deliberately compares the virtual colon-joined
    // byte sequence, so delimiter edge cases retain the legacy String-key behavior exactly.
    let mut newest_shadow_by_key = std::collections::HashMap::<JoinedEventKey<'_>, usize>::new();
    let mut newest_live_by_usage_identity =
        std::collections::HashMap::<JoinedEventKey<'_>, usize>::new();

    for (index, event) in events.iter().enumerate() {
        if let Some(key) = JoinedEventKey::live_usage(event) {
            match newest_live_by_usage_identity.entry(key) {
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(index);
                }
                std::collections::hash_map::Entry::Occupied(mut entry) => {
                    let prior_index = *entry.get();
                    if event_shadow_version_key(&events[prior_index])
                        < event_shadow_version_key(event)
                    {
                        entry.insert(index);
                    }
                }
            }
        }

        if !can_shadow_live_report_event(event) {
            continue;
        }
        let Some(key) = JoinedEventKey::shadow(event) else {
            continue;
        };
        match newest_shadow_by_key.entry(key) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(index);
            }
            std::collections::hash_map::Entry::Occupied(mut entry) => {
                let prior_index = *entry.get();
                if event_shadow_version_key(&events[prior_index]) < event_shadow_version_key(event)
                {
                    entry.insert(index);
                }
            }
        }
    }
    (newest_shadow_by_key, newest_live_by_usage_identity)
}

fn event_survives_shadowing(
    event_index: usize,
    events: &[TokenBudgetEvent],
    maps: &EventShadowMaps<'_>,
) -> bool {
    let event = &events[event_index];
    let (newest_shadow_by_key, newest_live_by_usage_identity) = maps;

    if let Some(key) = JoinedEventKey::live_usage(event) {
        if let Some(latest_index) = newest_live_by_usage_identity.get(&key)
            && event_shadow_version_key(&events[*latest_index]) > event_shadow_version_key(event)
        {
            return false;
        }
    }

    if event.traffic_class != "live" {
        return true;
    }
    let Some(key) = JoinedEventKey::shadow(event) else {
        return true;
    };
    let Some(shadow_index) = newest_shadow_by_key.get(&key) else {
        return true;
    };
    event_shadow_version_key(&events[*shadow_index]) < event_shadow_version_key(event)
}

fn filter_shadowed_live_events<F>(
    events: &[TokenBudgetEvent],
    mut include: F,
) -> Vec<TokenBudgetEvent>
where
    F: FnMut(&TokenBudgetEvent) -> bool,
{
    let maps = dashboard_event_shadow_maps(events);
    events
        .iter()
        .enumerate()
        .filter_map(|(index, event)| {
            (event_survives_shadowing(index, events, &maps) && include(event))
                .then(|| event.clone())
        })
        .collect()
}

fn filter_shadowed_live_events_owned<F>(
    mut events: Vec<TokenBudgetEvent>,
    mut include: F,
) -> Vec<TokenBudgetEvent>
where
    F: FnMut(&TokenBudgetEvent) -> bool,
{
    let maps = dashboard_event_shadow_maps(&events);
    let keep = events
        .iter()
        .enumerate()
        .map(|(index, event)| event_survives_shadowing(index, &events, &maps) && include(event))
        .collect::<Vec<_>>();
    // Drop all borrowed map keys before retain moves/drops any TokenBudgetEvent string fields.
    drop(maps);
    let mut index = 0;
    events.retain(|_| {
        let keep_event = keep[index];
        index += 1;
        keep_event
    });
    events
}

pub(crate) fn parse_snapshot_event(
    row: &ObservabilitySnapshotRecord,
) -> Result<Option<TokenBudgetEvent>> {
    let (node, fallback_source_kind) = match row.snapshot_kind.as_str() {
        "token_budget_event" => (&row.payload["token_budget_event"], None),
        "token_benchmark" => (
            &row.payload["token_benchmark"],
            Some("verify_token_benchmark_legacy"),
        ),
        _ => return Ok(None),
    };
    if !node.is_object() {
        return Ok(None);
    }
    let source_kind = node["source_kind"]
        .as_str()
        .or(fallback_source_kind)
        .unwrap_or("unknown")
        .to_string();
    let traffic_class =
        normalize_token_event_traffic_class(node["traffic_class"].as_str(), &source_kind);
    let project = node["project"]
        .as_str()
        .or_else(|| node["project_code"].as_str())
        .unwrap_or_default()
        .to_string();
    let namespace = node["namespace"]
        .as_str()
        .or_else(|| node["namespace_code"].as_str())
        .unwrap_or_default()
        .to_string();
    let query = node["query"].as_str().unwrap_or_default().to_string();
    let query_hash = node["query_hash"]
        .as_str()
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| hex_sha256(query.as_bytes()));
    let query_type = node["query_type"]
        .as_str()
        .filter(|value| !value.is_empty() && *value != "unknown")
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| derive_query_type(&query).to_string());
    let target_kind = node["target_kind"]
        .as_str()
        .filter(|value| !value.is_empty())
        .unwrap_or("unknown")
        .to_string();
    let baseline_hit_target = node["baseline_hit_target"].as_bool().unwrap_or(false);
    let amai_hit_target = node["amai_hit_target"].as_bool().unwrap_or(false);
    let cold_warm_state = node["cold_warm_state"]
        .as_str()
        .unwrap_or("unknown")
        .to_string();
    let baseline_strategy = node["baseline_strategy"]
        .as_str()
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| derive_baseline_strategy(&query_type).to_string());
    let retrieval_mode = node["retrieval_mode"].as_str().map(ToOwned::to_owned);
    let retrieval_scope_signature = node["retrieval_runtime"]["scope_signature"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let tokenizer = node["tokenizer"].as_str().unwrap_or_default().to_string();
    let latency_ms = node["latency_ms"].as_f64().unwrap_or(0.0);
    let event_id = node["event_id"]
        .as_str()
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("{}-{}", row.snapshot_kind, row.created_at_epoch_ms));
    let correlation_id = node["correlation_id"]
        .as_str()
        .map(ToOwned::to_owned)
        .or_else(|| node["context_pack_id"].as_str().map(ToOwned::to_owned))
        .unwrap_or_else(|| event_id.clone());
    let context_pack_id = node["context_pack_id"].as_str().map(ToOwned::to_owned);
    let thread_id = node["thread_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let turn_id = node["turn_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let agent_scope =
        normalize_token_event_agent_scope(node["agent_scope"].as_str(), &project, &namespace);
    let payload_origin = node["payload_origin"]
        .as_str()
        .unwrap_or("unknown")
        .to_string();
    let session_id = node["session_id"]
        .as_str()
        .map(ToOwned::to_owned)
        .unwrap_or_default();
    let rolling_window_profile = node["rolling_window_profile"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_default();
    let timestamp_utc = node["timestamp_utc"]
        .as_i64()
        .unwrap_or(row.created_at_epoch_ms);
    let occurred_at_epoch_ms = node["occurred_at_epoch_ms"]
        .as_i64()
        .unwrap_or(timestamp_utc);
    let ingested_at_epoch_ms = node["ingested_at_epoch_ms"]
        .as_i64()
        .unwrap_or(row.created_at_epoch_ms);
    let measurement_scope = node["measurement_scope"]
        .as_str()
        .unwrap_or("retrieval_lower_bound")
        .to_string();
    let usage_event_schema_version = node["contract"]["usage_event_schema_version"]
        .as_str()
        .unwrap_or("billing-usage-event-v0")
        .to_string();
    let settlement_statement_version = node["contract"]["settlement_statement_version"]
        .as_str()
        .unwrap_or("settlement-preview-v0")
        .to_string();
    let metering_event_schema_version = node["contract"]["metering_event_schema_version"]
        .as_str()
        .unwrap_or("token-budget-event-v1")
        .to_string();
    let usage_lifecycle_model_version = node["contract"]["usage_lifecycle_model_version"]
        .as_str()
        .unwrap_or("usage-lifecycle-v0")
        .to_string();
    let baseline_method_version = node["contract"]["baseline_method_version"]
        .as_str()
        .unwrap_or("retrieval-baseline-v0")
        .to_string();
    let quality_method_version = node["contract"]["quality_method_version"]
        .as_str()
        .unwrap_or("quality-gate-v0")
        .to_string();
    let coverage_model_version = node["contract"]["coverage_model_version"]
        .as_str()
        .unwrap_or("token-coverage-v0")
        .to_string();
    let metering_freshness_model_version = node["contract"]["metering_freshness_model_version"]
        .as_str()
        .unwrap_or("metering-freshness-v0")
        .to_string();
    let excluded_taxonomy_version = node["contract"]["excluded_taxonomy_version"]
        .as_str()
        .unwrap_or("token-excluded-usage-v0")
        .to_string();
    let dedup_contract_version = node["contract"]["dedup_contract_version"]
        .as_str()
        .unwrap_or("event-id-source-kind-v0")
        .to_string();
    let backfill_policy_version = node["contract"]["backfill_policy_version"]
        .as_str()
        .unwrap_or("report-only-backfill-v0")
        .to_string();
    let correction_policy_version = node["contract"]["correction_policy_version"]
        .as_str()
        .unwrap_or("report-only-correction-v0")
        .to_string();
    let freeze_close_policy_version = node["contract"]["freeze_close_policy_version"]
        .as_str()
        .unwrap_or("freeze-close-v0")
        .to_string();
    let late_arrival_policy_version = node["contract"]["late_arrival_policy_version"]
        .as_str()
        .unwrap_or("late-arrival-v0")
        .to_string();
    let dispute_policy_version = node["contract"]["dispute_policy_version"]
        .as_str()
        .unwrap_or("report-only-dispute-v0")
        .to_string();
    let settlement_lifecycle_model_version = node["contract"]["settlement_lifecycle_model_version"]
        .as_str()
        .unwrap_or("settlement-lifecycle-v0")
        .to_string();
    let statement_period_governance_version =
        node["contract"]["statement_period_governance_version"]
            .as_str()
            .unwrap_or("statement-period-governance-v0")
            .to_string();
    let adjustment_preview_model_version = node["contract"]["adjustment_preview_model_version"]
        .as_str()
        .unwrap_or("adjustment-preview-v0")
        .to_string();
    let adjustment_request_schema_version = node["contract"]["adjustment_request_schema_version"]
        .as_str()
        .unwrap_or("adjustment-request-v0")
        .to_string();
    let adjustment_registry_version = node["contract"]["adjustment_registry_version"]
        .as_str()
        .unwrap_or("adjustment-registry-v0")
        .to_string();
    let rate_card_binding_model_version = node["contract"]["rate_card_binding_model_version"]
        .as_str()
        .unwrap_or("rate-card-binding-v0")
        .to_string();
    let telemetry_surface_split_version = node["contract"]["telemetry_surface_split_version"]
        .as_str()
        .unwrap_or("tokenonomics-surface-split-v0")
        .to_string();
    let event_time_policy_version = node["contract"]["event_time_policy_version"]
        .as_str()
        .unwrap_or("client-visible-ingest-v0")
        .to_string();
    let billing_policy_version = node["contract"]["billing_policy_version"]
        .as_str()
        .unwrap_or("report-only-v0")
        .to_string();
    let suitability_model_version = node["contract"]["suitability_model_version"]
        .as_str()
        .unwrap_or("token-suitability-v0")
        .to_string();
    let billing_mode = node["contract"]["billing_mode"]
        .as_str()
        .unwrap_or("report_only")
        .to_string();
    let reconciliation_contract_version = node["contract"]["reconciliation_contract_version"]
        .as_str()
        .unwrap_or("provider-reconciliation-v0")
        .to_string();
    let margin_model_version = node["contract"]["margin_model_version"]
        .as_str()
        .unwrap_or("margin-view-v0")
        .to_string();
    let infra_cost_profile_version = node["contract"]["infra_cost_profile_version"]
        .as_str()
        .unwrap_or("unpriced-infra-v0")
        .to_string();
    let contractual_evidence_pack_version = node["contract"]["contractual_evidence_pack_version"]
        .as_str()
        .unwrap_or("contractual-evidence-pack-v0")
        .to_string();
    let rate_card_version = node["contract"]["rate_card_version"]
        .as_str()
        .unwrap_or("unpriced-v0")
        .to_string();
    let currency_profile = node["contract"]["currency_profile"]
        .as_str()
        .unwrap_or("unpriced")
        .to_string();
    let settlement_status = node["contract"]["settlement_status"]
        .as_str()
        .unwrap_or("unsettled_report_only")
        .to_string();
    let saved_tokens = json_path_u64(
        node,
        &["accounting", "projection", "savings", "saved_tokens"],
    )
    .or_else(|| node["savings"]["saved_tokens"].as_u64())
    .or_else(|| node["saved_tokens"].as_u64())
    .unwrap_or(0);
    let naive_tokens = json_path_u64(node, &["accounting", "raw", "baseline_tokens"])
        .or_else(|| node["naive_scope"]["tokens"].as_u64())
        .or_else(|| node["baseline_tokens"].as_u64())
        .or_else(|| node["naive_tokens"].as_u64())
        .unwrap_or(0);
    let context_tokens = json_path_u64(node, &["accounting", "raw", "delivered_tokens"])
        .or_else(|| node["context_pack_render"]["tokens"].as_u64())
        .or_else(|| node["delivered_tokens"].as_u64())
        .or_else(|| node["context_tokens"].as_u64())
        .unwrap_or(0);
    let recovery_tokens = json_path_u64(node, &["accounting", "raw", "recovery_tokens"])
        .or_else(|| node["recovery"]["recovery_tokens"].as_u64())
        .or_else(|| node["recovery_tokens"].as_u64())
        .unwrap_or(0);
    let effective_saved_tokens = json_path_i64(
        node,
        &[
            "accounting",
            "projection",
            "savings",
            "effective_saved_tokens",
        ],
    )
    .or_else(|| node["savings"]["effective_saved_tokens"].as_i64())
    .or_else(|| node["effective_saved_tokens"].as_i64())
    .unwrap_or_else(|| naive_tokens as i64 - (context_tokens as i64 + recovery_tokens as i64));
    let savings_factor = json_path_f64(
        node,
        &["accounting", "projection", "savings", "savings_factor"],
    )
    .or_else(|| node["savings"]["savings_factor"].as_f64())
    .or_else(|| node["savings_factor"].as_f64())
    .unwrap_or(0.0);
    let savings_percent = json_path_f64(
        node,
        &["accounting", "projection", "savings", "savings_percent"],
    )
    .or_else(|| node["savings"]["savings_percent"].as_f64())
    .or_else(|| node["gross_savings_pct"].as_f64())
    .or_else(|| node["savings_percent"].as_f64())
    .unwrap_or(0.0);
    let effective_savings_percent = json_path_f64(
        node,
        &[
            "accounting",
            "projection",
            "savings",
            "effective_savings_percent",
        ],
    )
    .or_else(|| node["savings"]["effective_savings_percent"].as_f64())
    .or_else(|| node["effective_savings_percent"].as_f64())
    .unwrap_or_else(|| percent_from_signed(effective_saved_tokens, naive_tokens));
    let quality_ok = json_path_bool(node, &["accounting", "policy", "quality", "quality_ok"])
        .or_else(|| node["quality"]["quality_ok"].as_bool())
        .or_else(|| node["quality_ok"].as_bool())
        .unwrap_or(false);
    let quality_score = json_path_f64(node, &["accounting", "policy", "quality", "quality_score"])
        .or_else(|| node["quality"]["quality_score"].as_f64())
        .or_else(|| node["quality_score"].as_f64())
        .unwrap_or(if quality_ok { 1.0 } else { 0.0 });
    let quality_method =
        json_path_string(node, &["accounting", "policy", "quality", "quality_method"])
            .or_else(|| {
                node["quality"]["quality_method"]
                    .as_str()
                    .map(ToOwned::to_owned)
            })
            .or_else(|| node["quality_method"].as_str().map(ToOwned::to_owned))
            .unwrap_or_else(|| {
                if node["quality"].is_object() {
                    "unknown".to_string()
                } else {
                    "legacy_unverified".to_string()
                }
            });
    let quality_tier = json_path_string(node, &["accounting", "policy", "quality", "quality_tier"])
        .or_else(|| {
            node["quality"]["quality_tier"]
                .as_str()
                .map(ToOwned::to_owned)
        })
        .or_else(|| node["quality_tier"].as_str().map(ToOwned::to_owned))
        .unwrap_or_else(|| "unknown".to_string());
    let head_hit_target = json_path_bool(
        node,
        &["accounting", "policy", "quality", "head_hit_target"],
    )
    .or_else(|| node["quality"]["head_hit_target"].as_bool())
    .or_else(|| node["head_hit_target"].as_bool())
    .unwrap_or(false);
    let needed_followup = json_path_bool(
        node,
        &["accounting", "policy", "followup", "needed_followup"],
    )
    .or_else(|| node["followup"]["needed_followup"].as_bool())
    .or_else(|| node["needed_followup"].as_bool())
    .unwrap_or(!quality_ok);
    let followup_count = json_path_u64(
        node,
        &["accounting", "policy", "followup", "followup_count"],
    )
    .or_else(|| node["followup"]["followup_count"].as_u64())
    .or_else(|| node["followup_count"].as_u64())
    .unwrap_or(0);
    let followup_of_event_id = json_path_string(
        node,
        &["accounting", "policy", "followup", "followup_of_event_id"],
    )
    .or_else(|| {
        node["followup"]["followup_of_event_id"]
            .as_str()
            .map(ToOwned::to_owned)
    });
    let resolved_by_event_id = json_path_string(
        node,
        &["accounting", "policy", "followup", "resolved_by_event_id"],
    )
    .or_else(|| {
        node["followup"]["resolved_by_event_id"]
            .as_str()
            .map(ToOwned::to_owned)
    });
    let fallback_triggered = json_path_bool(
        node,
        &["accounting", "raw", "recovery", "fallback_triggered"],
    )
    .or_else(|| node["recovery"]["fallback_triggered"].as_bool())
    .or_else(|| node["fallback_triggered"].as_bool())
    .unwrap_or(false);
    let fallback_count = json_path_u64(node, &["accounting", "raw", "recovery", "fallback_count"])
        .or_else(|| node["recovery"]["fallback_count"].as_u64())
        .or_else(|| node["fallback_count"].as_u64())
        .unwrap_or(0);
    let document_hits = json_path_u64(node, &["accounting", "raw", "shape", "document_hits"])
        .or_else(|| node["shape"]["document_hits"].as_u64())
        .or_else(|| node["document_hits"].as_u64())
        .unwrap_or(0);
    let symbol_hits_count = json_path_u64(node, &["accounting", "raw", "shape", "symbol_hits"])
        .or_else(|| node["shape"]["symbol_hits"].as_u64())
        .or_else(|| node["symbol_hits_count"].as_u64())
        .or_else(|| node["symbol_hits"].as_u64())
        .unwrap_or(0);
    let file_hits = json_path_u64(node, &["accounting", "raw", "shape", "file_hits"])
        .or_else(|| node["shape"]["file_hits"].as_u64())
        .or_else(|| node["file_hits"].as_u64())
        .unwrap_or(0);
    let sources_count = json_path_u64(node, &["accounting", "raw", "shape", "sources_count"])
        .or_else(|| node["shape"]["sources_count"].as_u64())
        .or_else(|| node["sources_count"].as_u64())
        .unwrap_or(0);
    let chunks_count = json_path_u64(node, &["accounting", "raw", "shape", "chunks_count"])
        .or_else(|| node["shape"]["chunks_count"].as_u64())
        .or_else(|| node["chunks_count"].as_u64())
        .unwrap_or(0);
    let pack_token_count = json_path_u64(node, &["accounting", "raw", "shape", "pack_token_count"])
        .or_else(|| node["shape"]["pack_token_count"].as_u64())
        .or_else(|| node["pack_token_count"].as_u64())
        .unwrap_or(context_tokens);
    let deduped_token_count =
        json_path_u64(node, &["accounting", "raw", "shape", "deduped_token_count"])
            .or_else(|| node["shape"]["deduped_token_count"].as_u64())
            .or_else(|| node["deduped_token_count"].as_u64())
            .unwrap_or(context_tokens);
    let client_prompt_tokens = json_path_u64(
        node,
        &[
            "accounting",
            "raw",
            "whole_cycle_observed",
            "client_prompt_tokens",
        ],
    )
    .or_else(|| node["whole_cycle_observed"]["client_prompt_tokens"].as_u64());
    let assistant_generation_tokens = json_path_u64(
        node,
        &[
            "accounting",
            "raw",
            "whole_cycle_observed",
            "assistant_generation_tokens",
        ],
    )
    .or_else(|| node["whole_cycle_observed"]["assistant_generation_tokens"].as_u64());
    let tool_overhead_tokens = json_path_u64(
        node,
        &[
            "accounting",
            "raw",
            "whole_cycle_observed",
            "tool_overhead_tokens",
        ],
    )
    .or_else(|| node["whole_cycle_observed"]["tool_overhead_tokens"].as_u64());
    let continuity_restore_tokens = json_path_u64(
        node,
        &[
            "accounting",
            "raw",
            "whole_cycle_observed",
            "continuity_restore_tokens",
        ],
    )
    .or_else(|| node["whole_cycle_observed"]["continuity_restore_tokens"].as_u64());
    let tool_overhead_source = node["whole_cycle_observed_source"]["tool_overhead"]
        .as_object()
        .map(|_| node["whole_cycle_observed_source"]["tool_overhead"].clone());
    let pre_amai_baseline_source = node["pre_amai_baseline_source"]
        .as_object()
        .map(|_| node["pre_amai_baseline_source"].clone());

    Ok(Some(TokenBudgetEvent {
        snapshot_id: Some(row.snapshot_id),
        created_at_epoch_ms: row.created_at_epoch_ms,
        event_id,
        correlation_id,
        context_pack_id,
        thread_id,
        turn_id,
        agent_scope,
        payload_origin,
        session_id,
        rolling_window_profile,
        timestamp_utc,
        occurred_at_epoch_ms,
        ingested_at_epoch_ms,
        snapshot_kind: row.snapshot_kind.clone(),
        source_kind,
        traffic_class,
        measurement_scope,
        usage_event_schema_version,
        settlement_statement_version,
        metering_event_schema_version,
        usage_lifecycle_model_version,
        baseline_method_version,
        quality_method_version,
        coverage_model_version,
        metering_freshness_model_version,
        excluded_taxonomy_version,
        dedup_contract_version,
        backfill_policy_version,
        correction_policy_version,
        freeze_close_policy_version,
        late_arrival_policy_version,
        dispute_policy_version,
        settlement_lifecycle_model_version,
        statement_period_governance_version,
        adjustment_preview_model_version,
        adjustment_request_schema_version,
        adjustment_registry_version,
        rate_card_binding_model_version,
        telemetry_surface_split_version,
        event_time_policy_version,
        billing_policy_version,
        suitability_model_version,
        billing_mode,
        reconciliation_contract_version,
        margin_model_version,
        infra_cost_profile_version,
        contractual_evidence_pack_version,
        rate_card_version,
        currency_profile,
        settlement_status,
        project,
        namespace,
        query,
        query_hash,
        query_type,
        target_kind,
        baseline_hit_target,
        amai_hit_target,
        cold_warm_state,
        baseline_strategy,
        retrieval_mode,
        retrieval_scope_signature,
        tokenizer,
        latency_ms,
        saved_tokens,
        naive_tokens,
        context_tokens,
        recovery_tokens,
        effective_saved_tokens,
        savings_factor,
        savings_percent,
        effective_savings_percent,
        quality_ok,
        quality_score,
        quality_method,
        quality_tier,
        head_hit_target,
        needed_followup,
        followup_count,
        followup_of_event_id,
        resolved_by_event_id,
        fallback_triggered,
        fallback_count,
        document_hits,
        symbol_hits_count,
        file_hits,
        sources_count,
        chunks_count,
        pack_token_count,
        deduped_token_count,
        client_prompt_tokens,
        assistant_generation_tokens,
        tool_overhead_tokens,
        continuity_restore_tokens,
        tool_overhead_source,
        pre_amai_baseline_source,
    }))
}

pub(crate) fn needs_live_reverification(payload: &Value) -> bool {
    let node = &payload["token_budget_event"];
    if !node.is_object() {
        return false;
    }
    let source_kind = node["source_kind"].as_str().unwrap_or_default();
    let traffic_class =
        normalize_token_event_traffic_class(node["traffic_class"].as_str(), source_kind);
    if traffic_class != "live" {
        return false;
    }
    let quality_method = node["quality"]["quality_method"]
        .as_str()
        .unwrap_or_default();
    let quality_ok = node["quality"]["quality_ok"].as_bool().unwrap_or(false);
    let needs_shape_upgrade = node["target_kind"]
        .as_str()
        .map(|value| value.is_empty() || value == "unknown")
        .unwrap_or(true)
        || node.get("latency_ms").is_none()
        || node["quality"].get("quality_tier").is_none()
        || node["quality"].get("head_hit_target").is_none()
        || node["shape"].get("pack_token_count").is_none()
        || node["shape"].get("deduped_token_count").is_none()
        || node["followup"].is_null()
        || node["shape"].get("file_hits").is_none();
    quality_method == "legacy_unverified"
        || (quality_method.is_empty() && !quality_ok)
        || needs_shape_upgrade
}

pub(crate) fn matches_token_ledger_repair_selector(
    event: &TokenBudgetEvent,
    request: &TokenLedgerRepairRequest,
) -> bool {
    if request
        .project
        .as_deref()
        .is_some_and(|expected| event.project != expected)
    {
        return false;
    }
    if request
        .project_prefix
        .as_deref()
        .is_some_and(|prefix| !event.project.starts_with(prefix))
    {
        return false;
    }
    if request
        .namespace
        .as_deref()
        .is_some_and(|expected| event.namespace != expected)
    {
        return false;
    }
    if request
        .source_kind
        .as_deref()
        .is_some_and(|expected| event.source_kind != expected)
    {
        return false;
    }
    if request
        .correlation_id
        .as_deref()
        .is_some_and(|expected| event.correlation_id != expected)
    {
        return false;
    }
    true
}

pub(crate) fn rewrite_token_ledger_source_kind_payload(
    row: &ObservabilitySnapshotRecord,
    rewrite_source_kind: &str,
    repair_reason: &str,
) -> Result<Option<Value>> {
    let mut updated = row.payload.clone();
    let root = updated
        .as_object_mut()
        .ok_or_else(|| anyhow!("token budget payload root is not an object"))?;
    let node = root
        .get_mut("token_budget_event")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| anyhow!("token budget payload missing token_budget_event"))?;
    let previous_source_kind = node
        .get("source_kind")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string();
    let previous_traffic_class = node
        .get("traffic_class")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| derive_traffic_class(&previous_source_kind));
    let rewritten_traffic_class = derive_traffic_class(rewrite_source_kind);
    if previous_source_kind == rewrite_source_kind
        && previous_traffic_class == rewritten_traffic_class
    {
        return Ok(None);
    }

    let event_id = node
        .get("event_id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let correlation_id = node
        .get("correlation_id")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| {
            node.get("context_pack_id")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| event_id.clone());
    let payload_origin = if rewritten_traffic_class == "live" {
        "context_pack_token_budget".to_string()
    } else {
        rewrite_source_kind.to_string()
    };
    node.insert(
        "source_kind".to_string(),
        Value::String(rewrite_source_kind.to_string()),
    );
    node.insert(
        "traffic_class".to_string(),
        Value::String(rewritten_traffic_class.clone()),
    );
    node.insert(
        "payload_origin".to_string(),
        Value::String(payload_origin.clone()),
    );
    node.insert(
        "usage_identity".to_string(),
        json!({
            "dedup_key": usage_dedup_key(rewrite_source_kind, &event_id),
            "idempotency_scope": "source_kind + event_id",
            "canonical_window_time_field": "occurred_at_epoch_ms",
            "event_id": event_id,
            "correlation_id": correlation_id,
        }),
    );
    let repair = ensure_nested_object(node, "repair")?;
    repair.insert(
        "operator_source_kind_rewrite".to_string(),
        json!({
            "repaired_at_utc": current_epoch_ms()?,
            "repair_reason": repair_reason,
            "previous_source_kind": previous_source_kind,
            "previous_traffic_class": previous_traffic_class,
            "rewritten_source_kind": rewrite_source_kind,
            "rewritten_traffic_class": rewritten_traffic_class,
            "rewritten_payload_origin": payload_origin,
        }),
    );
    let observability = ensure_nested_object(root, "_observability")?;
    observability.insert(
        "source_kind".to_string(),
        Value::String(rewrite_source_kind.to_string()),
    );

    let rebuilt = parse_snapshot_event(&ObservabilitySnapshotRecord {
        snapshot_id: row.snapshot_id,
        snapshot_kind: row.snapshot_kind.clone(),
        payload: updated.clone(),
        created_at_epoch_ms: row.created_at_epoch_ms,
    })?
    .ok_or_else(|| anyhow!("failed to rebuild token budget event after source kind rewrite"))?;
    let node = updated["token_budget_event"]
        .as_object_mut()
        .ok_or_else(|| anyhow!("token budget payload missing token_budget_event after rebuild"))?;
    node.insert(
        "usage_state".to_string(),
        json!({
            "lifecycle_status": usage_lifecycle_status(&rebuilt),
            "reporting_layer": usage_reporting_layer(&rebuilt),
            "included_in_verified_rollup": usage_excluded_reason_code(&rebuilt).is_none(),
            "excluded_reason_code": usage_excluded_reason_code(&rebuilt),
            "backfill_status": usage_backfill_status(&rebuilt),
            "settlement_status": rebuilt.settlement_status,
        }),
    );
    Ok(Some(updated))
}

pub(crate) fn usage_dedup_key(source_kind: &str, event_id: &str) -> String {
    format!("{source_kind}:{event_id}")
}

pub(crate) fn usage_excluded_reason_code(event: &TokenBudgetEvent) -> Option<&'static str> {
    if event.traffic_class != "live" {
        return Some("non_live_other");
    }
    if event.quality_ok {
        return None;
    }
    Some(excluded_event_code(event))
}

pub(crate) fn usage_lifecycle_status(event: &TokenBudgetEvent) -> &'static str {
    match usage_excluded_reason_code(event) {
        None => "verified_included",
        Some("quality_gate_failed") => "excluded_quality_gate_failed",
        Some("awaiting_followup_reconciliation") => "excluded_awaiting_followup_reconciliation",
        Some("legacy_unverified") => "excluded_legacy_unverified",
        Some(_) => "excluded_non_live",
    }
}

pub(crate) fn usage_reporting_layer(event: &TokenBudgetEvent) -> &'static str {
    if usage_excluded_reason_code(event).is_none() {
        "measured_non_billable"
    } else {
        "excluded"
    }
}

pub(crate) fn usage_backfill_status(event: &TokenBudgetEvent) -> &'static str {
    if event.traffic_class != "live" {
        "synthetic_ingest"
    } else if event.payload_origin == "reverified_live_context_pack" {
        "reverified_backfill"
    } else if event.metering_event_schema_version != default_metering_event_schema_version() {
        "legacy_ingest"
    } else {
        "live_ingest"
    }
}

pub(crate) fn json_path<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut current = value;
    for segment in path {
        current = current.get(*segment)?;
    }
    Some(current)
}

pub(crate) fn json_path_u64(value: &Value, path: &[&str]) -> Option<u64> {
    json_path(value, path).and_then(Value::as_u64)
}

pub(crate) fn json_path_i64(value: &Value, path: &[&str]) -> Option<i64> {
    json_path(value, path).and_then(Value::as_i64)
}

pub(crate) fn json_path_f64(value: &Value, path: &[&str]) -> Option<f64> {
    json_path(value, path).and_then(Value::as_f64)
}

pub(crate) fn json_path_bool(value: &Value, path: &[&str]) -> Option<bool> {
    json_path(value, path).and_then(Value::as_bool)
}

pub(crate) fn json_path_string(value: &Value, path: &[&str]) -> Option<String> {
    json_path(value, path)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
}

pub(crate) fn build_tokenomics_raw_section(
    baseline_tokens: u64,
    delivered_tokens: u64,
    recovery_tokens: u64,
    whole_cycle_observed: Value,
    recovery: Value,
    shape: Value,
) -> Value {
    json!({
        "baseline_tokens": baseline_tokens,
        "delivered_tokens": delivered_tokens,
        "recovery_tokens": recovery_tokens,
        "whole_cycle_observed": whole_cycle_observed,
        "recovery": recovery,
        "shape": shape,
    })
}

pub(crate) fn build_tokenomics_policy_section(quality: Value, followup: Value) -> Value {
    json!({
        "quality": quality,
        "followup": followup,
    })
}

pub(crate) fn build_tokenomics_projection_section(savings: Value) -> Value {
    json!({
        "savings": savings,
    })
}

pub(crate) fn build_tokenomics_accounting_json(
    raw: Value,
    policy: Value,
    projection: Value,
) -> Value {
    json!({
        "raw": raw,
        "policy": policy,
        "projection": projection,
    })
}

pub(crate) async fn reverify_live_event_payload(
    cfg: &AppConfig,
    db: &mut Client,
    measurement: &MeasurementConfig,
    contract: &TokenBudgetContractConfig,
    row: &ObservabilitySnapshotRecord,
) -> Result<Option<Value>> {
    let node = &row.payload["token_budget_event"];
    if !node.is_object() {
        return Ok(None);
    }

    let project = node["project"]
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| anyhow!("token event missing project"))?;
    let namespace = node["namespace"]
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| anyhow!("token event missing namespace"))?;
    let query = node["query"]
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| anyhow!("token event missing query"))?;

    let args = ContextPackArgs {
        project: project.to_string(),
        namespace: namespace.to_string(),
        query: query.to_string(),
        retrieval_mode: node["retrieval_mode"].as_str().map(ToOwned::to_owned),
        disable_cache: false,
        limit_documents: 5,
        limit_symbols: 8,
        limit_chunks: 8,
        limit_semantic_chunks: 8,
        at_epoch_ms: None,
        token_source_kind: "proof_reverify_context_pack".to_string(),
        client_prompt_tokens: None,
        assistant_generation_tokens: None,
        tool_overhead_tokens: None,
        continuity_restore_tokens: None,
    };

    let result =
        retrieval::execute_context_pack_capture_with_options(cfg, db, &args, false, false).await?;
    let source_kind = node["source_kind"]
        .as_str()
        .filter(|value| !value.is_empty())
        .unwrap_or("live_context_pack");
    let mut rebuilt = build_event_payload(
        &result.payload,
        measurement,
        contract,
        source_kind,
        "reverified_live_context_pack",
    )?;
    apply_reverification_metadata(&mut rebuilt, node, row.created_at_epoch_ms)?;
    Ok(Some(rebuilt))
}

pub(crate) fn apply_reverification_metadata(
    rebuilt_payload: &mut Value,
    original_node: &Value,
    fallback_timestamp_utc: i64,
) -> Result<()> {
    let target_kind_owned = rebuilt_payload["token_budget_event"]["target_kind"]
        .as_str()
        .unwrap_or("file")
        .to_string();
    let exact_hits = rebuilt_payload["retrieval"]["exact_documents"]
        .as_array()
        .map_or(0, Vec::len);
    let symbol_hits = rebuilt_payload["retrieval"]["symbol_hits"]
        .as_array()
        .map_or(0, Vec::len);
    let lexical_hits = rebuilt_payload["retrieval"]["lexical_chunks"]
        .as_array()
        .map_or(0, Vec::len);
    let semantic_hits = rebuilt_payload["retrieval"]["semantic_chunks"]
        .as_array()
        .map_or(0, Vec::len);
    let rebuilt_node = rebuilt_payload["token_budget_event"]
        .as_object_mut()
        .ok_or_else(|| anyhow!("rebuilt token event payload missing token_budget_event object"))?;

    let event_id = original_node["event_id"]
        .as_str()
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let timestamp_utc = original_node["timestamp_utc"]
        .as_i64()
        .unwrap_or(fallback_timestamp_utc);
    let source_kind = original_node["source_kind"]
        .as_str()
        .filter(|value| !value.is_empty())
        .unwrap_or("live_context_pack");
    let quality_ok = rebuilt_node
        .get("quality")
        .and_then(|value| value.get("quality_ok"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let reverified_at_utc = current_epoch_ms()?;

    rebuilt_node.insert("event_id".to_string(), Value::String(event_id));
    rebuilt_node.insert("timestamp_utc".to_string(), Value::from(timestamp_utc));
    rebuilt_node.insert(
        "source_kind".to_string(),
        Value::String(source_kind.to_string()),
    );
    rebuilt_node.insert(
        "traffic_class".to_string(),
        Value::String(derive_traffic_class(source_kind)),
    );
    rebuilt_node.insert(
        "payload_origin".to_string(),
        Value::String("reverified_live_context_pack".to_string()),
    );
    if let Some(quality) = rebuilt_node
        .get_mut("quality")
        .and_then(Value::as_object_mut)
    {
        let head_hit_target = quality
            .get("head_hit_target")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let answer_like_proxy = answer_like_from_counts(
            &target_kind_owned,
            head_hit_target,
            exact_hits,
            symbol_hits,
            lexical_hits,
            semantic_hits,
        );
        quality.insert(
            "quality_method".to_string(),
            Value::String(if quality_ok {
                if answer_like_proxy {
                    "reverified_answer_proxy".to_string()
                } else if head_hit_target {
                    "reverified_task_proxy".to_string()
                } else {
                    "reverified_retrieval_parity".to_string()
                }
            } else {
                "reverified_retrieval_miss".to_string()
            }),
        );
        quality.insert(
            "quality_tier".to_string(),
            Value::String(if quality_ok {
                if answer_like_proxy {
                    "answer_proxy".to_string()
                } else if head_hit_target {
                    "task_proxy".to_string()
                } else {
                    "retrieval".to_string()
                }
            } else {
                "partial".to_string()
            }),
        );
        quality.insert(
            "reverified_at_utc".to_string(),
            Value::from(reverified_at_utc),
        );
    }
    let (
        quality_ok_flat,
        quality_score_flat,
        quality_method_flat,
        quality_tier_flat,
        head_hit_target_flat,
    ) = rebuilt_node
        .get("quality")
        .and_then(Value::as_object)
        .map(|quality| {
            (
                quality
                    .get("quality_ok")
                    .and_then(Value::as_bool)
                    .unwrap_or(quality_ok),
                quality
                    .get("quality_score")
                    .and_then(Value::as_f64)
                    .unwrap_or(if quality_ok { 1.0 } else { 0.0 }),
                quality
                    .get("quality_method")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
                    .to_string(),
                quality
                    .get("quality_tier")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
                    .to_string(),
                quality
                    .get("head_hit_target")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            )
        })
        .unwrap_or((
            quality_ok,
            if quality_ok { 1.0 } else { 0.0 },
            "unknown".to_string(),
            "unknown".to_string(),
            false,
        ));
    rebuilt_node.insert("quality_ok".to_string(), Value::Bool(quality_ok_flat));
    rebuilt_node.insert("quality_score".to_string(), Value::from(quality_score_flat));
    rebuilt_node.insert(
        "quality_method".to_string(),
        Value::String(quality_method_flat),
    );
    rebuilt_node.insert("quality_tier".to_string(), Value::String(quality_tier_flat));
    rebuilt_node.insert(
        "head_hit_target".to_string(),
        Value::Bool(head_hit_target_flat),
    );
    let snapshot = Value::Object(rebuilt_node.clone());
    rebuilt_node.insert(
        "accounting".to_string(),
        build_tokenomics_accounting_json(
            build_tokenomics_raw_section(
                json_path_u64(&snapshot, &["naive_scope", "tokens"]).unwrap_or(0),
                json_path_u64(&snapshot, &["context_pack_render", "tokens"]).unwrap_or(0),
                json_path_u64(&snapshot, &["recovery", "recovery_tokens"]).unwrap_or(0),
                json_path(&snapshot, &["whole_cycle_observed"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
                json_path(&snapshot, &["recovery"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
                json_path(&snapshot, &["shape"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
            ),
            build_tokenomics_policy_section(
                json_path(&snapshot, &["quality"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
                json_path(&snapshot, &["followup"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
            ),
            build_tokenomics_projection_section(
                json_path(&snapshot, &["savings"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
            ),
        ),
    );
    rebuilt_node.insert(
        "reverification".to_string(),
        json!({
            "reverified_at_utc": reverified_at_utc,
            "previous_quality_method": original_node["quality"]["quality_method"]
                .as_str()
                .unwrap_or("missing"),
            "previous_quality_ok": original_node["quality"]["quality_ok"]
                .as_bool()
                .unwrap_or(false),
        }),
    );
    Ok(())
}

pub(crate) fn repair_legacy_token_event_payload(payload: &Value) -> Option<Value> {
    let mut updated = payload.clone();
    let node = updated.get_mut("token_budget_event")?;
    let object = node.as_object_mut()?;
    let source_kind = object
        .get("source_kind")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let query = object
        .get("query")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut changed = false;

    fn sync_alias(
        object: &mut serde_json::Map<String, Value>,
        changed: &mut bool,
        key: &str,
        value: Value,
    ) {
        if object.get(key) != Some(&value) {
            object.insert(key.to_string(), value);
            *changed = true;
        }
    }

    let query_type = derive_query_type(query).to_string();
    let baseline_strategy = derive_baseline_strategy(&query_type).to_string();
    sync_alias(
        object,
        &mut changed,
        "traffic_class",
        Value::String(derive_traffic_class(source_kind)),
    );
    sync_alias(
        object,
        &mut changed,
        "query_type",
        Value::String(query_type.clone()),
    );
    sync_alias(
        object,
        &mut changed,
        "baseline_strategy",
        Value::String(baseline_strategy),
    );
    if !object.contains_key("recovery") {
        object.insert(
            "recovery".to_string(),
            json!({
                "recovery_tokens": 0,
                "fallback_triggered": false,
                "fallback_count": 0
            }),
        );
        changed = true;
    }
    if !object.contains_key("shape") {
        object.insert(
            "shape".to_string(),
            json!({
                "sources_count": 0,
                "chunks_count": 0
            }),
        );
        changed = true;
    }
    if !object.contains_key("quality") {
        object.insert(
            "quality".to_string(),
            json!({
                "quality_ok": false,
                "quality_score": 0.0,
                "quality_method": "legacy_unverified",
                "quality_tier": "unverified",
                "head_hit_target": false
            }),
        );
        changed = true;
    }
    if !object.contains_key("followup") {
        let quality_ok = object
            .get("quality")
            .and_then(|value| value.get("quality_ok"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        object.insert(
            "followup".to_string(),
            json!({
                "needed_followup": !quality_ok,
                "followup_count": 0,
                "followup_of_event_id": Value::Null,
                "resolved_by_event_id": Value::Null
            }),
        );
        changed = true;
    }
    if !object.contains_key("whole_cycle_observed") {
        object.insert(
            "whole_cycle_observed".to_string(),
            json!({
                "client_prompt_tokens": Value::Null,
                "assistant_generation_tokens": Value::Null,
                "tool_overhead_tokens": Value::Null,
                "continuity_restore_tokens": Value::Null
            }),
        );
        changed = true;
    }
    let read_snapshot = Value::Object(object.clone());
    let naive_tokens = object
        .get("baseline_tokens")
        .and_then(Value::as_u64)
        .or_else(|| object.get("naive_tokens").and_then(Value::as_u64))
        .or_else(|| {
            object
                .get("naive_scope")
                .and_then(|value| value.get("tokens"))
                .and_then(Value::as_u64)
        })
        .or_else(|| json_path_u64(&read_snapshot, &["accounting", "raw", "baseline_tokens"]))
        .unwrap_or(0);
    let context_tokens = object
        .get("delivered_tokens")
        .and_then(Value::as_u64)
        .or_else(|| object.get("context_tokens").and_then(Value::as_u64))
        .or_else(|| {
            object
                .get("context_pack_render")
                .and_then(|value| value.get("tokens"))
                .and_then(Value::as_u64)
        })
        .or_else(|| json_path_u64(&read_snapshot, &["accounting", "raw", "delivered_tokens"]))
        .unwrap_or(0);
    let recovery_tokens = object
        .get("recovery_tokens")
        .and_then(Value::as_u64)
        .or_else(|| {
            object
                .get("recovery")
                .and_then(|value| value.get("recovery_tokens"))
                .and_then(Value::as_u64)
        })
        .or_else(|| json_path_u64(&read_snapshot, &["accounting", "raw", "recovery_tokens"]))
        .unwrap_or(0);
    let repair_quality_ok = object
        .get("quality_ok")
        .and_then(Value::as_bool)
        .or_else(|| {
            object
                .get("quality")
                .and_then(|value| value.get("quality_ok"))
                .and_then(Value::as_bool)
        })
        .or_else(|| {
            json_path_bool(
                &read_snapshot,
                &["accounting", "policy", "quality", "quality_ok"],
            )
        })
        .unwrap_or(false);
    let repair_quality_score = object
        .get("quality_score")
        .and_then(Value::as_f64)
        .or_else(|| {
            object
                .get("quality")
                .and_then(|value| value.get("quality_score"))
                .and_then(Value::as_f64)
        })
        .or_else(|| {
            json_path_f64(
                &read_snapshot,
                &["accounting", "policy", "quality", "quality_score"],
            )
        })
        .unwrap_or(if repair_quality_ok { 1.0 } else { 0.0 });
    let repair_quality_method = object
        .get("quality_method")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| {
            object
                .get("quality")
                .and_then(|value| value.get("quality_method"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .or_else(|| {
            json_path_string(
                &read_snapshot,
                &["accounting", "policy", "quality", "quality_method"],
            )
        })
        .unwrap_or_else(|| "legacy_unverified".to_string());
    let repair_quality_tier = object
        .get("quality_tier")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| {
            object
                .get("quality")
                .and_then(|value| value.get("quality_tier"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .or_else(|| {
            json_path_string(
                &read_snapshot,
                &["accounting", "policy", "quality", "quality_tier"],
            )
        })
        .unwrap_or_else(|| "unverified".to_string());
    let repair_head_hit_target = object
        .get("head_hit_target")
        .and_then(Value::as_bool)
        .or_else(|| {
            object
                .get("quality")
                .and_then(|value| value.get("head_hit_target"))
                .and_then(Value::as_bool)
        })
        .or_else(|| {
            json_path_bool(
                &read_snapshot,
                &["accounting", "policy", "quality", "head_hit_target"],
            )
        })
        .unwrap_or(false);
    let repair_needed_followup = object
        .get("needed_followup")
        .and_then(Value::as_bool)
        .or_else(|| {
            object
                .get("followup")
                .and_then(|value| value.get("needed_followup"))
                .and_then(Value::as_bool)
        })
        .or_else(|| {
            json_path_bool(
                &read_snapshot,
                &["accounting", "policy", "followup", "needed_followup"],
            )
        })
        .unwrap_or(!repair_quality_ok);
    let repair_followup_count = object
        .get("followup_count")
        .and_then(Value::as_u64)
        .or_else(|| {
            object
                .get("followup")
                .and_then(|value| value.get("followup_count"))
                .and_then(Value::as_u64)
        })
        .or_else(|| {
            json_path_u64(
                &read_snapshot,
                &["accounting", "policy", "followup", "followup_count"],
            )
        })
        .unwrap_or(0);
    let repair_followup_of_event_id = object
        .get("followup_of_event_id")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| {
            object
                .get("followup")
                .and_then(|value| value.get("followup_of_event_id"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .or_else(|| {
            json_path_string(
                &read_snapshot,
                &["accounting", "policy", "followup", "followup_of_event_id"],
            )
        });
    let repair_resolved_by_event_id = object
        .get("resolved_by_event_id")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| {
            object
                .get("followup")
                .and_then(|value| value.get("resolved_by_event_id"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .or_else(|| {
            json_path_string(
                &read_snapshot,
                &["accounting", "policy", "followup", "resolved_by_event_id"],
            )
        });
    let repair_fallback_triggered = object
        .get("fallback_triggered")
        .and_then(Value::as_bool)
        .or_else(|| {
            object
                .get("recovery")
                .and_then(|value| value.get("fallback_triggered"))
                .and_then(Value::as_bool)
        })
        .or_else(|| {
            json_path_bool(
                &read_snapshot,
                &["accounting", "raw", "recovery", "fallback_triggered"],
            )
        })
        .unwrap_or(false);
    let repair_fallback_count = object
        .get("fallback_count")
        .and_then(Value::as_u64)
        .or_else(|| {
            object
                .get("recovery")
                .and_then(|value| value.get("fallback_count"))
                .and_then(Value::as_u64)
        })
        .or_else(|| {
            json_path_u64(
                &read_snapshot,
                &["accounting", "raw", "recovery", "fallback_count"],
            )
        })
        .unwrap_or(0);
    let savings_factor = if context_tokens == 0 {
        naive_tokens as f64
    } else {
        naive_tokens as f64 / context_tokens as f64
    };
    let savings_percent = if naive_tokens == 0 {
        0.0
    } else {
        naive_tokens.saturating_sub(context_tokens) as f64 * 100.0 / naive_tokens as f64
    };
    let effective_saved_tokens =
        naive_tokens as i64 - (context_tokens as i64 + recovery_tokens as i64);
    let effective_savings_percent = percent_from_signed(effective_saved_tokens, naive_tokens);
    if let Some(savings) = object.get_mut("savings").and_then(Value::as_object_mut) {
        if !savings.contains_key("saved_tokens") {
            savings.insert(
                "saved_tokens".to_string(),
                Value::from(naive_tokens.saturating_sub(context_tokens)),
            );
            changed = true;
        }
        if !savings.contains_key("savings_factor") {
            savings.insert("savings_factor".to_string(), Value::from(savings_factor));
            changed = true;
        }
        if !savings.contains_key("savings_percent") {
            savings.insert("savings_percent".to_string(), Value::from(savings_percent));
            changed = true;
        }
        if !savings.contains_key("effective_saved_tokens") {
            savings.insert(
                "effective_saved_tokens".to_string(),
                Value::from(effective_saved_tokens),
            );
            changed = true;
        }
        if !savings.contains_key("effective_savings_percent") {
            savings.insert(
                "effective_savings_percent".to_string(),
                Value::from(effective_savings_percent),
            );
            changed = true;
        }
    } else {
        object.insert(
            "savings".to_string(),
            json!({
                "saved_tokens": naive_tokens.saturating_sub(context_tokens),
                "effective_saved_tokens": effective_saved_tokens,
                "savings_factor": savings_factor,
                "savings_percent": savings_percent,
                "effective_savings_percent": effective_savings_percent
            }),
        );
        changed = true;
    }

    fn sync_nested_map(
        object: &mut serde_json::Map<String, Value>,
        changed: &mut bool,
        key: &str,
        fields: &[(&str, Value)],
    ) {
        let slot = object
            .entry(key.to_string())
            .or_insert_with(|| Value::Object(serde_json::Map::new()));
        let nested = if let Some(nested) = slot.as_object_mut() {
            nested
        } else {
            *slot = Value::Object(serde_json::Map::new());
            *changed = true;
            slot.as_object_mut()
                .expect("nested object should be initialized")
        };
        for (field, value) in fields {
            if nested.get(*field) != Some(value) {
                nested.insert((*field).to_string(), value.clone());
                *changed = true;
            }
        }
    }

    sync_nested_map(
        object,
        &mut changed,
        "naive_scope",
        &[("tokens", Value::from(naive_tokens))],
    );
    sync_nested_map(
        object,
        &mut changed,
        "context_pack_render",
        &[("tokens", Value::from(context_tokens))],
    );
    sync_nested_map(
        object,
        &mut changed,
        "recovery",
        &[
            ("recovery_tokens", Value::from(recovery_tokens)),
            ("fallback_triggered", Value::Bool(repair_fallback_triggered)),
            ("fallback_count", Value::from(repair_fallback_count)),
        ],
    );
    sync_nested_map(
        object,
        &mut changed,
        "quality",
        &[
            ("quality_ok", Value::Bool(repair_quality_ok)),
            ("quality_score", Value::from(repair_quality_score)),
            (
                "quality_method",
                Value::String(repair_quality_method.clone()),
            ),
            ("quality_tier", Value::String(repair_quality_tier.clone())),
            ("head_hit_target", Value::Bool(repair_head_hit_target)),
        ],
    );
    sync_nested_map(
        object,
        &mut changed,
        "followup",
        &[
            ("needed_followup", Value::Bool(repair_needed_followup)),
            ("followup_count", Value::from(repair_followup_count)),
            (
                "followup_of_event_id",
                repair_followup_of_event_id
                    .clone()
                    .map(Value::String)
                    .unwrap_or(Value::Null),
            ),
            (
                "resolved_by_event_id",
                repair_resolved_by_event_id
                    .clone()
                    .map(Value::String)
                    .unwrap_or(Value::Null),
            ),
        ],
    );
    sync_nested_map(
        object,
        &mut changed,
        "savings",
        &[
            (
                "saved_tokens",
                Value::from(naive_tokens.saturating_sub(context_tokens)),
            ),
            (
                "effective_saved_tokens",
                Value::from(effective_saved_tokens),
            ),
            ("savings_factor", Value::from(savings_factor)),
            ("savings_percent", Value::from(savings_percent)),
            (
                "effective_savings_percent",
                Value::from(effective_savings_percent),
            ),
        ],
    );

    let snapshot = Value::Object(object.clone());
    let accounting = build_tokenomics_accounting_json(
        build_tokenomics_raw_section(
            json_path_u64(&snapshot, &["naive_scope", "tokens"]).unwrap_or(naive_tokens),
            json_path_u64(&snapshot, &["context_pack_render", "tokens"]).unwrap_or(context_tokens),
            json_path_u64(&snapshot, &["recovery", "recovery_tokens"]).unwrap_or(recovery_tokens),
            json_path(&snapshot, &["whole_cycle_observed"])
                .cloned()
                .unwrap_or_else(|| json!({})),
            json_path(&snapshot, &["recovery"])
                .cloned()
                .unwrap_or_else(|| json!({})),
            json_path(&snapshot, &["shape"])
                .cloned()
                .unwrap_or_else(|| json!({})),
        ),
        build_tokenomics_policy_section(
            json_path(&snapshot, &["quality"])
                .cloned()
                .unwrap_or_else(|| json!({})),
            json_path(&snapshot, &["followup"])
                .cloned()
                .unwrap_or_else(|| json!({})),
        ),
        build_tokenomics_projection_section(
            json_path(&snapshot, &["savings"])
                .cloned()
                .unwrap_or_else(|| json!({})),
        ),
    );
    if object.get("accounting") != Some(&accounting) {
        object.insert("accounting".to_string(), accounting);
        changed = true;
    }

    let quality_ok = object
        .get("quality")
        .and_then(|value| value.get("quality_ok"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let quality_score = object
        .get("quality")
        .and_then(|value| value.get("quality_score"))
        .and_then(Value::as_f64)
        .unwrap_or(if quality_ok { 1.0 } else { 0.0 });
    let quality_method = object
        .get("quality")
        .and_then(|value| value.get("quality_method"))
        .and_then(Value::as_str)
        .unwrap_or("legacy_unverified")
        .to_string();
    let quality_tier = object
        .get("quality")
        .and_then(|value| value.get("quality_tier"))
        .and_then(Value::as_str)
        .unwrap_or("unverified")
        .to_string();
    let head_hit_target = object
        .get("quality")
        .and_then(|value| value.get("head_hit_target"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    sync_alias(object, &mut changed, "quality_ok", Value::Bool(quality_ok));
    sync_alias(
        object,
        &mut changed,
        "quality_score",
        Value::from(quality_score),
    );
    sync_alias(
        object,
        &mut changed,
        "quality_method",
        Value::String(quality_method.clone()),
    );
    sync_alias(
        object,
        &mut changed,
        "quality_tier",
        Value::String(quality_tier.clone()),
    );
    sync_alias(
        object,
        &mut changed,
        "head_hit_target",
        Value::Bool(head_hit_target),
    );
    let needed_followup = object
        .get("followup")
        .and_then(|value| value.get("needed_followup"))
        .and_then(Value::as_bool)
        .unwrap_or(!quality_ok);
    let followup_count = object
        .get("followup")
        .and_then(|value| value.get("followup_count"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    sync_alias(
        object,
        &mut changed,
        "needed_followup",
        Value::Bool(needed_followup),
    );
    sync_alias(
        object,
        &mut changed,
        "followup_count",
        Value::from(followup_count),
    );
    sync_alias(
        object,
        &mut changed,
        "fallback_triggered",
        object
            .get("recovery")
            .and_then(|value| value.get("fallback_triggered"))
            .cloned()
            .unwrap_or(Value::Bool(false)),
    );
    sync_alias(
        object,
        &mut changed,
        "fallback_count",
        object
            .get("recovery")
            .and_then(|value| value.get("fallback_count"))
            .cloned()
            .unwrap_or(Value::from(0_u64)),
    );
    let followup_of_event_id = object
        .get("followup")
        .and_then(|value| value.get("followup_of_event_id"))
        .cloned();
    let resolved_by_event_id = object
        .get("followup")
        .and_then(|value| value.get("resolved_by_event_id"))
        .cloned();
    if let Some(value) = followup_of_event_id
        && object.get("followup_of_event_id") != Some(&value)
    {
        object.insert("followup_of_event_id".to_string(), value);
        changed = true;
    }
    if let Some(value) = resolved_by_event_id
        && object.get("resolved_by_event_id") != Some(&value)
    {
        object.insert("resolved_by_event_id".to_string(), value);
        changed = true;
    }

    sync_alias(
        object,
        &mut changed,
        "baseline_tokens",
        Value::from(naive_tokens),
    );
    sync_alias(
        object,
        &mut changed,
        "naive_tokens",
        Value::from(naive_tokens),
    );
    sync_alias(
        object,
        &mut changed,
        "delivered_tokens",
        Value::from(context_tokens),
    );
    sync_alias(
        object,
        &mut changed,
        "context_tokens",
        Value::from(context_tokens),
    );
    sync_alias(
        object,
        &mut changed,
        "saved_tokens",
        Value::from(naive_tokens.saturating_sub(context_tokens)),
    );
    sync_alias(
        object,
        &mut changed,
        "recovery_tokens",
        Value::from(recovery_tokens),
    );
    sync_alias(
        object,
        &mut changed,
        "effective_saved_tokens",
        Value::from(effective_saved_tokens),
    );
    sync_alias(
        object,
        &mut changed,
        "effective_savings_percent",
        Value::from(effective_savings_percent),
    );
    sync_alias(
        object,
        &mut changed,
        "savings_factor",
        Value::from(savings_factor),
    );
    sync_alias(
        object,
        &mut changed,
        "savings_percent",
        Value::from(savings_percent),
    );
    sync_alias(
        object,
        &mut changed,
        "gross_savings_pct",
        Value::from(savings_percent),
    );
    sync_alias(object, &mut changed, "quality_ok", Value::Bool(quality_ok));
    sync_alias(
        object,
        &mut changed,
        "quality_score",
        Value::from(
            object
                .get("quality")
                .and_then(|value| value.get("quality_score"))
                .and_then(Value::as_f64)
                .unwrap_or(if quality_ok { 1.0 } else { 0.0 }),
        ),
    );
    sync_alias(
        object,
        &mut changed,
        "quality_method",
        Value::String(
            object
                .get("quality")
                .and_then(|value| value.get("quality_method"))
                .and_then(Value::as_str)
                .unwrap_or("legacy_unverified")
                .to_string(),
        ),
    );
    sync_alias(
        object,
        &mut changed,
        "quality_tier",
        Value::String(
            object
                .get("quality")
                .and_then(|value| value.get("quality_tier"))
                .and_then(Value::as_str)
                .unwrap_or("unverified")
                .to_string(),
        ),
    );
    sync_alias(
        object,
        &mut changed,
        "head_hit_target",
        Value::Bool(
            object
                .get("quality")
                .and_then(|value| value.get("head_hit_target"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
        ),
    );
    sync_alias(
        object,
        &mut changed,
        "needed_followup",
        Value::Bool(
            object
                .get("followup")
                .and_then(|value| value.get("needed_followup"))
                .and_then(Value::as_bool)
                .unwrap_or(!quality_ok),
        ),
    );
    sync_alias(
        object,
        &mut changed,
        "followup_count",
        Value::from(
            object
                .get("followup")
                .and_then(|value| value.get("followup_count"))
                .and_then(Value::as_u64)
                .unwrap_or(0),
        ),
    );
    if let Some(value) = object
        .get("followup")
        .and_then(|value| value.get("followup_of_event_id"))
    {
        sync_alias(object, &mut changed, "followup_of_event_id", value.clone());
    }
    if let Some(value) = object
        .get("followup")
        .and_then(|value| value.get("resolved_by_event_id"))
    {
        sync_alias(object, &mut changed, "resolved_by_event_id", value.clone());
    }
    sync_alias(
        object,
        &mut changed,
        "fallback_triggered",
        object
            .get("recovery")
            .and_then(|value| value.get("fallback_triggered"))
            .cloned()
            .unwrap_or(Value::Bool(false)),
    );
    sync_alias(
        object,
        &mut changed,
        "fallback_count",
        object
            .get("recovery")
            .and_then(|value| value.get("fallback_count"))
            .cloned()
            .unwrap_or(Value::from(0_u64)),
    );

    changed.then_some(updated)
}

static DASHBOARD_CURRENT_SESSION_PROJECTIONS: std::sync::OnceLock<
    std::sync::Mutex<
        std::collections::HashMap<(usize, i64), std::sync::Weak<Vec<TokenBudgetEvent>>>,
    >,
> = std::sync::OnceLock::new();

/// Share a current-session projection across active reports that hold the same normalized
/// history Arc. The cache key is tied to that Arc's identity and the session-gap policy, and
/// only a Weak reference is retained, so a session that contains most of lifetime history is
/// not pinned after its last report reader exits.
pub(crate) fn current_session_events_shared(
    events: &std::sync::Arc<Vec<TokenBudgetEvent>>,
    session_gap_ms: i64,
) -> std::sync::Arc<Vec<TokenBudgetEvent>> {
    let key = (std::sync::Arc::as_ptr(events) as usize, session_gap_ms);
    let projections = DASHBOARD_CURRENT_SESSION_PROJECTIONS
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    {
        let mut guard = projections
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.retain(|_, projection| projection.strong_count() > 0);
        if let Some(projection) = guard.get(&key).and_then(std::sync::Weak::upgrade) {
            return projection;
        }
    }

    // When the current session is the complete selected history (common with one explicit
    // session_id or a single contiguous legacy gap-chain), share the original Arc instead of
    // cloning every event into a second vector.
    let projection = if current_session_covers_complete_history(events.as_slice(), session_gap_ms) {
        std::sync::Arc::clone(events)
    } else {
        std::sync::Arc::new(current_session_events(events.as_slice(), session_gap_ms))
    };
    let mut guard = projections
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.retain(|_, cached| cached.strong_count() > 0);
    if let Some(existing) = guard.get(&key).and_then(std::sync::Weak::upgrade) {
        return existing;
    }
    guard.insert(key, std::sync::Arc::downgrade(&projection));
    projection
}

fn current_session_covers_complete_history(
    events: &[TokenBudgetEvent],
    session_gap_ms: i64,
) -> bool {
    let Some(latest) = events.last() else {
        return true;
    };
    if !latest.session_id.trim().is_empty() {
        return events
            .iter()
            .all(|event| event.session_id == latest.session_id);
    }
    let mut newer_ts = latest.created_at_epoch_ms;
    for event in events.iter().rev().skip(1) {
        if newer_ts.saturating_sub(event.created_at_epoch_ms) > session_gap_ms {
            return false;
        }
        newer_ts = event.created_at_epoch_ms;
    }
    true
}

pub(crate) fn current_session_events(
    events: &[TokenBudgetEvent],
    session_gap_ms: i64,
) -> Vec<TokenBudgetEvent> {
    let Some(latest) = events.last() else {
        return Vec::new();
    };
    if !latest.session_id.trim().is_empty() {
        let session = events
            .iter()
            .filter(|event| event.session_id == latest.session_id)
            .cloned()
            .collect::<Vec<_>>();
        if !session.is_empty() {
            return session;
        }
    }
    let mut session = vec![latest.clone()];
    let mut newer_ts = latest.created_at_epoch_ms;
    for event in events.iter().rev().skip(1) {
        if newer_ts.saturating_sub(event.created_at_epoch_ms) > session_gap_ms {
            break;
        }
        session.push(event.clone());
        newer_ts = event.created_at_epoch_ms;
    }
    session.reverse();
    session
}

fn source_kind_starts_new_session(source_kind: &str) -> bool {
    source_kind.ends_with("continuity_startup")
}

pub(crate) fn active_same_meter_scope_event_refs<'a>(
    session_events: &'a [TokenBudgetEvent],
    rolling_window_events: &'a [TokenBudgetEvent],
) -> Vec<&'a TokenBudgetEvent> {
    let mut seen = std::collections::HashSet::new();
    let mut scoped = Vec::new();
    for event in session_events.iter().chain(rolling_window_events.iter()) {
        if seen.insert(event.event_id.as_str()) {
            scoped.push(event);
        }
    }
    scoped
}

#[cfg(test)]
pub(crate) fn active_same_meter_scope_events(
    session_events: &[TokenBudgetEvent],
    rolling_window_events: &[TokenBudgetEvent],
) -> Vec<TokenBudgetEvent> {
    let mut seen = BTreeSet::new();
    let mut scoped = Vec::new();
    for event in session_events.iter().chain(rolling_window_events.iter()) {
        if seen.insert(event.event_id.clone()) {
            scoped.push(event.clone());
        }
    }
    scoped
}

pub(crate) fn resolve_session_id(
    events: &[TokenBudgetEvent],
    current_ts: i64,
    session_gap_ms: i64,
    current_source_kind: &str,
    current_project: &str,
    current_namespace: &str,
    current_agent_scope: &str,
) -> String {
    if source_kind_starts_new_session(current_source_kind) {
        return Uuid::new_v4().to_string();
    }
    events
        .iter()
        .rev()
        .find(|event| {
            event.traffic_class == "live"
                && event.project == current_project
                && event.namespace == current_namespace
                && event.agent_scope == current_agent_scope
                && current_ts.saturating_sub(event.created_at_epoch_ms) <= session_gap_ms
        })
        .map(|event| {
            if event.session_id.is_empty() {
                event.event_id.clone()
            } else {
                event.session_id.clone()
            }
        })
        .unwrap_or_else(|| Uuid::new_v4().to_string())
}

pub(crate) fn set_recovery_penalty(
    payload: &mut Value,
    recovery_tokens: u64,
    followup_count: u64,
) -> Result<()> {
    let node = payload["token_budget_event"]
        .as_object_mut()
        .ok_or_else(|| anyhow!("token budget payload missing token_budget_event object"))?;
    {
        let recovery = ensure_nested_object(node, "recovery")?;
        recovery.insert("recovery_tokens".to_string(), Value::from(recovery_tokens));
    }
    {
        let followup = ensure_nested_object(node, "followup")?;
        followup.insert("followup_count".to_string(), Value::from(followup_count));
    }

    let read_snapshot = Value::Object(node.clone());
    let context_tokens = node
        .get("context_pack_render")
        .and_then(|value| value.get("tokens"))
        .and_then(Value::as_u64)
        .or_else(|| node.get("delivered_tokens").and_then(Value::as_u64))
        .or_else(|| node.get("context_tokens").and_then(Value::as_u64))
        .or_else(|| json_path_u64(&read_snapshot, &["accounting", "raw", "delivered_tokens"]))
        .unwrap_or(0);
    let naive_tokens = node
        .get("naive_scope")
        .and_then(|value| value.get("tokens"))
        .and_then(Value::as_u64)
        .or_else(|| node.get("baseline_tokens").and_then(Value::as_u64))
        .or_else(|| node.get("naive_tokens").and_then(Value::as_u64))
        .or_else(|| json_path_u64(&read_snapshot, &["accounting", "raw", "baseline_tokens"]))
        .unwrap_or(0);
    let effective_saved_tokens =
        naive_tokens as i64 - (context_tokens as i64 + recovery_tokens as i64);
    let effective_savings_percent = percent_from_signed(effective_saved_tokens, naive_tokens);
    {
        let savings = ensure_nested_object(node, "savings")?;
        savings.insert(
            "effective_saved_tokens".to_string(),
            Value::from(effective_saved_tokens),
        );
        savings.insert(
            "effective_savings_percent".to_string(),
            Value::from(effective_savings_percent),
        );
    }
    node.insert("recovery_tokens".to_string(), Value::from(recovery_tokens));
    node.insert("followup_count".to_string(), Value::from(followup_count));
    node.insert(
        "effective_saved_tokens".to_string(),
        Value::from(effective_saved_tokens),
    );
    node.insert(
        "effective_savings_percent".to_string(),
        Value::from(effective_savings_percent),
    );

    let snapshot = Value::Object(node.clone());
    node.insert(
        "accounting".to_string(),
        build_tokenomics_accounting_json(
            build_tokenomics_raw_section(
                json_path_u64(&snapshot, &["naive_scope", "tokens"]).unwrap_or(naive_tokens),
                json_path_u64(&snapshot, &["context_pack_render", "tokens"])
                    .unwrap_or(context_tokens),
                json_path_u64(&snapshot, &["recovery", "recovery_tokens"])
                    .unwrap_or(recovery_tokens),
                json_path(&snapshot, &["whole_cycle_observed"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
                json_path(&snapshot, &["recovery"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
                json_path(&snapshot, &["shape"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
            ),
            build_tokenomics_policy_section(
                json_path(&snapshot, &["quality"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
                json_path(&snapshot, &["followup"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
            ),
            build_tokenomics_projection_section(
                json_path(&snapshot, &["savings"])
                    .cloned()
                    .unwrap_or_else(|| json!({})),
            ),
        ),
    );
    Ok(())
}

pub(crate) fn ensure_nested_object<'a>(
    parent: &'a mut serde_json::Map<String, Value>,
    key: &str,
) -> Result<&'a mut serde_json::Map<String, Value>> {
    if !parent.get(key).is_some_and(Value::is_object) {
        parent.insert(key.to_string(), json!({}));
    }
    parent
        .get_mut(key)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| anyhow!("payload field {key} is not an object"))
}

#[cfg(test)]
pub(crate) fn reconcile_followup_recovery(
    events: &[TokenBudgetEvent],
    session_gap_ms: i64,
) -> Vec<TokenBudgetEvent> {
    reconcile_followup_recovery_owned(events.to_vec(), session_gap_ms)
}

/// Reconcile follow-up attribution in place when the caller can transfer ownership of its event
/// vector. This preserves the same ordering/attribution algorithm without a history-sized clone.
pub(crate) fn reconcile_followup_recovery_owned(
    mut reconciled: Vec<TokenBudgetEvent>,
    session_gap_ms: i64,
) -> Vec<TokenBudgetEvent> {
    // Only a live, previously-needed-follow-up row can be a predecessor. Index those row
    // positions by project + namespace once, so every current event does not scan unrelated
    // live/non-live history. Callers sort by created_at_epoch_ms before reconciliation, and each
    // candidate list therefore retains the exact legacy reverse chronology (including tie order).
    let mut candidates_by_scope = BTreeMap::<String, BTreeMap<String, Vec<usize>>>::new();
    for (index, event) in reconciled.iter().enumerate() {
        if event.traffic_class == "live"
            && event.needed_followup
            && event.resolved_by_event_id.is_none()
        {
            candidates_by_scope
                .entry(event.project.clone())
                .or_default()
                .entry(event.namespace.clone())
                .or_default()
                .push(index);
        }
    }

    for current_index in 1..reconciled.len() {
        if reconciled[current_index].traffic_class != "live"
            || reconciled[current_index].followup_of_event_id.is_some()
        {
            continue;
        }
        let current_ts = reconciled[current_index].created_at_epoch_ms;
        let current_project = reconciled[current_index].project.clone();
        let current_namespace = reconciled[current_index].namespace.clone();
        let current_key = followup_event_key(&reconciled[current_index]);

        let Some(previous_candidates) = candidates_by_scope
            .get(&current_project)
            .and_then(|by_namespace| by_namespace.get(&current_namespace))
        else {
            continue;
        };
        let previous_end =
            previous_candidates.partition_point(|previous_index| *previous_index < current_index);
        for previous_index in previous_candidates[..previous_end].iter().rev().copied() {
            // Preserve the legacy break boundary on sorted input, but skip rows which can never
            // be follow-up predecessors. If a candidate lies outside the session gap, every older
            // candidate is outside it too.
            if current_ts.saturating_sub(reconciled[previous_index].created_at_epoch_ms)
                > session_gap_ms
            {
                break;
            }
            // A candidate can have been resolved by an earlier successful follow-up since the
            // index was built, so read its mutable state before considering the match.
            if reconciled[previous_index].resolved_by_event_id.is_some() {
                continue;
            }
            if !followup_queries_related(
                followup_event_key(&reconciled[previous_index]),
                current_key,
            ) {
                continue;
            }
            let recovery_tokens = reconciled[current_index].recovery_tokens.saturating_add(
                reconciled[previous_index]
                    .context_tokens
                    .saturating_add(reconciled[previous_index].recovery_tokens),
            );
            reconciled[current_index].recovery_tokens = recovery_tokens;
            reconciled[current_index].followup_count =
                reconciled[previous_index].followup_count.saturating_add(1);
            reconciled[current_index].followup_of_event_id =
                Some(reconciled[previous_index].event_id.clone());
            reconciled[current_index].effective_saved_tokens = reconciled[current_index]
                .naive_tokens as i64
                - (reconciled[current_index].context_tokens as i64 + recovery_tokens as i64);
            reconciled[current_index].effective_savings_percent = percent_from_signed(
                reconciled[current_index].effective_saved_tokens,
                reconciled[current_index].naive_tokens,
            );
            reconciled[previous_index].resolved_by_event_id =
                Some(reconciled[current_index].event_id.clone());
            break;
        }
    }
    reconciled
}

pub(crate) fn followup_event_key(event: &TokenBudgetEvent) -> FollowupEventKey<'_> {
    FollowupEventKey {
        query: &event.query,
        query_hash: &event.query_hash,
        query_type: &event.query_type,
        target_kind: &event.target_kind,
    }
}

pub(crate) fn followup_queries_related(
    current: FollowupEventKey<'_>,
    follower: FollowupEventKey<'_>,
) -> bool {
    if !current.query_hash.is_empty() && current.query_hash == follower.query_hash {
        return true;
    }
    if current.query_type != follower.query_type {
        return false;
    }
    if current.target_kind != follower.target_kind {
        return false;
    }
    if normalized_query(current.query) == normalized_query(follower.query) {
        return true;
    }
    query_terms_overlap_count(current.query, follower.query) >= 2
}

fn query_terms_overlap_count(left: &str, right: &str) -> usize {
    let left_terms = extract_query_terms(left);
    if left_terms.is_empty() {
        return 0;
    }
    let right_terms = extract_query_terms(right);
    if right_terms.is_empty() {
        return 0;
    }
    let right_set = right_terms.into_iter().collect::<HashSet<_>>();
    left_terms
        .into_iter()
        .filter(|term| right_set.contains(term))
        .count()
}

fn normalized_query(query: &str) -> String {
    extract_query_terms(query).join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restored_token_event_summary_forces_full_read_without_fingerprint_cursor() {
        let previous = vec![postgres::ObservabilitySnapshotKindSummary {
            snapshot_kind: "token_budget_event".to_string(),
            snapshots_count: 23_974,
            latest_created_at_epoch_ms: Some(1_800_000_000_000),
            content_fingerprint: None,
        }];
        let current = vec![postgres::ObservabilitySnapshotKindSummary {
            snapshot_kind: "token_budget_event".to_string(),
            snapshots_count: 23_977,
            latest_created_at_epoch_ms: Some(1_800_000_000_300),
            content_fingerprint: None,
        }];
        assert_eq!(
            dashboard_token_events_delta_limit(&previous, &current, 32),
            None,
            "a summary without content fingerprints cannot prove that a bounded tail is complete"
        );
    }

    #[test]
    fn load_config_falls_back_to_amai_repo_config_for_plain_project_roots() {
        let temp_root = std::env::temp_dir().join(format!(
            "amai-token-budget-config-fallback-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time")
                .as_nanos()
        ));
        fs::create_dir_all(&temp_root).expect("create temp root");

        let resolved = resolve_token_budget_config_path(&temp_root);
        let expected = Path::new(env!("CARGO_MANIFEST_DIR")).join(CONFIG_RELATIVE_PATH);
        assert_eq!(
            fs::canonicalize(resolved).expect("resolved canonical path"),
            fs::canonicalize(expected).expect("expected canonical path")
        );

        let config = load_config(&temp_root).expect("fallback config");
        assert!(!config.default_profile.is_empty());
        assert!(
            config.profiles.contains_key(&config.default_profile),
            "default profile must resolve after fallback"
        );

        let _ = fs::remove_dir_all(temp_root);
    }
}

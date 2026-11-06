use super::*;

const MAX_READ_ONLY_TOKEN_EVENT_CACHE_HEAP_BYTES: usize = 256 * 1024 * 1024;

#[derive(Clone, Debug)]
pub(super) enum EventShadowId {
    Snapshot(uuid::Uuid),
    EventId(String),
}

impl std::cmp::PartialEq for EventShadowId {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl std::cmp::Eq for EventShadowId {}

impl std::cmp::PartialOrd for EventShadowId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::cmp::Ord for EventShadowId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (Self::Snapshot(left), Self::Snapshot(right)) => {
                // UUID bytes have the same lexical order as the lowercase canonical UUID strings:
                // all characters and hyphens occupy fixed positions.
                left.as_bytes().cmp(right.as_bytes())
            }
            (Self::EventId(left), Self::EventId(right)) => left.cmp(right),
            (Self::Snapshot(left), Self::EventId(right)) => left.to_string().as_str().cmp(right),
            (Self::EventId(left), Self::Snapshot(right)) => left.cmp(&right.to_string()),
        }
    }
}

fn dashboard_token_events_cache_active_events(
    entry: &DashboardTokenEventsCache,
) -> Option<std::sync::Arc<Vec<TokenBudgetEvent>>> {
    entry.raw_events.as_ref().cloned().or_else(|| {
        entry
            .raw_events_weak
            .as_ref()
            .and_then(std::sync::Weak::upgrade)
    })
}

fn dashboard_token_events_cache_active_events_for_mode(
    entry: &mut DashboardTokenEventsCache,
    persistent_write_allowed: bool,
) -> Option<std::sync::Arc<Vec<TokenBudgetEvent>>> {
    let raw_events = dashboard_token_events_cache_active_events(entry)?;
    if persistent_write_allowed {
        // An entry can outlive the mode in which it was created. Once writes are allowed,
        // keep only a Weak globally while this request owns its local Arc.
        entry.raw_events = None;
        entry.raw_events_weak = Some(std::sync::Arc::downgrade(&raw_events));
    }
    Some(raw_events)
}

fn dashboard_current_session_events_cache_active_events_for_mode(
    entry: &mut DashboardCurrentSessionEventsCache,
    persistent_write_allowed: bool,
) -> Option<std::sync::Arc<Vec<TokenBudgetEvent>>> {
    let events = entry
        .events
        .as_ref()
        .cloned()
        .or_else(|| entry.events_weak.as_ref().and_then(std::sync::Weak::upgrade))?;
    if persistent_write_allowed {
        // Demote stale read-only retention on a cache hit, not only when the entry is created.
        entry.events = None;
        entry.events_weak = Some(std::sync::Arc::downgrade(&events));
    }
    Some(events)
}

/// Keep at most one bounded read-only raw-history cache. Large histories are consumed in place
/// by the normalizer instead of being pinned here while a second full normalized vector is built.
fn should_retain_read_only_events(
    estimated_heap_bytes: usize,
    persistent_write_allowed: bool,
) -> bool {
    !persistent_write_allowed && estimated_heap_bytes <= MAX_READ_ONLY_TOKEN_EVENT_CACHE_HEAP_BYTES
}

/// Estimate decoded heap rather than serialized JSON size. Each TokenBudgetEvent owns many
/// individually allocated strings and optional JSON evidence values, so disk size/row count alone
/// would materially understate retained memory.
fn estimated_token_events_heap_bytes(events: &[TokenBudgetEvent], vector_capacity: usize) -> usize {
    let inline_bytes = vector_capacity.saturating_mul(std::mem::size_of::<TokenBudgetEvent>());
    events.iter().fold(inline_bytes, |total, event| {
        let string_capacity_bytes = [
            event.event_id.capacity(),
            event.correlation_id.capacity(),
            event.agent_scope.capacity(),
            event.payload_origin.capacity(),
            event.session_id.capacity(),
            event.rolling_window_profile.capacity(),
            event.snapshot_kind.capacity(),
            event.source_kind.capacity(),
            event.traffic_class.capacity(),
            event.measurement_scope.capacity(),
            event.usage_event_schema_version.capacity(),
            event.settlement_statement_version.capacity(),
            event.metering_event_schema_version.capacity(),
            event.usage_lifecycle_model_version.capacity(),
            event.baseline_method_version.capacity(),
            event.quality_method_version.capacity(),
            event.coverage_model_version.capacity(),
            event.metering_freshness_model_version.capacity(),
            event.excluded_taxonomy_version.capacity(),
            event.dedup_contract_version.capacity(),
            event.backfill_policy_version.capacity(),
            event.correction_policy_version.capacity(),
            event.freeze_close_policy_version.capacity(),
            event.late_arrival_policy_version.capacity(),
            event.dispute_policy_version.capacity(),
            event.settlement_lifecycle_model_version.capacity(),
            event.statement_period_governance_version.capacity(),
            event.adjustment_preview_model_version.capacity(),
            event.adjustment_request_schema_version.capacity(),
            event.adjustment_registry_version.capacity(),
            event.rate_card_binding_model_version.capacity(),
            event.telemetry_surface_split_version.capacity(),
            event.event_time_policy_version.capacity(),
            event.billing_policy_version.capacity(),
            event.suitability_model_version.capacity(),
            event.billing_mode.capacity(),
            event.reconciliation_contract_version.capacity(),
            event.margin_model_version.capacity(),
            event.infra_cost_profile_version.capacity(),
            event.contractual_evidence_pack_version.capacity(),
            event.rate_card_version.capacity(),
            event.currency_profile.capacity(),
            event.settlement_status.capacity(),
            event.project.capacity(),
            event.namespace.capacity(),
            event.query.capacity(),
            event.query_hash.capacity(),
            event.query_type.capacity(),
            event.target_kind.capacity(),
            event.cold_warm_state.capacity(),
            event.baseline_strategy.capacity(),
            event.tokenizer.capacity(),
            event.quality_method.capacity(),
            event.quality_tier.capacity(),
            event
                .followup_of_event_id
                .as_ref()
                .map_or(0, |value| value.capacity()),
            event
                .resolved_by_event_id
                .as_ref()
                .map_or(0, |value| value.capacity()),
            event
                .context_pack_id
                .as_ref()
                .map_or(0, |value| value.capacity()),
            event.thread_id.as_ref().map_or(0, |value| value.capacity()),
            event.turn_id.as_ref().map_or(0, |value| value.capacity()),
            event
                .retrieval_mode
                .as_ref()
                .map_or(0, |value| value.capacity()),
            event
                .retrieval_scope_signature
                .as_ref()
                .map_or(0, |value| value.capacity()),
        ]
        .into_iter()
        .fold(0usize, usize::saturating_add);
        total
            .saturating_add(string_capacity_bytes)
            .saturating_add(
                event
                    .tool_overhead_source
                    .as_ref()
                    .map_or(0, estimated_json_value_heap_bytes),
            )
            .saturating_add(
                event
                    .pre_amai_baseline_source
                    .as_ref()
                    .map_or(0, estimated_json_value_heap_bytes),
            )
    })
}

fn estimated_json_value_heap_bytes(value: &Value) -> usize {
    match value {
        Value::String(value) => value.capacity(),
        Value::Array(values) => values
            .capacity()
            .saturating_mul(std::mem::size_of::<Value>())
            .saturating_add(
                values
                    .iter()
                    .map(estimated_json_value_heap_bytes)
                    .fold(0usize, usize::saturating_add),
            ),
        Value::Object(values) => {
            values
                .iter()
                .fold(values.len().saturating_mul(64), |total, (key, value)| {
                    total
                        .saturating_add(key.capacity())
                        .saturating_add(estimated_json_value_heap_bytes(value))
                })
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => 0,
    }
}

fn dashboard_token_events_cache_entry(
    repo_root: &Path,
    signature: &str,
    snapshot_kinds: &[&str],
    summary: &[postgres::ObservabilitySnapshotKindSummary],
    events: &std::sync::Arc<Vec<TokenBudgetEvent>>,
    persistent_write_allowed: bool,
) -> DashboardTokenEventsCache {
    DashboardTokenEventsCache {
        repo_root: canonical_repo_root(repo_root),
        signature: signature.to_string(),
        snapshot_kinds: snapshot_kinds
            .iter()
            .map(|kind| (*kind).to_string())
            .collect(),
        summary: summary.to_vec(),
        raw_events: should_retain_read_only_events(
            estimated_token_events_heap_bytes(events.as_slice(), events.capacity()),
            persistent_write_allowed,
        )
        .then(|| std::sync::Arc::clone(events)),
        raw_events_weak: Some(std::sync::Arc::downgrade(events)),
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct DashboardTokenEventsLoadKey {
    repo_root: std::path::PathBuf,
    snapshot_kinds: Vec<String>,
    signature: String,
    session_gap_ms: i64,
}

pub(crate) type DashboardTokenEventsLoadCell =
    tokio::sync::OnceCell<std::sync::Arc<Vec<TokenBudgetEvent>>>;

static DASHBOARD_TOKEN_EVENTS_LOADS: std::sync::OnceLock<
    std::sync::Mutex<
        std::collections::HashMap<
            DashboardTokenEventsLoadKey,
            std::sync::Weak<DashboardTokenEventsLoadCell>,
        >,
    >,
> = std::sync::OnceLock::new();

// Weak normalized-report cache: active reports may share one filtered/sorted/reconciled history,
// but the process registry never pins that history after the last report releases its Arc.
static DASHBOARD_TOKEN_EVENTS_REPORTS: std::sync::OnceLock<
    std::sync::Mutex<
        std::collections::HashMap<
            DashboardTokenEventsLoadKey,
            std::sync::Weak<Vec<TokenBudgetEvent>>,
        >,
    >,
> = std::sync::OnceLock::new();

fn dashboard_token_events_load_key(
    repo_root: &Path,
    snapshot_kinds: &[&str],
    signature: &str,
    session_gap_ms: i64,
) -> DashboardTokenEventsLoadKey {
    DashboardTokenEventsLoadKey {
        repo_root: canonical_repo_root(repo_root),
        snapshot_kinds: snapshot_kinds
            .iter()
            .map(|kind| (*kind).to_string())
            .collect(),
        signature: signature.to_string(),
        session_gap_ms,
    }
}

pub(crate) fn cached_dashboard_token_events_report_events(
    repo_root: &Path,
    snapshot_kinds: &[&str],
    signature: &str,
    session_gap_ms: i64,
) -> Option<std::sync::Arc<Vec<TokenBudgetEvent>>> {
    let key = dashboard_token_events_load_key(repo_root, snapshot_kinds, signature, session_gap_ms);
    let reports = DASHBOARD_TOKEN_EVENTS_REPORTS
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    let mut guard = reports
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.retain(|_, events| events.strong_count() > 0);
    guard.get(&key).and_then(std::sync::Weak::upgrade)
}

pub(crate) fn store_dashboard_token_events_report_events(
    repo_root: &Path,
    snapshot_kinds: &[&str],
    signature: &str,
    session_gap_ms: i64,
    events: &std::sync::Arc<Vec<TokenBudgetEvent>>,
) {
    let key = dashboard_token_events_load_key(repo_root, snapshot_kinds, signature, session_gap_ms);
    let reports = DASHBOARD_TOKEN_EVENTS_REPORTS
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    let mut guard = reports
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.retain(|_, cached| cached.strong_count() > 0);
    guard.insert(key, std::sync::Arc::downgrade(events));
}

pub(crate) fn dashboard_token_events_load_cell(
    repo_root: &Path,
    snapshot_kinds: &[&str],
    signature: &str,
    session_gap_ms: i64,
) -> std::sync::Arc<DashboardTokenEventsLoadCell> {
    let key = dashboard_token_events_load_key(repo_root, snapshot_kinds, signature, session_gap_ms);
    let loads = DASHBOARD_TOKEN_EVENTS_LOADS
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    let mut guard = loads
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // The registry holds only Weak references; once active callers finish, the cell and event Arc
    // are released. Prune dead keys so it scales with concurrent loads, not historical signatures.
    guard.retain(|_, cell| cell.strong_count() > 0);
    if let Some(cell) = guard.get(&key).and_then(std::sync::Weak::upgrade) {
        return cell;
    }
    let cell = std::sync::Arc::new(DashboardTokenEventsLoadCell::new());
    guard.insert(key, std::sync::Arc::downgrade(&cell));
    cell
}

pub(super) fn cached_dashboard_token_events(
    repo_root: &Path,
    snapshot_kinds: &[&str],
    signature: &str,
) -> Option<std::sync::Arc<Vec<TokenBudgetEvent>>> {
    let persistent_write_allowed =
        super::token_budget_runtime_support::dashboard_token_events_cache_write_allowed();
    let cache = DASHBOARD_TOKEN_EVENTS_CACHE.get_or_init(|| Mutex::new(None));
    let repo_root = canonical_repo_root(repo_root);
    let matches_request = |entry: &DashboardTokenEventsCache| {
        entry.repo_root == repo_root
            && entry.signature == signature
            && entry
                .snapshot_kinds
                .iter()
                .map(String::as_str)
                .eq(snapshot_kinds.iter().copied())
    };

    // Prefer a vector already owned by an active report, but never populate the process-global
    // cache with a persistent-history vector. The normal steady-state entry is metadata-only.
    {
        let mut guard = cache.lock().ok()?;
        if let Some(entry) = guard.as_mut().filter(|entry| matches_request(entry))
            && let Some(raw_events) =
                dashboard_token_events_cache_active_events_for_mode(entry, persistent_write_allowed)
        {
            return Some(raw_events);
        }
    }

    let mut entry = load_shared_dashboard_token_events(&repo_root)?;
    if !matches_request(&entry) {
        return None;
    }
    let raw_events = std::sync::Arc::clone(entry.raw_events.as_ref()?);
    entry.raw_events_weak = Some(std::sync::Arc::downgrade(&raw_events));
    if !should_retain_read_only_events(
        estimated_token_events_heap_bytes(raw_events.as_slice(), raw_events.capacity()),
        persistent_write_allowed,
    ) {
        entry.raw_events = None;
    }
    if let Ok(mut guard) = cache.lock() {
        *guard = Some(entry);
    }
    Some(raw_events)
}

pub(super) fn update_cached_dashboard_token_events_summary(
    repo_root: &Path,
    snapshot_kinds: &[&str],
    signature: &str,
    summary: &[postgres::ObservabilitySnapshotKindSummary],
    raw_events: &[TokenBudgetEvent],
) {
    let cache = DASHBOARD_TOKEN_EVENTS_CACHE.get_or_init(|| Mutex::new(None));
    let Some(mut guard) = cache.lock().ok() else {
        return;
    };
    let repo_root = canonical_repo_root(repo_root);
    let Some(entry) = guard.as_mut().filter(|entry| {
        entry.repo_root == repo_root
            && entry.signature == signature
            && entry
                .snapshot_kinds
                .iter()
                .map(String::as_str)
                .eq(snapshot_kinds.iter().copied())
    }) else {
        return;
    };
    // v2 persisted caches did not retain this baseline. Because the signature matches
    // the live summary, backfill it once and rewrite as v3; future restarts can use a true delta.
    if entry.summary.is_empty() && !summary.is_empty() {
        entry.summary = summary.to_vec();
        if super::token_budget_runtime_support::dashboard_token_events_cache_write_allowed() {
            let _ = write_shared_dashboard_token_events_with_raw_events(entry, raw_events);
        }
    }
}

pub(super) fn cached_dashboard_current_session_events(
    repo_root: &Path,
    signature: &str,
    session_gap_ms: i64,
) -> Option<std::sync::Arc<Vec<TokenBudgetEvent>>> {
    let persistent_write_allowed =
        super::token_budget_runtime_support::dashboard_token_events_cache_write_allowed();
    let cache = DASHBOARD_CURRENT_SESSION_EVENTS_CACHE.get_or_init(|| Mutex::new(None));
    let repo_root = canonical_repo_root(repo_root);
    if let Ok(mut guard) = cache.lock()
        && let Some(entry) = guard.as_mut().filter(|entry| {
            entry.repo_root == repo_root
                && entry.signature == signature
                && entry.session_gap_ms == session_gap_ms
        })
        && let Some(events) =
            dashboard_current_session_events_cache_active_events_for_mode(
                entry,
                persistent_write_allowed,
            )
    {
        return Some(events);
    }

    // A persistent cache read creates one vector for the active report. Writable mode stores only
    // a Weak in the process cache, so the full selected session is not pinned after that report
    // drops its Arc. Read-only mode may retain a strong Arc only while its estimated heap stays
    // under MAX_READ_ONLY_TOKEN_EVENT_CACHE_HEAP_BYTES; larger selections remain weak-only.
    let events = std::sync::Arc::new(load_shared_dashboard_current_session_events(
        &repo_root,
        signature,
        session_gap_ms,
    )?);
    let entry = dashboard_current_session_events_cache_entry(
        &repo_root,
        signature,
        session_gap_ms,
        &events,
        persistent_write_allowed,
    );
    if let Ok(mut guard) = cache.lock() {
        *guard = Some(entry);
    }
    Some(events)
}

fn dashboard_current_session_events_cache_entry(
    repo_root: &Path,
    signature: &str,
    session_gap_ms: i64,
    events: &std::sync::Arc<Vec<TokenBudgetEvent>>,
    persistent_write_allowed: bool,
) -> DashboardCurrentSessionEventsCache {
    DashboardCurrentSessionEventsCache {
        repo_root: canonical_repo_root(repo_root),
        signature: signature.to_string(),
        session_gap_ms,
        events: should_retain_read_only_events(
            estimated_token_events_heap_bytes(events.as_slice(), events.capacity()),
            persistent_write_allowed,
        )
        .then(|| std::sync::Arc::clone(events)),
        events_weak: Some(std::sync::Arc::downgrade(events)),
    }
}

pub(super) fn current_dashboard_live_turn_retrieval_invalidation_epoch_ms(repo_root: &Path) -> i64 {
    load_shared_dashboard_live_turn_retrieval_invalidation(repo_root).unwrap_or_default()
}

pub(super) fn current_dashboard_token_events_invalidation_epoch_ms(repo_root: &Path) -> i64 {
    load_shared_dashboard_token_events_invalidation(repo_root).unwrap_or_default()
}

pub(crate) fn bump_dashboard_token_events_invalidation(
    repo_root: &Path,
    recorded_at_epoch_ms: i64,
) -> Result<()> {
    let latest =
        current_dashboard_token_events_invalidation_epoch_ms(repo_root).max(recorded_at_epoch_ms);
    write_shared_dashboard_token_events_invalidation(repo_root, latest)
}

pub(crate) fn bump_dashboard_live_turn_retrieval_invalidation(
    repo_root: &Path,
    recorded_at_epoch_ms: i64,
) -> Result<()> {
    let latest = current_dashboard_live_turn_retrieval_invalidation_epoch_ms(repo_root)
        .max(recorded_at_epoch_ms);
    write_shared_dashboard_live_turn_retrieval_invalidation(repo_root, latest)
}

pub(super) fn cached_dashboard_live_turn_retrieval(
    repo_root: &Path,
    thread_id: &str,
    lower_bound: i64,
    upper_bound: i64,
    invalidation_epoch_ms: i64,
) -> Option<(BTreeSet<String>, u64)> {
    let cache = DASHBOARD_LIVE_TURN_RETRIEVAL_CACHE.get_or_init(|| Mutex::new(None));
    let mut guard = cache.lock().ok()?;
    let repo_root = canonical_repo_root(repo_root);
    let entry = guard
        .as_ref()
        .filter(|entry| repo_root == entry.repo_root)
        .cloned()
        .or_else(|| load_shared_dashboard_live_turn_retrieval_cache(&repo_root))?;
    let exact_window_match = entry.thread_id == thread_id
        && entry.lower_bound == lower_bound
        && entry.upper_bound == upper_bound
        && entry.invalidation_epoch_ms == invalidation_epoch_ms;
    let extendable_same_turn_window = entry.thread_id == thread_id
        && entry.lower_bound == lower_bound
        && entry.upper_bound <= upper_bound
        && entry.invalidation_epoch_ms == invalidation_epoch_ms;
    if !exact_window_match && !extendable_same_turn_window {
        return None;
    }
    let mut entry = entry;
    if extendable_same_turn_window && entry.upper_bound != upper_bound {
        entry.upper_bound = upper_bound;
        let _ = write_shared_dashboard_live_turn_retrieval_cache(&entry);
    }
    *guard = Some(entry.clone());
    Some((entry.context_pack_ids, entry.retrieval_count))
}

pub(super) fn store_dashboard_live_turn_retrieval(
    repo_root: &Path,
    thread_id: &str,
    lower_bound: i64,
    upper_bound: i64,
    invalidation_epoch_ms: i64,
    context_pack_ids: &BTreeSet<String>,
    retrieval_count: u64,
) {
    let cache = DASHBOARD_LIVE_TURN_RETRIEVAL_CACHE.get_or_init(|| Mutex::new(None));
    let Some(mut guard) = cache.lock().ok() else {
        return;
    };
    let entry = DashboardLiveTurnRetrievalCache {
        repo_root: canonical_repo_root(repo_root),
        thread_id: thread_id.to_string(),
        lower_bound,
        upper_bound,
        invalidation_epoch_ms,
        context_pack_ids: context_pack_ids.clone(),
        retrieval_count,
    };
    let _ = write_shared_dashboard_live_turn_retrieval_cache(&entry);
    *guard = Some(entry);
}

pub(super) fn store_dashboard_token_events(
    repo_root: &Path,
    snapshot_kinds: &[&str],
    signature: &str,
    summary: &[postgres::ObservabilitySnapshotKindSummary],
    raw_events: Vec<TokenBudgetEvent>,
) -> std::sync::Arc<Vec<TokenBudgetEvent>> {
    let shared_events = std::sync::Arc::new(raw_events);
    let persistent_write_allowed =
        super::token_budget_runtime_support::dashboard_token_events_cache_write_allowed();
    let entry = dashboard_token_events_cache_entry(
        repo_root,
        signature,
        snapshot_kinds,
        summary,
        &shared_events,
        persistent_write_allowed,
    );
    if persistent_write_allowed {
        let _ =
            write_shared_dashboard_token_events_with_raw_events(&entry, shared_events.as_slice());
    }
    let cache = DASHBOARD_TOKEN_EVENTS_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = cache.lock() {
        *guard = Some(entry);
    }
    shared_events
}

pub(super) fn store_dashboard_current_session_events(
    repo_root: &Path,
    signature: &str,
    session_gap_ms: i64,
    events: std::sync::Arc<Vec<TokenBudgetEvent>>,
) {
    let cache = DASHBOARD_CURRENT_SESSION_EVENTS_CACHE.get_or_init(|| Mutex::new(None));
    let persistent_write_allowed =
        super::token_budget_runtime_support::dashboard_token_events_cache_write_allowed();
    let entry = dashboard_current_session_events_cache_entry(
        repo_root,
        signature,
        session_gap_ms,
        &events,
        persistent_write_allowed,
    );
    // Persist through the borrowed streaming writer: no event-vector clone or serialized-byte Vec.
    // Writable mode leaves only the weak reference in process cache; read-only mode keeps the Arc.
    let _ = persist_dashboard_current_session_events_if_allowed(&entry, persistent_write_allowed);
    if let Ok(mut guard) = cache.lock() {
        *guard = Some(entry);
    }
}

fn persist_dashboard_current_session_events_if_allowed(
    entry: &DashboardCurrentSessionEventsCache,
    persistent_write_allowed: bool,
) -> Result<()> {
    if persistent_write_allowed {
        write_shared_dashboard_current_session_events(entry)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod current_session_cache_write_guard_tests {
    use super::*;

    fn temporary_repo_root() -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "amai-current-session-write-guard-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).expect("create temporary root");
        root
    }

    #[test]
    fn persistent_current_session_cache_weak_reference_does_not_pin_event_vector() {
        let events = std::sync::Arc::new(Vec::<TokenBudgetEvent>::new());
        let root = temporary_repo_root();
        let entry = dashboard_current_session_events_cache_entry(
            &root,
            "weak-only-test",
            90 * 60_000,
            &events,
            true,
        );
        assert!(
            entry.events.is_none(),
            "writable cache must not retain a strong Arc"
        );
        assert!(
            entry
                .events_weak
                .as_ref()
                .and_then(std::sync::Weak::upgrade)
                .is_some()
        );
        drop(events);
        assert!(
            entry
                .events_weak
                .as_ref()
                .and_then(std::sync::Weak::upgrade)
                .is_none()
        );

        let readonly_events = std::sync::Arc::new(Vec::<TokenBudgetEvent>::new());
        let readonly_entry = dashboard_current_session_events_cache_entry(
            &root,
            "read-only-test",
            90 * 60_000,
            &readonly_events,
            false,
        );
        drop(readonly_events);
        assert!(
            readonly_entry.events.is_some(),
            "read-only cache may pin its Arc"
        );
        assert!(
            readonly_entry
                .events_weak
                .as_ref()
                .and_then(std::sync::Weak::upgrade)
                .is_some()
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn read_only_mode_skips_persistent_current_session_cache_write() {
        let root = temporary_repo_root();
        let events = std::sync::Arc::new(Vec::new());
        let entry = DashboardCurrentSessionEventsCache {
            repo_root: canonical_repo_root(&root),
            signature: "read-only-test".to_string(),
            session_gap_ms: 90 * 60_000,
            events: Some(std::sync::Arc::clone(&events)),
            events_weak: Some(std::sync::Arc::downgrade(&events)),
        };
        let path = root.join(DASHBOARD_CURRENT_SESSION_EVENTS_SHARED_CACHE_RELATIVE_PATH);

        persist_dashboard_current_session_events_if_allowed(&entry, false)
            .expect("read-only mode should not fail");
        assert!(
            !path.exists(),
            "read-only mode must not create a cache file"
        );

        persist_dashboard_current_session_events_if_allowed(&entry, true)
            .expect("writable mode should persist the cache");
        assert!(path.is_file(), "writable mode should create the cache file");
        let _ = std::fs::remove_dir_all(root);
    }
}

#[cfg(test)]
pub(super) fn dashboard_token_events_delta_limit(
    previous: &[postgres::ObservabilitySnapshotKindSummary],
    current: &[postgres::ObservabilitySnapshotKindSummary],
    overlap_rows: i64,
) -> Option<i64> {
    let previous = previous
        .iter()
        .map(|item| (item.snapshot_kind.clone(), item))
        .collect::<BTreeMap<_, _>>();
    let current = current
        .iter()
        .map(|item| (item.snapshot_kind.clone(), item))
        .collect::<BTreeMap<_, _>>();
    let kinds = previous
        .keys()
        .chain(current.keys())
        .cloned()
        .collect::<BTreeSet<_>>();
    let mut delta_total = 0_i64;
    for kind in kinds {
        let previous_item = previous.get(&kind);
        let current_item = current.get(&kind);
        let previous_count = previous_item.map(|item| item.snapshots_count).unwrap_or(0);
        let current_count = current_item.map(|item| item.snapshots_count).unwrap_or(0);
        if current_count < previous_count {
            return None;
        }
        let previous_latest = previous_item.and_then(|item| item.latest_created_at_epoch_ms);
        let current_latest = current_item.and_then(|item| item.latest_created_at_epoch_ms);
        if current_latest < previous_latest {
            return None;
        }
        // COUNT + MAX(created_at) cannot prove append-only order. Require a present,
        // unchanged content fingerprint before using the overlap-based delta shortcut.
        let previous_fingerprint =
            previous_item.and_then(|item| item.content_fingerprint.as_deref());
        let current_fingerprint = current_item.and_then(|item| item.content_fingerprint.as_deref());
        if previous_fingerprint.is_none()
            || current_fingerprint.is_none()
            || previous_fingerprint != current_fingerprint
        {
            return None;
        }
        // An unchanged full-content fingerprint cannot prove that a count increase is a tail-only
        // append. Treat this contradictory summary as inconsistent and require a full read too.
        if current_count != previous_count {
            return None;
        }
        delta_total = delta_total.saturating_add(current_count.saturating_sub(previous_count));
    }
    if delta_total == 0 {
        None
    } else {
        // Fetch every newly appended row plus a recent overlap to refresh shadowed versions.
        // A large append must not force a full-history scan on every dashboard refresh.
        Some(delta_total.saturating_add(overlap_rows.max(0)))
    }
}

pub(super) fn event_shadow_version_key(event: &TokenBudgetEvent) -> (i64, i64, EventShadowId) {
    (
        event.created_at_epoch_ms,
        event.ingested_at_epoch_ms,
        event
            .snapshot_id
            .as_ref()
            .map(|snapshot_id| EventShadowId::Snapshot(*snapshot_id))
            .unwrap_or_else(|| EventShadowId::EventId(event.event_id.clone())),
    )
}

#[cfg(test)]
pub(super) fn live_usage_identity_shadow_key(event: &TokenBudgetEvent) -> Option<String> {
    if event.traffic_class != "live" {
        return None;
    }
    let event_id = event.event_id.trim();
    if event_id.is_empty() {
        return None;
    }
    Some(format!(
        "{}:{}:{}:{}:{}:{}",
        event.project,
        event.namespace,
        event.agent_scope,
        event.measurement_scope,
        event.source_kind,
        event_id
    ))
}

#[cfg(test)]
pub(super) fn dashboard_token_event_merge_key(event: &TokenBudgetEvent) -> String {
    if event.traffic_class == "live"
        && let Some(context_pack_id) = event
            .context_pack_id
            .as_ref()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
    {
        return format!(
            "{}:{}:{}:{}:{}:{}",
            event.project,
            event.namespace,
            event.agent_scope,
            event.measurement_scope,
            event.source_kind,
            context_pack_id
        );
    }
    live_usage_identity_shadow_key(event).unwrap_or_else(|| {
        format!(
            "{}:{}:{}:{}:{}:{}",
            event.project,
            event.namespace,
            event.measurement_scope,
            event.traffic_class,
            event.source_kind,
            event.event_id
        )
    })
}

#[cfg(test)]
pub(super) fn merge_dashboard_token_events(
    previous_events: &[TokenBudgetEvent],
    delta_events: Vec<TokenBudgetEvent>,
) -> Vec<TokenBudgetEvent> {
    // Keep event payloads in one contiguous Vec and let the tree hold only identity -> index.
    // The old BTreeMap<String, TokenBudgetEvent> allocated a tree node for every full event,
    // then moved the events into a second Vec. Ordering is preserved by draining indices in the
    // BTreeMap's key order, exactly matching BTreeMap::into_values().
    let capacity = previous_events.len().saturating_add(delta_events.len());
    let mut event_slots = Vec::<Option<TokenBudgetEvent>>::with_capacity(capacity);
    let mut index_by_key = BTreeMap::<String, usize>::new();
    for event in previous_events.iter().cloned().chain(delta_events) {
        let key = dashboard_token_event_merge_key(&event);
        if let Some(index) = index_by_key.get(&key).copied() {
            let existing = event_slots[index]
                .as_ref()
                .expect("merge index must reference an event");
            if event_shadow_version_key(existing) >= event_shadow_version_key(&event) {
                continue;
            }
            event_slots[index] = Some(event);
        } else {
            let index = event_slots.len();
            index_by_key.insert(key, index);
            event_slots.push(Some(event));
        }
    }
    index_by_key
        .into_values()
        .map(|index| {
            event_slots[index]
                .take()
                .expect("every merge index must yield one event")
        })
        .collect()
}

#[cfg(test)]
mod token_event_cache_weak_reference_tests {
    use super::{
        MAX_READ_ONLY_TOKEN_EVENT_CACHE_HEAP_BYTES,
        dashboard_current_session_events_cache_active_events_for_mode,
        dashboard_current_session_events_cache_entry, dashboard_token_events_cache_active_events,
        dashboard_token_events_cache_active_events_for_mode, dashboard_token_events_cache_entry,
        estimated_token_events_heap_bytes, should_retain_read_only_events,
    };
    use crate::postgres::ObservabilitySnapshotKindSummary;
    use std::path::Path;
    use std::sync::Arc;

    fn summary() -> Vec<ObservabilitySnapshotKindSummary> {
        vec![ObservabilitySnapshotKindSummary {
            snapshot_kind: "token_budget_event".to_string(),
            snapshots_count: 1,
            latest_created_at_epoch_ms: Some(1),
            content_fingerprint: Some("fingerprint".to_string()),
        }]
    }

    #[test]
    fn persistent_token_cache_shares_weak_reference_without_pinning_after_last_reader() {
        let events = Arc::new(Vec::new());
        let entry = dashboard_token_events_cache_entry(
            Path::new("/tmp/amai-weak-token-cache-test"),
            "signature",
            &["token_budget_event"],
            &summary(),
            &events,
            true,
        );
        assert!(entry.raw_events.is_none());
        let shared = dashboard_token_events_cache_active_events(&entry).expect("active weak Arc");
        assert!(Arc::ptr_eq(&events, &shared));
        drop(shared);
        drop(events);
        assert!(dashboard_token_events_cache_active_events(&entry).is_none());
    }

    #[test]
    fn read_only_token_cache_retains_strong_arc_and_weak_lookup_still_matches() {
        let events = Arc::new(Vec::new());
        let entry = dashboard_token_events_cache_entry(
            Path::new("/tmp/amai-weak-token-cache-readonly-test"),
            "signature",
            &["token_budget_event"],
            &summary(),
            &events,
            false,
        );
        drop(events);
        let retained = dashboard_token_events_cache_active_events(&entry).expect("strong Arc");
        assert_eq!(retained.len(), 0);
        assert!(
            entry
                .raw_events_weak
                .as_ref()
                .and_then(std::sync::Weak::upgrade)
                .is_some()
        );
    }

    #[test]
    fn writable_cache_hit_demotes_read_only_token_history_to_weak_reference() {
        let events = Arc::new(Vec::<crate::token_budget::TokenBudgetEvent>::new());
        let mut entry = dashboard_token_events_cache_entry(
            Path::new("/tmp/amai-weak-token-cache-mode-transition"),
            "signature",
            &["token_budget_event"],
            &summary(),
            &events,
            false,
        );
        drop(events);

        let active =
            dashboard_token_events_cache_active_events_for_mode(&mut entry, true)
                .expect("read-only cache hit should remain usable by the active caller");
        assert!(entry.raw_events.is_none());
        assert!(
            entry
                .raw_events_weak
                .as_ref()
                .and_then(std::sync::Weak::upgrade)
                .is_some(),
            "weak reference should remain valid while the caller owns the Arc"
        );
        drop(active);
        assert!(
            entry
                .raw_events_weak
                .as_ref()
                .and_then(std::sync::Weak::upgrade)
                .is_none(),
            "writable global cache must not retain the completed reader's history"
        );
    }

    #[test]
    fn writable_current_session_cache_hit_demotes_read_only_events_to_weak_reference() {
        let events = Arc::new(Vec::<crate::token_budget::TokenBudgetEvent>::new());
        let mut entry = dashboard_current_session_events_cache_entry(
            Path::new("/tmp/amai-current-session-cache-mode-transition"),
            "signature",
            90 * 60_000,
            &events,
            false,
        );
        drop(events);

        let active =
            dashboard_current_session_events_cache_active_events_for_mode(&mut entry, true)
                .expect("read-only current-session cache hit should remain usable");
        assert!(entry.events.is_none());
        assert!(
            entry
                .events_weak
                .as_ref()
                .and_then(std::sync::Weak::upgrade)
                .is_some(),
            "weak current-session reference should remain valid while the caller owns the Arc"
        );
        drop(active);
        assert!(
            entry
                .events_weak
                .as_ref()
                .and_then(std::sync::Weak::upgrade)
                .is_none(),
            "writable current-session cache must not pin completed history"
        );
    }

    #[test]
    fn read_only_history_retention_obeys_estimated_heap_budget() {
        assert!(should_retain_read_only_events(0, false));
        assert!(should_retain_read_only_events(
            MAX_READ_ONLY_TOKEN_EVENT_CACHE_HEAP_BYTES,
            false
        ));
        assert!(!should_retain_read_only_events(
            MAX_READ_ONLY_TOKEN_EVENT_CACHE_HEAP_BYTES.saturating_add(1),
            false
        ));
        assert!(!should_retain_read_only_events(0, true));

        let events = Vec::<crate::token_budget::TokenBudgetEvent>::with_capacity(4);
        let minimum_inline_capacity =
            4 * std::mem::size_of::<crate::token_budget::TokenBudgetEvent>();
        assert!(
            estimated_token_events_heap_bytes(&events, events.capacity())
                >= minimum_inline_capacity
        );
    }
}

#[cfg(test)]
mod dashboard_token_events_singleflight_tests {
    use super::{
        cached_dashboard_token_events_report_events, dashboard_token_events_load_cell,
        store_dashboard_token_events_report_events,
    };
    use crate::token_budget::TokenBudgetEvent;
    use std::path::Path;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[test]
    fn concurrent_same_signature_loads_run_the_initializer_once() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("test runtime");
        runtime.block_on(async {
            let cell = dashboard_token_events_load_cell(
                Path::new("/tmp/amai-singleflight-same-key"),
                &["token_budget_event", "token_benchmark"],
                "same-signature",
                90 * 60_000,
            );
            let attempts = Arc::new(AtomicUsize::new(0));
            let left_attempts = Arc::clone(&attempts);
            let right_attempts = Arc::clone(&attempts);
            let (left, right) = tokio::join!(
                cell.get_or_try_init(|| async move {
                    left_attempts.fetch_add(1, Ordering::SeqCst);
                    tokio::task::yield_now().await;
                    Ok::<_, anyhow::Error>(Arc::new(Vec::<TokenBudgetEvent>::new()))
                }),
                cell.get_or_try_init(|| async move {
                    right_attempts.fetch_add(1, Ordering::SeqCst);
                    tokio::task::yield_now().await;
                    Ok::<_, anyhow::Error>(Arc::new(Vec::<TokenBudgetEvent>::new()))
                })
            );
            let left = left.expect("first load");
            let right = right.expect("second load");
            assert_eq!(attempts.load(Ordering::SeqCst), 1);
            assert!(Arc::ptr_eq(left, right));
        });
    }

    #[test]
    fn load_cells_are_scoped_by_session_gap() {
        let root = Path::new("/tmp/amai-singleflight-gap-key");
        let left = dashboard_token_events_load_cell(
            root,
            &["token_budget_event"],
            "same-signature",
            90 * 60_000,
        );
        let same = dashboard_token_events_load_cell(
            root,
            &["token_budget_event"],
            "same-signature",
            90 * 60_000,
        );
        let other_gap = dashboard_token_events_load_cell(
            root,
            &["token_budget_event"],
            "same-signature",
            30 * 60_000,
        );
        assert!(Arc::ptr_eq(&left, &same));
        assert!(!Arc::ptr_eq(&left, &other_gap));
    }

    #[test]
    fn normalized_report_cache_shares_while_active_but_does_not_pin_history() {
        let root = Path::new("/tmp/amai-normalized-report-weak-cache");
        let events = Arc::new(Vec::<TokenBudgetEvent>::new());
        store_dashboard_token_events_report_events(
            root,
            &["token_budget_event"],
            "same-signature",
            90 * 60_000,
            &events,
        );
        let cached = cached_dashboard_token_events_report_events(
            root,
            &["token_budget_event"],
            "same-signature",
            90 * 60_000,
        )
        .expect("active normalized report should be shareable");
        assert!(Arc::ptr_eq(&events, &cached));
        drop(cached);
        drop(events);
        assert!(
            cached_dashboard_token_events_report_events(
                root,
                &["token_budget_event"],
                "same-signature",
                90 * 60_000,
            )
            .is_none()
        );
        assert!(
            cached_dashboard_token_events_report_events(
                root,
                &["token_budget_event"],
                "same-signature",
                30 * 60_000,
            )
            .is_none()
        );
    }

    #[test]
    fn different_signatures_do_not_share_a_load_cell() {
        let left = dashboard_token_events_load_cell(
            Path::new("/tmp/amai-singleflight-different-key"),
            &["token_budget_event"],
            "signature-a",
            90 * 60_000,
        );
        let right = dashboard_token_events_load_cell(
            Path::new("/tmp/amai-singleflight-different-key"),
            &["token_budget_event"],
            "signature-b",
            90 * 60_000,
        );
        assert!(!Arc::ptr_eq(&left, &right));
    }
}

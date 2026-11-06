use super::*;

#[derive(Debug, Clone)]
pub(super) struct DashboardTokenEventsCache {
    pub(super) repo_root: PathBuf,
    pub(super) signature: String,
    pub(super) snapshot_kinds: Vec<String>,
    pub(super) summary: Vec<postgres::ObservabilitySnapshotKindSummary>,
    // Persistent mode keeps only a weak event reference: active callers can share the same
    // history, but the global cache does not pin a second full vector after they finish.
    // Read-only mode may retain a strong Arc because it cannot rely on the persistent file.
    pub(super) raw_events: Option<std::sync::Arc<Vec<TokenBudgetEvent>>>,
    pub(super) raw_events_weak: Option<std::sync::Weak<Vec<TokenBudgetEvent>>>,
}

#[derive(Debug, Clone)]
pub(super) struct DashboardCurrentSessionEventsCache {
    pub(super) repo_root: PathBuf,
    pub(super) signature: String,
    pub(super) session_gap_ms: i64,
    // Writable mode retains only a Weak reference so a large session cannot stay pinned after
    // the report completes. Active callers may still share the same Arc while it is alive.
    // Read-only mode may hold a strong Arc because it cannot rely on a persistent cache write.
    pub(super) events: Option<std::sync::Arc<Vec<TokenBudgetEvent>>>,
    pub(super) events_weak: Option<std::sync::Weak<Vec<TokenBudgetEvent>>>,
}

#[derive(Debug, Clone)]
pub(super) struct DashboardLiveTurnRetrievalCache {
    pub(super) repo_root: PathBuf,
    pub(super) thread_id: String,
    pub(super) lower_bound: i64,
    pub(super) upper_bound: i64,
    pub(super) invalidation_epoch_ms: i64,
    pub(super) context_pack_ids: BTreeSet<String>,
    pub(super) retrieval_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedDashboardTokenEventsCache {
    cache_version: String,
    repo_root: String,
    signature: String,
    snapshot_kinds: Vec<String>,
    #[serde(default)]
    summary: Vec<postgres::ObservabilitySnapshotKindSummary>,
    raw_events: Vec<TokenBudgetEvent>,
}

#[derive(Serialize)]
struct PersistedDashboardTokenEventsCacheRef<'a> {
    cache_version: &'a str,
    repo_root: &'a str,
    signature: &'a str,
    snapshot_kinds: &'a [String],
    summary: &'a [postgres::ObservabilitySnapshotKindSummary],
    raw_events: &'a [TokenBudgetEvent],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedDashboardCurrentSessionEventsCache {
    cache_version: String,
    repo_root: String,
    signature: String,
    session_gap_ms: i64,
    events: Vec<TokenBudgetEvent>,
}

#[derive(Serialize)]
struct PersistedDashboardCurrentSessionEventsCacheRef<'a> {
    cache_version: &'a str,
    repo_root: &'a str,
    signature: &'a str,
    session_gap_ms: i64,
    events: &'a [TokenBudgetEvent],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedDashboardTokenEventsInvalidationCache {
    cache_version: String,
    repo_root: String,
    latest_recorded_at_epoch_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedDashboardLiveTurnRetrievalCache {
    cache_version: String,
    repo_root: String,
    thread_id: String,
    lower_bound: i64,
    upper_bound: i64,
    invalidation_epoch_ms: i64,
    context_pack_ids: BTreeSet<String>,
    retrieval_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedDashboardLiveTurnRetrievalInvalidationCache {
    cache_version: String,
    repo_root: String,
    latest_recorded_at_epoch_ms: i64,
}

fn dashboard_token_events_shared_cache_path(repo_root: &Path) -> PathBuf {
    repo_root.join(DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_RELATIVE_PATH)
}

fn dashboard_token_events_invalidation_shared_cache_path(repo_root: &Path) -> PathBuf {
    repo_root.join(DASHBOARD_TOKEN_EVENTS_INVALIDATION_SHARED_CACHE_RELATIVE_PATH)
}

fn dashboard_current_session_events_shared_cache_path(repo_root: &Path) -> PathBuf {
    repo_root.join(DASHBOARD_CURRENT_SESSION_EVENTS_SHARED_CACHE_RELATIVE_PATH)
}

fn dashboard_live_turn_retrieval_shared_cache_path(repo_root: &Path) -> PathBuf {
    repo_root.join(DASHBOARD_LIVE_TURN_RETRIEVAL_SHARED_CACHE_RELATIVE_PATH)
}

fn dashboard_live_turn_retrieval_invalidation_shared_cache_path(repo_root: &Path) -> PathBuf {
    repo_root.join(DASHBOARD_LIVE_TURN_RETRIEVAL_INVALIDATION_SHARED_CACHE_RELATIVE_PATH)
}

pub(super) fn load_shared_dashboard_token_events(
    repo_root: &Path,
) -> Option<DashboardTokenEventsCache> {
    let path = dashboard_token_events_shared_cache_path(repo_root);
    let file = fs::File::open(&path).ok()?;
    let reader = std::io::BufReader::new(file);
    let persisted: PersistedDashboardTokenEventsCache = serde_json::from_reader(reader).ok()?;
    if persisted.cache_version != DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_VERSION
        && persisted.cache_version != DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_LEGACY_VERSION
    {
        return None;
    }
    if canonical_repo_root(Path::new(&persisted.repo_root)) != canonical_repo_root(repo_root) {
        return None;
    }
    Some(DashboardTokenEventsCache {
        repo_root: canonical_repo_root(repo_root),
        signature: persisted.signature,
        snapshot_kinds: persisted.snapshot_kinds,
        summary: persisted.summary,
        raw_events: Some(std::sync::Arc::new(persisted.raw_events)),
        raw_events_weak: None,
    })
}

pub(super) fn load_shared_dashboard_token_events_invalidation(repo_root: &Path) -> Option<i64> {
    let path = dashboard_token_events_invalidation_shared_cache_path(repo_root);
    let bytes = fs::read(&path).ok()?;
    let persisted: PersistedDashboardTokenEventsInvalidationCache =
        serde_json::from_slice(&bytes).ok()?;
    if persisted.cache_version != DASHBOARD_TOKEN_EVENTS_INVALIDATION_SHARED_CACHE_VERSION {
        return None;
    }
    if canonical_repo_root(Path::new(&persisted.repo_root)) != canonical_repo_root(repo_root) {
        return None;
    }
    Some(persisted.latest_recorded_at_epoch_ms)
}

pub(super) fn load_shared_dashboard_current_session_events(
    repo_root: &Path,
    signature: &str,
    session_gap_ms: i64,
) -> Option<Vec<TokenBudgetEvent>> {
    let path = dashboard_current_session_events_shared_cache_path(repo_root);
    // Current-session caches can be sizable too; stream JSON from disk so raw serialized bytes
    // do not coexist with the parsed event vector during cache restoration.
    let reader = std::io::BufReader::new(fs::File::open(&path).ok()?);
    let persisted: PersistedDashboardCurrentSessionEventsCache =
        serde_json::from_reader(reader).ok()?;
    if persisted.cache_version != DASHBOARD_CURRENT_SESSION_EVENTS_SHARED_CACHE_VERSION {
        return None;
    }
    if canonical_repo_root(Path::new(&persisted.repo_root)) != canonical_repo_root(repo_root) {
        return None;
    }
    (persisted.signature == signature && persisted.session_gap_ms == session_gap_ms)
        .then_some(persisted.events)
}

pub(super) fn load_shared_dashboard_live_turn_retrieval_cache(
    repo_root: &Path,
) -> Option<DashboardLiveTurnRetrievalCache> {
    let path = dashboard_live_turn_retrieval_shared_cache_path(repo_root);
    let bytes = fs::read(&path).ok()?;
    let persisted: PersistedDashboardLiveTurnRetrievalCache =
        serde_json::from_slice(&bytes).ok()?;
    if persisted.cache_version != DASHBOARD_LIVE_TURN_RETRIEVAL_SHARED_CACHE_VERSION {
        return None;
    }
    if canonical_repo_root(Path::new(&persisted.repo_root)) != canonical_repo_root(repo_root) {
        return None;
    }
    Some(DashboardLiveTurnRetrievalCache {
        repo_root: canonical_repo_root(repo_root),
        thread_id: persisted.thread_id,
        lower_bound: persisted.lower_bound,
        upper_bound: persisted.upper_bound,
        invalidation_epoch_ms: persisted.invalidation_epoch_ms,
        context_pack_ids: persisted.context_pack_ids,
        retrieval_count: persisted.retrieval_count,
    })
}

pub(super) fn write_shared_dashboard_live_turn_retrieval_cache(
    entry: &DashboardLiveTurnRetrievalCache,
) -> Result<()> {
    let path = dashboard_live_turn_retrieval_shared_cache_path(&entry.repo_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let persisted = PersistedDashboardLiveTurnRetrievalCache {
        cache_version: DASHBOARD_LIVE_TURN_RETRIEVAL_SHARED_CACHE_VERSION.to_string(),
        repo_root: entry.repo_root.display().to_string(),
        thread_id: entry.thread_id.clone(),
        lower_bound: entry.lower_bound,
        upper_bound: entry.upper_bound,
        invalidation_epoch_ms: entry.invalidation_epoch_ms,
        context_pack_ids: entry.context_pack_ids.clone(),
        retrieval_count: entry.retrieval_count,
    };
    fs::write(&path, serde_json::to_vec(&persisted)?)
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

pub(super) fn load_shared_dashboard_live_turn_retrieval_invalidation(
    repo_root: &Path,
) -> Option<i64> {
    let path = dashboard_live_turn_retrieval_invalidation_shared_cache_path(repo_root);
    let bytes = fs::read(&path).ok()?;
    let persisted: PersistedDashboardLiveTurnRetrievalInvalidationCache =
        serde_json::from_slice(&bytes).ok()?;
    if persisted.cache_version != DASHBOARD_LIVE_TURN_RETRIEVAL_INVALIDATION_SHARED_CACHE_VERSION {
        return None;
    }
    if canonical_repo_root(Path::new(&persisted.repo_root)) != canonical_repo_root(repo_root) {
        return None;
    }
    Some(persisted.latest_recorded_at_epoch_ms)
}

pub(super) fn write_shared_dashboard_live_turn_retrieval_invalidation(
    repo_root: &Path,
    latest_recorded_at_epoch_ms: i64,
) -> Result<()> {
    let repo_root = canonical_repo_root(repo_root);
    let path = dashboard_live_turn_retrieval_invalidation_shared_cache_path(&repo_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let persisted = PersistedDashboardLiveTurnRetrievalInvalidationCache {
        cache_version: DASHBOARD_LIVE_TURN_RETRIEVAL_INVALIDATION_SHARED_CACHE_VERSION.to_string(),
        repo_root: repo_root.display().to_string(),
        latest_recorded_at_epoch_ms,
    };
    fs::write(&path, serde_json::to_vec(&persisted)?)
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
pub(super) fn write_shared_dashboard_token_events(entry: &DashboardTokenEventsCache) -> Result<()> {
    let raw_events = entry
        .raw_events
        .as_deref()
        .ok_or_else(|| anyhow!("token-event cache payload is not resident in memory"))?;
    write_shared_dashboard_token_events_with_raw_events(entry, raw_events.as_slice())
}

pub(super) fn write_shared_dashboard_token_events_with_raw_events(
    entry: &DashboardTokenEventsCache,
    raw_events: &[TokenBudgetEvent],
) -> Result<()> {
    let path = dashboard_token_events_shared_cache_path(&entry.repo_root);
    let repo_root = entry.repo_root.display().to_string();
    let persisted = PersistedDashboardTokenEventsCacheRef {
        cache_version: DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_VERSION,
        repo_root: &repo_root,
        signature: &entry.signature,
        snapshot_kinds: &entry.snapshot_kinds,
        summary: &entry.summary,
        raw_events,
    };
    crate::atomic_file::replace_with_writer(&path, 0o600, Some(&entry.repo_root), |file| {
        let mut writer = std::io::BufWriter::new(file);
        serde_json::to_writer(&mut writer, &persisted)
            .context("failed to serialize token event cache")?;
        std::io::Write::flush(&mut writer).context("failed to flush token event cache")?;
        Ok(())
    })
    .with_context(|| format!("failed to atomically write {}", path.display()))
}

pub(super) fn write_shared_dashboard_current_session_events(
    entry: &DashboardCurrentSessionEventsCache,
) -> Result<()> {
    let path = dashboard_current_session_events_shared_cache_path(&entry.repo_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let events = entry
        .events
        .as_ref()
        .cloned()
        .or_else(|| {
            entry
                .events_weak
                .as_ref()
                .and_then(std::sync::Weak::upgrade)
        })
        .context("current-session cache event vector is no longer available")?;
    let repo_root = entry.repo_root.display().to_string();
    let persisted = PersistedDashboardCurrentSessionEventsCacheRef {
        cache_version: DASHBOARD_CURRENT_SESSION_EVENTS_SHARED_CACHE_VERSION,
        repo_root: &repo_root,
        signature: &entry.signature,
        session_gap_ms: entry.session_gap_ms,
        events: events.as_slice(),
    };
    crate::atomic_file::replace_with_writer(&path, 0o600, Some(&entry.repo_root), |file| {
        let mut writer = std::io::BufWriter::new(file);
        serde_json::to_writer(&mut writer, &persisted)
            .context("failed to serialize current-session event cache")?;
        std::io::Write::flush(&mut writer)
            .context("failed to flush current-session event cache")?;
        Ok(())
    })
    .with_context(|| format!("failed to atomically write {}", path.display()))
}

pub(super) fn write_shared_dashboard_token_events_invalidation(
    repo_root: &Path,
    latest_recorded_at_epoch_ms: i64,
) -> Result<()> {
    let repo_root = canonical_repo_root(repo_root);
    let path = dashboard_token_events_invalidation_shared_cache_path(&repo_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let persisted = PersistedDashboardTokenEventsInvalidationCache {
        cache_version: DASHBOARD_TOKEN_EVENTS_INVALIDATION_SHARED_CACHE_VERSION.to_string(),
        repo_root: repo_root.display().to_string(),
        latest_recorded_at_epoch_ms,
    };
    fs::write(&path, serde_json::to_vec(&persisted)?)
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod token_events_cache_tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    fn temporary_repo_root(label: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "amai-token-events-cache-{label}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ));
        fs::create_dir_all(&root).expect("create temporary repo root");
        root
    }

    fn test_summary(count: i64) -> Vec<postgres::ObservabilitySnapshotKindSummary> {
        vec![postgres::ObservabilitySnapshotKindSummary {
            snapshot_kind: "token_budget_event".to_string(),
            snapshots_count: count,
            latest_created_at_epoch_ms: Some(1_800_000_000_000),
            content_fingerprint: None,
        }]
    }

    #[test]
    fn v4_token_event_cache_roundtrips_summary_and_uses_atomic_private_write() {
        let root = temporary_repo_root("v4-roundtrip");
        let entry = DashboardTokenEventsCache {
            repo_root: canonical_repo_root(&root),
            signature: "test-signature".to_string(),
            snapshot_kinds: vec!["token_budget_event".to_string()],
            summary: test_summary(23_974),
            raw_events: Some(std::sync::Arc::new(Vec::new())),
            raw_events_weak: None,
        };
        write_shared_dashboard_token_events(&entry).expect("write v4 cache");
        let path = dashboard_token_events_shared_cache_path(&root);
        let persisted: serde_json::Value = serde_json::from_reader(std::io::BufReader::new(
            fs::File::open(&path).expect("open cache"),
        ))
        .expect("parse persisted cache metadata");
        assert_eq!(
            persisted["cache_version"].as_str(),
            Some(DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_VERSION)
        );
        assert_eq!(
            persisted["summary"][0]["snapshots_count"].as_i64(),
            Some(23_974)
        );

        let loaded = load_shared_dashboard_token_events(&root).expect("load v4 cache");
        assert_eq!(loaded.signature, "test-signature");
        assert_eq!(loaded.summary.len(), 1);
        assert_eq!(loaded.summary[0].snapshots_count, 23_974);
        assert_eq!(
            loaded.raw_events.as_ref().map(|events| events.len()),
            Some(0)
        );
        #[cfg(unix)]
        assert_eq!(
            fs::metadata(&path)
                .expect("stat cache")
                .permissions()
                .mode()
                & 0o777,
            0o600,
            "cache files should not be world-readable because event payloads can contain query/context metadata"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn cache_v3_is_rejected_after_snapshot_consistency_contract_changed() {
        let root = temporary_repo_root("v3-stale-contract");
        let path = dashboard_token_events_shared_cache_path(&root);
        fs::create_dir_all(path.parent().expect("cache parent")).expect("create cache parent");
        let stale = serde_json::json!({
            "cache_version": "dashboard-token-events-cache-v3",
            "repo_root": canonical_repo_root(&root).display().to_string(),
            "signature": "same-metadata-signature",
            "snapshot_kinds": ["token_budget_event"],
            "summary": test_summary(2),
            "raw_events": []
        });
        fs::write(
            &path,
            serde_json::to_vec(&stale).expect("serialize stale v3 cache"),
        )
        .expect("write stale v3 cache");

        assert!(
            load_shared_dashboard_token_events(&root).is_none(),
            "v3 artifacts may have been written with metadata and payload from different statement snapshots"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn current_session_cache_v2_is_rejected_after_explicit_session_completeness_fix() {
        let root = temporary_repo_root("current-session-v2-stale");
        let path = dashboard_current_session_events_shared_cache_path(&root);
        fs::create_dir_all(path.parent().expect("cache parent")).expect("create cache parent");
        let stale = serde_json::json!({
            "cache_version": "dashboard-current-session-events-cache-v2",
            "repo_root": canonical_repo_root(&root).display().to_string(),
            "signature": "same-content-signature",
            "session_gap_ms": 90 * 60_000,
            "events": []
        });
        fs::write(
            &path,
            serde_json::to_vec(&stale).expect("serialize stale current-session cache"),
        )
        .expect("write stale current-session cache");

        assert!(
            load_shared_dashboard_current_session_events(
                &root,
                "same-content-signature",
                90 * 60_000
            )
            .is_none(),
            "v2 current-session entries may contain a truncated explicit session_id selection"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn legacy_v2_cache_is_readable_then_can_be_upgraded_with_live_summary() {
        let root = temporary_repo_root("v2-legacy");
        let path = dashboard_token_events_shared_cache_path(&root);
        fs::create_dir_all(path.parent().expect("cache parent")).expect("create cache parent");
        let legacy = serde_json::json!({
            "cache_version": DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_LEGACY_VERSION,
            "repo_root": canonical_repo_root(&root).display().to_string(),
            "signature": "legacy-signature",
            "snapshot_kinds": ["token_budget_event"],
            "raw_events": []
        });
        fs::write(
            &path,
            serde_json::to_vec(&legacy).expect("serialize legacy cache"),
        )
        .expect("write legacy cache");

        let mut loaded = load_shared_dashboard_token_events(&root).expect("load legacy v2 cache");
        assert_eq!(loaded.signature, "legacy-signature");
        assert!(
            loaded.summary.is_empty(),
            "v2 cache had no summary baseline"
        );
        loaded.summary = test_summary(23_974);
        write_shared_dashboard_token_events(&loaded).expect("upgrade legacy cache to v4");

        let upgraded = load_shared_dashboard_token_events(&root).expect("reload upgraded cache");
        assert_eq!(upgraded.summary.len(), 1);
        assert_eq!(upgraded.summary[0].snapshots_count, 23_974);
        let persisted: serde_json::Value = serde_json::from_reader(std::io::BufReader::new(
            fs::File::open(&path).expect("open upgraded cache"),
        ))
        .expect("parse upgraded cache");
        assert_eq!(
            persisted["cache_version"].as_str(),
            Some(DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_VERSION)
        );
        let _ = fs::remove_dir_all(root);
    }
}

#[cfg(test)]
use crate::atomic_file;
use crate::cli::IndexProjectArgs;
use crate::config::{AppConfig, discover_repo_root};
use crate::postgres::RegisteredProjectRootChanged;
use crate::resource_governor_policy::{
    InfrastructureProbe, InfrastructureProbeState, InfrastructureSnapshot, ResourceBudgetDecision,
    ResourceGovernorConfig, evaluate_resource_budget_with_infrastructure,
};
use crate::{artifact_cleanup, indexer, observe, postgres, resource_governor};
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, hash_map::DefaultHasher};
use std::fs;
use std::future::Future;
use std::hash::{Hash, Hasher};
use std::io::{BufWriter, Write};
#[cfg(test)]
use std::os::fd::AsFd;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::{Mutex as AsyncMutex, Notify};
use tokio::time::{Instant, MissedTickBehavior};
use tokio_postgres::Client;
use uuid::Uuid;

const AUTOMATIC_MAINTENANCE_ADVISORY_LOCK_KEY: i64 = 0x414d41495f6d6169;
const AUTOMATIC_MAINTENANCE_CONFIG_RELATIVE_PATH: &str = "config/maintenance.toml";
const MAINTENANCE_JOB_STATE_VERSION: &str = "automatic-maintenance-job-state-v1";
const MAINTENANCE_WORKER_STATE_VERSION: &str = "automatic-maintenance-worker-state-v1";
const MAX_CODE_INDEX_QUEUE_MANIFEST_BYTES: u64 = 128 * 1024 * 1024;
const MAX_CODE_INDEX_QUEUE_CURSOR_BYTES: u64 = 1024 * 1024;
const MAX_MAINTENANCE_STATE_FILE_BYTES: u64 = 1024 * 1024;
const CODE_INDEX_WORKER_STACK_SIZE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct MaintenanceSchedule {
    code_index_interval_seconds: u64,
    auto_memory_extract_interval_seconds: u64,
    memory_consolidation_interval_seconds: u64,
    // Backward compatibility only: legacy provider-analytics scheduling is ignored.
    #[allow(dead_code)]
    #[serde(default, rename = "client_limit_trend_analysis_interval_seconds")]
    _legacy_client_limit_trend_analysis_interval_seconds: Option<u64>,
    import_packet_quarantine_resolution_interval_seconds: u64,
    snapshot_retention_interval_seconds: u64,
    startup_max_runtime_seconds: u64,
    code_index_max_runtime_seconds: u64,
    auto_memory_extract_max_runtime_seconds: u64,
    memory_consolidation_max_runtime_seconds: u64,
    #[allow(dead_code)]
    #[serde(default, rename = "client_limit_trend_analysis_max_runtime_seconds")]
    _legacy_client_limit_trend_analysis_max_runtime_seconds: Option<u64>,
    import_packet_quarantine_resolution_max_runtime_seconds: u64,
    snapshot_retention_max_runtime_seconds: u64,
    artifact_cleanup_max_runtime_seconds: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct CodeIndexSchedule {
    batch_files: usize,
    full_reconcile_interval_seconds: u64,
    watch_poll_seconds: u64,
    #[serde(default)]
    allowed_symlink_roots: BTreeMap<String, PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
struct MaintenanceJobState {
    artifact_version: String,
    job: String,
    status: String,
    interval_seconds: u64,
    last_started_epoch_ms: Option<u128>,
    last_finished_epoch_ms: Option<u128>,
    last_success_epoch_ms: Option<u128>,
    consecutive_failures: u64,
    last_error: Option<String>,
    process_id: u32,
}

#[derive(Debug, Clone, Serialize)]
struct MaintenanceWorkerState {
    artifact_version: &'static str,
    status: &'static str,
    pid: u32,
    updated_at_epoch_ms: u128,
    leader_lock_key: i64,
    jobs: &'static [&'static str],
}

#[derive(Debug, Clone, Serialize)]
struct FilesystemObserverState {
    artifact_version: &'static str,
    status: &'static str,
    pid: u32,
    updated_at_epoch_ms: u128,
    watched_roots: usize,
    dirty_roots: usize,
}

const CODE_INDEX_INVENTORY_STATE_VERSION: &str = "automatic-code-index-inventory-v3";
// Bump this version whenever collect_files path-filter policy changes.
const CODE_INDEX_QUEUE_MANIFEST_VERSION: &str = "automatic-code-index-queue-manifest-v2";
const CODE_INDEX_QUEUE_CURSOR_VERSION: &str = "automatic-code-index-queue-cursor-v1";
const FILESYSTEM_OBSERVER_STATE_VERSION: &str = "amai-filesystem-observer-v1";
type WatchedRoots = Arc<Mutex<BTreeSet<PathBuf>>>;
type DirtyRoots = Arc<Mutex<BTreeSet<PathBuf>>>;

/// Owns the dirty roots drained for one maintenance pass. If the pass exits
/// before its durable inventory state is committed, Drop restores the leased
/// roots so an infrastructure error cannot silently lose an observer event.
struct DirtyRootRequeueGuard {
    dirty_roots: DirtyRoots,
    roots_to_requeue: BTreeSet<PathBuf>,
}

impl DirtyRootRequeueGuard {
    fn new(dirty_roots: DirtyRoots, roots_to_requeue: BTreeSet<PathBuf>) -> Self {
        Self {
            dirty_roots,
            roots_to_requeue,
        }
    }

    fn replace_roots_to_requeue(&mut self, roots: BTreeSet<PathBuf>) {
        self.roots_to_requeue = roots;
    }
}

impl Drop for DirtyRootRequeueGuard {
    fn drop(&mut self) {
        if self.roots_to_requeue.is_empty() {
            return;
        }
        match self.dirty_roots.lock() {
            Ok(mut dirty_roots) => dirty_roots.append(&mut self.roots_to_requeue),
            Err(_) => {
                // A destructor must not panic while handling an earlier failure.
                let _ = writeln!(
                    std::io::stderr().lock(),
                    "Amai filesystem observer could not restore leased dirty roots because its queue lock was poisoned"
                );
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
struct CodeIndexInventoryState {
    artifact_version: String,
    // Completion means every currently available and approved root was reconciled.
    // Missing/inaccessible roots are tracked separately as known review items.
    last_full_reconciliation_epoch_ms: Option<u128>,
    last_processed_project_code: Option<String>,
    skipped_project_roots: Vec<String>,
    project_root_history: Vec<CodeIndexProjectRootRecord>,
    last_completed_root_scan_epoch_ms: Option<u128>,
    last_registered_project_root_count: usize,
    last_available_project_root_count: usize,
    last_unavailable_project_root_count: usize,
    last_blocked_project_root_count: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum CodeIndexProjectRootStatus {
    Missing,
    Inaccessible,
    NotDirectory,
    UnapprovedSymlinkTarget,
    Relocated,
    Restored,
    RegisteredRootChanged,
    NoLongerInActiveRegistry,
}

impl CodeIndexProjectRootStatus {
    fn blocks_full_reconciliation(self) -> bool {
        matches!(
            self,
            Self::NotDirectory | Self::UnapprovedSymlinkTarget | Self::Relocated
        )
    }

    fn is_currently_unavailable(self) -> bool {
        matches!(self, Self::Missing | Self::Inaccessible)
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Inaccessible => "inaccessible",
            Self::NotDirectory => "not_directory",
            Self::UnapprovedSymlinkTarget => "unapproved_symlink_target",
            Self::Relocated => "relocated",
            Self::Restored => "restored",
            Self::RegisteredRootChanged => "registered_root_changed",
            Self::NoLongerInActiveRegistry => "no_longer_in_active_registry",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct CodeIndexProjectRootRecord {
    project_code: String,
    registered_root: String,
    status: CodeIndexProjectRootStatus,
    first_observed_epoch_ms: u128,
    last_observed_epoch_ms: u128,
    observation_count: u64,
    resolved_epoch_ms: Option<u128>,
    last_error_kind: Option<String>,
    last_error: Option<String>,
}

#[derive(Debug, Clone)]
struct CodeIndexProjectRootObservation {
    project_code: String,
    registered_root: String,
    status: CodeIndexProjectRootStatus,
    error_kind: Option<String>,
    error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CodeIndexQueueManifest {
    artifact_version: String,
    snapshot_id: String,
    base_reconciliation_epoch_ms: Option<u128>,
    snapshot: indexer::CodeIndexSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
struct CodeIndexQueueCursor {
    artifact_version: String,
    snapshot_id: String,
    next_changed_path_index: usize,
    complete: bool,
}

fn code_index_queue_paths(
    repo_root: &Path,
    project_code: &str,
    namespace_code: &str,
) -> (PathBuf, PathBuf) {
    let mut hasher = DefaultHasher::new();
    project_code.hash(&mut hasher);
    namespace_code.hash(&mut hasher);
    let key = format!("{:016x}", hasher.finish());
    let root = maintenance_state_root(repo_root).join("code-index-queues");
    (
        root.join(format!("{key}.manifest.json")),
        root.join(format!("{key}.cursor.json")),
    )
}

fn invalidate_code_index_queue_generation(
    repo_root: &Path,
    project_code: &str,
    namespace_code: &str,
) -> Result<()> {
    let (manifest_path, cursor_path) =
        code_index_queue_paths(repo_root, project_code, namespace_code);
    for stale_path in [&manifest_path, &cursor_path] {
        indexer::remove_regular_file_no_follow(stale_path).with_context(|| {
            format!(
                "failed to invalidate stale code-index queue artifact {}",
                stale_path.display()
            )
        })?;
    }
    Ok(())
}

fn code_index_inventory_state_path(repo_root: &Path) -> PathBuf {
    maintenance_state_root(repo_root).join("code-index-inventory.json")
}

fn load_code_index_inventory_state(repo_root: &Path) -> Result<CodeIndexInventoryState> {
    let path = code_index_inventory_state_path(repo_root);
    let mut state = match read_bounded_state_file(&path, MAX_MAINTENANCE_STATE_FILE_BYTES)? {
        Some(bytes) => serde_json::from_slice(&bytes)
            .with_context(|| format!("invalid code-index inventory state {}", path.display()))?,
        None => CodeIndexInventoryState::default(),
    };
    state.artifact_version = CODE_INDEX_INVENTORY_STATE_VERSION.to_string();
    Ok(state)
}

fn project_root_status_for_io_error(error: &std::io::Error) -> CodeIndexProjectRootStatus {
    if error.kind() == std::io::ErrorKind::NotFound {
        CodeIndexProjectRootStatus::Missing
    } else {
        // Permission errors and transient filesystem errors are recorded distinctly from a
        // missing path, but neither is a reason to fail indexing of other registered projects.
        CodeIndexProjectRootStatus::Inaccessible
    }
}

fn reconcile_project_root_history(
    history: &mut Vec<CodeIndexProjectRootRecord>,
    current_observations: &[CodeIndexProjectRootObservation],
    active_project_roots: &BTreeMap<String, String>,
    now: u128,
) {
    let mut records = history
        .drain(..)
        .map(|record| {
            (
                (record.project_code.clone(), record.registered_root.clone()),
                record,
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut observed_keys = BTreeSet::new();

    for observation in current_observations {
        let key = (
            observation.project_code.clone(),
            observation.registered_root.clone(),
        );
        observed_keys.insert(key.clone());
        let record = records
            .entry(key)
            .or_insert_with(|| CodeIndexProjectRootRecord {
                project_code: observation.project_code.clone(),
                registered_root: observation.registered_root.clone(),
                status: observation.status,
                first_observed_epoch_ms: now,
                last_observed_epoch_ms: now,
                observation_count: 0,
                resolved_epoch_ms: None,
                last_error_kind: None,
                last_error: None,
            });
        let status_changed = record.status != observation.status;
        let error_changed = record.last_error_kind != observation.error_kind
            || record.last_error != observation.error;
        // Probe roots on every bounded indexing pass, but persist repeated identical absence
        // observations at most once per minute. Status/error changes are always persisted now.
        let observation_interval_elapsed =
            now.saturating_sub(record.last_observed_epoch_ms) >= 60_000;
        if record.observation_count == 0
            || status_changed
            || error_changed
            || observation_interval_elapsed
        {
            record.last_observed_epoch_ms = now;
            record.observation_count = record.observation_count.saturating_add(1);
            record.last_error_kind = observation.error_kind.clone();
            record.last_error = observation.error.clone();
        }
        record.status = observation.status;
        record.resolved_epoch_ms = None;
    }

    for (key, record) in &mut records {
        if observed_keys.contains(key) || record.resolved_epoch_ms.is_some() {
            continue;
        }
        let current_root = active_project_roots.get(&record.project_code);
        record.status = match current_root {
            Some(root) if root == &record.registered_root => CodeIndexProjectRootStatus::Restored,
            Some(_) => CodeIndexProjectRootStatus::RegisteredRootChanged,
            None => CodeIndexProjectRootStatus::NoLongerInActiveRegistry,
        };
        record.resolved_epoch_ms = Some(now);
    }

    let mut values = records.into_values().collect::<Vec<_>>();
    values.sort_by(|left, right| {
        left.project_code
            .cmp(&right.project_code)
            .then_with(|| left.registered_root.cmp(&right.registered_root))
    });
    // The history is diagnostic metadata, not an unbounded event log. Preserve every
    // unresolved review item and retain only the most recent 500 resolved history records.
    if values.len() > 500 {
        let mut unresolved = values
            .iter()
            .filter(|record| record.resolved_epoch_ms.is_none())
            .cloned()
            .collect::<Vec<_>>();
        let mut resolved = values
            .into_iter()
            .filter(|record| record.resolved_epoch_ms.is_some())
            .collect::<Vec<_>>();
        resolved.sort_by(|left, right| {
            right
                .last_observed_epoch_ms
                .cmp(&left.last_observed_epoch_ms)
        });
        resolved.truncate(500);
        unresolved.extend(resolved);
        unresolved.sort_by(|left, right| {
            left.project_code
                .cmp(&right.project_code)
                .then_with(|| left.registered_root.cmp(&right.registered_root))
        });
        values = unresolved;
    }
    *history = values;
}

fn code_index_inventory_report(state: &CodeIndexInventoryState) -> serde_json::Value {
    let unavailable = state
        .project_root_history
        .iter()
        .filter(|record| {
            record.resolved_epoch_ms.is_none() && record.status.is_currently_unavailable()
        })
        .collect::<Vec<_>>();
    let blocked = state
        .project_root_history
        .iter()
        .filter(|record| {
            record.resolved_epoch_ms.is_none() && record.status.blocks_full_reconciliation()
        })
        .collect::<Vec<_>>();
    serde_json::json!({
        "artifact_version": CODE_INDEX_INVENTORY_STATE_VERSION,
        "last_full_reconciliation_status": if state.last_full_reconciliation_epoch_ms.is_some() && blocked.is_empty() {
            "completed_for_all_available_roots"
        } else if !blocked.is_empty() {
            "blocked_by_unsafe_project_roots"
        } else {
            "not_yet_completed"
        },
        "last_full_reconciliation_epoch_ms": state.last_full_reconciliation_epoch_ms,
        "last_completed_root_scan_epoch_ms": state.last_completed_root_scan_epoch_ms,
        "last_completed_registered_project_root_count": state.last_completed_root_scan_epoch_ms.map(|_| state.last_registered_project_root_count),
        "last_completed_available_project_root_count": state.last_completed_root_scan_epoch_ms.map(|_| state.last_available_project_root_count),
        "last_completed_unavailable_project_root_count": state.last_completed_root_scan_epoch_ms.map(|_| state.last_unavailable_project_root_count),
        "last_completed_blocked_project_root_count": state.last_completed_root_scan_epoch_ms.map(|_| state.last_blocked_project_root_count),
        "last_processed_project_code": state.last_processed_project_code.as_deref(),
        "current_registered_root_skips": &state.skipped_project_roots,
        "unavailable_roots_are_review_items_not_index_failures": true,
        "currently_unavailable_project_roots": unavailable,
        "currently_blocked_project_roots": blocked,
        "project_root_history": &state.project_root_history,
        "agent_review_guidance": [
            "For a missing root, inspect project metadata, Git remotes/hosting, and available backups before proposing restoration.",
            "If an authoritative repository exists and the project is still wanted, propose restoring it to its registered root and allow normal indexing to resume.",
            "If the project is obsolete, propose retiring its automatic-index registration only after checking ownership and retained index references; do not delete records automatically.",
            "For an inaccessible, relocated, non-directory, or unapproved symlink root, report the exact path and cause before recommending any change."
        ]
    })
}

pub fn print_code_index_inventory(repo_root: &Path) -> Result<()> {
    let state = load_code_index_inventory_state(repo_root)?;
    let report = code_index_inventory_report(&state);
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn source_tree_fingerprint(root: &Path) -> Result<u64> {
    let mut files = indexer::collect_files(root, None, None)?;
    files.sort();
    let root_handle = indexer::open_directory_path_no_follow(root)?;
    let mut hasher = DefaultHasher::new();
    for path in files {
        let relative_path = path.strip_prefix(root).map_err(|_| {
            anyhow!(
                "watched source path escaped its registered root: {}",
                path.display()
            )
        })?;
        relative_path.hash(&mut hasher);
        let metadata = match indexer::source_metadata_from_root_handle_no_follow(
            &root_handle,
            root,
            relative_path,
        )? {
            Some(metadata) => metadata,
            None => continue,
        };
        metadata.len().hash(&mut hasher);
        let modified_epoch_ns = metadata
            .modified()
            .ok()
            .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        modified_epoch_ns.hash(&mut hasher);
        // mtime can be deliberately restored after a same-size rewrite. On Unix,
        // ctime still records the inode status change; device/inode also detect
        // atomic replacement even when path, size and timestamps are preserved.
        #[cfg(unix)]
        {
            metadata.dev().hash(&mut hasher);
            metadata.ino().hash(&mut hasher);
            metadata.ctime().hash(&mut hasher);
            metadata.ctime_nsec().hash(&mut hasher);
        }
    }
    Ok(hasher.finish())
}

/// A lightweight, persistent observer. It fingerprints only indexable paths and file metadata;
/// expensive hashing, parsing, embeddings, and database writes happen in the bounded worker job.
fn start_filesystem_change_observer(
    repo_root: PathBuf,
    watched_roots: WatchedRoots,
    dirty_roots: DirtyRoots,
    dirty_notify: Arc<Notify>,
    interval: Duration,
    mark_initial_roots_dirty: bool,
    shutdown: Arc<AtomicBool>,
) -> Result<thread::JoinHandle<()>> {
    let handle = thread::Builder::new()
        .name("amai-source-change-observer".to_string())
        .spawn(move || {
            let mut fingerprints = BTreeMap::<PathBuf, u64>::new();
            let mut initialized = false;
            loop {
                if shutdown.load(Ordering::SeqCst) {
                    break;
                }
                let roots = watched_roots
                    .lock()
                    .map(|roots| roots.clone())
                    .unwrap_or_default();
                let mut next_fingerprints = BTreeMap::new();
                let mut notify_worker = false;
                for root in roots {
                    if shutdown.load(Ordering::SeqCst) {
                        break;
                    }
                    if !root.is_dir() {
                        continue;
                    }
                    match source_tree_fingerprint(&root) {
                        Ok(fingerprint) => {
                            let changed = match fingerprints.get(&root) {
                                Some(previous) => *previous != fingerprint,
                                None => initialized || mark_initial_roots_dirty,
                            };
                            if changed {
                                let inserted = dirty_roots
                                    .lock()
                                    .map(|mut dirty| dirty.insert(root.clone()))
                                    .unwrap_or(false);
                                if inserted {
                                    // The dirty-root set remains authoritative. Persist the
                                    // observer heartbeat before notifying so queue-age evidence can
                                    // anchor the enqueue event before the worker is woken.
                                    notify_worker = true;
                                    eprintln!(
                                        "Amai filesystem observer queued changed source root {}",
                                        root.display()
                                    );
                                }
                            }
                            next_fingerprints.insert(root, fingerprint);
                        }
                        Err(error) => eprintln!(
                            "Amai filesystem observer could not fingerprint {}: {error:#}",
                            root.display()
                        ),
                    }
                }
                fingerprints = next_fingerprints;
                initialized = true;
                let observer_state = FilesystemObserverState {
                    artifact_version: FILESYSTEM_OBSERVER_STATE_VERSION,
                    status: "running",
                    pid: std::process::id(),
                    updated_at_epoch_ms: now_epoch_ms(),
                    watched_roots: fingerprints.len(),
                    dirty_roots: dirty_roots
                        .lock()
                        .map(|dirty| dirty.len())
                        .unwrap_or_default(),
                };
                if let Err(error) = atomic_json_write(
                    &maintenance_state_root(&repo_root).join("filesystem-observer.json"),
                    &observer_state,
                ) {
                    eprintln!("Amai filesystem observer heartbeat write failed: {error:#}");
                }
                if notify_worker {
                    // notify_one retains a permit if the worker has not polled
                    // its wait future yet; the queue remains the source of truth.
                    dirty_notify.notify_one();
                }
                thread::park_timeout(interval);
            }
            let stopped_state = FilesystemObserverState {
                artifact_version: FILESYSTEM_OBSERVER_STATE_VERSION,
                status: "stopped",
                pid: std::process::id(),
                updated_at_epoch_ms: now_epoch_ms(),
                watched_roots: fingerprints.len(),
                dirty_roots: dirty_roots
                    .lock()
                    .map(|dirty| dirty.len())
                    .unwrap_or_default(),
            };
            if let Err(error) = atomic_json_write(
                &maintenance_state_root(&repo_root).join("filesystem-observer.json"),
                &stopped_state,
            ) {
                eprintln!("Amai filesystem observer shutdown-state write failed: {error:#}");
            }
        })
        .context("failed to start Amai filesystem change observer")?;
    Ok(handle)
}

fn now_epoch_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis())
        .unwrap_or_default()
}

fn read_bounded_maintenance_config(path: &Path, max_bytes: u64) -> Result<String> {
    let parent = path
        .parent()
        .ok_or_else(|| anyhow!("maintenance config path has no parent: {}", path.display()))?;
    let file_name = path.file_name().ok_or_else(|| {
        anyhow!(
            "maintenance config path has no file name: {}",
            path.display()
        )
    })?;
    let parent_dir = indexer::open_directory_path_no_follow(parent).with_context(|| {
        format!(
            "failed to open maintenance config directory without symlinks: {}",
            parent.display()
        )
    })?;
    let bytes = indexer::read_bounded_regular_file_at(&parent_dir, file_name, path, max_bytes)?
        .ok_or_else(|| {
            anyhow!(
                "maintenance config is missing or unsafe: {}",
                path.display()
            )
        })?;
    String::from_utf8(bytes)
        .with_context(|| format!("maintenance config is not valid UTF-8: {}", path.display()))
}

fn load_schedule(repo_root: &Path) -> Result<MaintenanceSchedule> {
    let path = repo_root.join(AUTOMATIC_MAINTENANCE_CONFIG_RELATIVE_PATH);
    let content = read_bounded_maintenance_config(&path, 1024 * 1024).with_context(|| {
        format!(
            "failed to read automatic maintenance schedule {}",
            path.display()
        )
    })?;
    let schedule: MaintenanceSchedule = toml::from_str(&content)
        .with_context(|| format!("invalid automatic maintenance schedule {}", path.display()))?;
    let checks = [
        (
            "code_index_interval_seconds",
            schedule.code_index_interval_seconds,
            60,
            86_400,
        ),
        (
            "auto_memory_extract_interval_seconds",
            schedule.auto_memory_extract_interval_seconds,
            30,
            86_400,
        ),
        (
            "memory_consolidation_interval_seconds",
            schedule.memory_consolidation_interval_seconds,
            60,
            604_800,
        ),
        (
            "import_packet_quarantine_resolution_interval_seconds",
            schedule.import_packet_quarantine_resolution_interval_seconds,
            30,
            86_400,
        ),
        (
            "snapshot_retention_interval_seconds",
            schedule.snapshot_retention_interval_seconds,
            60,
            604_800,
        ),
    ];
    for (field, value, minimum, maximum) in checks {
        if !(minimum..=maximum).contains(&value) {
            bail!("{field} must be between {minimum} and {maximum} seconds; got {value}");
        }
    }
    let runtime_checks = [
        (
            "startup_max_runtime_seconds",
            schedule.startup_max_runtime_seconds,
        ),
        (
            "code_index_max_runtime_seconds",
            schedule.code_index_max_runtime_seconds,
        ),
        (
            "auto_memory_extract_max_runtime_seconds",
            schedule.auto_memory_extract_max_runtime_seconds,
        ),
        (
            "memory_consolidation_max_runtime_seconds",
            schedule.memory_consolidation_max_runtime_seconds,
        ),
        (
            "import_packet_quarantine_resolution_max_runtime_seconds",
            schedule.import_packet_quarantine_resolution_max_runtime_seconds,
        ),
        (
            "snapshot_retention_max_runtime_seconds",
            schedule.snapshot_retention_max_runtime_seconds,
        ),
        (
            "artifact_cleanup_max_runtime_seconds",
            schedule.artifact_cleanup_max_runtime_seconds,
        ),
    ];
    for (field, value) in runtime_checks {
        if !(60..=604_800).contains(&value) {
            bail!("{field} must be between 60 and 604800 seconds; got {value}");
        }
    }
    Ok(schedule)
}

fn load_code_index_schedule(repo_root: &Path) -> Result<CodeIndexSchedule> {
    let path = repo_root.join("config/code_index_maintenance.toml");
    let content = read_bounded_maintenance_config(&path, 1024 * 1024).with_context(|| {
        format!(
            "failed to read code-index maintenance schedule {}",
            path.display()
        )
    })?;
    let schedule: CodeIndexSchedule = toml::from_str(&content)
        .with_context(|| format!("invalid code-index maintenance schedule {}", path.display()))?;
    if !(1..=200).contains(&schedule.batch_files) {
        bail!(
            "batch_files must be between 1 and 200; got {}",
            schedule.batch_files
        );
    }
    if !(300..=604_800).contains(&schedule.full_reconcile_interval_seconds) {
        bail!(
            "full_reconcile_interval_seconds must be between 300 and 604800; got {}",
            schedule.full_reconcile_interval_seconds
        );
    }
    if !(5..=300).contains(&schedule.watch_poll_seconds) {
        bail!(
            "watch_poll_seconds must be between 5 and 300; got {}",
            schedule.watch_poll_seconds
        );
    }
    for (project_code, canonical_target) in &schedule.allowed_symlink_roots {
        if project_code.trim().is_empty() {
            bail!("allowed_symlink_roots contains an empty project code");
        }
        if !canonical_target.is_absolute() {
            bail!(
                "allowed_symlink_roots target for project {} must be absolute: {}",
                project_code,
                canonical_target.display()
            );
        }
    }
    Ok(schedule)
}

fn maintenance_state_root(repo_root: &Path) -> PathBuf {
    repo_root.join("state").join("maintenance")
}

fn atomic_json_write(path: &Path, value: &impl Serialize) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| anyhow!("maintenance state path has no parent: {}", path.display()))?;
    let file_name = path.file_name().ok_or_else(|| {
        anyhow!(
            "maintenance state path has no file name: {}",
            path.display()
        )
    })?;
    let parent_dir =
        indexer::ensure_directory_path_no_follow(parent, 0o777).with_context(|| {
            format!(
                "failed to open maintenance state directory without symlinks: {}",
                parent.display()
            )
        })?;
    indexer::atomic_write_regular_file_at(&parent_dir, file_name, 0o666, |file| {
        let mut writer = BufWriter::with_capacity(64 * 1024, file);
        serde_json::to_writer_pretty(&mut writer, value).with_context(|| {
            format!(
                "failed to serialize temporary maintenance state for {}",
                path.display()
            )
        })?;
        writer.flush().with_context(|| {
            format!(
                "failed to flush temporary maintenance state for {}",
                path.display()
            )
        })?;
        Ok(())
    })
    .with_context(|| {
        format!(
            "failed to atomically publish maintenance state {}",
            path.display()
        )
    })
}

fn read_bounded_state_file(path: &Path, max_bytes: u64) -> Result<Option<Vec<u8>>> {
    let parent = path.parent().ok_or_else(|| {
        anyhow!(
            "maintenance state path has no parent directory: {}",
            path.display()
        )
    })?;
    let file_name = path.file_name().ok_or_else(|| {
        anyhow!(
            "maintenance state path has no file name: {}",
            path.display()
        )
    })?;
    // Pin the parent directory first; opening the leaf by its original pathname after a separate lstat would permit a parent-symlink swap.
    let parent_dir = match indexer::open_directory_path_no_follow(parent) {
        Ok(directory) => directory,
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound) =>
        {
            return Ok(None);
        }
        Err(error) => {
            return Err(error).with_context(|| {
                format!(
                    "failed to open maintenance state parent without symlinks: {}",
                    parent.display()
                )
            });
        }
    };
    indexer::read_bounded_regular_file_at(&parent_dir, file_name, path, max_bytes)
}

fn snapshot_paths_are_safe(snapshot: &indexer::CodeIndexSnapshot, canonical_root: &Path) -> bool {
    indexer::validate_code_index_snapshot(snapshot, canonical_root).is_ok()
}

fn code_index_queue_manifest_is_reusable(
    candidate: &CodeIndexQueueManifest,
    base_reconciliation_epoch_ms: Option<u128>,
    canonical_root: &str,
    project_code: &str,
    namespace_code: &str,
) -> bool {
    candidate.artifact_version == CODE_INDEX_QUEUE_MANIFEST_VERSION
        && candidate.base_reconciliation_epoch_ms == base_reconciliation_epoch_ms
        && candidate.snapshot.root == canonical_root
        && candidate.snapshot.project_code == project_code
        && candidate.snapshot.namespace_code == namespace_code
        // This validator also compares the snapshot policy digest with the
        // currently loaded project/global policy before a complete cursor is reused.
        && snapshot_paths_are_safe(&candidate.snapshot, Path::new(canonical_root))
}

async fn load_or_create_code_index_queue(
    cfg: &AppConfig,
    db: &mut Client,
    repo_root: &Path,
    args: &crate::cli::IndexProjectArgs,
    base_reconciliation_epoch_ms: Option<u128>,
) -> Result<(CodeIndexQueueManifest, CodeIndexQueueCursor)> {
    let (manifest_path, cursor_path) =
        code_index_queue_paths(repo_root, &args.code, &args.namespace);
    let mut manifest =
        read_bounded_state_file(&manifest_path, MAX_CODE_INDEX_QUEUE_MANIFEST_BYTES)?
            .and_then(|bytes| serde_json::from_slice::<CodeIndexQueueManifest>(&bytes).ok());
    let canonical_root = args
        .path
        .canonicalize()
        .with_context(|| format!("failed to canonicalize queue root {}", args.path.display()))?
        .display()
        .to_string();
    let reusable = manifest.as_ref().is_some_and(|candidate| {
        code_index_queue_manifest_is_reusable(
            candidate,
            base_reconciliation_epoch_ms,
            &canonical_root,
            &args.code,
            &args.namespace,
        )
    });
    if !reusable {
        let snapshot = indexer::build_code_index_snapshot(cfg, db, args).await?;
        let new_manifest = CodeIndexQueueManifest {
            artifact_version: CODE_INDEX_QUEUE_MANIFEST_VERSION.to_string(),
            snapshot_id: Uuid::new_v4().to_string(),
            base_reconciliation_epoch_ms,
            snapshot,
        };
        atomic_json_write(&manifest_path, &new_manifest)?;
        let new_cursor = CodeIndexQueueCursor {
            artifact_version: CODE_INDEX_QUEUE_CURSOR_VERSION.to_string(),
            snapshot_id: new_manifest.snapshot_id.clone(),
            next_changed_path_index: 0,
            complete: false,
        };
        atomic_json_write(&cursor_path, &new_cursor)?;
        eprintln!(
            "Amai code-index snapshot created [{}/{}]: source_files={} changed_files={} reconciliation_base={:?}",
            new_manifest.snapshot.project_code,
            new_manifest.snapshot.namespace_code,
            new_manifest.snapshot.source_revisions.len(),
            new_manifest.snapshot.changed_paths.len(),
            new_manifest.base_reconciliation_epoch_ms
        );
        return Ok((new_manifest, new_cursor));
    }
    let manifest = manifest.take().expect("reusable manifest exists");
    let mut cursor = read_bounded_state_file(&cursor_path, MAX_CODE_INDEX_QUEUE_CURSOR_BYTES)?
        .and_then(|bytes| serde_json::from_slice::<CodeIndexQueueCursor>(&bytes).ok())
        .unwrap_or_default();
    if cursor.artifact_version != CODE_INDEX_QUEUE_CURSOR_VERSION
        || cursor.snapshot_id != manifest.snapshot_id
        || cursor.next_changed_path_index > manifest.snapshot.changed_paths.len()
        || (cursor.complete
            && cursor.next_changed_path_index < manifest.snapshot.changed_paths.len())
    {
        cursor = CodeIndexQueueCursor {
            artifact_version: CODE_INDEX_QUEUE_CURSOR_VERSION.to_string(),
            snapshot_id: manifest.snapshot_id.clone(),
            next_changed_path_index: 0,
            complete: false,
        };
        atomic_json_write(&cursor_path, &cursor)?;
    }
    Ok((manifest, cursor))
}

fn write_worker_state(repo_root: &Path, status: &'static str) {
    let value = MaintenanceWorkerState {
        artifact_version: MAINTENANCE_WORKER_STATE_VERSION,
        status,
        pid: std::process::id(),
        updated_at_epoch_ms: now_epoch_ms(),
        leader_lock_key: AUTOMATIC_MAINTENANCE_ADVISORY_LOCK_KEY,
        jobs: &[
            "filesystem_change_observer",
            "automatic_code_index_refresh",
            "automatic_memory_extract",
            "memory_consolidation_and_freshness",
            "import_packet_quarantine_resolution",
            "observability_retention",
            "artifact_cleanup",
        ],
    };
    if let Err(error) = atomic_json_write(
        &maintenance_state_root(repo_root).join("worker.json"),
        &value,
    ) {
        eprintln!("Amai maintenance worker state write failed: {error:#}");
    }
}

fn load_job_state(
    repo_root: &Path,
    job_name: &'static str,
    interval: Duration,
) -> MaintenanceJobState {
    let path = maintenance_state_root(repo_root)
        .join("jobs")
        .join(format!("{job_name}.json"));
    let mut state = read_bounded_state_file(&path, MAX_MAINTENANCE_STATE_FILE_BYTES)
        .ok()
        .flatten()
        .and_then(|bytes| serde_json::from_slice::<MaintenanceJobState>(&bytes).ok())
        .unwrap_or_default();
    state.artifact_version = MAINTENANCE_JOB_STATE_VERSION.to_string();
    state.job = job_name.to_string();
    state.interval_seconds = interval.as_secs();
    state.process_id = std::process::id();
    state
}

fn start_job_state(repo_root: &Path, job_name: &'static str, interval: Duration) {
    let mut state = load_job_state(repo_root, job_name, interval);
    state.status = "running".to_string();
    state.last_started_epoch_ms = Some(now_epoch_ms());
    if let Err(error) = atomic_json_write(
        &maintenance_state_root(repo_root)
            .join("jobs")
            .join(format!("{job_name}.json")),
        &state,
    ) {
        eprintln!("Amai maintenance job-state start write failed for {job_name}: {error:#}");
    }
}

fn finish_job_state_resource_throttled(repo_root: &Path, interval: Duration) {
    let mut state = load_job_state(repo_root, "automatic_code_index_refresh", interval);
    state.status = "throttled".to_string();
    state.last_finished_epoch_ms = Some(now_epoch_ms());
    state.last_error = Some(
        "Resource Governor closed admission at a safe boundary; unfinished work remains queued until pressure clears".to_string(),
    );
    if let Err(error) = atomic_json_write(
        &maintenance_state_root(repo_root)
            .join("jobs")
            .join("automatic_code_index_refresh.json"),
        &state,
    ) {
        eprintln!("Amai maintenance job-state throttle write failed: {error:#}");
    }
}

fn finish_job_state_source_change_retry(repo_root: &Path, interval: Duration) {
    let mut state = load_job_state(repo_root, "automatic_code_index_refresh", interval);
    state.status = "retrying_source_change".to_string();
    state.last_finished_epoch_ms = Some(now_epoch_ms());
    state.last_error = Some(
        "source revision/inventory changed during indexing; stale generation was invalidated and a fast retry is scheduled".to_string(),
    );
    // A concurrent source edit is not an infrastructure failure and must not
    // erase the last completed-pass timestamp or increment failure counters.
    if let Err(error) = atomic_json_write(
        &maintenance_state_root(repo_root)
            .join("jobs")
            .join("automatic_code_index_refresh.json"),
        &state,
    ) {
        eprintln!("Amai maintenance job-state source-change retry write failed: {error:#}");
    }
}

fn finish_job_state(
    repo_root: &Path,
    job_name: &'static str,
    interval: Duration,
    result: &Result<()>,
) {
    let mut state = load_job_state(repo_root, job_name, interval);
    state.last_finished_epoch_ms = Some(now_epoch_ms());
    match result {
        Ok(()) => {
            state.status = "ok".to_string();
            state.last_success_epoch_ms = state.last_finished_epoch_ms;
            state.consecutive_failures = 0;
            state.last_error = None;
        }
        Err(error) => {
            state.status = "degraded".to_string();
            state.consecutive_failures = state.consecutive_failures.saturating_add(1);
            state.last_error = Some(format!("{error:#}"));
        }
    }
    if let Err(error) = atomic_json_write(
        &maintenance_state_root(repo_root)
            .join("jobs")
            .join(format!("{job_name}.json")),
        &state,
    ) {
        eprintln!("Amai maintenance job-state finish write failed for {job_name}: {error:#}");
    }
}

struct MaintenanceJobAdmission {
    stopping: AtomicBool,
    gate: AsyncMutex<()>,
    active_jobs: AtomicUsize,
    drained: Notify,
}

impl MaintenanceJobAdmission {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            stopping: AtomicBool::new(false),
            gate: AsyncMutex::new(()),
            active_jobs: AtomicUsize::new(0),
            drained: Notify::new(),
        })
    }

    async fn begin(self: &Arc<Self>) -> Option<MaintenanceJobRunGuard> {
        let _gate = self.gate.lock().await;
        if self.stopping.load(Ordering::SeqCst) {
            return None;
        }
        self.active_jobs.fetch_add(1, Ordering::SeqCst);
        Some(MaintenanceJobRunGuard {
            admission: self.clone(),
        })
    }

    async fn stop_and_drain(&self) {
        {
            let _gate = self.gate.lock().await;
            self.stopping.store(true, Ordering::SeqCst);
        }
        loop {
            let drained = self.drained.notified();
            tokio::pin!(drained);
            if self.active_jobs.load(Ordering::SeqCst) == 0 {
                break;
            }
            drained.await;
        }
    }
}

struct MaintenanceJobRunGuard {
    admission: Arc<MaintenanceJobAdmission>,
}

impl Drop for MaintenanceJobRunGuard {
    fn drop(&mut self) {
        if self.admission.active_jobs.fetch_sub(1, Ordering::SeqCst) == 1 {
            self.admission.drained.notify_one();
        }
    }
}

fn spawn_periodic_job<F, Fut>(
    repo_root: PathBuf,
    job_name: &'static str,
    every: Duration,
    max_runtime: Duration,
    shutdown: Arc<AtomicBool>,
    shutdown_notify: Arc<Notify>,
    admission: Arc<MaintenanceJobAdmission>,
    run: F,
) -> tokio::task::JoinHandle<()>
where
    F: Fn() -> Fut + 'static,
    Fut: Future<Output = Result<()>> + 'static,
{
    tokio::task::spawn_local(async move {
        if shutdown.load(Ordering::SeqCst) {
            return;
        }
        let Some(run_guard) = admission.begin().await else {
            return;
        };
        start_job_state(&repo_root, job_name, every);
        let result = match tokio::time::timeout(max_runtime, run()).await {
            Ok(result) => result,
            Err(_) => Err(anyhow!(
                "maintenance job {job_name} exceeded maximum runtime of {} seconds",
                max_runtime.as_secs()
            )),
        };
        finish_job_state(&repo_root, job_name, every, &result);
        drop(run_guard);
        match result {
            Ok(()) => eprintln!("Amai maintenance job {job_name} completed"),
            Err(error) => eprintln!("Amai maintenance job {job_name} failed: {error:#}"),
        }
        if shutdown.load(Ordering::SeqCst) {
            return;
        }

        let mut interval = tokio::time::interval_at(Instant::now() + every, every);
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = interval.tick() => {}
                _ = shutdown_notify.notified() => {
                    if shutdown.load(Ordering::SeqCst) {
                        break;
                    }
                }
            }
            if shutdown.load(Ordering::SeqCst) {
                break;
            }
            let Some(run_guard) = admission.begin().await else {
                break;
            };
            write_worker_state(&repo_root, "running");
            start_job_state(&repo_root, job_name, every);
            let result = match tokio::time::timeout(max_runtime, run()).await {
                Ok(result) => result,
                Err(_) => Err(anyhow!(
                    "maintenance job {job_name} exceeded maximum runtime of {} seconds",
                    max_runtime.as_secs()
                )),
            };
            finish_job_state(&repo_root, job_name, every, &result);
            drop(run_guard);
            match result {
                Ok(()) => eprintln!("Amai maintenance job {job_name} completed"),
                Err(error) => eprintln!("Amai maintenance job {job_name} failed: {error:#}"),
            }
            if shutdown.load(Ordering::SeqCst) {
                break;
            }
        }
    })
}

fn unavailable_infrastructure_probe(reason: impl Into<String>) -> InfrastructureProbe {
    InfrastructureProbe {
        state: InfrastructureProbeState::Unavailable,
        latency_ms: None,
        reason: Some(reason.into()),
        metrics: BTreeMap::new(),
    }
}

fn parse_prometheus_metric_sum(body: &str, metric_name: &str) -> Option<f64> {
    let mut found = false;
    let mut total = 0.0_f64;
    for line in body.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((sample_name, raw_value)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let base_name = sample_name.split('{').next().unwrap_or(sample_name);
        if base_name != metric_name {
            continue;
        }
        let value = raw_value.trim().parse::<f64>().ok()?;
        if !value.is_finite() || value < 0.0 {
            return None;
        }
        total += value;
        found = true;
    }
    found.then_some(total)
}

const POSTGRES_INFRASTRUCTURE_PROBE_QUERY: &str = r#"
    SELECT current_setting('max_connections')::bigint,
           (SELECT COUNT(*) FROM pg_stat_activity WHERE backend_type = 'client backend'),
           (SELECT COUNT(*) FROM pg_locks WHERE NOT granted)
    "#;

async fn collect_postgres_infrastructure_probe(
    cfg: &AppConfig,
    client: &mut Option<Client>,
    policy: &ResourceGovernorConfig,
) -> InfrastructureProbe {
    if client.is_none() {
        let connected = match postgres::connect_indexer_writer_if_configured().await {
            Ok(Some(client)) => Ok(client),
            Ok(None) => postgres::connect_app(cfg).await,
            Err(error) => Err(error),
        };
        match connected {
            Ok(connected) => *client = Some(connected),
            Err(error) => {
                return unavailable_infrastructure_probe(format!(
                    "least-privilege PostgreSQL probe connection failed: {error:#}"
                ));
            }
        }
    }
    let Some(db) = client.as_ref() else {
        return unavailable_infrastructure_probe("PostgreSQL probe client is unavailable");
    };
    let started = Instant::now();
    let query = tokio::time::timeout(
        Duration::from_millis(policy.infrastructure_probe_timeout_ms),
        db.query_one(POSTGRES_INFRASTRUCTURE_PROBE_QUERY, &[]),
    )
    .await;
    match query {
        Ok(Ok(row)) => {
            let max_connections = row.get::<_, i64>(0);
            let active_connections = row.get::<_, i64>(1);
            let lock_waits = row.get::<_, i64>(2);
            if max_connections <= 0 || active_connections < 0 || lock_waits < 0 {
                return unavailable_infrastructure_probe(
                    "PostgreSQL returned invalid connection or lock-wait counters",
                );
            }
            let ratio = active_connections as f64 / max_connections as f64;
            let pressured = ratio >= policy.postgres_connection_pressure_ratio
                || lock_waits as u64 >= policy.postgres_lock_wait_pressure_count;
            let mut metrics = BTreeMap::new();
            metrics.insert("active_connections".into(), active_connections as f64);
            metrics.insert("max_connections".into(), max_connections as f64);
            metrics.insert("connection_usage_ratio".into(), ratio);
            metrics.insert("lock_waits".into(), lock_waits as f64);
            InfrastructureProbe {
                state: if pressured {
                    InfrastructureProbeState::Pressured
                } else {
                    InfrastructureProbeState::Healthy
                },
                latency_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
                reason: pressured
                    .then(|| format!("connection_usage_ratio={ratio:.3}, lock_waits={lock_waits}")),
                metrics,
            }
        }
        Ok(Err(error)) => {
            *client = None;
            unavailable_infrastructure_probe(format!("PostgreSQL pressure query failed: {error:#}"))
        }
        Err(_) => {
            *client = None;
            unavailable_infrastructure_probe("PostgreSQL pressure query timed out")
        }
    }
}

async fn collect_qdrant_infrastructure_probe(
    cfg: &AppConfig,
    http: &reqwest::Client,
    policy: &ResourceGovernorConfig,
) -> InfrastructureProbe {
    let started = Instant::now();
    let request = match crate::config::qdrant_http_get(
        http,
        format!("{}/metrics", cfg.qdrant_http_url.trim_end_matches('/')),
    ) {
        Ok(request) => request,
        Err(error) => {
            return unavailable_infrastructure_probe(format!(
                "Qdrant authenticated metrics request could not be built: {error:#}"
            ));
        }
    };
    let response = tokio::time::timeout(
        Duration::from_millis(policy.infrastructure_probe_timeout_ms),
        async {
            let response = request.send().await?;
            if !response.status().is_success() {
                anyhow::bail!(
                    "Qdrant metrics endpoint returned HTTP {}",
                    response.status()
                );
            }
            let body = response.text().await?;
            Ok::<String, anyhow::Error>(body)
        },
    )
    .await;
    match response {
        Ok(Ok(body)) => {
            let Some(update_queue) =
                parse_prometheus_metric_sum(&body, "collection_update_queue_length")
            else {
                return unavailable_infrastructure_probe(
                    "Qdrant metrics did not expose a valid collection_update_queue_length sample",
                );
            };
            let mut metrics = BTreeMap::new();
            metrics.insert("update_queue_length".into(), update_queue);
            let pressured = update_queue >= policy.qdrant_update_queue_pressure as f64;
            InfrastructureProbe {
                state: if pressured {
                    InfrastructureProbeState::Pressured
                } else {
                    InfrastructureProbeState::Healthy
                },
                latency_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
                reason: pressured.then(|| format!("update_queue_length={update_queue}")),
                metrics,
            }
        }
        Ok(Err(error)) => {
            unavailable_infrastructure_probe(format!("Qdrant pressure probe failed: {error:#}"))
        }
        Err(_) => unavailable_infrastructure_probe("Qdrant pressure probe timed out"),
    }
}

async fn collect_nats_infrastructure_probe(
    cfg: &AppConfig,
    http: &reqwest::Client,
    policy: &ResourceGovernorConfig,
) -> InfrastructureProbe {
    let started = Instant::now();
    let request = http.get(format!("{}/varz", cfg.nats_http_url.trim_end_matches('/')));
    let response = tokio::time::timeout(
        Duration::from_millis(policy.infrastructure_probe_timeout_ms),
        async {
            let response = request.send().await?;
            if !response.status().is_success() {
                anyhow::bail!("NATS varz endpoint returned HTTP {}", response.status());
            }
            let payload = response.json::<serde_json::Value>().await?;
            Ok::<serde_json::Value, anyhow::Error>(payload)
        },
    )
    .await;
    match response {
        Ok(Ok(varz)) => {
            let Some(slow_consumers) = varz.get("slow_consumers").and_then(|value| value.as_u64())
            else {
                return unavailable_infrastructure_probe(
                    "NATS varz response is missing a valid slow_consumers counter",
                );
            };
            let connections = varz.get("connections").and_then(|value| value.as_u64());
            let max_connections = varz.get("max_connections").and_then(|value| value.as_u64());
            let mut metrics = BTreeMap::new();
            metrics.insert("slow_consumers".into(), slow_consumers as f64);
            if let Some(connections) = connections {
                metrics.insert("connections".into(), connections as f64);
            }
            if let Some(max_connections) = max_connections {
                metrics.insert("max_connections".into(), max_connections as f64);
            }
            let pressured = slow_consumers >= policy.nats_slow_consumers_pressure;
            InfrastructureProbe {
                state: if pressured {
                    InfrastructureProbeState::Pressured
                } else {
                    InfrastructureProbeState::Healthy
                },
                latency_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
                reason: pressured.then(|| format!("slow_consumers={slow_consumers}")),
                metrics,
            }
        }
        Ok(Err(error)) => {
            unavailable_infrastructure_probe(format!("NATS pressure probe failed: {error:#}"))
        }
        Err(_) => unavailable_infrastructure_probe("NATS pressure probe timed out"),
    }
}

async fn collect_infrastructure_snapshot(
    cfg: &AppConfig,
    postgres_client: &mut Option<Client>,
    http: &reqwest::Client,
    policy: &ResourceGovernorConfig,
) -> InfrastructureSnapshot {
    let (postgres, qdrant, nats) = tokio::join!(
        collect_postgres_infrastructure_probe(cfg, postgres_client, policy),
        collect_qdrant_infrastructure_probe(cfg, http, policy),
        collect_nats_infrastructure_probe(cfg, http, policy),
    );
    InfrastructureSnapshot {
        schema_version: 1,
        captured_at_epoch_ms: u64::try_from(now_epoch_ms()).unwrap_or(u64::MAX),
        consecutive_healthy_samples: 0,
        postgres,
        qdrant,
        nats,
    }
}

fn publish_shared_resource_budget(
    shared_budget: &RwLock<indexer::IndexResourceBudget>,
    decision: ResourceBudgetDecision,
) {
    let enforcement_enabled = decision.enforcement_state == "enforced";
    indexer::update_code_index_memory_budget(
        enforcement_enabled,
        decision.memory_budget_bytes,
        decision.valid_until_epoch_ms,
    );
    indexer::reconcile_pending_code_embedder_model_work_permits(
        decision.resource_sample_captured_at_epoch_ms,
        decision.resource_sample_valid_until_epoch_ms,
    );
    let execution_budget = indexer::IndexResourceBudget::from_governor(
        enforcement_enabled,
        decision.valid_until_epoch_ms,
        decision.heavy_task_admission_open,
        decision.cpu_budget_cores,
        decision.memory_budget_bytes,
        decision.io_budget_ratio,
        decision.reasons,
    );
    match shared_budget.write() {
        Ok(mut shared) => *shared = execution_budget,
        Err(poisoned) => *poisoned.into_inner() = execution_budget,
    }
}

fn spawn_resource_governor_sampler(
    cfg: AppConfig,
    repo_root: PathBuf,
    shutdown: Arc<AtomicBool>,
    shutdown_notify: Arc<Notify>,
    shared_budget: Arc<RwLock<indexer::IndexResourceBudget>>,
) -> tokio::task::JoinHandle<()> {
    tokio::task::spawn_local(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
        let mut last_write_failed = false;
        let mut last_policy_write_failed = false;
        let mut last_config_load_failed = false;
        let mut previous_snapshot: Option<resource_governor::ResourceSnapshot> = None;
        let mut previous_decision: Option<ResourceBudgetDecision> = None;
        let mut postgres_client: Option<Client> = None;
        let mut infrastructure_healthy_streak = 0_u32;
        let http = reqwest::Client::new();
        let mut last_infrastructure_write_failed = false;
        loop {
            tokio::select! {
                _ = interval.tick() => {}
                _ = shutdown_notify.notified() => {
                    if shutdown.load(Ordering::SeqCst) {
                        break;
                    }
                }
            }
            if shutdown.load(Ordering::SeqCst) {
                break;
            }
            let snapshot =
                match tokio::task::spawn_blocking(resource_governor::collect_resource_snapshot)
                    .await
                {
                    Ok(snapshot) => snapshot,
                    Err(error) => {
                        if !last_write_failed {
                            eprintln!("Amai Resource Governor fast sampler failed: {error}");
                        }
                        last_write_failed = true;
                        publish_shared_resource_budget(
                            &shared_budget,
                            ResourceBudgetDecision::unavailable(
                                u64::try_from(now_epoch_ms()).unwrap_or(u64::MAX),
                                format!("Resource sampler failed: {error}"),
                            ),
                        );
                        continue;
                    }
                };
            let state_root = maintenance_state_root(&repo_root);
            let telemetry_path = state_root.join("resource-governor-telemetry.json");
            match atomic_json_write(&telemetry_path, &snapshot) {
                Ok(()) => last_write_failed = false,
                Err(error) => {
                    if !last_write_failed {
                        eprintln!("Amai Resource Governor telemetry persistence failed: {error:#}");
                    }
                    last_write_failed = true;
                }
            }

            let now = u64::try_from(now_epoch_ms()).unwrap_or(u64::MAX);
            let decision = match ResourceGovernorConfig::load(&repo_root) {
                Ok(config) => {
                    last_config_load_failed = false;
                    let mut infrastructure =
                        collect_infrastructure_snapshot(&cfg, &mut postgres_client, &http, &config)
                            .await;
                    if infrastructure.postgres.state == InfrastructureProbeState::Healthy
                        && infrastructure.qdrant.state == InfrastructureProbeState::Healthy
                        && infrastructure.nats.state == InfrastructureProbeState::Healthy
                    {
                        infrastructure_healthy_streak =
                            infrastructure_healthy_streak.saturating_add(1);
                    } else {
                        infrastructure_healthy_streak = 0;
                    }
                    infrastructure.consecutive_healthy_samples = infrastructure_healthy_streak;
                    let infrastructure_path =
                        state_root.join("resource-governor-infrastructure.json");
                    match atomic_json_write(&infrastructure_path, &infrastructure) {
                        Ok(()) => last_infrastructure_write_failed = false,
                        Err(error) => {
                            if !last_infrastructure_write_failed {
                                eprintln!(
                                    "Amai Resource Governor infrastructure telemetry persistence failed: {error:#}"
                                );
                            }
                            last_infrastructure_write_failed = true;
                        }
                    }
                    evaluate_resource_budget_with_infrastructure(
                        &snapshot,
                        previous_snapshot.as_ref(),
                        previous_decision.as_ref(),
                        Some(&infrastructure),
                        &config,
                        now,
                    )
                }
                Err(error) => {
                    if !last_config_load_failed {
                        eprintln!(
                            "Amai Resource Governor policy config unavailable; admission remains closed: {error:#}"
                        );
                    }
                    last_config_load_failed = true;
                    ResourceBudgetDecision::unavailable(
                        now,
                        format!("Policy config unavailable or invalid: {error:#}"),
                    )
                }
            };
            publish_shared_resource_budget(&shared_budget, decision.clone());
            let policy_path = state_root.join("resource-governor-policy.json");
            match atomic_json_write(&policy_path, &decision) {
                Ok(()) => last_policy_write_failed = false,
                Err(error) => {
                    if !last_policy_write_failed {
                        eprintln!("Amai Resource Governor policy persistence failed: {error:#}");
                    }
                    last_policy_write_failed = true;
                }
            }
            previous_snapshot = Some(snapshot);
            previous_decision = Some(decision);
        }
    })
}

fn spawn_worker_heartbeat(
    repo_root: PathBuf,
    shutdown: Arc<AtomicBool>,
    shutdown_notify: Arc<Notify>,
) -> tokio::task::JoinHandle<()> {
    tokio::task::spawn_local(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = interval.tick() => {}
                _ = shutdown_notify.notified() => {
                    if shutdown.load(Ordering::SeqCst) {
                        break;
                    }
                }
            }
            if shutdown.load(Ordering::SeqCst) {
                break;
            }
            write_worker_state(&repo_root, "running");
        }
    })
}

fn should_rebuild_completed_code_index_queue(
    full_reconcile_due: bool,
    root_dirty: bool,
    cursor_complete: bool,
) -> bool {
    full_reconcile_due && root_dirty && cursor_complete
}

fn dirty_roots_to_requeue_after_pass(
    full_reconcile_due: bool,
    pending_roots: BTreeSet<PathBuf>,
    roots_to_process: &BTreeSet<PathBuf>,
    processed_roots: &BTreeSet<PathBuf>,
) -> BTreeSet<PathBuf> {
    if full_reconcile_due {
        // Full mode selects every valid root again on the next pass. Durable queue
        // cursors, not dirty-root scheduling, carry the remaining work forward.
        return BTreeSet::new();
    }
    let mut roots_to_requeue = pending_roots;
    roots_to_requeue.extend(roots_to_process.difference(processed_roots).cloned());
    roots_to_requeue
}

fn full_reconciliation_can_be_marked_complete(
    full_reconcile_due: bool,
    roots_blocked: usize,
    pending_files_total: usize,
    budget_exhausted: bool,
    scopes_failed: usize,
) -> bool {
    // Missing/inaccessible roots are recorded as reviewable registration gaps. They do not
    // prevent a complete reconciliation of every root that is currently available and safe.
    // Unsafe path changes and invalid root types remain blockers.
    full_reconcile_due
        && roots_blocked == 0
        && pending_files_total == 0
        && !budget_exhausted
        && scopes_failed == 0
}

fn is_recoverable_code_index_source_change(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<indexer::SourceRevisionChanged>()
        .is_some()
        || error
            .downcast_ref::<indexer::SourceInventoryChanged>()
            .is_some()
        || error
            .downcast_ref::<indexer::SourcePathPolicyChanged>()
            .is_some()
        || error
            .downcast_ref::<postgres::RegisteredProjectRootChanged>()
            .is_some()
}

fn code_index_source_change_retry_delay(consecutive_retries: u32) -> Duration {
    Duration::from_millis(100_u64.saturating_mul(1_u64 << consecutive_retries.min(5)))
}

fn code_index_worker_next_delay(
    result: &Result<CodeIndexPassOutcome>,
    source_change_retry_streak: &mut u32,
    normal_delay: Duration,
    infrastructure_retry_delay: Duration,
) -> Duration {
    match result {
        Ok(outcome) if outcome.resource_admission_closed => {
            *source_change_retry_streak = 0;
            Duration::from_secs(1)
        }
        Ok(outcome) if outcome.recoverable_source_change => {
            *source_change_retry_streak = source_change_retry_streak.saturating_add(1);
            code_index_source_change_retry_delay(*source_change_retry_streak - 1)
        }
        Ok(_) => {
            *source_change_retry_streak = 0;
            normal_delay
        }
        Err(_) => {
            *source_change_retry_streak = 0;
            infrastructure_retry_delay
        }
    }
}

#[derive(Debug, Default)]
struct CodeIndexPassOutcome {
    recoverable_source_change: bool,
    resource_admission_closed: bool,
}

const QDRANT_CLEANUP_IDLE_INTERVAL: Duration = Duration::from_secs(60);
const QDRANT_CLEANUP_PROGRESS_INTERVAL: Duration = Duration::from_secs(1);
const QDRANT_CLEANUP_DEFERRED_INTERVAL: Duration = Duration::from_secs(30);
const QDRANT_CLEANUP_LOCK_RETRY_INTERVAL: Duration = Duration::from_secs(5);
const QDRANT_CLEANUP_RESOURCE_RETRY_INTERVAL: Duration = Duration::from_secs(1);
const QDRANT_CLEANUP_OPERATION_TIMEOUT: Duration = Duration::from_secs(60);

fn qdrant_cleanup_resource_admission_open(
    shared_budget: &RwLock<indexer::IndexResourceBudget>,
) -> bool {
    let budget = match shared_budget.read() {
        Ok(budget) => budget.clone(),
        Err(_) => indexer::IndexResourceBudget::unavailable(
            "shared Resource Governor budget lock is poisoned",
        ),
    };
    !budget.enforced
        || (indexer::current_epoch_ms() < budget.valid_until_epoch_ms
            && budget.heavy_task_admission_open)
}

/// Admit exactly one bounded replay pass from the shared sampler decision.
///
/// The future is lazy: when admission is closed it is dropped without being polled,
/// so no PostgreSQL connection or Qdrant request can start. Once admitted, the
/// bounded pass is allowed to finish even if the next Resource Governor sample
/// closes admission; the durable marker remains the recovery boundary.
async fn run_qdrant_cleanup_pass_if_admitted<T, F>(
    shared_budget: &RwLock<indexer::IndexResourceBudget>,
    pass: F,
) -> Result<Option<T>>
where
    F: Future<Output = Result<T>>,
{
    if !qdrant_cleanup_resource_admission_open(shared_budget) {
        return Ok(None);
    }
    pass.await.map(Some)
}

fn qdrant_cleanup_worker_next_delay(
    result: &Result<indexer::QdrantOrphanCleanupReplayStats>,
    infrastructure_retry_streak: &mut u32,
) -> Duration {
    match result {
        Ok(stats) => {
            *infrastructure_retry_streak = 0;
            if stats.queue_lock_contended {
                QDRANT_CLEANUP_LOCK_RETRY_INTERVAL
            } else if stats.pending_markers == 0 {
                QDRANT_CLEANUP_IDLE_INTERVAL
            } else if stats.completed_markers > 0 {
                QDRANT_CLEANUP_PROGRESS_INTERVAL.max(Duration::from_millis(stats.scan_duration_ms))
            } else {
                QDRANT_CLEANUP_DEFERRED_INTERVAL
            }
        }
        Err(_) => {
            let delay = Duration::from_secs(
                5_u64.saturating_mul(1_u64 << (*infrastructure_retry_streak).min(6)),
            )
            .min(Duration::from_secs(300));
            *infrastructure_retry_streak = (*infrastructure_retry_streak).saturating_add(1);
            delay
        }
    }
}

async fn qdrant_cleanup_worker_supervisor(
    cfg: AppConfig,
    repo_root: PathBuf,
    shutdown: Arc<AtomicBool>,
    shared_resource_budget: Arc<RwLock<indexer::IndexResourceBudget>>,
) -> Result<()> {
    loop {
        if shutdown.load(Ordering::SeqCst) {
            break;
        }
        let worker = tokio::task::spawn_local(qdrant_cleanup_worker_loop(
            cfg.clone(),
            repo_root.clone(),
            shutdown.clone(),
            shared_resource_budget.clone(),
        ));
        match worker.await {
            Ok(Ok(())) if shutdown.load(Ordering::SeqCst) => break,
            Ok(Ok(())) => eprintln!(
                "Amai Qdrant cleanup worker exited unexpectedly; supervisor will restart it"
            ),
            Ok(Err(error)) => eprintln!(
                "Amai Qdrant cleanup worker returned an error: {error:#}; supervisor will restart it"
            ),
            Err(error) => eprintln!(
                "Amai Qdrant cleanup worker panicked or was cancelled: {error}; supervisor will restart it"
            ),
        }
        if shutdown.load(Ordering::SeqCst) {
            break;
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(5)) => {},
            _ = async {
                while !shutdown.load(Ordering::SeqCst) {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            } => {}
        }
    }
    Ok(())
}

async fn qdrant_cleanup_worker_loop(
    cfg: AppConfig,
    repo_root: PathBuf,
    shutdown: Arc<AtomicBool>,
    shared_resource_budget: Arc<RwLock<indexer::IndexResourceBudget>>,
) -> Result<()> {
    let mut infrastructure_retry_streak = 0_u32;
    let mut resource_throttle_active = false;
    loop {
        if shutdown.load(Ordering::SeqCst) {
            break;
        }
        // The shared decision is checked at the exact pass-admission boundary.
        // The operation future is lazy, so a closed/stale decision cannot open a
        // PostgreSQL connection or start Qdrant work. An admitted pass is bounded
        // by its 16-marker cap and this timeout; later samples gate the next pass.
        let pass = tokio::time::timeout(
            QDRANT_CLEANUP_OPERATION_TIMEOUT,
            run_qdrant_cleanup_pass_if_admitted(&shared_resource_budget, async {
                // Cleanup replay only reads PostgreSQL ownership/pointer state and takes
                // transaction-scoped advisory locks; in strict deployments it must not
                // use the administrative superuser connection for that read-only role.
                let mut db = match postgres::connect_indexer_writer_if_configured().await? {
                    Some(writer) => writer,
                    None => postgres::connect_admin(&cfg).await?,
                };
                indexer::replay_pending_qdrant_orphan_cleanup_with_stats(
                    &cfg,
                    &mut db,
                    &repo_root,
                    indexer::QDRANT_ORPHAN_CLEANUP_BATCH_LIMIT,
                )
                .await
            }),
        )
        .await
        .map_err(|_| {
            anyhow!(
                "Qdrant orphan cleanup replay exceeded {} seconds",
                QDRANT_CLEANUP_OPERATION_TIMEOUT.as_secs()
            )
        })
        .and_then(|result| result);

        let pass = match pass {
            Ok(Some(stats)) => {
                if resource_throttle_active {
                    eprintln!(
                        "Amai Qdrant cleanup worker resumed after Resource Governor admission reopened"
                    );
                    resource_throttle_active = false;
                }
                Ok(stats)
            }
            Ok(None) => {
                if !resource_throttle_active {
                    eprintln!(
                        "Amai Qdrant cleanup worker paused by Resource Governor; durable cleanup markers remain queued"
                    );
                    resource_throttle_active = true;
                }
                tokio::select! {
                    _ = tokio::time::sleep(QDRANT_CLEANUP_RESOURCE_RETRY_INTERVAL) => {},
                    _ = async {
                        while !shutdown.load(Ordering::SeqCst) {
                            tokio::time::sleep(Duration::from_millis(100)).await;
                        }
                    } => {}
                }
                continue;
            }
            Err(error) => Err(error),
        };

        let next_delay = qdrant_cleanup_worker_next_delay(&pass, &mut infrastructure_retry_streak);
        match &pass {
            Ok(stats) if stats.completed_markers > 0 => eprintln!(
                "Amai Qdrant cleanup worker completed markers={} total={} selected={} pending={} failed_or_deferred={} scan_ms={} oldest_age_ms={:?}; next pass in {}ms",
                stats.completed_markers,
                stats.total_markers,
                stats.selected_markers,
                stats.pending_markers,
                stats.failed_or_deferred_markers,
                stats.scan_duration_ms,
                stats.oldest_marker_age_ms,
                next_delay.as_millis()
            ),
            Ok(stats) if stats.pending_markers > 0 => eprintln!(
                "Amai Qdrant cleanup worker deferred markers={} oldest_age_ms={:?}; next pass in {}s",
                stats.pending_markers,
                stats.oldest_marker_age_ms,
                next_delay.as_secs()
            ),
            Err(error) => eprintln!(
                "Amai Qdrant cleanup worker pass failed: {error:#}; retry in {}s",
                next_delay.as_secs()
            ),
            _ => {}
        }

        if shutdown.load(Ordering::SeqCst) {
            break;
        }
        tokio::select! {
            _ = tokio::time::sleep(next_delay) => {},
            _ = async {
                while !shutdown.load(Ordering::SeqCst) {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            } => {}
        }
    }
    Ok(())
}

async fn wait_for_code_index_worker_next_pass(
    dirty_notify: &Notify,
    shutdown: &AtomicBool,
    next_delay: Duration,
) {
    tokio::select! {
        _ = tokio::time::sleep(next_delay) => {},
        // notify_one stores one permit if the observer event arrives before
        // this future is polled, closing the pass-completion/sleep lost-wakeup window.
        _ = dirty_notify.notified() => {},
        _ = async {
            while !shutdown.load(Ordering::SeqCst) {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        } => {},
    }
}

fn code_index_next_delay(
    repo_root: &Path,
    dirty_roots: &DirtyRoots,
    normal_interval: Duration,
    full_reconcile_interval: Duration,
) -> Duration {
    let full_reconcile_due = match load_code_index_inventory_state(repo_root) {
        Ok(state) => state
            .last_full_reconciliation_epoch_ms
            .map(|last| now_epoch_ms().saturating_sub(last) >= full_reconcile_interval.as_millis())
            .unwrap_or(true),
        Err(error) => {
            eprintln!(
                "Amai code-index inventory state is unreadable; keeping catch-up retry cadence: {error:#}"
            );
            true
        }
    };
    let dirty_work_pending = dirty_roots
        .lock()
        .map(|roots| !roots.is_empty())
        .unwrap_or(true);
    if full_reconcile_due || dirty_work_pending {
        // Large initial inventories need many bounded batches. Continue quickly while work is
        // pending; the indexer is isolated from memory jobs and rotates across project roots.
        Duration::from_secs(5)
    } else {
        normal_interval
    }
}

fn start_code_index_worker_thread(
    cfg: AppConfig,
    repo_root: PathBuf,
    watched_roots: WatchedRoots,
    dirty_roots: DirtyRoots,
    dirty_notify: Arc<Notify>,
    interval: Duration,
    max_runtime: Duration,
    batch_files: usize,
    full_reconcile_interval: Duration,
    allowed_symlink_roots: BTreeMap<String, PathBuf>,
    shared_budget: Arc<RwLock<indexer::IndexResourceBudget>>,
) -> Result<(Arc<AtomicBool>, thread::JoinHandle<()>)> {
    let shutdown = Arc::new(AtomicBool::new(false));
    let thread_shutdown = shutdown.clone();
    let thread_handle = std::thread::Builder::new()
        .name("amai-code-index-worker".to_string())
        .stack_size(CODE_INDEX_WORKER_STACK_SIZE_BYTES)
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    let failure = Err(anyhow!(
                        "failed to create dedicated code-index runtime: {error:#}"
                    ));
                    finish_job_state(
                        &repo_root,
                        "automatic_code_index_refresh",
                        interval,
                        &failure,
                    );
                    eprintln!("Amai dedicated code-index worker failed to start: {error:#}");
                    return;
                }
            };
            let local = tokio::task::LocalSet::new();
            let worker_repo_root = repo_root.clone();
            let worker_cfg = cfg.clone();
            let worker_watched_roots = watched_roots.clone();
            let worker_dirty_roots = dirty_roots.clone();
            let worker_dirty_notify = dirty_notify.clone();
            let worker_allowed_symlink_roots = allowed_symlink_roots.clone();
            let worker_shared_budget = shared_budget.clone();
            eprintln!(
                "Amai code index uses an isolated worker thread so CPU-heavy ONNX inference cannot stall memory-maintenance timers"
            );
            local.block_on(&runtime, async move {
                let mut source_change_retry_streak = 0_u32;
                let mut last_resource_throttle: Option<String> = None;
                // Keep the ONNX model alive across bounded catch-up passes. Reinitializing it
                // every five seconds causes repeated model-load work and native allocator churn.
                let mut embedder_slot = indexer::CodeEmbedderSlot::default();
                embedder_slot.set_shared_resource_budget(worker_shared_budget.clone());
                loop {
                    if thread_shutdown.load(Ordering::SeqCst) {
                        break;
                    }
                    let budget = worker_shared_budget
                        .read()
                        .map(|budget| budget.clone())
                        .unwrap_or_else(|_| indexer::IndexResourceBudget::unavailable(
                            "shared Resource Governor budget lock is poisoned",
                        ));
                    if budget.enforced
                        && (indexer::current_epoch_ms() >= budget.valid_until_epoch_ms
                            || !budget.heavy_task_admission_open)
                    {
                        let throttle = budget.reasons.join("; ");
                        if last_resource_throttle.as_deref() != Some(throttle.as_str()) {
                            eprintln!(
                                "Amai code index paused by Resource Governor: reasons={}",
                                throttle
                            );
                            last_resource_throttle = Some(throttle);
                        }
                        tokio::time::sleep(Duration::from_secs(1)).await;
                        continue;
                    }
                    if last_resource_throttle.take().is_some() {
                        eprintln!("Amai code index resumed after Resource Governor admission reopened");
                    }
                    let _index_job_lock = loop {
                        if thread_shutdown.load(Ordering::SeqCst) {
                            break None;
                        }
                        match indexer::try_lock_code_index_workload(&worker_repo_root) {
                            Ok(Some(lock)) => break Some(lock),
                            Ok(None) => tokio::time::sleep(Duration::from_millis(250)).await,
                            Err(error) => {
                                let failure = Err(anyhow!(
                                    "could not acquire code-index deployment-exclusion lock: {error:#}"
                                ));
                                finish_job_state(
                                    &worker_repo_root,
                                    "automatic_code_index_refresh",
                                    interval,
                                    &failure,
                                );
                                eprintln!("Amai code-index worker is failing closed: {error:#}");
                                tokio::time::sleep(interval).await;
                                break None;
                            }
                        }
                    };
                    let Some(_index_job_lock) = _index_job_lock else {
                        if thread_shutdown.load(Ordering::SeqCst) {
                            break;
                        }
                        continue;
                    };
                    start_job_state(
                        &worker_repo_root,
                        "automatic_code_index_refresh",
                        interval,
                    );
                    let cfg = worker_cfg.clone();
                    let root = worker_repo_root.clone();
                    let watched_roots = worker_watched_roots.clone();
                    let dirty_roots = worker_dirty_roots.clone();
                    let allowed_symlink_roots = worker_allowed_symlink_roots.clone();
                    let embedder_slot = &mut embedder_slot;
                    let result = match tokio::time::timeout(max_runtime, async move {
                        let current_root = discover_repo_root(None)?;
                        if current_root != root {
                            bail!("maintenance repo root changed during service lifetime");
                        }
                        refresh_registered_code_indexes(
                            &cfg,
                            &root,
                            &watched_roots,
                            &dirty_roots,
                            batch_files,
                            full_reconcile_interval,
                            &allowed_symlink_roots,
                            embedder_slot,
                        )
                        .await
                    })
                    .await
                    {
                        Ok(result) => result,
                        Err(_) => Err(anyhow!(
                            "maintenance job automatic_code_index_refresh exceeded maximum runtime of {} seconds",
                            max_runtime.as_secs()
                        )),
                    };
                    match &result {
                        Ok(outcome) if outcome.resource_admission_closed => {
                            finish_job_state_resource_throttled(&worker_repo_root, interval);
                        }
                        Ok(outcome) if outcome.recoverable_source_change => {
                            finish_job_state_source_change_retry(&worker_repo_root, interval);
                        }
                        _ => {
                            let job_state_result = result
                                .as_ref()
                                .map(|_| ())
                                .map_err(|error| anyhow!("{error:#}"));
                            finish_job_state(
                                &worker_repo_root,
                                "automatic_code_index_refresh",
                                interval,
                                &job_state_result,
                            );
                        }
                    }
                    drop(_index_job_lock);
                    let normal_delay = code_index_next_delay(
                        &worker_repo_root,
                        &worker_dirty_roots,
                        interval,
                        full_reconcile_interval,
                    );
                    let next_delay = code_index_worker_next_delay(
                        &result,
                        &mut source_change_retry_streak,
                        normal_delay,
                        interval,
                    );
                    match result {
                        Ok(outcome) if outcome.resource_admission_closed => eprintln!(
                            "Amai maintenance job automatic_code_index_refresh was throttled by Resource Governor; next safe retry in {}s",
                            next_delay.as_secs()
                        ),
                        Ok(outcome) if outcome.recoverable_source_change => eprintln!(
                            "Amai maintenance job automatic_code_index_refresh detected a source revision change; stale snapshot was invalidated and rebuild is scheduled in {}ms",
                            next_delay.as_millis()
                        ),
                        Ok(_) => eprintln!("Amai maintenance job automatic_code_index_refresh completed; next pass in {}s", next_delay.as_secs()),
                        Err(error) => eprintln!("Amai maintenance job automatic_code_index_refresh failed: {error:#}; retry in {}s", next_delay.as_secs()),
                    }
                    if thread_shutdown.load(Ordering::SeqCst) {
                        break;
                    }
                    wait_for_code_index_worker_next_pass(
                        &worker_dirty_notify,
                        &thread_shutdown,
                        next_delay,
                    )
                    .await;
                }
            });
        })
        .context("failed to spawn dedicated Amai code-index worker thread")?;
    Ok((shutdown, thread_handle))
}

async fn acquire_maintenance_leadership(cfg: &AppConfig) -> Result<Client> {
    let db = postgres::connect_admin(cfg).await?;
    postgres::bootstrap_schema(&db, cfg).await?;
    loop {
        let acquired: bool = db
            .query_one(
                "SELECT pg_try_advisory_lock($1)",
                &[&AUTOMATIC_MAINTENANCE_ADVISORY_LOCK_KEY],
            )
            .await
            .context("failed to acquire automatic maintenance leader lock")?
            .get(0);
        if acquired {
            return Ok(db);
        }
        eprintln!(
            "another Amai maintenance worker is active; waiting for its database leader lock"
        );
        tokio::time::sleep(Duration::from_secs(30)).await;
    }
}

fn project_rotation_start_index(project_codes: &[String], last_processed: Option<&str>) -> usize {
    if project_codes.is_empty() {
        return 0;
    }
    last_processed
        .and_then(|last| project_codes.iter().position(|code| code == last))
        .map(|last_index| (last_index + 1) % project_codes.len())
        .unwrap_or(0)
}

fn is_approved_symlink_root(
    project_code: &str,
    stored_root: &Path,
    canonical_root: &Path,
    allowed_symlink_roots: &BTreeMap<String, PathBuf>,
) -> bool {
    if !stored_root.is_symlink() {
        return false;
    }
    allowed_symlink_roots
        .get(project_code)
        .and_then(|allowed| allowed.canonicalize().ok())
        .is_some_and(|allowed| allowed.as_path() == canonical_root)
}

async fn refresh_registered_code_indexes(
    cfg: &AppConfig,
    repo_root: &Path,
    watched_roots: &WatchedRoots,
    dirty_roots: &DirtyRoots,
    batch_files: usize,
    full_reconcile_interval: Duration,
    allowed_symlink_roots: &BTreeMap<String, PathBuf>,
    embedder_slot: &mut indexer::CodeEmbedderSlot,
) -> Result<CodeIndexPassOutcome> {
    let mut db = postgres::connect_admin(cfg).await?;
    postgres::bootstrap_schema(&db, cfg).await?;
    let projects = postgres::list_active_projects_for_automatic_indexing(&db).await?;
    let active_project_roots = projects
        .iter()
        .map(|project| (project.code.clone(), project.repo_root.clone()))
        .collect::<BTreeMap<_, _>>();
    let mut valid_projects = Vec::new();
    let mut valid_roots = BTreeSet::new();
    let mut roots_skipped = 0usize;
    let mut roots_blocked = 0usize;
    let mut skipped_project_roots = Vec::new();
    let mut skipped_root_messages = Vec::new();
    let mut root_observations = Vec::new();

    for project in projects {
        let stored_root = PathBuf::from(&project.repo_root);
        let canonical_root = match stored_root.canonicalize() {
            Ok(root) => match fs::metadata(&root) {
                Ok(metadata) if metadata.is_dir() => root,
                Ok(_) => {
                    roots_skipped += 1;
                    roots_blocked += 1;
                    let status = CodeIndexProjectRootStatus::NotDirectory;
                    skipped_project_roots.push(format!("{}:{}", project.code, status.as_str()));
                    skipped_root_messages.push(format!(
                        "Amai automatic code index blocked non-directory project root [{}]: {}",
                        project.code, project.repo_root
                    ));
                    root_observations.push(CodeIndexProjectRootObservation {
                        project_code: project.code.clone(),
                        registered_root: project.repo_root.clone(),
                        status,
                        error_kind: None,
                        error: Some("registered path exists but is not a directory".to_string()),
                    });
                    continue;
                }
                Err(error) => {
                    roots_skipped += 1;
                    let status = if stored_root.is_symlink()
                        && !is_approved_symlink_root(
                            &project.code,
                            &stored_root,
                            &root,
                            allowed_symlink_roots,
                        ) {
                        CodeIndexProjectRootStatus::UnapprovedSymlinkTarget
                    } else {
                        project_root_status_for_io_error(&error)
                    };
                    if status.blocks_full_reconciliation() {
                        roots_blocked += 1;
                    }
                    skipped_project_roots.push(format!("{}:{}", project.code, status.as_str()));
                    skipped_root_messages.push(format!(
                        "Amai automatic code index recorded {} project root [{}]: {} ({})",
                        status.as_str(),
                        project.code,
                        project.repo_root,
                        error
                    ));
                    root_observations.push(CodeIndexProjectRootObservation {
                        project_code: project.code.clone(),
                        registered_root: project.repo_root.clone(),
                        status,
                        error_kind: Some(format!("{:?}", error.kind())),
                        error: Some(error.to_string()),
                    });
                    continue;
                }
            },
            Err(error) => {
                roots_skipped += 1;
                let status = if stored_root.is_symlink() {
                    CodeIndexProjectRootStatus::UnapprovedSymlinkTarget
                } else {
                    project_root_status_for_io_error(&error)
                };
                if status.blocks_full_reconciliation() {
                    roots_blocked += 1;
                }
                skipped_project_roots.push(format!("{}:{}", project.code, status.as_str()));
                skipped_root_messages.push(format!(
                    "Amai automatic code index recorded {} project root [{}]: {} ({})",
                    status.as_str(),
                    project.code,
                    project.repo_root,
                    error
                ));
                root_observations.push(CodeIndexProjectRootObservation {
                    project_code: project.code.clone(),
                    registered_root: project.repo_root.clone(),
                    status,
                    error_kind: Some(format!("{:?}", error.kind())),
                    error: Some(error.to_string()),
                });
                continue;
            }
        };
        if canonical_root.display().to_string() != project.repo_root
            && !is_approved_symlink_root(
                &project.code,
                &stored_root,
                &canonical_root,
                allowed_symlink_roots,
            )
        {
            // Never silently rebind a registered project through a changed symlink/relocation.
            // Only a matching, explicit allowlist entry permits a known stable symlink root.
            roots_skipped += 1;
            roots_blocked += 1;
            let (status, detail) = if stored_root.is_symlink() {
                (
                    CodeIndexProjectRootStatus::UnapprovedSymlinkTarget,
                    format!("unapproved symlink target {}", canonical_root.display()),
                )
            } else {
                (
                    CodeIndexProjectRootStatus::Relocated,
                    format!("canonical path changed to {}", canonical_root.display()),
                )
            };
            skipped_project_roots.push(format!("{}:{}", project.code, status.as_str()));
            skipped_root_messages.push(format!(
                "Amai automatic code index blocked {} project root [{}]: stored={} canonical={}",
                status.as_str(),
                project.code,
                project.repo_root,
                canonical_root.display()
            ));
            root_observations.push(CodeIndexProjectRootObservation {
                project_code: project.code.clone(),
                registered_root: project.repo_root.clone(),
                status,
                error_kind: None,
                error: Some(detail),
            });
            continue;
        }
        valid_roots.insert(canonical_root.clone());
        valid_projects.push((project, canonical_root));
    }
    skipped_project_roots.sort();
    *watched_roots
        .lock()
        .map_err(|_| anyhow!("filesystem observer root registry lock was poisoned"))? =
        valid_roots.clone();

    let mut inventory_state = load_code_index_inventory_state(repo_root)?;
    let previous_root_history = inventory_state.project_root_history.clone();
    reconcile_project_root_history(
        &mut inventory_state.project_root_history,
        &root_observations,
        &active_project_roots,
        now_epoch_ms(),
    );
    let root_history_changed = inventory_state.project_root_history != previous_root_history;
    let full_reconcile_due = inventory_state
        .last_full_reconciliation_epoch_ms
        .map(|last| now_epoch_ms().saturating_sub(last) >= full_reconcile_interval.as_millis())
        .unwrap_or(true);
    let skipped_roots_changed = inventory_state.skipped_project_roots != skipped_project_roots;
    if skipped_roots_changed {
        if skipped_project_roots.is_empty() && !inventory_state.skipped_project_roots.is_empty() {
            eprintln!(
                "Amai automatic code index: all previously skipped project roots are available again"
            );
        } else {
            for message in &skipped_root_messages {
                eprintln!("{message}");
            }
        }
    }
    inventory_state.skipped_project_roots = skipped_project_roots.clone();
    if root_history_changed || skipped_roots_changed {
        atomic_json_write(
            &code_index_inventory_state_path(repo_root),
            &inventory_state,
        )?;
    }
    let available_project_root_count = valid_projects.len();
    valid_projects.sort_by(|left, right| left.0.code.cmp(&right.0.code));
    // Rotate on both full reconciliation and ordinary observer-triggered refreshes. Otherwise a
    // continuously dirty large repository can starve every other dirty root indefinitely.
    let project_codes = valid_projects
        .iter()
        .map(|(project, _)| project.code.clone())
        .collect::<Vec<_>>();
    let rotation = project_rotation_start_index(
        &project_codes,
        inventory_state.last_processed_project_code.as_deref(),
    );
    if rotation > 0 {
        valid_projects.rotate_left(rotation);
    }
    // Drain observer events during both incremental refreshes and full reconciliation.
    // A blocked registered root can keep full_reconcile_due true for many passes; without
    // consuming these events, a completed queue for another root would be reused forever.
    let dirty = std::mem::take(
        &mut *dirty_roots
            .lock()
            .map_err(|_| anyhow!("filesystem observer dirty-root lock was poisoned"))?,
    );
    let dirty_roots_for_pass = dirty
        .intersection(&valid_roots)
        .cloned()
        .collect::<BTreeSet<_>>();
    let roots_to_process = if full_reconcile_due {
        valid_roots.clone()
    } else {
        dirty_roots_for_pass.clone()
    };
    let requeue_guard =
        DirtyRootRequeueGuard::new(dirty_roots.clone(), dirty_roots_for_pass.clone());
    let mut dirty_root_requeue = requeue_guard;
    if roots_to_process.is_empty() {
        if full_reconcile_due && roots_blocked == 0 {
            let reconciled_at = now_epoch_ms();
            inventory_state.last_full_reconciliation_epoch_ms = Some(reconciled_at);
            inventory_state.last_completed_root_scan_epoch_ms = Some(reconciled_at);
            inventory_state.last_registered_project_root_count = active_project_roots.len();
            inventory_state.last_available_project_root_count = available_project_root_count;
            inventory_state.last_unavailable_project_root_count = root_observations
                .iter()
                .filter(|observation| observation.status.is_currently_unavailable())
                .count();
            inventory_state.last_blocked_project_root_count = roots_blocked;
            atomic_json_write(
                &code_index_inventory_state_path(repo_root),
                &inventory_state,
            )?;
            eprintln!(
                "Amai full code-index reconciliation completed for all currently available roots; unavailable_registered_roots={}",
                root_observations
                    .iter()
                    .filter(|observation| observation.status.is_currently_unavailable())
                    .count()
            );
        } else if full_reconcile_due && roots_blocked > 0 {
            bail!(
                "automatic code-index reconciliation has no usable roots and found {roots_blocked} blocked project roots requiring review"
            );
        }
        return Ok(CodeIndexPassOutcome::default());
    }

    let mut scopes_failed = 0usize;
    let mut recoverable_source_change = false;
    let mut resource_admission_closed = false;
    let mut files_indexed = 0usize;
    let mut pending_files_total = 0usize;
    let mut scopes_scanned = 0usize;
    let mut remaining_budget = batch_files;
    let mut budget_exhausted = false;
    let mut processed_roots = BTreeSet::new();
    let mut pending_roots = BTreeSet::new();
    let mut last_processed_project_code = inventory_state.last_processed_project_code.clone();

    for (project, canonical_root) in valid_projects {
        if !roots_to_process.contains(&canonical_root) {
            continue;
        }
        if remaining_budget == 0 {
            budget_exhausted = true;
            break;
        }
        processed_roots.insert(canonical_root.clone());
        last_processed_project_code = Some(project.code.clone());
        let namespaces =
            match postgres::list_code_index_namespaces_for_project(&db, project.project_id).await {
                Ok(namespaces) => namespaces,
                Err(error) => {
                    scopes_failed += 1;
                    pending_roots.insert(canonical_root.clone());
                    eprintln!(
                        "Amai automatic code index could not list namespaces for [{}]: {error:#}",
                        project.code
                    );
                    continue;
                }
            };
        let mut root_has_pending_work = false;
        for namespace in namespaces {
            scopes_scanned += 1;
            let args = IndexProjectArgs {
                code: project.code.clone(),
                path: canonical_root.clone(),
                namespace: namespace.code.clone(),
                limit_files: None,
                paths_file: None,
                skip_embeddings: false,
                preserve_namespace_documents: true,
                incremental: true,
            };
            let index_result: Result<(indexer::IndexingStats, usize, usize, bool)> =
                if full_reconcile_due {
                    match load_or_create_code_index_queue(
                        cfg,
                        &mut db,
                        repo_root,
                        &args,
                        inventory_state.last_full_reconciliation_epoch_ms,
                    )
                    .await
                    {
                        Ok((manifest, cursor)) => {
                            let (manifest, mut cursor) =
                                if should_rebuild_completed_code_index_queue(
                                    full_reconcile_due,
                                    dirty_roots_for_pass.contains(&canonical_root),
                                    cursor.complete,
                                ) {
                                    invalidate_code_index_queue_generation(
                                        repo_root,
                                        &project.code,
                                        &namespace.code,
                                    )
                                    .context(
                                        "failed to invalidate completed code-index queue after a root change",
                                    )?;
                                    load_or_create_code_index_queue(
                                        cfg,
                                        &mut db,
                                        repo_root,
                                        &args,
                                        inventory_state.last_full_reconciliation_epoch_ms,
                                    )
                                    .await?
                                } else {
                                    (manifest, cursor)
                                };
                            if cursor.complete {
                                continue;
                            }
                            match indexer::index_project_snapshot_batch_with_embedder_slot(
                                cfg,
                                &mut db,
                                &args,
                                remaining_budget,
                                &manifest.snapshot,
                                cursor.next_changed_path_index,
                                embedder_slot,
                            )
                            .await
                            {
                                Ok((stats, pending_files, consumed, isolated_large_file)) => {
                                    cursor.next_changed_path_index =
                                        cursor.next_changed_path_index.saturating_add(consumed);
                                    cursor.complete = cursor.next_changed_path_index
                                        >= manifest.snapshot.changed_paths.len()
                                        && pending_files == 0;
                                    let (_, cursor_path) = code_index_queue_paths(
                                        repo_root,
                                        &project.code,
                                        &namespace.code,
                                    );
                                    match atomic_json_write(&cursor_path, &cursor) {
                                        Ok(()) => Ok((
                                            stats,
                                            pending_files,
                                            consumed,
                                            isolated_large_file,
                                        )),
                                        Err(error) => Err(error).context(format!(
                                            "failed to persist code-index cursor for [{}/{}]",
                                            project.code, namespace.code
                                        )),
                                    }
                                }
                                Err(error)
                                    if error
                                        .downcast_ref::<indexer::SourceRevisionChanged>()
                                        .is_some()
                                        || error
                                            .downcast_ref::<indexer::SourceInventoryChanged>()
                                            .is_some()
                                        || error
                                            .downcast_ref::<indexer::SourcePathPolicyChanged>()
                                            .is_some()
                                        || error
                                            .downcast_ref::<RegisteredProjectRootChanged>()
                                            .is_some() =>
                                {
                                    invalidate_code_index_queue_generation(
                                        repo_root,
                                        &project.code,
                                        &namespace.code,
                                    )
                                    .context("failed to invalidate stale code-index generation")?;
                                    eprintln!(
                                        "Amai code-index source inventory, revision, path policy or registered project root changed during final reconciliation; invalidated the stale snapshot and will rebuild it on the next pass: {error:#}"
                                    );
                                    Err(error)
                                }
                                Err(error) => Err(error),
                            }
                        }
                        Err(error) => Err(error),
                    }
                } else {
                    indexer::index_project_batched_with_embedder_slot(
                        cfg,
                        &mut db,
                        &args,
                        remaining_budget,
                        embedder_slot,
                    )
                    .await
                    .map(|(stats, pending_files, isolated_large_file)| {
                        let consumed = stats.files_indexed;
                        (stats, pending_files, consumed, isolated_large_file)
                    })
                };
            match index_result {
                Ok((stats, pending_files, consumed, isolated_large_file)) => {
                    remaining_budget = remaining_budget.saturating_sub(consumed);
                    if isolated_large_file {
                        // Do not let another project consume the remainder of this pass after
                        // a large file. The full-reconcile cursor or dirty-root requeue resumes it
                        // on the next pass, depending on the active indexing mode.
                        remaining_budget = 0;
                        budget_exhausted = true;
                        root_has_pending_work = true;
                    }
                    files_indexed = files_indexed.saturating_add(stats.files_indexed);
                    pending_files_total = pending_files_total.saturating_add(pending_files);
                    if pending_files > 0 {
                        root_has_pending_work = true;
                        eprintln!(
                            "Amai automatic code index batch [{}/{}]: indexed_files={} consumed_paths={} pending_changed_files={} chunks={} vectors={} elapsed_ms={}",
                            project.code,
                            namespace.code,
                            stats.files_indexed,
                            consumed,
                            pending_files,
                            stats.chunks_written,
                            stats.vector_points_written,
                            stats.elapsed_ms
                        );
                    } else if stats.files_indexed > 0 {
                        eprintln!(
                            "Amai automatic code index [{}/{}]: changed_files={} chunks={} vectors={} elapsed_ms={}",
                            project.code,
                            namespace.code,
                            stats.files_indexed,
                            stats.chunks_written,
                            stats.vector_points_written,
                            stats.elapsed_ms
                        );
                    }
                    if remaining_budget == 0 {
                        // Requeue the current root even when this namespace finished exactly at
                        // the budget: later namespaces or roots still need a turn next pass.
                        budget_exhausted = true;
                        root_has_pending_work = true;
                    }
                }
                Err(error) => {
                    root_has_pending_work = true;
                    remaining_budget = 0;
                    budget_exhausted = true;
                    if error
                        .downcast_ref::<indexer::ResourceGovernorAdmissionClosed>()
                        .is_some()
                    {
                        resource_admission_closed = true;
                        eprintln!(
                            "Amai code index stopped at a safe pre-publication boundary because Resource Governor closed admission [{}/{}]; the uncommitted file will be retried after pressure clears: {error:#}",
                            project.code, namespace.code
                        );
                    } else if is_recoverable_code_index_source_change(&error) {
                        recoverable_source_change = true;
                        eprintln!(
                            "Amai automatic code index detected a source revision/inventory/path-policy or registered-root change [{}/{}]; stale snapshot invalidated, canonical publication remains guarded, and the latest generation will be rebuilt immediately: {error:#}",
                            project.code, namespace.code
                        );
                    } else {
                        scopes_failed += 1;
                        eprintln!(
                            "Amai automatic code index failed [{}/{}]; existing canonical index is retained where possible: {error:#}",
                            project.code, namespace.code
                        );
                    }
                }
            }
            if remaining_budget == 0 {
                break;
            }
        }
        if root_has_pending_work {
            pending_roots.insert(canonical_root);
        }
        if remaining_budget == 0 {
            budget_exhausted = true;
            break;
        }
    }

    // Full mode selects every valid root again on the next pass; persisted cursors
    // carry unfinished work. Do not turn budget rotation into a false source-change event.
    let mut dirty_roots_after_success = dirty_roots_to_requeue_after_pass(
        full_reconcile_due,
        pending_roots,
        &roots_to_process,
        &processed_roots,
    );
    if roots_skipped > 0
        || files_indexed > 0
        || scopes_failed > 0
        || pending_files_total > 0
        || budget_exhausted
    {
        eprintln!(
            "Amai automatic code index pass: full_reconcile_due={} scopes_scanned={} changed_files={} pending_changed_files={} root_issues_recorded={} roots_blocked={} scopes_failed={} budget_exhausted={}",
            full_reconcile_due,
            scopes_scanned,
            files_indexed,
            pending_files_total,
            roots_skipped,
            roots_blocked,
            scopes_failed,
            budget_exhausted
        );
    }
    inventory_state.last_processed_project_code = last_processed_project_code.clone();
    inventory_state.skipped_project_roots = skipped_project_roots.clone();
    let full_reconciliation_complete = full_reconciliation_can_be_marked_complete(
        full_reconcile_due,
        roots_blocked,
        pending_files_total,
        budget_exhausted,
        scopes_failed,
    );
    if full_reconciliation_complete {
        let reconciled_at = now_epoch_ms();
        inventory_state.last_full_reconciliation_epoch_ms = Some(reconciled_at);
        inventory_state.last_completed_root_scan_epoch_ms = Some(reconciled_at);
        inventory_state.last_registered_project_root_count = active_project_roots.len();
        inventory_state.last_available_project_root_count = available_project_root_count;
        inventory_state.last_unavailable_project_root_count = root_observations
            .iter()
            .filter(|observation| observation.status.is_currently_unavailable())
            .count();
        inventory_state.last_blocked_project_root_count = roots_blocked;
    }
    // Persist the cursor after every pass, including observer-triggered incremental refreshes.
    // This makes rotation survive restarts and prevents a hot root from monopolizing the budget.
    atomic_json_write(
        &code_index_inventory_state_path(repo_root),
        &inventory_state,
    )?;
    // Only relinquish the lease after the pass's durable inventory state is
    // committed. Any earlier return restores every drained root, including
    // roots already processed in this attempt (safe because indexing is idempotent).
    dirty_root_requeue.replace_roots_to_requeue(std::mem::take(&mut dirty_roots_after_success));
    if scopes_failed > 0 {
        bail!(
            "automatic code indexing failed for {scopes_failed} project/namespace scopes; retry is scheduled"
        );
    }

    if full_reconciliation_complete {
        eprintln!(
            "Amai full code-index inventory reconciliation completed for all currently available and approved roots; next safety reconciliation in {} seconds; unavailable_registered_roots={} blocked_registered_roots={}",
            full_reconcile_interval.as_secs(),
            root_observations
                .iter()
                .filter(|observation| observation.status.is_currently_unavailable())
                .count(),
            roots_blocked
        );
    } else if pending_files_total > 0 || budget_exhausted {
        // Each pass indexes a bounded global file budget. Processed files persist transactionally,
        // and the saved project cursor gives other registered roots a turn on the next pass.
        eprintln!(
            "Amai code-index catch-up continues automatically; pending_changed_files={} budget_exhausted={} scopes_failed={} next_project_cursor={:?}",
            pending_files_total,
            budget_exhausted,
            scopes_failed,
            inventory_state.last_processed_project_code
        );
    }
    Ok(CodeIndexPassOutcome {
        recoverable_source_change,
        resource_admission_closed,
    })
}

pub async fn serve(cfg: &AppConfig) -> Result<()> {
    let local = tokio::task::LocalSet::new();
    let cfg = cfg.clone();
    local.run_until(serve_local(cfg)).await
}

async fn serve_local(cfg: AppConfig) -> Result<()> {
    let repo_root = discover_repo_root(None)?;
    let schedule = load_schedule(&repo_root)?;
    let code_index_schedule = load_code_index_schedule(&repo_root)?;
    let leader_connection = tokio::time::timeout(
        Duration::from_secs(schedule.startup_max_runtime_seconds),
        acquire_maintenance_leadership(&cfg),
    )
    .await
    .map_err(|_| {
        anyhow!(
            "automatic maintenance startup exceeded maximum runtime of {} seconds",
            schedule.startup_max_runtime_seconds
        )
    })??;
    // Keep a PID-tagged least-privilege writer session alive for the lifetime of
    // the maintenance worker. Besides failing startup closed when strict writer
    // mode is misconfigured, this gives the release verifier durable live
    // provenance even when an incremental pass has no changed files and therefore
    // does not enter index_project_with_batch_limit.
    let _indexer_writer_provenance_session = postgres::connect_indexer_writer_if_configured()
        .await
        .context("maintenance could not establish its dedicated PostgreSQL indexer-writer provenance session")?;
    // Read inventory state only after acquiring leadership, so a worker that waited for another
    // instance does not make its startup decision from stale reconciliation state.
    let initial_inventory_state = load_code_index_inventory_state(&repo_root)?;
    let initial_full_reconcile_due = initial_inventory_state
        .last_full_reconciliation_epoch_ms
        .map(|last| {
            now_epoch_ms().saturating_sub(last)
                >= Duration::from_secs(code_index_schedule.full_reconcile_interval_seconds)
                    .as_millis()
        })
        .unwrap_or(true);
    let initial_projects =
        postgres::list_active_projects_for_automatic_indexing(&leader_connection).await?;
    let initial_roots = initial_projects
        .into_iter()
        .filter_map(|project| {
            let stored_root = PathBuf::from(&project.repo_root);
            match stored_root.canonicalize() {
                Ok(root)
                    if root.is_dir()
                        && (root.display().to_string() == project.repo_root
                            || is_approved_symlink_root(
                                &project.code,
                                &stored_root,
                                &root,
                                &code_index_schedule.allowed_symlink_roots,
                            )) =>
                {
                    Some(root)
                }
                _ => None,
            }
        })
        .collect::<BTreeSet<_>>();
    let watched_roots: WatchedRoots = Arc::new(Mutex::new(initial_roots));
    let dirty_roots: DirtyRoots = Arc::new(Mutex::new(BTreeSet::new()));
    let shutdown = Arc::new(AtomicBool::new(false));
    // Keep observing source roots while the dedicated indexer drains its current
    // bounded publication batch. The observer's terminal timestamp must therefore
    // be newer than the final index-job completion timestamp.
    let observer_shutdown = Arc::new(AtomicBool::new(false));
    let shutdown_notify = Arc::new(Notify::new());
    let mut interrupt_signal =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())
            .context("failed to register maintenance SIGINT handler")?;
    let mut terminate_signal =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .context("failed to register maintenance SIGTERM handler")?;
    let dirty_notify = Arc::new(Notify::new());
    let observer_thread = start_filesystem_change_observer(
        repo_root.clone(),
        watched_roots.clone(),
        dirty_roots.clone(),
        dirty_notify.clone(),
        Duration::from_secs(code_index_schedule.watch_poll_seconds),
        !initial_full_reconcile_due,
        observer_shutdown.clone(),
    )?;

    write_worker_state(&repo_root, "running");
    eprintln!(
        "Amai automatic maintenance worker active: code_index={}s batch_files={} watcher_poll={}s full_reconcile={}s memory_extract={}s consolidation={}s",
        schedule.code_index_interval_seconds,
        code_index_schedule.batch_files,
        code_index_schedule.watch_poll_seconds,
        code_index_schedule.full_reconcile_interval_seconds,
        schedule.auto_memory_extract_interval_seconds,
        schedule.memory_consolidation_interval_seconds
    );

    let shared_resource_budget = Arc::new(RwLock::new(indexer::IndexResourceBudget::unavailable(
        "waiting for the first Resource Governor sample",
    )));
    let (code_index_shutdown, code_index_thread) = start_code_index_worker_thread(
        cfg.clone(),
        repo_root.clone(),
        watched_roots.clone(),
        dirty_roots.clone(),
        dirty_notify,
        Duration::from_secs(schedule.code_index_interval_seconds),
        Duration::from_secs(schedule.code_index_max_runtime_seconds),
        code_index_schedule.batch_files,
        Duration::from_secs(code_index_schedule.full_reconcile_interval_seconds),
        code_index_schedule.allowed_symlink_roots.clone(),
        shared_resource_budget.clone(),
    )?;
    let cleanup_worker = tokio::task::spawn_local(qdrant_cleanup_worker_supervisor(
        cfg.clone(),
        repo_root.clone(),
        shutdown.clone(),
        shared_resource_budget.clone(),
    ));

    let admission = MaintenanceJobAdmission::new();
    let mut periodic_jobs = Vec::with_capacity(5);
    let extract_cfg = cfg.clone();
    periodic_jobs.push(spawn_periodic_job(
        repo_root.clone(),
        "automatic_memory_extract",
        Duration::from_secs(schedule.auto_memory_extract_interval_seconds),
        Duration::from_secs(schedule.auto_memory_extract_max_runtime_seconds),
        shutdown.clone(),
        shutdown_notify.clone(),
        admission.clone(),
        move || {
            let cfg = extract_cfg.clone();
            async move { observe::persist_periodic_auto_memory_extract(&cfg).await }
        },
    ));

    let consolidation_cfg = cfg.clone();
    periodic_jobs.push(spawn_periodic_job(
        repo_root.clone(),
        "memory_consolidation_and_freshness",
        Duration::from_secs(schedule.memory_consolidation_interval_seconds),
        Duration::from_secs(schedule.memory_consolidation_max_runtime_seconds),
        shutdown.clone(),
        shutdown_notify.clone(),
        admission.clone(),
        move || {
            let cfg = consolidation_cfg.clone();
            async move { observe::persist_periodic_memory_consolidation(&cfg).await }
        },
    ));

    let quarantine_cfg = cfg.clone();
    periodic_jobs.push(spawn_periodic_job(
        repo_root.clone(),
        "import_packet_quarantine_resolution",
        Duration::from_secs(schedule.import_packet_quarantine_resolution_interval_seconds),
        Duration::from_secs(schedule.import_packet_quarantine_resolution_max_runtime_seconds),
        shutdown.clone(),
        shutdown_notify.clone(),
        admission.clone(),
        move || {
            let cfg = quarantine_cfg.clone();
            async move { observe::persist_periodic_import_packet_quarantine_resolution(&cfg).await }
        },
    ));

    let retention_cfg = cfg.clone();
    periodic_jobs.push(spawn_periodic_job(
        repo_root.clone(),
        "observability_retention",
        Duration::from_secs(schedule.snapshot_retention_interval_seconds),
        Duration::from_secs(schedule.snapshot_retention_max_runtime_seconds),
        shutdown.clone(),
        shutdown_notify.clone(),
        admission.clone(),
        move || {
            let cfg = retention_cfg.clone();
            async move { observe::run_periodic_snapshot_retention_cleanup(&cfg).await }
        },
    ));

    let artifact_interval = artifact_cleanup::sweep_interval()?;
    periodic_jobs.push(spawn_periodic_job(
        repo_root.clone(),
        "artifact_cleanup",
        artifact_interval,
        Duration::from_secs(schedule.artifact_cleanup_max_runtime_seconds),
        shutdown.clone(),
        shutdown_notify.clone(),
        admission.clone(),
        move || async move { observe::run_periodic_artifact_cleanup().await },
    ));

    let heartbeat =
        spawn_worker_heartbeat(repo_root.clone(), shutdown.clone(), shutdown_notify.clone());
    let resource_governor_sampler = spawn_resource_governor_sampler(
        cfg.clone(),
        repo_root.clone(),
        shutdown.clone(),
        shutdown_notify.clone(),
        shared_resource_budget.clone(),
    );

    tokio::select! {
        _ = interrupt_signal.recv() => eprintln!("Amai maintenance received SIGINT; draining in-flight jobs"),
        _ = terminate_signal.recv() => eprintln!("Amai maintenance received SIGTERM; draining in-flight jobs"),
    }
    write_worker_state(&repo_root, "stopping");
    shutdown.store(true, Ordering::SeqCst);
    shutdown_notify.notify_waiters();
    admission.stop_and_drain().await;

    // The code-index worker is excluded by the deployment lock and is asked to finish its
    // current bounded batch before the process exits.
    let mut shutdown_errors = Vec::new();
    code_index_shutdown.store(true, Ordering::SeqCst);
    match tokio::task::spawn_blocking(move || code_index_thread.join()).await {
        Ok(Ok(())) => {}
        Ok(Err(_)) => shutdown_errors.push("dedicated Amai code-index worker panicked".to_string()),
        Err(error) => shutdown_errors.push(format!(
            "failed to join dedicated code-index worker: {error}"
        )),
    }

    // Do not let the observer publish its stopped marker before the indexer has
    // reached its final durable boundary. It remains active during the drain so
    // changes made while indexing are retained as dirty roots for the next pass.
    observer_shutdown.store(true, Ordering::SeqCst);
    observer_thread.thread().unpark();

    // Periodic memory/Qdrant/retention jobs are not cancelled: each finishes its current
    // bounded operation, writes its final job state, then exits without scheduling another run.
    for job in periodic_jobs {
        if let Err(error) = job.await {
            shutdown_errors.push(format!("periodic maintenance job panicked: {error}"));
        }
    }
    match cleanup_worker.await {
        Ok(Ok(())) => {}
        Ok(Err(error)) => shutdown_errors.push(format!("Qdrant cleanup worker failed: {error:#}")),
        Err(error) => shutdown_errors.push(format!("Qdrant cleanup worker panicked: {error}")),
    }
    if let Err(error) = heartbeat.await {
        shutdown_errors.push(format!("maintenance heartbeat task panicked: {error}"));
    }
    if let Err(error) = resource_governor_sampler.await {
        shutdown_errors.push(format!(
            "Resource Governor fast sampler task panicked: {error}"
        ));
    }
    match tokio::task::spawn_blocking(move || observer_thread.join()).await {
        Ok(Ok(())) => {}
        Ok(Err(_)) => shutdown_errors.push("filesystem observer panicked".to_string()),
        Err(error) => shutdown_errors.push(format!("failed to join filesystem observer: {error}")),
    }

    write_worker_state(&repo_root, "stopped");
    if shutdown_errors.is_empty() {
        Ok(())
    } else {
        bail!(
            "maintenance graceful shutdown completed with task errors: {}",
            shutdown_errors.join("; ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::AtomicUsize;

    struct ScopedMaintenanceEnv {
        key: &'static str,
        previous: Option<std::ffi::OsString>,
    }

    impl ScopedMaintenanceEnv {
        fn set(key: &'static str, value: &str) -> Self {
            let previous = std::env::var_os(key);
            unsafe { std::env::set_var(key, value) };
            Self { key, previous }
        }

        fn remove(key: &'static str) -> Self {
            let previous = std::env::var_os(key);
            unsafe { std::env::remove_var(key) };
            Self { key, previous }
        }
    }

    impl Drop for ScopedMaintenanceEnv {
        fn drop(&mut self) {
            if let Some(previous) = self.previous.take() {
                unsafe { std::env::set_var(self.key, previous) };
            } else {
                unsafe { std::env::remove_var(self.key) };
            }
        }
    }

    fn validate_disposable_maintenance_test_dsn(dsn: &str) -> Result<()> {
        let config = dsn
            .parse::<tokio_postgres::Config>()
            .context("invalid AMAI_TEST_POSTGRES_DSN")?;
        anyhow::ensure!(
            config.get_dbname() == Some("amai_test"),
            "maintenance integration test requires database amai_test"
        );
        anyhow::ensure!(
            config.get_user() == Some("amai_test"),
            "maintenance integration test requires user amai_test"
        );
        let ports = config.get_ports();
        anyhow::ensure!(
            ports.len() == 1 && ports[0] == 55433,
            "maintenance integration test requires dedicated port 55433"
        );
        let hosts = config.get_hosts();
        anyhow::ensure!(
            hosts.len() == 1,
            "maintenance integration test requires one explicit loopback host"
        );
        match &hosts[0] {
            tokio_postgres::config::Host::Tcp(host) => {
                let address = host
                    .parse::<std::net::IpAddr>()
                    .context("maintenance test PostgreSQL host must be a literal loopback IP")?;
                anyhow::ensure!(
                    address.is_loopback(),
                    "refusing non-loopback maintenance test PostgreSQL host"
                );
            }
            #[cfg(unix)]
            tokio_postgres::config::Host::Unix(_) => {
                anyhow::bail!("maintenance integration test requires TCP loopback")
            }
        }
        Ok(())
    }

    #[tokio::test]
    async fn code_index_worker_wakeup_preempts_interval_and_consumes_one_stored_permit()
    -> Result<()> {
        let dirty_notify = Notify::new();
        let shutdown = AtomicBool::new(false);

        // The observer may enqueue a root after the pass has completed but
        // before the worker starts polling its next wait future.
        dirty_notify.notify_one();
        tokio::time::timeout(
            Duration::from_millis(100),
            wait_for_code_index_worker_next_pass(&dirty_notify, &shutdown, Duration::from_secs(60)),
        )
        .await
        .context("a notification sent before the worker wait was lost")?;

        // One stored permit is consumed exactly once; without a new event the
        // worker must respect its normal delay rather than spin.
        anyhow::ensure!(
            tokio::time::timeout(
                Duration::from_millis(30),
                wait_for_code_index_worker_next_pass(
                    &dirty_notify,
                    &shutdown,
                    Duration::from_secs(60),
                ),
            )
            .await
            .is_err(),
            "one dirty-root notification must not create repeated immediate passes"
        );

        dirty_notify.notify_one();
        tokio::time::timeout(
            Duration::from_millis(100),
            wait_for_code_index_worker_next_pass(&dirty_notify, &shutdown, Duration::from_secs(60)),
        )
        .await
        .context("a new dirty-root notification did not interrupt the normal interval")?;

        shutdown.store(true, Ordering::SeqCst);
        tokio::time::timeout(
            Duration::from_millis(100),
            wait_for_code_index_worker_next_pass(&dirty_notify, &shutdown, Duration::from_secs(60)),
        )
        .await
        .context("worker shutdown did not interrupt its wait")?;
        Ok(())
    }

    #[tokio::test]
    async fn filesystem_observer_notifies_only_when_a_root_enters_the_dirty_queue() -> Result<()> {
        let repo_root =
            std::env::temp_dir().join(format!("amai-observer-notify-{}", Uuid::new_v4()));
        let source_root = repo_root.join("project");
        fs::create_dir_all(source_root.join("src"))?;
        let source_path = source_root.join("src/lib.rs");
        fs::write(&source_path, "pub fn value() -> u8 { 1 }\n")?;

        let watched_roots = Arc::new(Mutex::new(BTreeSet::from([source_root.clone()])));
        let dirty_roots = Arc::new(Mutex::new(BTreeSet::new()));
        let dirty_notify = Arc::new(Notify::new());
        let shutdown = Arc::new(AtomicBool::new(false));
        let observer = start_filesystem_change_observer(
            repo_root.clone(),
            watched_roots,
            dirty_roots.clone(),
            dirty_notify.clone(),
            Duration::from_millis(10),
            false,
            shutdown.clone(),
        )?;

        let result = async {
            let state_path = maintenance_state_root(&repo_root).join("filesystem-observer.json");
            tokio::time::timeout(Duration::from_secs(2), async {
                loop {
                    if let Ok(bytes) = fs::read(&state_path) {
                        if let Ok(state) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                            if state.get("status").and_then(serde_json::Value::as_str)
                                == Some("running")
                                && state
                                    .get("watched_roots")
                                    .and_then(serde_json::Value::as_u64)
                                    == Some(1)
                                && state.get("dirty_roots").and_then(serde_json::Value::as_u64)
                                    == Some(0)
                            {
                                break;
                            }
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            })
            .await
            .context("filesystem observer did not establish its clean baseline")?;

            anyhow::ensure!(
                tokio::time::timeout(Duration::from_millis(30), dirty_notify.notified())
                    .await
                    .is_err(),
                "initial observer baseline must not emit a dirty-root notification"
            );

            fs::write(&source_path, "pub fn value() -> u8 { 2 }\n")?;
            fs::File::open(&source_path)?.sync_all()?;
            tokio::time::timeout(Duration::from_secs(1), dirty_notify.notified())
                .await
                .context("new dirty root did not wake the code-index worker")?;
            anyhow::ensure!(
                dirty_roots
                    .lock()
                    .map(|roots| roots.contains(&source_root))
                    .unwrap_or(false),
                "notification must correspond to an authoritative dirty-root queue entry"
            );

            // A second source change while this root is already queued must not
            // produce a notification storm; the queue entry remains authoritative.
            anyhow::ensure!(
                tokio::time::timeout(Duration::from_millis(100), dirty_notify.notified())
                    .await
                    .is_err(),
                "an already-queued root must not repeatedly notify the worker"
            );

            // Once the worker drains the root, a subsequent source change must
            // produce a fresh wake-up notification.
            let drained =
                std::mem::take(&mut *dirty_roots.lock().map_err(|_| {
                    anyhow!("filesystem observer dirty-root test lock was poisoned")
                })?);
            anyhow::ensure!(
                drained.contains(&source_root),
                "expected queued root to drain"
            );
            fs::write(&source_path, "pub fn value() -> u8 { 3 }\n")?;
            fs::File::open(&source_path)?.sync_all()?;
            tokio::time::timeout(Duration::from_secs(1), dirty_notify.notified())
                .await
                .context("observer did not notify after the worker drained a root")?;
            Ok::<(), anyhow::Error>(())
        }
        .await;

        shutdown.store(true, Ordering::SeqCst);
        observer
            .join()
            .map_err(|_| anyhow!("filesystem observer test thread panicked"))?;
        fs::remove_dir_all(&repo_root)?;
        result
    }

    #[tokio::test]
    async fn filesystem_observer_worker_queue_age_100_samples() -> Result<()> {
        const SAMPLE_COUNT: usize = 100;
        const OBSERVER_POLL: Duration = Duration::from_millis(10);
        const NORMAL_WORKER_INTERVAL: Duration = Duration::from_secs(60);
        let repo_root =
            std::env::temp_dir().join(format!("amai-queue-age-proof-{}", Uuid::new_v4()));
        let source_root = repo_root.join("project");
        fs::create_dir_all(source_root.join("src"))?;
        let source_path = source_root.join("src/lib.rs");
        fs::write(&source_path, "pub fn queue_age_sample() -> u64 { 0 }\n")?;

        let watched_roots = Arc::new(Mutex::new(BTreeSet::from([source_root.clone()])));
        let dirty_roots = Arc::new(Mutex::new(BTreeSet::new()));
        let dirty_notify = Arc::new(Notify::new());
        let shutdown = Arc::new(AtomicBool::new(false));
        let observer = start_filesystem_change_observer(
            repo_root.clone(),
            watched_roots,
            dirty_roots.clone(),
            dirty_notify.clone(),
            OBSERVER_POLL,
            false,
            shutdown.clone(),
        )?;

        let result = async {
            let observer_state_path =
                maintenance_state_root(&repo_root).join("filesystem-observer.json");
            let job_state_path = maintenance_state_root(&repo_root)
                .join("jobs")
                .join("automatic_code_index_refresh.json");

            let baseline = tokio::time::timeout(Duration::from_secs(2), async {
                loop {
                    if let Ok(bytes) = fs::read(&observer_state_path) {
                        if let Ok(state) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                            let status = state.get("status").and_then(serde_json::Value::as_str);
                            let dirty = state
                                .get("dirty_roots")
                                .and_then(serde_json::Value::as_u64);
                            let updated = state
                                .get("updated_at_epoch_ms")
                                .and_then(serde_json::Value::as_u64);
                            if status == Some("running") && dirty == Some(0) {
                                if let Some(updated) = updated {
                                    break updated as u128;
                                }
                            }
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(2)).await;
                }
            })
            .await
            .context("observer did not establish a clean baseline for queue-age proof")?;

            let mut previous_observer_update = baseline;
            let mut raw_samples = String::from(
                "sample,observer_enqueue_epoch_ms,worker_start_epoch_ms,queue_age_ms\n",
            );
            let mut queue_age_samples_ms = Vec::with_capacity(SAMPLE_COUNT);

            for sample in 0..SAMPLE_COUNT {
                if sample > 0 {
                    // The previous simulated pass drains the authoritative set.
                    // Wait for the observer to publish that clean state before the next edit.
                    let clean_update = tokio::time::timeout(Duration::from_secs(2), async {
                        loop {
                            if let Ok(bytes) = fs::read(&observer_state_path) {
                                if let Ok(state) =
                                    serde_json::from_slice::<serde_json::Value>(&bytes)
                                {
                                    let dirty = state
                                        .get("dirty_roots")
                                        .and_then(serde_json::Value::as_u64);
                                    let updated = state
                                        .get("updated_at_epoch_ms")
                                        .and_then(serde_json::Value::as_u64);
                                    if dirty == Some(0) {
                                        if let Some(updated) = updated {
                                            if (updated as u128) > previous_observer_update {
                                                break updated as u128;
                                            }
                                        }
                                    }
                                }
                            }
                            tokio::time::sleep(Duration::from_millis(2)).await;
                        }
                    })
                    .await
                    .context("observer did not publish the drained queue before the next sample")?;
                    previous_observer_update = clean_update;
                }

                // This is the exact wait helper used by the maintenance worker.
                // A 60-second timer makes any missed wake-up immediately visible.
                let worker_notify = dirty_notify.clone();
                let worker_shutdown = shutdown.clone();
                let worker_wait = tokio::spawn(async move {
                    wait_for_code_index_worker_next_pass(
                        worker_notify.as_ref(),
                        worker_shutdown.as_ref(),
                        NORMAL_WORKER_INTERVAL,
                    )
                    .await;
                });

                fs::write(
                    &source_path,
                    format!("pub fn queue_age_sample() -> u64 {{ {} }}\n", sample + 1),
                )?;
                fs::File::open(&source_path)?.sync_all()?;

                // Observer state is persisted before notify_one(), so this timestamp
                // anchors the enqueue event before the worker can wake.
                let enqueue_epoch_ms = tokio::time::timeout(Duration::from_secs(2), async {
                    loop {
                        if let Ok(bytes) = fs::read(&observer_state_path) {
                            if let Ok(state) =
                                serde_json::from_slice::<serde_json::Value>(&bytes)
                            {
                                let dirty = state
                                    .get("dirty_roots")
                                    .and_then(serde_json::Value::as_u64);
                                let updated = state
                                    .get("updated_at_epoch_ms")
                                    .and_then(serde_json::Value::as_u64);
                                if dirty == Some(1) {
                                    if let Some(updated) = updated {
                                        if (updated as u128) > previous_observer_update {
                                            break updated as u128;
                                        }
                                    }
                                }
                            }
                        }
                        tokio::time::sleep(Duration::from_millis(2)).await;
                    }
                })
                .await
                .with_context(|| format!("observer did not enqueue sample {sample}"))?;

                tokio::time::timeout(Duration::from_secs(1), worker_wait)
                    .await
                    .with_context(|| {
                        format!("worker did not wake within 1s for queued sample {sample}")
                    })?
                    .context("queue-age worker wait task panicked")?;

                // Match the production ordering after the wake-up helper:
                // acquire the same repo-scoped workload lock, then write the pass-start marker.
                let _index_job_lock = indexer::try_lock_code_index_workload(&repo_root)?
                    .context("queue-age proof could not acquire its isolated workload lock")?;
                start_job_state(
                    &repo_root,
                    "automatic_code_index_refresh",
                    NORMAL_WORKER_INTERVAL,
                );
                let job_state: MaintenanceJobState =
                    serde_json::from_slice(&fs::read(&job_state_path)?)?;
                drop(_index_job_lock);
                let worker_start_epoch_ms = job_state
                    .last_started_epoch_ms
                    .context("worker start marker did not contain a timestamp")?;
                let queue_age_ms = worker_start_epoch_ms.saturating_sub(enqueue_epoch_ms);
                queue_age_samples_ms.push(queue_age_ms);
                raw_samples.push_str(&format!(
                    "{sample},{enqueue_epoch_ms},{worker_start_epoch_ms},{queue_age_ms}\n"
                ));

                let drained = std::mem::take(
                    &mut *dirty_roots.lock().map_err(|_| {
                        anyhow!("queue-age proof dirty-root lock was poisoned")
                    })?,
                );
                anyhow::ensure!(
                    drained.contains(&source_root),
                    "worker start marker must correspond to a queued source root"
                );
                previous_observer_update = enqueue_epoch_ms;
            }

            queue_age_samples_ms.sort_unstable();
            let percentile = |p: usize| -> u128 {
                let index = (queue_age_samples_ms.len() * p)
                    .div_ceil(100)
                    .saturating_sub(1);
                queue_age_samples_ms[index.min(queue_age_samples_ms.len() - 1)]
            };
            let p50_ms = percentile(50);
            let p95_ms = percentile(95);
            let p99_ms = percentile(99);
            let max_ms = *queue_age_samples_ms.last().unwrap_or(&0);
            let summary = serde_json::json!({
                "artifact_version": "amai_automatic_code_index_queue_age_v1",
                "sample_count": queue_age_samples_ms.len(),
                "observer_poll_interval_ms": OBSERVER_POLL.as_millis(),
                "normal_worker_interval_seconds": NORMAL_WORKER_INTERVAL.as_secs(),
                "queue_age_definition": "FilesystemObserverState.updated_at_epoch_ms with dirty_roots=1 to MaintenanceJobState.last_started_epoch_ms after wait_for_code_index_worker_next_pass returns",
                "worker_wait_helper": "wait_for_code_index_worker_next_pass",
                "percentile_method": "nearest_rank",
                "p50_ms": p50_ms,
                "p95_ms": p95_ms,
                "p99_ms": p99_ms,
                "max_ms": max_ms,
                "targets_ms": { "p95": 10_000, "p99": 30_000 },
                "p95_target_met": p95_ms <= 10_000,
                "p99_target_met": p99_ms <= 30_000,
                "measurement_scope": "isolated observer enqueue to worker wake, uncontended repo-scoped workload-lock acquisition and pass-start marker; no PostgreSQL, Qdrant, embedding or indexing",
                "workload_lock_acquisition_measured": true,
                "workload_lock_contention": false,
                "resource_governor_enforced": false,
                "time_to_visible_measured": false,
                "production": false
            });

            let artifact_dir = std::env::var_os("AMAI_TEST_QUEUE_AGE_ARTIFACT_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| repo_root.join("queue-age-proof"));
            fs::create_dir_all(&artifact_dir)?;
            fs::write(artifact_dir.join("raw-samples.csv"), raw_samples)?;
            fs::write(
                artifact_dir.join("summary.json"),
                serde_json::to_vec_pretty(&summary)?,
            )?;

            anyhow::ensure!(
                queue_age_samples_ms.len() == SAMPLE_COUNT,
                "queue-age proof did not collect the requested sample count"
            );
            anyhow::ensure!(
                p95_ms <= 10_000,
                "observer-to-worker queue age p95 exceeded the 10-second target: {p95_ms} ms"
            );
            anyhow::ensure!(
                p99_ms <= 30_000,
                "observer-to-worker queue age p99 exceeded the 30-second target: {p99_ms} ms"
            );
            eprintln!(
                "automatic_code_index_queue_age sample_count={} observer_poll_ms={} worker_interval_s={} p50_ms={} p95_ms={} p99_ms={} max_ms={} p95_target_met=true p99_target_met=true scope=observer_enqueue_to_worker_start_marker",
                queue_age_samples_ms.len(),
                OBSERVER_POLL.as_millis(),
                NORMAL_WORKER_INTERVAL.as_secs(),
                p50_ms,
                p95_ms,
                p99_ms,
                max_ms
            );
            Ok::<(), anyhow::Error>(())
        }
        .await;

        shutdown.store(true, Ordering::SeqCst);
        observer
            .join()
            .map_err(|_| anyhow!("queue-age proof observer thread panicked"))?;
        fs::remove_dir_all(&repo_root)?;
        result
    }

    #[test]
    fn dirty_root_requeue_guard_restores_leased_roots_on_early_exit() {
        let completed_root = PathBuf::from("/fixture/completed");
        let pending_root = PathBuf::from("/fixture/pending");
        let dirty_roots = Arc::new(Mutex::new(BTreeSet::from([
            completed_root.clone(),
            pending_root.clone(),
        ])));
        let leased_roots = std::mem::take(&mut *dirty_roots.lock().expect("dirty-root lock"));
        let guard = DirtyRootRequeueGuard::new(dirty_roots.clone(), leased_roots);

        // Simulate an observer event arriving while the pass owns the lease.
        let concurrent_root = PathBuf::from("/fixture/concurrent");
        dirty_roots
            .lock()
            .expect("dirty-root lock")
            .insert(concurrent_root.clone());
        drop(guard); // Simulate any early return before durable pass-state commit.

        let restored = dirty_roots.lock().expect("dirty-root lock").clone();
        assert_eq!(
            restored,
            BTreeSet::from([completed_root, pending_root, concurrent_root]),
            "an interrupted pass must restore every leased root without overwriting new observer events"
        );
    }

    #[test]
    fn dirty_root_requeue_guard_commits_pending_roots_after_success() {
        let completed_root = PathBuf::from("/fixture/completed");
        let pending_root = PathBuf::from("/fixture/pending");
        let dirty_roots = Arc::new(Mutex::new(BTreeSet::from([
            completed_root.clone(),
            pending_root.clone(),
        ])));
        let leased_roots = std::mem::take(&mut *dirty_roots.lock().expect("dirty-root lock"));
        let mut guard = DirtyRootRequeueGuard::new(dirty_roots.clone(), leased_roots);

        // A new observer event must survive the pass's completion bookkeeping.
        let concurrent_root = PathBuf::from("/fixture/concurrent");
        dirty_roots
            .lock()
            .expect("dirty-root lock")
            .insert(concurrent_root.clone());
        guard.replace_roots_to_requeue(BTreeSet::from([pending_root.clone()]));
        drop(guard);

        let restored = dirty_roots.lock().expect("dirty-root lock").clone();
        assert_eq!(
            restored,
            BTreeSet::from([pending_root, concurrent_root]),
            "successful passes must retain only pending roots plus concurrent observer events"
        );
    }

    #[test]
    fn source_and_registered_root_changes_are_recoverable_and_retry_without_infrastructure_backoff()
    {
        let revision_error = anyhow::Error::new(indexer::SourceRevisionChanged {
            relative_path: "docs/audit.md".to_string(),
            expected_size_bytes: 10,
            observed_size_bytes: 11,
            expected_sha256: "a".repeat(64),
            observed_sha256: "b".repeat(64),
        });
        let inventory_error = anyhow::Error::new(indexer::SourceInventoryChanged {
            relative_path: "src/new_file.rs".to_string(),
        });
        let policy_error = anyhow::Error::new(indexer::SourcePathPolicyChanged {
            expected_sha256: "a".repeat(64),
            observed_sha256: "b".repeat(64),
        });
        let registered_root_error = anyhow::Error::new(RegisteredProjectRootChanged {
            project_id: uuid::Uuid::nil(),
            expected_repo_root: "/old/root".to_string(),
            observed_repo_root: Some("/new/root".to_string()),
        });
        let infrastructure_error = anyhow!("PostgreSQL connection refused");

        assert!(is_recoverable_code_index_source_change(&revision_error));
        assert!(is_recoverable_code_index_source_change(&inventory_error));
        assert!(is_recoverable_code_index_source_change(&policy_error));
        assert!(is_recoverable_code_index_source_change(
            &registered_root_error
        ));
        assert!(!is_recoverable_code_index_source_change(
            &infrastructure_error
        ));
        assert_eq!(
            code_index_source_change_retry_delay(0),
            Duration::from_millis(100)
        );
        assert_eq!(
            code_index_source_change_retry_delay(1),
            Duration::from_millis(200)
        );
        assert_eq!(
            code_index_source_change_retry_delay(2),
            Duration::from_millis(400)
        );
        assert_eq!(
            code_index_source_change_retry_delay(5),
            Duration::from_millis(3_200)
        );
        assert_eq!(
            code_index_source_change_retry_delay(50),
            Duration::from_millis(3_200)
        );

        let mut retry_streak = 0;
        let source_change = Ok(CodeIndexPassOutcome {
            recoverable_source_change: true,
            resource_admission_closed: false,
        });
        let resource_throttle = Ok(CodeIndexPassOutcome {
            recoverable_source_change: false,
            resource_admission_closed: true,
        });
        assert_eq!(
            code_index_worker_next_delay(
                &resource_throttle,
                &mut retry_streak,
                Duration::from_secs(5),
                Duration::from_secs(60),
            ),
            Duration::from_secs(1)
        );
        assert_eq!(retry_streak, 0);
        assert_eq!(
            code_index_worker_next_delay(
                &source_change,
                &mut retry_streak,
                Duration::from_secs(5),
                Duration::from_secs(60),
            ),
            Duration::from_millis(100)
        );
        assert_eq!(retry_streak, 1);
        assert_eq!(
            code_index_worker_next_delay(
                &source_change,
                &mut retry_streak,
                Duration::from_secs(5),
                Duration::from_secs(60),
            ),
            Duration::from_millis(200)
        );
        assert_eq!(retry_streak, 2);

        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        let temp_root = std::env::temp_dir().join(format!(
            "amai-code-index-queue-invalidation-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&temp_root).expect("temporary queue root should be created");
        let (manifest_path, cursor_path) =
            code_index_queue_paths(&temp_root, "project", "namespace");
        std::fs::create_dir_all(manifest_path.parent().expect("manifest parent"))
            .expect("queue directory should be created");
        std::fs::write(&manifest_path, b"stale manifest")
            .expect("stale manifest should be written");
        std::fs::write(&cursor_path, b"stale cursor").expect("stale cursor should be written");
        invalidate_code_index_queue_generation(&temp_root, "project", "namespace")
            .expect("recoverable source changes must invalidate both queue artifacts");
        assert!(!manifest_path.exists(), "stale manifest must be removed");
        assert!(!cursor_path.exists(), "stale cursor must be removed");
        std::fs::remove_dir_all(&temp_root).expect("temporary queue root should be cleaned up");

        let infrastructure_error: Result<CodeIndexPassOutcome> =
            Err(anyhow!("database unavailable"));
        assert_eq!(
            code_index_worker_next_delay(
                &infrastructure_error,
                &mut retry_streak,
                Duration::from_secs(5),
                Duration::from_secs(60),
            ),
            Duration::from_secs(60)
        );
        assert_eq!(retry_streak, 0);

        let normal_success = Ok(CodeIndexPassOutcome::default());
        assert_eq!(
            code_index_worker_next_delay(
                &normal_success,
                &mut retry_streak,
                Duration::from_secs(5),
                Duration::from_secs(60),
            ),
            Duration::from_secs(5)
        );
    }

    #[test]
    fn qdrant_cleanup_worker_uses_progress_deferred_and_infrastructure_backoff() {
        let mut retry_streak = 0;
        assert_eq!(
            qdrant_cleanup_worker_next_delay(
                &Ok(indexer::QdrantOrphanCleanupReplayStats::default()),
                &mut retry_streak,
            ),
            QDRANT_CLEANUP_IDLE_INTERVAL
        );

        let progress = Ok(indexer::QdrantOrphanCleanupReplayStats {
            total_markers: 40,
            selected_markers: 16,
            completed_markers: 16,
            pending_markers: 24,
            scan_duration_ms: 2_500,
            ..indexer::QdrantOrphanCleanupReplayStats::default()
        });
        assert_eq!(
            qdrant_cleanup_worker_next_delay(&progress, &mut retry_streak),
            Duration::from_millis(2_500)
        );

        let deferred = Ok(indexer::QdrantOrphanCleanupReplayStats {
            total_markers: 40,
            selected_markers: 16,
            failed_or_deferred_markers: 16,
            pending_markers: 40,
            oldest_marker_age_ms: Some(120_000),
            ..indexer::QdrantOrphanCleanupReplayStats::default()
        });
        assert_eq!(
            qdrant_cleanup_worker_next_delay(&deferred, &mut retry_streak),
            QDRANT_CLEANUP_DEFERRED_INTERVAL
        );

        let lock_contended = Ok(indexer::QdrantOrphanCleanupReplayStats {
            queue_lock_contended: true,
            ..indexer::QdrantOrphanCleanupReplayStats::default()
        });
        assert_eq!(
            qdrant_cleanup_worker_next_delay(&lock_contended, &mut retry_streak),
            QDRANT_CLEANUP_LOCK_RETRY_INTERVAL
        );

        let infrastructure_error: Result<indexer::QdrantOrphanCleanupReplayStats> =
            Err(anyhow!("PostgreSQL unavailable"));
        for expected_seconds in [5, 10, 20, 40, 80, 160, 300, 300] {
            assert_eq!(
                qdrant_cleanup_worker_next_delay(&infrastructure_error, &mut retry_streak),
                Duration::from_secs(expected_seconds)
            );
        }

        // A successful pass resets only the infrastructure backoff; a subsequent
        // connection failure starts again at five seconds.
        assert_eq!(
            qdrant_cleanup_worker_next_delay(
                &Ok(indexer::QdrantOrphanCleanupReplayStats::default()),
                &mut retry_streak,
            ),
            QDRANT_CLEANUP_IDLE_INTERVAL
        );
        assert_eq!(
            qdrant_cleanup_worker_next_delay(&infrastructure_error, &mut retry_streak),
            Duration::from_secs(5)
        );
    }

    #[test]
    fn qdrant_cleanup_worker_obeys_shared_governor_admission() {
        let now = indexer::current_epoch_ms();
        let observe_only_closed = RwLock::new(indexer::IndexResourceBudget::from_governor(
            false,
            0,
            false,
            None,
            None,
            None,
            vec!["observe-only pressure must remain advisory".into()],
        ));
        assert!(qdrant_cleanup_resource_admission_open(&observe_only_closed));

        let enforced_open = RwLock::new(indexer::IndexResourceBudget::from_governor(
            true,
            now.saturating_add(5_000),
            true,
            Some(1.0),
            Some(1024 * 1024),
            Some(1.0),
            Vec::new(),
        ));
        assert!(qdrant_cleanup_resource_admission_open(&enforced_open));

        let enforced_closed = RwLock::new(indexer::IndexResourceBudget::from_governor(
            true,
            now.saturating_add(5_000),
            false,
            Some(1.0),
            Some(1024 * 1024),
            Some(1.0),
            vec!["Qdrant infrastructure is pressured".into()],
        ));
        assert!(!qdrant_cleanup_resource_admission_open(&enforced_closed));

        let enforced_stale = RwLock::new(indexer::IndexResourceBudget::from_governor(
            true,
            now.saturating_sub(1),
            true,
            Some(1.0),
            Some(1024 * 1024),
            Some(1.0),
            Vec::new(),
        ));
        assert!(!qdrant_cleanup_resource_admission_open(&enforced_stale));

        let poisoned = Arc::new(RwLock::new(indexer::IndexResourceBudget::default()));
        let poison_writer = poisoned.clone();
        let _ = std::thread::spawn(move || {
            let _guard = poison_writer.write().expect("acquire test budget lock");
            panic!("poison the test-only shared budget lock");
        })
        .join();
        assert!(!qdrant_cleanup_resource_admission_open(&poisoned));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn qdrant_cleanup_enforced_pressure_transition_drains_only_the_admitted_pass()
    -> Result<()> {
        let budget = Arc::new(RwLock::new(indexer::IndexResourceBudget::from_governor(
            true,
            indexer::current_epoch_ms().saturating_add(30_000),
            true,
            Some(1.0),
            Some(1024 * 1024),
            Some(1.0),
            Vec::new(),
        )));
        let started = Arc::new(Notify::new());
        let release = Arc::new(Notify::new());
        let operations = Arc::new(AtomicUsize::new(0));

        // Open admission starts one bounded marker-pass future.
        let pass_budget = budget.clone();
        let pass_started = started.clone();
        let pass_release = release.clone();
        let pass_operations = operations.clone();
        let in_flight = tokio::spawn(async move {
            run_qdrant_cleanup_pass_if_admitted(&pass_budget, async move {
                pass_operations.fetch_add(1, Ordering::SeqCst);
                pass_started.notify_one();
                pass_release.notified().await;
                Ok::<_, anyhow::Error>(16usize)
            })
            .await
        });
        started.notified().await;
        assert_eq!(operations.load(Ordering::SeqCst), 1);

        // The next sample closes admission while the already admitted batch is
        // in flight. That batch must finish; closing the gate must not cancel it.
        *budget.write().expect("write enforced closed budget") =
            indexer::IndexResourceBudget::from_governor(
                true,
                indexer::current_epoch_ms().saturating_add(30_000),
                false,
                Some(0.0),
                Some(0),
                Some(0.0),
                vec!["synthetic Qdrant pressure transition".into()],
            );
        release.notify_one();
        assert_eq!(
            in_flight.await??,
            Some(16),
            "the admitted bounded pass must finish after a pressure transition"
        );

        // A closed gate must not even poll the lazy pass future (no new operation).
        let rejected = run_qdrant_cleanup_pass_if_admitted(&budget, async {
            operations.fetch_add(1, Ordering::SeqCst);
            Ok::<_, anyhow::Error>(())
        })
        .await?;
        assert!(rejected.is_none());
        assert_eq!(operations.load(Ordering::SeqCst), 1);

        // Repeated close/open transitions model a deterministic pressure soak:
        // every closed interval admits zero new passes, and every fresh-open
        // interval admits exactly one. No sleeps or wall-clock timing are used.
        for _ in 0..128 {
            *budget.write().expect("write closed pressure sample") =
                indexer::IndexResourceBudget::from_governor(
                    true,
                    indexer::current_epoch_ms().saturating_add(30_000),
                    false,
                    Some(0.0),
                    Some(0),
                    Some(0.0),
                    vec!["synthetic pressure soak".into()],
                );
            let rejected = run_qdrant_cleanup_pass_if_admitted(&budget, async {
                operations.fetch_add(1, Ordering::SeqCst);
                Ok::<_, anyhow::Error>(())
            })
            .await?;
            assert!(rejected.is_none());
            let before_reopen = operations.load(Ordering::SeqCst);

            *budget.write().expect("write reopened pressure sample") =
                indexer::IndexResourceBudget::from_governor(
                    true,
                    indexer::current_epoch_ms().saturating_add(30_000),
                    true,
                    Some(1.0),
                    Some(1024 * 1024),
                    Some(1.0),
                    Vec::new(),
                );
            let admitted = run_qdrant_cleanup_pass_if_admitted(&budget, async {
                operations.fetch_add(1, Ordering::SeqCst);
                Ok::<_, anyhow::Error>(())
            })
            .await?;
            assert_eq!(admitted, Some(()));
            assert_eq!(operations.load(Ordering::SeqCst), before_reopen + 1);
        }
        assert_eq!(operations.load(Ordering::SeqCst), 129);
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn maintenance_shutdown_drains_in_flight_periodic_job_without_rescheduling() -> Result<()>
    {
        let root = std::env::temp_dir().join(format!("amai-maintenance-drain-{}", Uuid::new_v4()));
        fs::create_dir_all(&root)?;
        let local = tokio::task::LocalSet::new();
        local
            .run_until(async {
                let shutdown = Arc::new(AtomicBool::new(false));
                let shutdown_notify = Arc::new(Notify::new());
                let admission = MaintenanceJobAdmission::new();
                let started = Arc::new(Notify::new());
                let release = Arc::new(Notify::new());
                let runs = Arc::new(AtomicUsize::new(0));
                let job_root = root.clone();
                let job_started = started.clone();
                let job_release = release.clone();
                let job_runs = runs.clone();
                let mut job = spawn_periodic_job(
                    job_root,
                    "automatic_memory_extract",
                    Duration::from_secs(60),
                    Duration::from_secs(10),
                    shutdown.clone(),
                    shutdown_notify.clone(),
                    admission.clone(),
                    move || {
                        let started = job_started.clone();
                        let release = job_release.clone();
                        let runs = job_runs.clone();
                        async move {
                            runs.fetch_add(1, Ordering::SeqCst);
                            started.notify_one();
                            release.notified().await;
                            Ok(())
                        }
                    },
                );

                started.notified().await;
                shutdown.store(true, Ordering::SeqCst);
                shutdown_notify.notify_waiters();
                let drain_admission = admission.clone();
                let mut drain = tokio::task::spawn_local(async move {
                    drain_admission.stop_and_drain().await;
                });
                assert!(
                    tokio::time::timeout(Duration::from_millis(10), &mut drain)
                        .await
                        .is_err(),
                    "shutdown barrier must wait for the in-flight job permit"
                );
                assert!(
                    tokio::time::timeout(Duration::from_millis(10), &mut job)
                        .await
                        .is_err(),
                    "shutdown must not cancel an in-flight publication job"
                );
                release.notify_one();
                job.await.context("draining periodic job task")?;
                drain
                    .await
                    .context("waiting for maintenance admission drain")?;
                anyhow::ensure!(
                    runs.load(Ordering::SeqCst) == 1,
                    "shutdown must not schedule a second run"
                );
                let state: serde_json::Value = serde_json::from_slice(&fs::read(
                    maintenance_state_root(&root).join("jobs/automatic_memory_extract.json"),
                )?)?;
                anyhow::ensure!(
                    state["status"] == "ok",
                    "drained job must persist its final successful state"
                );
                Ok::<(), anyhow::Error>(())
            })
            .await?;
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn maintenance_config_reads_are_bounded_and_no_follow() -> Result<()> {
        let root = std::env::temp_dir().join(format!("amai-maintenance-config-{}", Uuid::new_v4()));
        fs::create_dir_all(root.join("config"))?;
        fs::write(root.join("config/schedule.toml"), b"batch_files = 10\n")?;
        assert_eq!(
            read_bounded_maintenance_config(&root.join("config/schedule.toml"), 1024)?,
            "batch_files = 10\n"
        );

        let outside = root.join("outside.toml");
        fs::write(&outside, b"batch_files = 99\n")?;
        std::os::unix::fs::symlink(&outside, root.join("config/linked.toml"))?;
        assert!(
            read_bounded_maintenance_config(&root.join("config/linked.toml"), 1024).is_err(),
            "maintenance config must reject leaf symlinks"
        );

        fs::write(root.join("config/oversized.toml"), vec![b'x'; 2048])?;
        assert!(
            read_bounded_maintenance_config(&root.join("config/oversized.toml"), 1024).is_err(),
            "maintenance config must enforce a strict read budget"
        );

        std::os::unix::fs::symlink(&root, root.join("config-link"))?;
        assert!(
            read_bounded_maintenance_config(&root.join("config-link/schedule.toml"), 1024).is_err(),
            "maintenance config must reject symlinked parent directories"
        );
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn code_index_deployment_lock_serializes_refresh_and_release() -> Result<()> {
        let root = std::env::temp_dir().join(format!("amai-index-deploy-lock-{}", Uuid::new_v4()));
        fs::create_dir_all(&root)?;
        let lock_path = maintenance_state_root(&root).join("automatic-code-index-refresh.lock");
        let refresh_lock = atomic_file::lock_nonblocking(&lock_path)?;
        assert!(
            atomic_file::try_lock_nonblocking(&lock_path)?.is_none(),
            "release must not acquire the deployment lock while an index refresh owns it"
        );
        drop(refresh_lock);
        let release_lock = atomic_file::try_lock_nonblocking(&lock_path)?
            .expect("release can acquire the lock after the refresh finishes");
        assert!(
            atomic_file::try_lock_nonblocking(&lock_path)?.is_none(),
            "maintenance must wait while release holds the deployment lock"
        );
        drop(release_lock);
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn atomic_json_state_write_streams_and_syncs_replacements() -> Result<()> {
        let root = std::env::temp_dir().join(format!("amai-atomic-state-{}", Uuid::new_v4()));
        fs::create_dir_all(&root)?;
        let path = root.join("cursor.json");
        let first = serde_json::json!({"cursor": 7, "complete": false});
        let parent_mode_before = fs::metadata(&root)?.permissions().mode() & 0o777;
        let baseline_file = root.join("baseline-mode");
        drop(
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&baseline_file)?,
        );
        let baseline_file_mode = fs::metadata(&baseline_file)?.permissions().mode() & 0o777;
        atomic_json_write(&path, &first)?;
        assert_eq!(
            fs::metadata(&root)?.permissions().mode() & 0o777,
            parent_mode_before,
            "atomic state publication must preserve existing parent directory permissions"
        );
        assert_eq!(
            fs::metadata(&path)?.permissions().mode() & 0o777,
            baseline_file_mode,
            "atomic state publication must preserve the previous default file mode"
        );
        let new_parent = root.join("new-state-parent");
        let new_state_path = new_parent.join("state.json");
        atomic_json_write(&new_state_path, &first)?;
        let baseline_dir = root.join("baseline-directory-mode");
        fs::create_dir(&baseline_dir)?;
        assert_eq!(
            fs::metadata(&new_parent)?.permissions().mode() & 0o777,
            fs::metadata(&baseline_dir)?.permissions().mode() & 0o777,
            "new state directories must preserve the previous create_dir_all umask behavior"
        );
        assert_eq!(
            fs::metadata(&new_state_path)?.permissions().mode() & 0o777,
            baseline_file_mode,
            "new state files must preserve the previous OpenOptions umask behavior"
        );
        let stored: serde_json::Value = serde_json::from_slice(&fs::read(&path)?)?;
        assert_eq!(stored, first);
        assert_eq!(
            read_bounded_state_file(&path, MAX_MAINTENANCE_STATE_FILE_BYTES)?,
            Some(fs::read(&path)?)
        );
        let symlink_path = root.join("cursor-link.json");
        std::os::unix::fs::symlink(&path, &symlink_path)?;
        assert!(
            read_bounded_state_file(&symlink_path, MAX_MAINTENANCE_STATE_FILE_BYTES)?.is_none()
        );
        atomic_json_write(&symlink_path, &first)?;
        assert!(
            fs::symlink_metadata(&symlink_path)?.file_type().is_file(),
            "atomic publication must replace the leaf symlink itself"
        );
        let outside_dir = root.join("outside-state");
        fs::create_dir_all(&outside_dir)?;
        fs::write(outside_dir.join("cursor.json"), b"outside-state")?;
        let parent_symlink = root.join("state-parent-link");
        std::os::unix::fs::symlink(&outside_dir, &parent_symlink)?;
        assert!(
            read_bounded_state_file(
                &parent_symlink.join("cursor.json"),
                MAX_MAINTENANCE_STATE_FILE_BYTES
            )
            .is_err(),
            "maintenance state reads must reject symlinked parent directories"
        );
        assert!(
            atomic_json_write(&parent_symlink.join("cursor.json"), &first).is_err(),
            "maintenance state writes must reject symlinked parent directories"
        );
        assert_eq!(
            fs::read(outside_dir.join("cursor.json"))?,
            b"outside-state",
            "a symlinked parent must never redirect maintenance state writes"
        );
        let fifo_path = root.join("state-fifo");
        let root_dir = indexer::open_directory_path_no_follow(&root)?;
        assert!(
            indexer::read_bounded_regular_file_at(
                &root_dir,
                std::ffi::OsStr::new("sub/cursor.json"),
                &root.join("sub/cursor.json"),
                1024
            )
            .is_err(),
            "bounded descriptor-relative reads must accept only one normal leaf name"
        );
        assert!(
            indexer::atomic_write_regular_file_at(
                &root_dir,
                std::ffi::OsStr::new("sub/cursor.json"),
                0o600,
                |_| Ok(())
            )
            .is_err(),
            "atomic descriptor-relative writes must accept only one normal leaf name"
        );
        rustix::fs::mkfifoat(
            root_dir.as_fd(),
            "state-fifo",
            rustix::fs::Mode::from_raw_mode(0o600),
        )?;
        assert!(
            read_bounded_state_file(&fifo_path, MAX_MAINTENANCE_STATE_FILE_BYTES)?.is_none(),
            "non-regular maintenance state paths must be rejected without blocking on FIFOs"
        );

        let write_race_parent = root.join("write-race-parent");
        let write_race_outside = root.join("write-race-outside");
        let write_race_parked = root.join("write-race-parent-parked");
        fs::create_dir_all(&write_race_parent)?;
        fs::create_dir_all(&write_race_outside)?;
        fs::write(write_race_parent.join("state.json"), b"pinned-before")?;
        fs::write(write_race_outside.join("state.json"), b"outside-sentinel")?;
        let write_race_handle = indexer::open_directory_path_no_follow(&write_race_parent)?;
        fs::rename(&write_race_parent, &write_race_parked)?;
        std::os::unix::fs::symlink(&write_race_outside, &write_race_parent)?;
        indexer::atomic_write_regular_file_at(
            &write_race_handle,
            std::ffi::OsStr::new("state.json"),
            0o666,
            |file| {
                file.write_all(b"pinned-after")?;
                Ok(())
            },
        )?;
        assert_eq!(
            fs::read(write_race_parked.join("state.json"))?,
            b"pinned-after",
            "atomic state publication must remain attached to the pinned parent descriptor"
        );
        assert_eq!(
            fs::read(write_race_outside.join("state.json"))?,
            b"outside-sentinel",
            "parent replacement must never redirect atomic state publication"
        );
        drop(write_race_handle);
        fs::remove_file(&write_race_parent)?;
        fs::rename(&write_race_parked, &write_race_parent)?;

        let race_parent = root.join("race-parent");
        let race_outside = root.join("race-outside");
        let race_parked = root.join("race-parent-parked");
        fs::create_dir_all(&race_parent)?;
        fs::create_dir_all(&race_outside)?;
        fs::write(race_parent.join("cursor.json"), b"inside")?;
        fs::write(race_outside.join("cursor.json"), b"outside")?;
        let swap_parent = race_parent.clone();
        let swap_outside = race_outside.clone();
        let swap_parked = race_parked.clone();
        let swapper = std::thread::spawn(move || {
            for _ in 0..500 {
                if fs::rename(&swap_parent, &swap_parked).is_ok() {
                    let _ = std::os::unix::fs::symlink(&swap_outside, &swap_parent);
                    let _ = fs::remove_file(&swap_parent);
                    fs::rename(&swap_parked, &swap_parent)
                        .expect("restore the original maintenance state directory");
                }
            }
        });
        for _ in 0..1000 {
            match read_bounded_state_file(
                &race_parent.join("cursor.json"),
                MAX_MAINTENANCE_STATE_FILE_BYTES,
            ) {
                Ok(Some(bytes)) => assert_eq!(
                    bytes, b"inside",
                    "a parent-directory swap must never redirect a state read outside its original directory"
                ),
                Ok(None) => {}
                Err(error) => {
                    let expected_race_error = error.chain().any(|cause| {
                        cause
                            .downcast_ref::<std::io::Error>()
                            .and_then(std::io::Error::raw_os_error)
                            .is_some_and(|code| {
                                code == rustix::io::Errno::NOENT.raw_os_error()
                                    || code == rustix::io::Errno::LOOP.raw_os_error()
                                    || code == rustix::io::Errno::NOTDIR.raw_os_error()
                            })
                    });
                    assert!(
                        expected_race_error,
                        "parent swap may fail closed only for missing/symlinked path errors: {error:#}"
                    );
                }
            }
        }
        swapper
            .join()
            .expect("maintenance state parent-swap thread must finish");

        let oversized_path = root.join("oversized-manifest.json");
        let oversized_file = fs::File::create(&oversized_path)?;
        oversized_file.set_len(MAX_MAINTENANCE_STATE_FILE_BYTES + 1)?;
        drop(oversized_file);
        assert!(
            read_bounded_state_file(&oversized_path, MAX_MAINTENANCE_STATE_FILE_BYTES)?.is_none()
        );
        let second = serde_json::json!({"cursor": 11, "complete": true});
        atomic_json_write(&path, &second)?;
        let stored: serde_json::Value = serde_json::from_slice(&fs::read(&path)?)?;
        assert_eq!(stored, second);
        let temporary_files = fs::read_dir(&root)?
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp-"))
            .count();
        assert_eq!(temporary_files, 0);
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn automatic_maintenance_schedule_loads_validated_defaults() {
        let repo_root = discover_repo_root(None).expect("repo root");
        let schedule = load_schedule(&repo_root).expect("maintenance schedule");
        assert!(schedule.code_index_interval_seconds >= 60);
        assert!(schedule.code_index_max_runtime_seconds >= schedule.code_index_interval_seconds);
        assert!(schedule.startup_max_runtime_seconds >= 60);
        assert!(schedule.auto_memory_extract_interval_seconds >= 30);
        assert!(schedule.memory_consolidation_interval_seconds >= 60);
        assert!(schedule.import_packet_quarantine_resolution_interval_seconds >= 30);
        assert!(
            schedule
                ._legacy_client_limit_trend_analysis_interval_seconds
                .is_none()
        );
        assert!(
            schedule
                ._legacy_client_limit_trend_analysis_max_runtime_seconds
                .is_none()
        );
    }

    #[test]
    fn maintenance_schedule_accepts_legacy_provider_trend_keys_without_scheduling_them()
    -> Result<()> {
        let repo_root = discover_repo_root(None).expect("repo root");
        let config_path = repo_root.join("config/maintenance.toml");
        let current_config = fs::read_to_string(&config_path)?;
        let legacy_config = format!(
            "{current_config}\nclient_limit_trend_analysis_interval_seconds = 900\nclient_limit_trend_analysis_max_runtime_seconds = 600\n"
        );

        let schedule: MaintenanceSchedule = toml::from_str(&legacy_config)?;
        assert_eq!(
            schedule._legacy_client_limit_trend_analysis_interval_seconds,
            Some(900)
        );
        assert_eq!(
            schedule._legacy_client_limit_trend_analysis_max_runtime_seconds,
            Some(600)
        );
        Ok(())
    }

    #[test]
    fn code_index_inventory_state_migrates_older_state_without_losing_reconciliation_time() {
        let state: CodeIndexInventoryState = serde_json::from_str(
            r#"{"artifact_version":"automatic-code-index-inventory-v1","last_full_reconciliation_epoch_ms":12345}"#,
        )
        .expect("legacy inventory state parses");
        assert_eq!(state.last_full_reconciliation_epoch_ms, Some(12345));
        assert_eq!(state.last_processed_project_code, None);
        assert!(state.skipped_project_roots.is_empty());
        assert!(state.project_root_history.is_empty());
        assert_eq!(state.last_completed_root_scan_epoch_ms, None);
        assert_eq!(state.last_registered_project_root_count, 0);
    }

    #[test]
    fn code_index_inventory_state_migrates_v2_skipped_roots_into_the_new_schema() {
        let state: CodeIndexInventoryState = serde_json::from_str(
            r#"{
                "artifact_version":"automatic-code-index-inventory-v2",
                "last_full_reconciliation_epoch_ms":12345,
                "last_processed_project_code":"amai",
                "skipped_project_roots":["old-project:unavailable"]
            }"#,
        )
        .expect("v2 inventory state parses");
        assert_eq!(state.last_full_reconciliation_epoch_ms, Some(12345));
        assert_eq!(state.last_processed_project_code.as_deref(), Some("amai"));
        assert_eq!(
            state.skipped_project_roots,
            vec!["old-project:unavailable".to_string()]
        );
        assert!(state.project_root_history.is_empty());
        assert_eq!(state.last_registered_project_root_count, 0);
    }

    #[test]
    fn code_index_queue_manifest_is_invalidated_when_path_policy_changes() -> Result<()> {
        let root = std::env::temp_dir().join(format!("amai-policy-manifest-{}", Uuid::new_v4()));
        fs::create_dir_all(&root)?;
        let canonical_root = root.canonicalize()?.display().to_string();
        let current_policy = indexer::code_index_path_policy_sha256(&root)?;
        let manifest = CodeIndexQueueManifest {
            artifact_version: CODE_INDEX_QUEUE_MANIFEST_VERSION.to_string(),
            snapshot_id: Uuid::new_v4().to_string(),
            base_reconciliation_epoch_ms: Some(123),
            snapshot: indexer::CodeIndexSnapshot {
                root: canonical_root.clone(),
                project_code: "amai".to_string(),
                namespace_code: "default".to_string(),
                path_policy_sha256: current_policy.clone(),
                changed_paths: Vec::new(),
                source_revisions: BTreeMap::new(),
            },
        };
        assert!(code_index_queue_manifest_is_reusable(
            &manifest,
            Some(123),
            &canonical_root,
            "amai",
            "default",
        ));
        let mut stale_policy_manifest = manifest.clone();
        stale_policy_manifest.snapshot.path_policy_sha256 = "0".repeat(64);
        assert!(
            !code_index_queue_manifest_is_reusable(
                &stale_policy_manifest,
                Some(123),
                &canonical_root,
                "amai",
                "default",
            ),
            "a completed snapshot must not be reused after the path policy changes"
        );
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "requires disposable AMAI_TEST_POSTGRES_DSN on loopback port 55433"]
    async fn code_index_queue_resumes_cursor_and_refreshes_after_reconciliation_generation()
    -> Result<()> {
        let test_dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        validate_disposable_maintenance_test_dsn(&test_dsn)?;
        let mut cfg = AppConfig::from_env()?;
        cfg.postgres_dsn = test_dsn.clone();
        cfg.app_postgres_dsn = test_dsn;
        cfg.pg_db = "amai_test".to_string();
        let _test_writer_dsn = ScopedMaintenanceEnv::remove("AMI_INDEXER_POSTGRES_DSN");
        let _test_writer_user = ScopedMaintenanceEnv::remove("AMI_INDEXER_DB_USER");
        let _test_writer_password = ScopedMaintenanceEnv::remove("AMI_INDEXER_DB_PASSWORD");
        let _test_writer_strict =
            ScopedMaintenanceEnv::set("AMI_REQUIRE_INDEXER_POSTGRES_DSN", "0");
        let mut db = postgres::connect_admin(&cfg).await?;
        postgres::bootstrap_schema(&db, &cfg).await?;

        let suffix = Uuid::new_v4();
        let fixture_root = std::env::temp_dir().join(format!("amai-code-index-queue-{suffix}"));
        let project_root = fixture_root.join("project");
        let state_root = fixture_root.join("maintenance-root");
        fs::create_dir_all(project_root.join("src"))?;
        fs::write(
            project_root.join("src/lib.rs"),
            "pub fn queued() -> usize { 7 }",
        )?;
        let project_code = format!("queue-test-{suffix}");
        let project = postgres::upsert_project(
            &db,
            &project_code,
            &project_code,
            &project_root.display().to_string(),
            None,
            "default",
            "project_shared",
            &cfg.default_retrieval_mode,
        )
        .await?;
        let namespace = postgres::ensure_namespace(
            &db,
            project.project_id,
            "default",
            Some("default"),
            &cfg.default_retrieval_mode,
        )
        .await?;
        let args = IndexProjectArgs {
            code: project.code.clone(),
            path: project_root.clone(),
            namespace: namespace.code.clone(),
            limit_files: None,
            paths_file: None,
            skip_embeddings: true,
            preserve_namespace_documents: true,
            incremental: true,
        };

        let (manifest, mut cursor) =
            load_or_create_code_index_queue(&cfg, &mut db, &state_root, &args, None).await?;
        assert_eq!(manifest.snapshot.changed_paths.len(), 1);
        assert_eq!(cursor.next_changed_path_index, 0);
        // Exercise the same native thread + current-thread Tokio runtime used by
        // start_code_index_worker_thread(). The batch future has a large generated
        // state machine, so the production stack size must be explicit and tested.
        let worker_cfg = cfg.clone();
        let worker_args = IndexProjectArgs {
            code: args.code.clone(),
            path: args.path.clone(),
            namespace: args.namespace.clone(),
            limit_files: args.limit_files,
            paths_file: args.paths_file.clone(),
            skip_embeddings: args.skip_embeddings,
            preserve_namespace_documents: args.preserve_namespace_documents,
            incremental: args.incremental,
        };
        let worker_snapshot = manifest.snapshot.clone();
        let worker_cursor = cursor.next_changed_path_index;
        let worker = std::thread::Builder::new()
            .name("amai-code-index-worker-test".to_string())
            .stack_size(CODE_INDEX_WORKER_STACK_SIZE_BYTES)
            .spawn(move || -> Result<_> {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()?;
                runtime.block_on(async move {
                    let mut worker_db = postgres::connect_admin(&worker_cfg).await?;
                    indexer::index_project_snapshot_batch(
                        &worker_cfg,
                        &mut worker_db,
                        &worker_args,
                        1,
                        &worker_snapshot,
                        worker_cursor,
                    )
                    .await
                })
            })?;
        let (stats, pending, consumed, isolated_large_file) = worker
            .join()
            .map_err(|_| anyhow!("dedicated code-index test worker panicked"))??;
        assert_eq!(stats.files_indexed, 1);
        assert_eq!(pending, 0);
        assert_eq!(consumed, 1);
        assert!(!isolated_large_file);
        cursor.next_changed_path_index += consumed;
        cursor.complete = true;
        let (_, cursor_path) = code_index_queue_paths(&state_root, &project.code, &namespace.code);
        atomic_json_write(&cursor_path, &cursor)?;

        // A new process reloads the same immutable snapshot and its committed cursor.
        let (resumed_manifest, resumed_cursor) =
            load_or_create_code_index_queue(&cfg, &mut db, &state_root, &args, None).await?;
        assert_eq!(resumed_manifest.snapshot_id, manifest.snapshot_id);
        assert_eq!(resumed_cursor.next_changed_path_index, 1);
        assert!(resumed_cursor.complete);

        // A completed cursor must be invalidated when project policy changes,
        // even if the reconciliation base timestamp remains the same.
        fs::write(project_root.join(".amai-indexerignore"), "/src/lib.rs\n")?;
        let (policy_manifest, policy_cursor) =
            load_or_create_code_index_queue(&cfg, &mut db, &state_root, &args, None).await?;
        assert_ne!(policy_manifest.snapshot_id, manifest.snapshot_id);
        assert!(policy_manifest.snapshot.source_revisions.is_empty());
        assert!(policy_manifest.snapshot.changed_paths.is_empty());
        assert_eq!(policy_cursor.next_changed_path_index, 0);
        assert!(!policy_cursor.complete);

        // The next scheduled full reconciliation gets a new snapshot generation.
        let (next_manifest, next_cursor) =
            load_or_create_code_index_queue(&cfg, &mut db, &state_root, &args, Some(123456))
                .await?;
        assert_ne!(next_manifest.snapshot_id, policy_manifest.snapshot_id);
        assert!(next_manifest.snapshot.changed_paths.is_empty());
        assert_eq!(next_cursor.next_changed_path_index, 0);
        assert!(!next_cursor.complete);

        fs::remove_dir_all(&fixture_root)?;
        Ok(())
    }

    #[test]
    fn persisted_code_index_snapshot_rejects_escape_paths_and_non_inventory_changes() {
        let snapshot = indexer::CodeIndexSnapshot {
            root: "/repo".to_string(),
            project_code: "chimera".to_string(),
            namespace_code: "default".to_string(),
            path_policy_sha256: indexer::code_index_path_policy_sha256(Path::new("/repo"))
                .expect("default source policy digest"),
            changed_paths: vec!["src/lib.rs".to_string()],
            source_revisions: BTreeMap::from([
                (
                    "README.md".to_string(),
                    indexer::CodeIndexSourceRevision {
                        size_bytes: 12,
                        sha256: "a".repeat(64),
                    },
                ),
                (
                    "src/lib.rs".to_string(),
                    indexer::CodeIndexSourceRevision {
                        size_bytes: 34,
                        sha256: "b".repeat(64),
                    },
                ),
            ]),
        };
        assert!(snapshot_paths_are_safe(&snapshot, Path::new("/repo")));

        let mut pre_policy_snapshot = snapshot.clone();
        pre_policy_snapshot.path_policy_sha256.clear();
        assert!(
            !snapshot_paths_are_safe(&pre_policy_snapshot, Path::new("/repo")),
            "legacy manifests without a path-policy digest must be rebuilt"
        );

        let mut legacy_manifest = serde_json::to_value(&snapshot).expect("serialize snapshot");
        legacy_manifest["relative_paths"] = serde_json::json!(["README.md", "src/lib.rs"]);
        let restored_legacy: indexer::CodeIndexSnapshot =
            serde_json::from_value(legacy_manifest).expect("ignore legacy duplicate path vector");
        assert_eq!(restored_legacy.source_revisions.len(), 2);

        let mut escaped = snapshot.clone();
        escaped.changed_paths = vec!["../outside.rs".to_string()];
        assert!(!snapshot_paths_are_safe(&escaped, Path::new("/repo")));

        let mut missing = snapshot.clone();
        missing.changed_paths = vec!["ghost.rs".to_string()];
        assert!(!snapshot_paths_are_safe(&missing, Path::new("/repo")));

        let mut invalid_revision = snapshot.clone();
        invalid_revision
            .source_revisions
            .get_mut("README.md")
            .expect("inventory revision exists")
            .sha256 = "not-a-sha256".to_string();
        assert!(!snapshot_paths_are_safe(
            &invalid_revision,
            Path::new("/repo")
        ));

        let mut unsafe_inventory = snapshot;
        unsafe_inventory.source_revisions.insert(
            "../outside.rs".to_string(),
            indexer::CodeIndexSourceRevision {
                size_bytes: 1,
                sha256: "c".repeat(64),
            },
        );
        assert!(!snapshot_paths_are_safe(
            &unsafe_inventory,
            Path::new("/repo")
        ));

        let mut noncanonical_inventory = unsafe_inventory.clone();
        noncanonical_inventory
            .source_revisions
            .remove("../outside.rs");
        noncanonical_inventory.source_revisions.insert(
            "src//lib.rs".to_string(),
            indexer::CodeIndexSourceRevision {
                size_bytes: 34,
                sha256: "d".repeat(64),
            },
        );
        assert!(!snapshot_paths_are_safe(
            &noncanonical_inventory,
            Path::new("/repo")
        ));

        let mut wrong_root = noncanonical_inventory;
        wrong_root.source_revisions.remove("src//lib.rs");
        wrong_root.root = "/another-repo".to_string();
        assert!(!snapshot_paths_are_safe(&wrong_root, Path::new("/repo")));
    }

    #[test]
    fn code_index_queue_state_paths_are_stable_and_namespace_specific() {
        let root = Path::new("/repo");
        let first = code_index_queue_paths(root, "chimera", "default");
        let repeat = code_index_queue_paths(root, "chimera", "default");
        let other_namespace = code_index_queue_paths(root, "chimera", "continuity");
        assert_eq!(first, repeat);
        assert_ne!(first, other_namespace);
        assert!(
            first
                .0
                .file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with(".manifest.json")
        );
        assert!(
            first
                .1
                .file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with(".cursor.json")
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlink_project_root_requires_an_explicit_matching_canonical_target() {
        let root = std::env::temp_dir().join(format!("amai-symlink-root-test-{}", Uuid::new_v4()));
        let target = root.join("target");
        let alias = root.join("alias");
        fs::create_dir_all(&target).expect("create target");
        std::os::unix::fs::symlink(&target, &alias).expect("create symlink");
        let canonical = target.canonicalize().expect("canonical target");
        let mut allowlist = BTreeMap::new();
        allowlist.insert("art".to_string(), canonical.clone());

        assert!(is_approved_symlink_root(
            "art", &alias, &canonical, &allowlist
        ));
        assert!(!is_approved_symlink_root(
            "other", &alias, &canonical, &allowlist
        ));
        allowlist.insert("art".to_string(), root.join("different-target"));
        assert!(!is_approved_symlink_root(
            "art", &alias, &canonical, &allowlist
        ));
        fs::remove_dir_all(root).expect("cleanup fixture");
    }

    #[test]
    fn full_reconciliation_rotates_project_order_after_last_processed_project() {
        let codes = vec!["amai".to_string(), "graphify".to_string(), "rt".to_string()];
        assert_eq!(project_rotation_start_index(&codes, Some("amai")), 1);
        assert_eq!(project_rotation_start_index(&codes, Some("graphify")), 2);
        assert_eq!(project_rotation_start_index(&codes, Some("rt")), 0);
        assert_eq!(project_rotation_start_index(&codes, Some("missing")), 0);
        assert_eq!(project_rotation_start_index(&[], Some("amai")), 0);
    }

    #[test]
    fn code_index_catchup_uses_short_retry_only_while_inventory_or_dirty_work_is_pending() {
        let root = std::env::temp_dir().join(format!("amai-index-catchup-test-{}", Uuid::new_v4()));
        let dirty_roots: DirtyRoots = Arc::new(Mutex::new(BTreeSet::new()));
        let normal = Duration::from_secs(60);
        let full = Duration::from_secs(21_600);

        assert_eq!(
            code_index_next_delay(&root, &dirty_roots, normal, full),
            Duration::from_secs(5)
        );
        let mut state = CodeIndexInventoryState::default();
        state.last_full_reconciliation_epoch_ms = Some(now_epoch_ms());
        atomic_json_write(&code_index_inventory_state_path(&root), &state)
            .expect("write completed inventory state");
        assert_eq!(
            code_index_next_delay(&root, &dirty_roots, normal, full),
            normal
        );
        dirty_roots
            .lock()
            .expect("dirty roots lock")
            .insert(root.join("changed-project"));
        assert_eq!(
            code_index_next_delay(&root, &dirty_roots, normal, full),
            Duration::from_secs(5)
        );
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn dirty_completed_code_index_queue_is_rebuilt_while_a_blocked_root_keeps_reconciliation_due() {
        assert!(!full_reconciliation_can_be_marked_complete(
            true, 1, 0, false, 0,
        ));
        assert!(should_rebuild_completed_code_index_queue(true, true, true));
        assert!(!should_rebuild_completed_code_index_queue(
            true, false, true
        ));
        assert!(!should_rebuild_completed_code_index_queue(
            true, true, false
        ));
        assert!(!should_rebuild_completed_code_index_queue(
            false, true, true
        ));

        let pending = BTreeSet::from([PathBuf::from("/pending")]);
        let selected = BTreeSet::from([
            PathBuf::from("/processed"),
            PathBuf::from("/not-yet-processed"),
        ]);
        let processed = BTreeSet::from([PathBuf::from("/processed")]);
        assert!(
            dirty_roots_to_requeue_after_pass(true, pending.clone(), &selected, &processed)
                .is_empty(),
            "full reconciliation must rely on durable cursors and revisit every valid root"
        );
        assert_eq!(
            dirty_roots_to_requeue_after_pass(false, pending, &selected, &processed),
            BTreeSet::from([
                PathBuf::from("/pending"),
                PathBuf::from("/not-yet-processed"),
            ])
        );
    }

    #[test]
    fn full_reconciliation_completion_allows_known_unavailable_roots_but_not_blocked_roots() {
        // Missing/inaccessible roots are tracked as registered-but-unavailable review items.
        assert!(full_reconciliation_can_be_marked_complete(
            true, 0, 0, false, 0,
        ));
        assert!(!full_reconciliation_can_be_marked_complete(
            true, 1, 0, false, 0,
        ));
        assert!(!full_reconciliation_can_be_marked_complete(
            false, 0, 0, false, 0,
        ));
        assert!(!full_reconciliation_can_be_marked_complete(
            true, 0, 1, false, 0,
        ));
        assert!(!full_reconciliation_can_be_marked_complete(
            true, 0, 0, true, 0,
        ));
        assert!(!full_reconciliation_can_be_marked_complete(
            true, 0, 0, false, 1,
        ));
    }

    #[test]
    fn project_root_io_errors_are_classified_without_hiding_the_cause() {
        assert_eq!(
            project_root_status_for_io_error(&std::io::Error::from(std::io::ErrorKind::NotFound)),
            CodeIndexProjectRootStatus::Missing
        );
        assert_eq!(
            project_root_status_for_io_error(&std::io::Error::from(
                std::io::ErrorKind::PermissionDenied
            )),
            CodeIndexProjectRootStatus::Inaccessible
        );
        assert!(CodeIndexProjectRootStatus::Missing.is_currently_unavailable());
        assert!(CodeIndexProjectRootStatus::Inaccessible.is_currently_unavailable());
        assert!(!CodeIndexProjectRootStatus::Missing.blocks_full_reconciliation());
        assert!(CodeIndexProjectRootStatus::NotDirectory.blocks_full_reconciliation());
        assert!(CodeIndexProjectRootStatus::UnapprovedSymlinkTarget.blocks_full_reconciliation());
        assert!(CodeIndexProjectRootStatus::Relocated.blocks_full_reconciliation());
    }

    #[test]
    fn project_root_history_tracks_repeated_absence_recovery_and_registry_retirement() {
        let root = "/workspace/vanished-project".to_string();
        let active = BTreeMap::from([("vanished".to_string(), root.clone())]);
        let missing = CodeIndexProjectRootObservation {
            project_code: "vanished".to_string(),
            registered_root: root.clone(),
            status: CodeIndexProjectRootStatus::Missing,
            error_kind: Some("NotFound".to_string()),
            error: Some("No such file or directory".to_string()),
        };
        let mut history = Vec::new();

        reconcile_project_root_history(&mut history, &[missing.clone()], &active, 100);
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].status, CodeIndexProjectRootStatus::Missing);
        assert_eq!(history[0].first_observed_epoch_ms, 100);
        assert_eq!(history[0].observation_count, 1);
        assert_eq!(history[0].resolved_epoch_ms, None);

        let inaccessible = CodeIndexProjectRootObservation {
            status: CodeIndexProjectRootStatus::Inaccessible,
            error_kind: Some("PermissionDenied".to_string()),
            error: Some("permission denied".to_string()),
            ..missing.clone()
        };
        reconcile_project_root_history(&mut history, &[inaccessible.clone()], &active, 200);
        assert_eq!(history[0].status, CodeIndexProjectRootStatus::Inaccessible);
        assert_eq!(history[0].first_observed_epoch_ms, 100);
        assert_eq!(history[0].last_observed_epoch_ms, 200);
        assert_eq!(history[0].observation_count, 2);

        reconcile_project_root_history(&mut history, &[inaccessible.clone()], &active, 250);
        assert_eq!(history[0].last_observed_epoch_ms, 200);
        assert_eq!(history[0].observation_count, 2);

        reconcile_project_root_history(&mut history, &[inaccessible], &active, 60_200);
        assert_eq!(history[0].last_observed_epoch_ms, 60_200);
        assert_eq!(history[0].observation_count, 3);

        reconcile_project_root_history(&mut history, &[], &active, 60_300);
        assert_eq!(history[0].status, CodeIndexProjectRootStatus::Restored);
        assert_eq!(history[0].resolved_epoch_ms, Some(60_300));

        // If registration disappears from the active automatic-index scope, record that fact;
        // do not delete the record or mutate project metadata from the inventory observer.
        let other = CodeIndexProjectRootObservation {
            project_code: "retired".to_string(),
            registered_root: "/workspace/retired".to_string(),
            status: CodeIndexProjectRootStatus::Missing,
            error_kind: Some("NotFound".to_string()),
            error: Some("No such file or directory".to_string()),
        };
        let previously_active =
            BTreeMap::from([("retired".to_string(), "/workspace/retired".to_string())]);
        reconcile_project_root_history(&mut history, &[other], &previously_active, 400);
        reconcile_project_root_history(&mut history, &[], &BTreeMap::new(), 500);
        let retired = history
            .iter()
            .find(|record| record.project_code == "retired")
            .expect("retired root remains visible in history");
        assert_eq!(
            retired.status,
            CodeIndexProjectRootStatus::NoLongerInActiveRegistry
        );
        assert_eq!(retired.resolved_epoch_ms, Some(500));
    }

    #[test]
    fn code_index_inventory_report_distinguishes_unavailable_roots_from_incomplete_scans() {
        let record = CodeIndexProjectRootRecord {
            project_code: "archived_project".to_string(),
            registered_root: "/workspace/archived_project".to_string(),
            status: CodeIndexProjectRootStatus::Missing,
            first_observed_epoch_ms: 100,
            last_observed_epoch_ms: 100,
            observation_count: 1,
            resolved_epoch_ms: None,
            last_error_kind: Some("NotFound".to_string()),
            last_error: Some("No such file or directory".to_string()),
        };
        let mut state = CodeIndexInventoryState {
            skipped_project_roots: vec!["archived_project:missing".to_string()],
            project_root_history: vec![record],
            ..CodeIndexInventoryState::default()
        };
        let pending = code_index_inventory_report(&state);
        assert_eq!(
            pending["last_full_reconciliation_status"],
            "not_yet_completed"
        );
        assert!(pending["last_completed_registered_project_root_count"].is_null());
        assert_eq!(
            pending["current_registered_root_skips"][0],
            "archived_project:missing"
        );
        assert_eq!(
            pending["currently_unavailable_project_roots"][0]["status"],
            "missing"
        );
        assert_eq!(
            pending["unavailable_roots_are_review_items_not_index_failures"],
            true
        );

        state.last_full_reconciliation_epoch_ms = Some(200);
        state.last_completed_root_scan_epoch_ms = Some(200);
        state.last_registered_project_root_count = 9;
        state.last_available_project_root_count = 8;
        state.last_unavailable_project_root_count = 1;
        state.last_blocked_project_root_count = 0;
        let completed = code_index_inventory_report(&state);
        assert_eq!(
            completed["last_full_reconciliation_status"],
            "completed_for_all_available_roots"
        );
        assert_eq!(completed["last_completed_registered_project_root_count"], 9);
        assert_eq!(completed["last_completed_available_project_root_count"], 8);
        assert_eq!(
            completed["last_completed_unavailable_project_root_count"],
            1
        );
        assert_eq!(
            completed["currently_unavailable_project_roots"][0]["status"],
            "missing"
        );
    }

    #[test]
    fn code_index_schedule_is_bounded_and_loads_separately_from_maintenance() {
        let root = discover_repo_root(None).expect("repo root");
        let schedule = load_code_index_schedule(&root).expect("code-index schedule");
        assert!((1..=200).contains(&schedule.batch_files));
        assert!(
            schedule.batch_files <= 10,
            "interactive workstation batches must remain small"
        );
        assert!((300..=604_800).contains(&schedule.full_reconcile_interval_seconds));
        assert!((5..=300).contains(&schedule.watch_poll_seconds));
        assert!(
            schedule
                .allowed_symlink_roots
                .values()
                .all(|path| path.is_absolute())
        );
    }

    #[test]
    fn source_observer_detects_indexable_changes_and_ignores_excluded_trees() {
        let root =
            std::env::temp_dir().join(format!("amai-source-observer-test-{}", Uuid::new_v4()));
        fs::create_dir_all(root.join("src")).expect("create source directory");
        fs::write(root.join("src/main.rs"), "pub fn initial() {}\n").expect("write source");
        let initial = source_tree_fingerprint(&root).expect("initial fingerprint");

        fs::create_dir_all(root.join(".opencode/cache")).expect("create excluded directory");
        fs::write(
            root.join(".opencode/cache/generated.rs"),
            "pub fn generated() {}\n",
        )
        .expect("write excluded file");
        let excluded_change =
            source_tree_fingerprint(&root).expect("fingerprint after excluded change");
        assert_eq!(initial, excluded_change);

        fs::write(
            root.join("src/main.rs"),
            "pub fn changed_source_content() {}\n",
        )
        .expect("modify source");
        let changed = source_tree_fingerprint(&root).expect("changed fingerprint");
        assert_ne!(initial, changed);
        fs::remove_dir_all(root).expect("cleanup fixture");
    }

    #[cfg(unix)]
    #[test]
    fn source_observer_detects_same_size_rewrite_with_restored_mtime() {
        let root = std::env::temp_dir().join(format!(
            "amai-source-ctime-observer-test-{}",
            Uuid::new_v4()
        ));
        fs::create_dir_all(root.join("src")).expect("create source directory");
        let source = root.join("src/main.rs");
        fs::write(&source, "pub fn initial() {}\n").expect("write initial source");
        let initial_metadata = fs::metadata(&source).expect("initial metadata");
        let initial_modified = initial_metadata.modified().expect("initial mtime");
        let initial = source_tree_fingerprint(&root).expect("initial fingerprint");

        // Ensure ctime differs even on filesystems with one-second timestamp precision.
        thread::sleep(Duration::from_millis(1_100));
        fs::write(&source, "pub fn revised() {}\n").expect("rewrite source with same byte length");
        let rewritten = fs::OpenOptions::new()
            .write(true)
            .open(&source)
            .expect("open rewritten source");
        rewritten
            .set_modified(initial_modified)
            .expect("restore original mtime");
        let restored_metadata = fs::metadata(&source).expect("restored metadata");
        assert_eq!(initial_metadata.len(), restored_metadata.len());
        assert_eq!(
            initial_metadata.modified().expect("initial mtime"),
            restored_metadata.modified().expect("restored mtime")
        );
        assert_ne!(
            (initial_metadata.ctime(), initial_metadata.ctime_nsec()),
            (restored_metadata.ctime(), restored_metadata.ctime_nsec()),
            "a same-size write followed by mtime restoration must still change ctime"
        );

        let changed = source_tree_fingerprint(&root).expect("fingerprint after mtime restoration");
        assert_ne!(
            initial, changed,
            "observer fingerprint must detect same-size content rewrites when mtime is restored"
        );
        fs::remove_dir_all(root).expect("cleanup fixture");
    }

    #[test]
    fn source_change_retry_state_is_not_misreported_as_success_or_infrastructure_failure() {
        let root =
            std::env::temp_dir().join(format!("amai-maintenance-source-retry-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create retry state root");
        let interval = Duration::from_secs(60);
        start_job_state(&root, "automatic_code_index_refresh", interval);
        let path = maintenance_state_root(&root)
            .join("jobs")
            .join("automatic_code_index_refresh.json");
        let mut seeded: MaintenanceJobState =
            serde_json::from_slice(&fs::read(&path).expect("started job state"))
                .expect("started job json");
        let previous_success = Some(123_u128);
        seeded.last_success_epoch_ms = previous_success;
        seeded.consecutive_failures = 2;
        atomic_json_write(&path, &seeded).expect("seed prior success and failure history");

        finish_job_state_source_change_retry(&root, interval);
        let retrying: MaintenanceJobState =
            serde_json::from_slice(&fs::read(&path).expect("retrying job state"))
                .expect("retrying job json");
        assert_eq!(retrying.status, "retrying_source_change");
        assert_eq!(retrying.consecutive_failures, 2);
        assert_eq!(retrying.last_success_epoch_ms, previous_success);
        assert!(
            retrying
                .last_error
                .as_deref()
                .unwrap_or_default()
                .contains("fast retry")
        );

        fs::remove_dir_all(root).expect("cleanup retry state root");
    }

    #[test]
    fn postgres_infrastructure_probe_uses_cluster_wide_client_and_lock_views() {
        let query = POSTGRES_INFRASTRUCTURE_PROBE_QUERY.to_ascii_lowercase();
        assert!(query.contains("from pg_stat_activity where backend_type = 'client backend'"));
        assert!(query.contains("from pg_locks where not granted"));
        assert!(!query.contains("wait_event_type"));
        assert!(!query.contains("datname = current_database"));
    }

    #[test]
    fn prometheus_metric_parser_sums_labeled_samples_and_rejects_missing_or_invalid_values() {
        let body = "# HELP collection_update_queue_length queued updates\n# TYPE collection_update_queue_length gauge\ncollection_update_queue_length{id=\"code_chunks_v1\"} 2\ncollection_update_queue_length{id=\"memory_cards_v1\"} 3\nother_metric 99\n";
        assert_eq!(
            parse_prometheus_metric_sum(body, "collection_update_queue_length"),
            Some(5.0)
        );
        assert_eq!(parse_prometheus_metric_sum(body, "missing_metric"), None);
        let invalid = "collection_update_queue_length{id=\"bad\"} NaN\n";
        assert_eq!(
            parse_prometheus_metric_sum(invalid, "collection_update_queue_length"),
            None
        );
    }

    #[test]
    fn maintenance_job_state_records_failure_and_recovery() {
        let root =
            std::env::temp_dir().join(format!("amai-maintenance-state-test-{}", Uuid::new_v4()));
        let interval = Duration::from_secs(60);
        start_job_state(&root, "test_job", interval);
        let failure: Result<()> = Err(anyhow!("synthetic scheduled-job failure"));
        finish_job_state(&root, "test_job", interval, &failure);

        let path = maintenance_state_root(&root)
            .join("jobs")
            .join("test_job.json");
        let failed: MaintenanceJobState =
            serde_json::from_slice(&fs::read(&path).expect("failed job state")).expect("json");
        assert_eq!(failed.status, "degraded");
        assert_eq!(failed.consecutive_failures, 1);
        assert!(
            failed
                .last_error
                .as_deref()
                .unwrap_or_default()
                .contains("synthetic")
        );

        finish_job_state(&root, "test_job", interval, &Ok(()));
        let recovered: MaintenanceJobState =
            serde_json::from_slice(&fs::read(&path).expect("recovered job state")).expect("json");
        assert_eq!(recovered.status, "ok");
        assert_eq!(recovered.consecutive_failures, 0);
        assert!(recovered.last_success_epoch_ms.is_some());
        fs::remove_dir_all(root).expect("cleanup maintenance state fixture");
    }
}

use crate::cli::IndexProjectArgs;
use crate::config::{AppConfig, discover_repo_root};
use crate::{artifact_cleanup, indexer, observe, postgres};
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, hash_map::DefaultHasher};
use std::fs::{self, OpenOptions};
use std::future::Future;
use std::hash::{Hash, Hasher};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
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

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct MaintenanceSchedule {
    code_index_interval_seconds: u64,
    auto_memory_extract_interval_seconds: u64,
    memory_consolidation_interval_seconds: u64,
    client_limit_trend_analysis_interval_seconds: u64,
    import_packet_quarantine_resolution_interval_seconds: u64,
    snapshot_retention_interval_seconds: u64,
    startup_max_runtime_seconds: u64,
    code_index_max_runtime_seconds: u64,
    auto_memory_extract_max_runtime_seconds: u64,
    memory_consolidation_max_runtime_seconds: u64,
    client_limit_trend_analysis_max_runtime_seconds: u64,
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

const CODE_INDEX_INVENTORY_STATE_VERSION: &str = "automatic-code-index-inventory-v2";
// Bump this version whenever collect_files path-filter policy changes.
const CODE_INDEX_QUEUE_MANIFEST_VERSION: &str = "automatic-code-index-queue-manifest-v2";
const CODE_INDEX_QUEUE_CURSOR_VERSION: &str = "automatic-code-index-queue-cursor-v1";
const FILESYSTEM_OBSERVER_STATE_VERSION: &str = "amai-filesystem-observer-v1";
type WatchedRoots = Arc<Mutex<BTreeSet<PathBuf>>>;
type DirtyRoots = Arc<Mutex<BTreeSet<PathBuf>>>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
struct CodeIndexInventoryState {
    artifact_version: String,
    last_full_reconciliation_epoch_ms: Option<u128>,
    last_processed_project_code: Option<String>,
    skipped_project_roots: Vec<String>,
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

fn source_tree_fingerprint(root: &Path) -> Result<u64> {
    let mut files = indexer::collect_files(root, None, None)?;
    files.sort();
    let mut hasher = DefaultHasher::new();
    for path in files {
        path.strip_prefix(root).unwrap_or(&path).hash(&mut hasher);
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(error).with_context(|| {
                    format!("failed to inspect watched source file {}", path.display())
                });
            }
        };
        metadata.len().hash(&mut hasher);
        let modified_epoch_ns = metadata
            .modified()
            .ok()
            .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        modified_epoch_ns.hash(&mut hasher);
    }
    Ok(hasher.finish())
}

/// A lightweight, persistent observer. It fingerprints only indexable paths and file metadata;
/// expensive hashing, parsing, embeddings, and database writes happen in the bounded worker job.
fn start_filesystem_change_observer(
    repo_root: PathBuf,
    watched_roots: WatchedRoots,
    dirty_roots: DirtyRoots,
    interval: Duration,
    mark_initial_roots_dirty: bool,
) -> Result<()> {
    thread::Builder::new()
        .name("amai-source-change-observer".to_string())
        .spawn(move || {
            let mut fingerprints = BTreeMap::<PathBuf, u64>::new();
            let mut initialized = false;
            loop {
                let roots = watched_roots
                    .lock()
                    .map(|roots| roots.clone())
                    .unwrap_or_default();
                let mut next_fingerprints = BTreeMap::new();
                for root in roots {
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
                thread::sleep(interval);
            }
        })
        .context("failed to start Amai filesystem change observer")?;
    Ok(())
}

fn now_epoch_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis())
        .unwrap_or_default()
}

fn load_schedule(repo_root: &Path) -> Result<MaintenanceSchedule> {
    let path = repo_root.join(AUTOMATIC_MAINTENANCE_CONFIG_RELATIVE_PATH);
    let content = fs::read_to_string(&path).with_context(|| {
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
            "client_limit_trend_analysis_interval_seconds",
            schedule.client_limit_trend_analysis_interval_seconds,
            60,
            86_400,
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
            "client_limit_trend_analysis_max_runtime_seconds",
            schedule.client_limit_trend_analysis_max_runtime_seconds,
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
    let content = fs::read_to_string(&path).with_context(|| {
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
    fs::create_dir_all(parent).with_context(|| {
        format!(
            "failed to create maintenance state directory {}",
            parent.display()
        )
    })?;
    let temp_path = path.with_extension(format!(
        "json.tmp-{}-{}",
        std::process::id(),
        Uuid::new_v4()
    ));
    let write_result = (|| -> Result<()> {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
            .with_context(|| {
                format!(
                    "failed to create temporary maintenance state {}",
                    temp_path.display()
                )
            })?;
        let mut writer = BufWriter::with_capacity(64 * 1024, file);
        serde_json::to_writer_pretty(&mut writer, value).with_context(|| {
            format!(
                "failed to serialize temporary maintenance state {}",
                temp_path.display()
            )
        })?;
        writer.flush().with_context(|| {
            format!(
                "failed to flush temporary maintenance state {}",
                temp_path.display()
            )
        })?;
        writer.get_ref().sync_all().with_context(|| {
            format!(
                "failed to sync temporary maintenance state {}",
                temp_path.display()
            )
        })?;
        drop(writer);
        fs::rename(&temp_path, path).with_context(|| {
            format!(
                "failed to atomically replace maintenance state {} with {}",
                path.display(),
                temp_path.display()
            )
        })?;
        fs::File::open(parent)
            .and_then(|directory| directory.sync_all())
            .with_context(|| {
                format!(
                    "failed to sync maintenance state directory {}",
                    parent.display()
                )
            })?;
        Ok(())
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    write_result
}

fn read_bounded_state_file(path: &Path, max_bytes: u64) -> Result<Option<Vec<u8>>> {
    let path_metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error).with_context(|| {
                format!("failed to inspect maintenance state {}", path.display())
            });
        }
    };
    if !path_metadata.file_type().is_file() {
        eprintln!(
            "Amai maintenance state path is not a regular file and will be rebuilt or defaulted: {}",
            path.display()
        );
        return Ok(None);
    }
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("failed to open maintenance state {}", path.display()));
        }
    };
    let initial_size = file.metadata()?.len();
    if initial_size > max_bytes {
        eprintln!(
            "Amai maintenance state file exceeds its read budget and will be rebuilt or defaulted: path={} size_bytes={} max_bytes={max_bytes}",
            path.display(),
            initial_size
        );
        return Ok(None);
    }
    let mut bytes = Vec::with_capacity(initial_size as usize);
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .with_context(|| {
            format!(
                "failed to read bounded maintenance state {}",
                path.display()
            )
        })?;
    if bytes.len() as u64 > max_bytes {
        eprintln!(
            "Amai maintenance state file grew beyond its read budget and will be rebuilt or defaulted: path={} max_bytes={max_bytes}",
            path.display()
        );
        return Ok(None);
    }
    Ok(Some(bytes))
}

fn snapshot_paths_are_safe(snapshot: &indexer::CodeIndexSnapshot) -> bool {
    for (raw_path, revision) in &snapshot.source_revisions {
        let path = Path::new(raw_path);
        if path.is_absolute()
            || path
                .components()
                .any(|component| matches!(component, std::path::Component::ParentDir))
            || revision.sha256.len() != 64
            || !revision.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return false;
        }
    }
    snapshot.changed_paths.iter().all(|raw_path| {
        let path = Path::new(raw_path);
        !path.is_absolute()
            && !path
                .components()
                .any(|component| matches!(component, std::path::Component::ParentDir))
            && snapshot.source_revisions.contains_key(raw_path)
    })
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
        candidate.artifact_version == CODE_INDEX_QUEUE_MANIFEST_VERSION
            && candidate.base_reconciliation_epoch_ms == base_reconciliation_epoch_ms
            && candidate.snapshot.root == canonical_root
            && candidate.snapshot.project_code == args.code
            && candidate.snapshot.namespace_code == args.namespace
            && snapshot_paths_are_safe(&candidate.snapshot)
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
            "client_limit_trend_analysis",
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

fn spawn_periodic_job<F, Fut>(
    repo_root: PathBuf,
    job_name: &'static str,
    every: Duration,
    max_runtime: Duration,
    run: F,
) where
    F: Fn() -> Fut + 'static,
    Fut: Future<Output = Result<()>> + 'static,
{
    tokio::task::spawn_local(async move {
        start_job_state(&repo_root, job_name, every);
        let result = match tokio::time::timeout(max_runtime, run()).await {
            Ok(result) => result,
            Err(_) => Err(anyhow!(
                "maintenance job {job_name} exceeded maximum runtime of {} seconds",
                max_runtime.as_secs()
            )),
        };
        finish_job_state(&repo_root, job_name, every, &result);
        match result {
            Ok(()) => eprintln!("Amai maintenance job {job_name} completed"),
            Err(error) => eprintln!("Amai maintenance job {job_name} failed: {error:#}"),
        }

        let mut interval = tokio::time::interval_at(Instant::now() + every, every);
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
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
            match result {
                Ok(()) => eprintln!("Amai maintenance job {job_name} completed"),
                Err(error) => eprintln!("Amai maintenance job {job_name} failed: {error:#}"),
            }
        }
    });
}

fn spawn_worker_heartbeat(repo_root: PathBuf) {
    tokio::task::spawn_local(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            write_worker_state(&repo_root, "running");
        }
    });
}

fn full_reconciliation_can_be_marked_complete(
    full_reconcile_due: bool,
    roots_skipped: usize,
    pending_files_total: usize,
    budget_exhausted: bool,
    scopes_failed: usize,
) -> bool {
    full_reconcile_due
        && roots_skipped == 0
        && pending_files_total == 0
        && !budget_exhausted
        && scopes_failed == 0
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
    interval: Duration,
    max_runtime: Duration,
    batch_files: usize,
    full_reconcile_interval: Duration,
    allowed_symlink_roots: BTreeMap<String, PathBuf>,
) -> Result<(Arc<AtomicBool>, thread::JoinHandle<()>)> {
    let shutdown = Arc::new(AtomicBool::new(false));
    let thread_shutdown = shutdown.clone();
    let thread_handle = std::thread::Builder::new()
        .name("amai-code-index-worker".to_string())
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
            let worker_allowed_symlink_roots = allowed_symlink_roots.clone();
            eprintln!(
                "Amai code index uses an isolated worker thread so CPU-heavy ONNX inference cannot stall memory-maintenance timers"
            );
            local.block_on(&runtime, async move {
                // Keep the ONNX model alive across bounded catch-up passes. Reinitializing it
                // every five seconds causes repeated model-load work and native allocator churn.
                let mut embedder_slot = indexer::CodeEmbedderSlot::default();
                loop {
                    if thread_shutdown.load(Ordering::SeqCst) {
                        break;
                    }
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
                    finish_job_state(
                        &worker_repo_root,
                        "automatic_code_index_refresh",
                        interval,
                        &result,
                    );
                    let next_delay = if result.is_ok() {
                        code_index_next_delay(
                            &worker_repo_root,
                            &worker_dirty_roots,
                            interval,
                            full_reconcile_interval,
                        )
                    } else {
                        interval
                    };
                    match result {
                        Ok(()) => eprintln!("Amai maintenance job automatic_code_index_refresh completed; next pass in {}s", next_delay.as_secs()),
                        Err(error) => eprintln!("Amai maintenance job automatic_code_index_refresh failed: {error:#}; retry in {}s", next_delay.as_secs()),
                    }
                    if thread_shutdown.load(Ordering::SeqCst) {
                        break;
                    }
                    tokio::select! {
                        _ = tokio::time::sleep(next_delay) => {},
                        _ = async {
                            while !thread_shutdown.load(Ordering::SeqCst) {
                                tokio::time::sleep(Duration::from_millis(100)).await;
                            }
                        } => {},
                    }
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
) -> Result<()> {
    let mut db = postgres::connect_admin(cfg).await?;
    postgres::bootstrap_schema(&db, cfg).await?;
    match indexer::replay_pending_qdrant_orphan_cleanup(
        cfg,
        &mut db,
        repo_root,
        indexer::QDRANT_ORPHAN_CLEANUP_BATCH_LIMIT,
    )
    .await
    {
        Ok(replayed) if replayed > 0 => {
            eprintln!("Amai Qdrant orphan cleanup replay completed markers={replayed}")
        }
        Ok(_) => {}
        Err(error) => tracing::warn!(
            error = %format!("{error:#}"),
            "Amai Qdrant orphan cleanup replay could not run; durable markers remain for a later maintenance pass"
        ),
    }
    let projects = postgres::list_active_projects_for_automatic_indexing(&db).await?;
    let mut valid_projects = Vec::new();
    let mut valid_roots = BTreeSet::new();
    let mut roots_skipped = 0usize;
    let mut skipped_project_roots = Vec::new();
    let mut skipped_root_messages = Vec::new();

    for project in projects {
        let stored_root = PathBuf::from(&project.repo_root);
        let canonical_root = match stored_root.canonicalize() {
            Ok(root) if root.is_dir() => root,
            _ => {
                roots_skipped += 1;
                skipped_project_roots.push(format!("{}:unavailable", project.code));
                skipped_root_messages.push(format!(
                    "Amai automatic code index skipped unavailable project root [{}]: {}",
                    project.code, project.repo_root
                ));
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
            if stored_root.is_symlink() {
                skipped_project_roots.push(format!("{}:unapproved_symlink_target", project.code));
                skipped_root_messages.push(format!(
                    "Amai automatic code index skipped unapproved symlink project root [{}]: stored={} canonical={}; review project-root boundaries before allowlisting",
                    project.code,
                    project.repo_root,
                    canonical_root.display()
                ));
            } else {
                skipped_project_roots.push(format!("{}:relocated", project.code));
                skipped_root_messages.push(format!(
                    "Amai automatic code index skipped relocated project root [{}]: stored={} canonical={}",
                    project.code,
                    project.repo_root,
                    canonical_root.display()
                ));
            }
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
    let full_reconcile_due = inventory_state
        .last_full_reconciliation_epoch_ms
        .map(|last| now_epoch_ms().saturating_sub(last) >= full_reconcile_interval.as_millis())
        .unwrap_or(true);
    if inventory_state.skipped_project_roots != skipped_project_roots {
        if skipped_project_roots.is_empty() && !inventory_state.skipped_project_roots.is_empty() {
            eprintln!(
                "Amai automatic code index: all previously skipped project roots are available again"
            );
        } else {
            for message in &skipped_root_messages {
                eprintln!("{message}");
            }
        }
        inventory_state.skipped_project_roots = skipped_project_roots.clone();
        atomic_json_write(
            &code_index_inventory_state_path(repo_root),
            &inventory_state,
        )?;
    }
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
    let roots_to_process = if full_reconcile_due {
        valid_roots.clone()
    } else {
        let dirty = std::mem::take(
            &mut *dirty_roots
                .lock()
                .map_err(|_| anyhow!("filesystem observer dirty-root lock was poisoned"))?,
        );
        dirty
            .intersection(&valid_roots)
            .cloned()
            .collect::<BTreeSet<_>>()
    };
    if roots_to_process.is_empty() {
        if full_reconcile_due && roots_skipped == 0 {
            inventory_state.last_full_reconciliation_epoch_ms = Some(now_epoch_ms());
            atomic_json_write(
                &code_index_inventory_state_path(repo_root),
                &inventory_state,
            )?;
            eprintln!("Amai full code-index reconciliation completed: no active project roots");
        } else if full_reconcile_due && roots_skipped > 0 {
            bail!(
                "automatic code-index reconciliation found no usable roots and skipped {roots_skipped} registered projects"
            );
        }
        return Ok(());
    }

    let mut scopes_failed = 0usize;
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
                        Ok((_, cursor)) if cursor.complete => continue,
                        Ok((manifest, mut cursor)) => {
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
                                        .is_some() =>
                                {
                                    let (manifest_path, cursor_path) = code_index_queue_paths(
                                        repo_root,
                                        &project.code,
                                        &namespace.code,
                                    );
                                    for stale_path in [&manifest_path, &cursor_path] {
                                        match fs::remove_file(stale_path) {
                                            Ok(()) => {}
                                            Err(remove_error)
                                                if remove_error.kind()
                                                    == std::io::ErrorKind::NotFound => {}
                                            Err(remove_error) => {
                                                return Err(remove_error).with_context(|| {
                                                    format!(
                                                        "failed to invalidate stale code-index generation {}",
                                                        stale_path.display()
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    eprintln!(
                                        "Amai code-index source revision changed during publication preparation; invalidated the stale snapshot and will rebuild it on the next pass: {error:#}"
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
                    scopes_failed += 1;
                    root_has_pending_work = true;
                    remaining_budget = 0;
                    budget_exhausted = true;
                    eprintln!(
                        "Amai automatic code index failed [{}/{}]; existing canonical index is retained where possible: {error:#}",
                        project.code, namespace.code
                    );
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

    if !full_reconcile_due {
        let mut dirty = dirty_roots
            .lock()
            .map_err(|_| anyhow!("filesystem observer dirty-root lock was poisoned"))?;
        dirty.extend(pending_roots);
        dirty.extend(roots_to_process.difference(&processed_roots).cloned());
    }
    if roots_skipped > 0
        || files_indexed > 0
        || scopes_failed > 0
        || pending_files_total > 0
        || budget_exhausted
    {
        eprintln!(
            "Amai automatic code index pass: full_reconcile_due={} scopes_scanned={} changed_files={} pending_changed_files={} roots_skipped={} scopes_failed={} budget_exhausted={}",
            full_reconcile_due,
            scopes_scanned,
            files_indexed,
            pending_files_total,
            roots_skipped,
            scopes_failed,
            budget_exhausted
        );
    }
    inventory_state.last_processed_project_code = last_processed_project_code.clone();
    inventory_state.skipped_project_roots = skipped_project_roots.clone();
    let full_reconciliation_complete = full_reconciliation_can_be_marked_complete(
        full_reconcile_due,
        roots_skipped,
        pending_files_total,
        budget_exhausted,
        scopes_failed,
    );
    if full_reconciliation_complete {
        inventory_state.last_full_reconciliation_epoch_ms = Some(now_epoch_ms());
    }
    // Persist the cursor after every pass, including observer-triggered incremental refreshes.
    // This makes rotation survive restarts and prevents a hot root from monopolizing the budget.
    atomic_json_write(
        &code_index_inventory_state_path(repo_root),
        &inventory_state,
    )?;
    if scopes_failed > 0 {
        bail!(
            "automatic code indexing failed for {scopes_failed} project/namespace scopes; retry is scheduled"
        );
    }

    if full_reconciliation_complete {
        eprintln!(
            "Amai full code-index inventory reconciliation completed for available roots; next safety reconciliation in {} seconds; skipped_project_roots={:?}",
            full_reconcile_interval.as_secs(),
            inventory_state.skipped_project_roots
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
    Ok(())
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
    start_filesystem_change_observer(
        repo_root.clone(),
        watched_roots.clone(),
        dirty_roots.clone(),
        Duration::from_secs(code_index_schedule.watch_poll_seconds),
        !initial_full_reconcile_due,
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

    let (code_index_shutdown, code_index_thread) = start_code_index_worker_thread(
        cfg.clone(),
        repo_root.clone(),
        watched_roots.clone(),
        dirty_roots.clone(),
        Duration::from_secs(schedule.code_index_interval_seconds),
        Duration::from_secs(schedule.code_index_max_runtime_seconds),
        code_index_schedule.batch_files,
        Duration::from_secs(code_index_schedule.full_reconcile_interval_seconds),
        code_index_schedule.allowed_symlink_roots.clone(),
    )?;

    let extract_cfg = cfg.clone();
    spawn_periodic_job(
        repo_root.clone(),
        "automatic_memory_extract",
        Duration::from_secs(schedule.auto_memory_extract_interval_seconds),
        Duration::from_secs(schedule.auto_memory_extract_max_runtime_seconds),
        move || {
            let cfg = extract_cfg.clone();
            async move { observe::persist_periodic_auto_memory_extract(&cfg).await }
        },
    );

    let consolidation_cfg = cfg.clone();
    spawn_periodic_job(
        repo_root.clone(),
        "memory_consolidation_and_freshness",
        Duration::from_secs(schedule.memory_consolidation_interval_seconds),
        Duration::from_secs(schedule.memory_consolidation_max_runtime_seconds),
        move || {
            let cfg = consolidation_cfg.clone();
            async move { observe::persist_periodic_memory_consolidation(&cfg).await }
        },
    );

    let trend_cfg = cfg.clone();
    spawn_periodic_job(
        repo_root.clone(),
        "client_limit_trend_analysis",
        Duration::from_secs(schedule.client_limit_trend_analysis_interval_seconds),
        Duration::from_secs(schedule.client_limit_trend_analysis_max_runtime_seconds),
        move || {
            let cfg = trend_cfg.clone();
            async move { observe::persist_periodic_client_limit_trend_analysis(&cfg).await }
        },
    );

    let quarantine_cfg = cfg.clone();
    spawn_periodic_job(
        repo_root.clone(),
        "import_packet_quarantine_resolution",
        Duration::from_secs(schedule.import_packet_quarantine_resolution_interval_seconds),
        Duration::from_secs(schedule.import_packet_quarantine_resolution_max_runtime_seconds),
        move || {
            let cfg = quarantine_cfg.clone();
            async move { observe::persist_periodic_import_packet_quarantine_resolution(&cfg).await }
        },
    );

    let retention_cfg = cfg.clone();
    spawn_periodic_job(
        repo_root.clone(),
        "observability_retention",
        Duration::from_secs(schedule.snapshot_retention_interval_seconds),
        Duration::from_secs(schedule.snapshot_retention_max_runtime_seconds),
        move || {
            let cfg = retention_cfg.clone();
            async move { observe::run_periodic_snapshot_retention_cleanup(&cfg).await }
        },
    );

    let artifact_interval = artifact_cleanup::sweep_interval()?;
    spawn_periodic_job(
        repo_root.clone(),
        "artifact_cleanup",
        artifact_interval,
        Duration::from_secs(schedule.artifact_cleanup_max_runtime_seconds),
        move || async move { observe::run_periodic_artifact_cleanup().await },
    );

    spawn_worker_heartbeat(repo_root.clone());

    tokio::signal::ctrl_c()
        .await
        .context("failed to wait for maintenance worker shutdown signal")?;
    // Ask the isolated indexer to finish its current bounded batch, then join it before the
    // process exits. This avoids killing ONNX/Qdrant/Postgres work at an arbitrary cross-store point.
    code_index_shutdown.store(true, Ordering::SeqCst);
    tokio::task::spawn_blocking(move || code_index_thread.join())
        .await
        .context("failed to wait for dedicated code-index worker shutdown")?
        .map_err(|_| anyhow!("dedicated Amai code-index worker panicked during shutdown"))?;
    write_worker_state(&repo_root, "stopped");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_json_state_write_streams_and_syncs_replacements() -> Result<()> {
        let root = std::env::temp_dir().join(format!("amai-atomic-state-{}", Uuid::new_v4()));
        fs::create_dir_all(&root)?;
        let path = root.join("cursor.json");
        let first = serde_json::json!({"cursor": 7, "complete": false});
        atomic_json_write(&path, &first)?;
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
    }

    #[tokio::test]
    async fn code_index_queue_resumes_cursor_and_refreshes_after_reconciliation_generation()
    -> Result<()> {
        let cfg = AppConfig::from_env()?;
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
        let (stats, pending, consumed, isolated_large_file) =
            indexer::index_project_snapshot_batch(
                &cfg,
                &mut db,
                &args,
                1,
                &manifest.snapshot,
                cursor.next_changed_path_index,
            )
            .await?;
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

        // The next scheduled full reconciliation gets a new snapshot generation.
        let (next_manifest, next_cursor) =
            load_or_create_code_index_queue(&cfg, &mut db, &state_root, &args, Some(123456))
                .await?;
        assert_ne!(next_manifest.snapshot_id, manifest.snapshot_id);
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
        assert!(snapshot_paths_are_safe(&snapshot));

        let mut legacy_manifest = serde_json::to_value(&snapshot).expect("serialize snapshot");
        legacy_manifest["relative_paths"] = serde_json::json!(["README.md", "src/lib.rs"]);
        let restored_legacy: indexer::CodeIndexSnapshot =
            serde_json::from_value(legacy_manifest).expect("ignore legacy duplicate path vector");
        assert_eq!(restored_legacy.source_revisions.len(), 2);

        let mut escaped = snapshot.clone();
        escaped.changed_paths = vec!["../outside.rs".to_string()];
        assert!(!snapshot_paths_are_safe(&escaped));

        let mut missing = snapshot.clone();
        missing.changed_paths = vec!["ghost.rs".to_string()];
        assert!(!snapshot_paths_are_safe(&missing));

        let mut invalid_revision = snapshot.clone();
        invalid_revision
            .source_revisions
            .get_mut("README.md")
            .expect("inventory revision exists")
            .sha256 = "not-a-sha256".to_string();
        assert!(!snapshot_paths_are_safe(&invalid_revision));

        let mut unsafe_inventory = snapshot;
        unsafe_inventory.source_revisions.insert(
            "../outside.rs".to_string(),
            indexer::CodeIndexSourceRevision {
                size_bytes: 1,
                sha256: "c".repeat(64),
            },
        );
        assert!(!snapshot_paths_are_safe(&unsafe_inventory));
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
    fn full_reconciliation_completion_requires_zero_skipped_roots_and_no_pending_work() {
        assert!(!full_reconciliation_can_be_marked_complete(
            true, 1, 0, false, 0,
        ));
        assert!(full_reconciliation_can_be_marked_complete(
            true, 0, 0, false, 0,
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

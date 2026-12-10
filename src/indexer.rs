use crate::atomic_file;
use crate::config::{AppConfig, MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT};
use crate::edge_cache;
use crate::language::detect;
#[cfg(test)]
use crate::postgres::ReplaceDocumentIndexErrorPhase;
use crate::postgres::{
    self, ChunkRecord, DocumentRecord, NamespaceRecord, ProjectRecord, SymbolRecord,
};
use crate::qdrant::{self, VectorPoint};
use crate::syntax;
#[cfg(test)]
use anyhow::Error;
use anyhow::{Context, Result, anyhow, bail};
use fastembed::TextEmbedding;
use ignore::WalkBuilder;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::io::AsyncReadExt;
use tokio::sync::Notify;
use tokio_postgres::Client;
use uuid::Uuid;

const MAX_TREE_SITTER_ANALYSIS_BYTES: usize = 512 * 1024;
// Files above the tree-sitter analysis budget get a dedicated pass. Keeping this aligned
// with the parser budget prevents a near-megabyte fallback file from being hidden inside a
// five-file catch-up batch and monopolizing the worker for a minute.
const LARGE_FILE_BATCH_THRESHOLD_BYTES: u64 = 512 * 1024;
const MAX_FALLBACK_CHUNK_BYTES: usize = 64 * 1024;
// Analysis currently materializes one decoded source document in memory. Keep that
// working set bounded well below the PostgreSQL signed-offset ceiling until parsing
// and chunk generation can consume a streaming source abstraction end-to-end.
const MAX_INDEXED_SOURCE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_CODE_INDEX_SNAPSHOT_FILES: usize = 100_000;
const MAX_CODE_INDEX_SNAPSHOT_METADATA_BYTES: usize = 64 * 1024 * 1024;
const CODE_INDEX_SOURCE_READ_BUFFER_BYTES: u64 = 64 * 1024;
// Structural estimate for source text, chunk strings, symbols and publication metadata.
// Exact embedding vector payload bytes are reserved separately after chunk analysis. Capacity
// comes from live Resource Governor headroom, never a host-specific default.
const CODE_INDEX_MEMORY_MULTIPLIER: u64 = 4;
const MAX_CODE_INDEX_EMBEDDING_VECTOR_BYTES: usize = 64 * 1024 * 1024;
static CODE_INDEX_MEMORY_BUDGET: OnceLock<Arc<DynamicMemoryBudget>> = OnceLock::new();
#[cfg(test)]
static INDEXER_CLEANUP_QUEUE_ENV_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
#[cfg(test)]
static INDEXER_SOURCE_DRIFT_AFTER_QDRANT_STAGING_ARMED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
const MAX_QDRANT_ORPHAN_CLEANUP_MARKER_BYTES: u64 = 64 * 1024;
const CODE_INDEX_SNAPSHOT_HASH_BATCH_SIZE: usize = 128;
const MANUAL_INCREMENTAL_INDEX_BATCH_FILES: usize = 5;
pub(crate) const QDRANT_ORPHAN_CLEANUP_ARTIFACT_VERSION: &str = "qdrant_orphan_cleanup_marker_v2";
const QDRANT_ORPHAN_CLEANUP_LEGACY_VERSION: &str = "qdrant_orphan_cleanup_marker_v1";
pub(crate) const QDRANT_ORPHAN_CLEANUP_BATCH_LIMIT: usize = 16;
const QDRANT_ORPHAN_CLEANUP_CURSOR_FILE: &str = ".replay-cursor-v1";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct QdrantOrphanCleanupMarker {
    pub artifact_version: String,
    pub created_at_epoch_ms: u128,
    pub project_id: Uuid,
    pub project_code: String,
    pub namespace_id: Uuid,
    pub namespace_code: String,
    pub document_id: Uuid,
    pub collection_alias: String,
    #[serde(default)]
    pub physical_collection: Option<String>,
    pub relative_path: String,
}

fn validate_qdrant_orphan_cleanup_marker_shape(marker: &QdrantOrphanCleanupMarker) -> Result<()> {
    if !matches!(
        marker.artifact_version.as_str(),
        QDRANT_ORPHAN_CLEANUP_ARTIFACT_VERSION | QDRANT_ORPHAN_CLEANUP_LEGACY_VERSION
    ) {
        bail!("Qdrant cleanup marker has an unsupported artifact version");
    }
    if marker.project_id.is_nil() || marker.namespace_id.is_nil() || marker.document_id.is_nil() {
        bail!("Qdrant cleanup marker contains a nil project, namespace or document ID");
    }
    if marker.project_code.trim().is_empty()
        || marker.namespace_code.trim().is_empty()
        || marker.collection_alias.trim().is_empty()
    {
        bail!("Qdrant cleanup marker contains an empty project, namespace or collection code");
    }
    if !is_canonical_relative_source_path(&marker.relative_path) {
        bail!(
            "Qdrant cleanup marker contains a noncanonical relative source path: {:?}",
            marker.relative_path
        );
    }
    match marker.artifact_version.as_str() {
        QDRANT_ORPHAN_CLEANUP_ARTIFACT_VERSION
            if marker
                .physical_collection
                .as_deref()
                .is_none_or(|collection| collection.trim().is_empty()) =>
        {
            bail!("Qdrant cleanup marker v2 has no pinned physical collection");
        }
        QDRANT_ORPHAN_CLEANUP_LEGACY_VERSION if marker.physical_collection.is_some() => {
            bail!(
                "legacy Qdrant cleanup marker unexpectedly contains a v2 physical collection pin"
            );
        }
        _ => {}
    }
    Ok(())
}

pub(crate) fn qdrant_orphan_cleanup_queue_dir(repo_root: &Path) -> PathBuf {
    std::env::var_os("AMAI_QDRANT_ORPHAN_CLEANUP_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            repo_root
                .join("state")
                .join("maintenance")
                .join("qdrant-orphan-cleanup")
        })
}

fn absolute_qdrant_orphan_cleanup_queue_dir(repo_root: &Path) -> Result<PathBuf> {
    let requested = qdrant_orphan_cleanup_queue_dir(repo_root);
    if requested.is_absolute() {
        Ok(requested)
    } else {
        Ok(std::env::current_dir()
            .context("failed to resolve relative Qdrant cleanup queue directory")?
            .join(requested))
    }
}

fn open_existing_qdrant_orphan_cleanup_queue_dir(
    repo_root: &Path,
) -> Result<Option<(PathBuf, fs::File)>> {
    let queue_dir = absolute_qdrant_orphan_cleanup_queue_dir(repo_root)?;
    match open_directory_path_no_follow(&queue_dir) {
        Ok(directory) => Ok(Some((queue_dir, directory))),
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound) =>
        {
            Ok(None)
        }
        Err(error) => Err(error).with_context(|| {
            format!(
                "failed to open Qdrant cleanup queue without symlinks: {}",
                queue_dir.display()
            )
        }),
    }
}

fn qdrant_orphan_cleanup_marker_path(
    queue_dir: &Path,
    marker: &QdrantOrphanCleanupMarker,
) -> PathBuf {
    // A v2 marker is pinned to a physical collection as well as an alias. The
    // queue key must retain that physical identity: if the same document/alias
    // is later staged against a different collection, atomically replacing the
    // old filename would silently discard the earlier cleanup obligation.
    // Legacy v1 markers have no physical pin and deliberately keep their
    // historical alias-only key so existing queue entries remain compatible.
    let identity = match marker.physical_collection.as_deref() {
        Some(physical_collection) => {
            format!("{}\0{}", marker.collection_alias, physical_collection)
        }
        None => marker.collection_alias.clone(),
    };
    let identity_hash = format!("{:x}", Sha256::digest(identity.as_bytes()));
    queue_dir.join(format!(
        "{}__{}__{}__{}.json",
        marker.project_id,
        marker.namespace_id,
        marker.document_id,
        &identity_hash[..16]
    ))
}

fn persist_qdrant_orphan_cleanup_marker(
    repo_root: &Path,
    project_id: Uuid,
    project_code: &str,
    namespace_id: Uuid,
    namespace_code: &str,
    document_id: Uuid,
    collection_alias: &str,
    physical_collection: &str,
    relative_path: &str,
) -> Result<PathBuf> {
    let requested_queue_dir = absolute_qdrant_orphan_cleanup_queue_dir(repo_root)?;
    let queue_dir_handle = create_directory_path_no_follow(&requested_queue_dir, 0o700)?;
    let queue_dir = requested_queue_dir;
    let created_at_epoch_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock is before unix epoch while persisting Qdrant cleanup marker")?
        .as_millis();
    let marker = QdrantOrphanCleanupMarker {
        artifact_version: QDRANT_ORPHAN_CLEANUP_ARTIFACT_VERSION.to_string(),
        created_at_epoch_ms,
        project_id,
        project_code: project_code.to_string(),
        namespace_id,
        namespace_code: namespace_code.to_string(),
        document_id,
        collection_alias: collection_alias.to_string(),
        physical_collection: Some(physical_collection.to_string()),
        relative_path: relative_path.to_string(),
    };
    validate_qdrant_orphan_cleanup_marker_shape(&marker)
        .context("refusing to persist an invalid Qdrant orphan cleanup marker")?;
    let marker_path = qdrant_orphan_cleanup_marker_path(&queue_dir, &marker);
    let marker_name = marker_path
        .file_name()
        .ok_or_else(|| anyhow!("Qdrant cleanup marker path has no file name"))?;
    let temp_name = OsString::from(format!(
        ".{}.tmp-{}",
        marker_name.to_string_lossy(),
        Uuid::new_v4()
    ));
    let temp_path = queue_dir.join(&temp_name);
    let payload = serde_json::to_vec_pretty(&marker)
        .context("failed to serialize Qdrant orphan cleanup marker")?;
    let opened = rustix::fs::openat2(
        queue_dir_handle.as_fd(),
        Path::new(&temp_name),
        rustix::fs::OFlags::WRONLY
            | rustix::fs::OFlags::CREATE
            | rustix::fs::OFlags::EXCL
            | rustix::fs::OFlags::CLOEXEC
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::NONBLOCK,
        rustix::fs::Mode::from_raw_mode(0o600),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    )
    .map_err(|error| std::io::Error::from_raw_os_error(error.raw_os_error()))
    .with_context(|| {
        format!(
            "failed to create temporary Qdrant cleanup marker {} without symlinks",
            temp_path.display()
        )
    })?;
    let mut file = fs::File::from(opened);
    let write_result = file
        .write_all(&payload)
        .with_context(|| format!("failed to write cleanup marker {}", temp_path.display()))
        .and_then(|()| {
            file.sync_all()
                .with_context(|| format!("failed to sync cleanup marker {}", temp_path.display()))
        });
    drop(file);
    if let Err(error) = write_result {
        let _ = rustix::fs::unlinkat(
            queue_dir_handle.as_fd(),
            Path::new(&temp_name),
            rustix::fs::AtFlags::empty(),
        );
        return Err(error);
    }
    if let Err(error) = rustix::fs::renameat(
        queue_dir_handle.as_fd(),
        Path::new(&temp_name),
        queue_dir_handle.as_fd(),
        Path::new(marker_name),
    ) {
        let _ = rustix::fs::unlinkat(
            queue_dir_handle.as_fd(),
            Path::new(&temp_name),
            rustix::fs::AtFlags::empty(),
        );
        return Err(anyhow!(std::io::Error::from_raw_os_error(
            error.raw_os_error()
        )))
        .with_context(|| {
            format!(
                "failed to atomically publish Qdrant cleanup marker {}",
                marker_path.display()
            )
        });
    }
    queue_dir_handle.sync_all().with_context(|| {
        format!(
            "failed to sync Qdrant cleanup queue {}",
            queue_dir.display()
        )
    })?;
    Ok(marker_path)
}

pub(crate) fn remove_regular_file_no_follow(path: &Path) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| anyhow!("regular file has no parent: {}", path.display()))?;
    let file_name = path
        .file_name()
        .ok_or_else(|| anyhow!("regular file has no file name: {}", path.display()))?;
    let parent_dir = match open_directory_path_no_follow(parent) {
        Ok(directory) => directory,
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound) =>
        {
            return Ok(());
        }
        Err(error) => {
            return Err(error).with_context(|| {
                format!(
                    "failed to open regular-file parent without symlinks: {}",
                    parent.display()
                )
            });
        }
    };
    let opened = match rustix::fs::openat2(
        parent_dir.as_fd(),
        Path::new(file_name),
        rustix::fs::OFlags::PATH | rustix::fs::OFlags::CLOEXEC | rustix::fs::OFlags::NOFOLLOW,
        rustix::fs::Mode::empty(),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    ) {
        Ok(opened) => opened,
        Err(error) if error == rustix::io::Errno::NOENT => return Ok(()),
        Err(error) => {
            return Err(anyhow!(std::io::Error::from_raw_os_error(
                error.raw_os_error()
            )))
            .with_context(|| {
                format!(
                    "failed to inspect regular file without symlinks: {}",
                    path.display()
                )
            });
        }
    };
    let marker_file = fs::File::from(opened);
    if !marker_file.metadata()?.file_type().is_file() {
        bail!("refusing to remove non-regular file {}", path.display());
    }
    rustix::fs::unlinkat(
        parent_dir.as_fd(),
        Path::new(file_name),
        rustix::fs::AtFlags::empty(),
    )
    .map_err(|error| std::io::Error::from_raw_os_error(error.raw_os_error()))
    .with_context(|| format!("failed to remove regular file {}", path.display()))?;
    parent_dir.sync_all().with_context(|| {
        format!(
            "failed to sync regular-file parent directory {}",
            parent.display()
        )
    })?;
    Ok(())
}

async fn verify_qdrant_orphan_cleanup_marker_scope<C>(
    db: &C,
    marker: &QdrantOrphanCleanupMarker,
) -> Result<()>
where
    C: tokio_postgres::GenericClient + Sync,
{
    let identity = postgres::qdrant_orphan_cleanup_scope_identity(
        db,
        marker.project_id,
        marker.namespace_id,
        marker.document_id,
    )
    .await?
    .ok_or_else(|| {
        anyhow!(
            "Qdrant cleanup marker references a missing project/namespace scope: project_id={} namespace_id={}",
            marker.project_id,
            marker.namespace_id
        )
    })?;
    if identity.project_code != marker.project_code
        || identity.namespace_code != marker.namespace_code
    {
        bail!(
            "Qdrant cleanup marker code identity does not match PostgreSQL: marker={}/{} database={}/{}",
            marker.project_code,
            marker.namespace_code,
            identity.project_code,
            identity.namespace_code
        );
    }
    match (
        identity.document_project_id,
        identity.document_namespace_id,
        identity.document_relative_path.as_deref(),
    ) {
        (None, None, None) => Ok(()),
        (Some(project_id), Some(namespace_id), Some(relative_path))
            if project_id == marker.project_id
                && namespace_id == marker.namespace_id
                && relative_path == marker.relative_path =>
        {
            Ok(())
        }
        (Some(project_id), Some(namespace_id), Some(relative_path)) => {
            bail!(
                "Qdrant cleanup marker document identity no longer matches PostgreSQL: marker_project={} marker_namespace={} marker_path={} database_project={} database_namespace={} database_path={}",
                marker.project_id,
                marker.namespace_id,
                marker.relative_path,
                project_id,
                namespace_id,
                relative_path
            );
        }
        _ => bail!(
            "PostgreSQL returned an incomplete document identity for Qdrant cleanup marker document {}",
            marker.document_id
        ),
    }
}

fn insert_sorted_bounded_marker_name(names: &mut Vec<OsString>, name: OsString, limit: usize) {
    if limit == 0 {
        return;
    }
    let index = match names.binary_search(&name) {
        Ok(_) => return,
        Err(index) => index,
    };
    if index >= limit {
        return;
    }
    names.insert(index, name);
    if names.len() > limit {
        names.pop();
    }
}

fn select_fair_qdrant_cleanup_marker_names<I>(
    names: I,
    cursor: Option<&std::ffi::OsStr>,
    limit: usize,
) -> Result<(Vec<OsString>, usize)>
where
    I: IntoIterator<Item = Result<OsString>>,
{
    if limit == 0 {
        return Ok((Vec::new(), 0));
    }
    let mut after_cursor = Vec::with_capacity(limit);
    let mut wraparound = Vec::with_capacity(limit);
    let mut total_markers = 0usize;
    for name in names {
        let name = name?;
        if Path::new(&name)
            .extension()
            .is_none_or(|extension| extension != "json")
        {
            continue;
        }
        total_markers = total_markers.saturating_add(1);
        if cursor.is_none_or(|cursor| name.as_os_str() > cursor) {
            insert_sorted_bounded_marker_name(&mut after_cursor, name, limit);
        } else {
            insert_sorted_bounded_marker_name(&mut wraparound, name, limit);
        }
    }
    if after_cursor.len() < limit {
        let remaining = limit - after_cursor.len();
        after_cursor.extend(wraparound.into_iter().take(remaining));
    }
    Ok((after_cursor, total_markers))
}

fn read_qdrant_cleanup_replay_cursor(
    queue_dir_handle: &fs::File,
    queue_dir: &Path,
) -> Result<Option<OsString>> {
    let cursor_name = std::ffi::OsStr::new(QDRANT_ORPHAN_CLEANUP_CURSOR_FILE);
    let Some(bytes) = read_bounded_regular_file_at(
        queue_dir_handle,
        cursor_name,
        &queue_dir.join(cursor_name),
        255,
    )?
    else {
        return Ok(None);
    };
    if bytes.is_empty() || bytes.contains(&0) {
        tracing::warn!(path = %queue_dir.join(cursor_name).display(), "Qdrant cleanup replay cursor is empty or contains a NUL byte; restarting the rotation from the beginning");
        return Ok(None);
    }
    let value = OsString::from_vec(bytes);
    if validate_single_normal_file_name(&value).is_err()
        || Path::new(&value)
            .extension()
            .is_none_or(|extension| extension != "json")
    {
        tracing::warn!(path = %queue_dir.join(cursor_name).display(), "Qdrant cleanup replay cursor is not a valid marker filename; restarting the rotation from the beginning");
        return Ok(None);
    }
    Ok(Some(value))
}

fn persist_qdrant_cleanup_replay_cursor(
    queue_dir_handle: &fs::File,
    queue_dir: &Path,
    marker_name: &std::ffi::OsStr,
) -> Result<()> {
    validate_single_normal_file_name(marker_name)?;
    if Path::new(marker_name)
        .extension()
        .is_none_or(|extension| extension != "json")
    {
        bail!("refusing to persist a non-JSON Qdrant cleanup cursor filename");
    }
    let marker_name = marker_name.as_bytes();
    if marker_name.len() > 255 {
        bail!("Qdrant cleanup cursor filename exceeds the filesystem name limit");
    }
    let temporary_name = OsString::from(format!(
        ".{}.tmp-{}",
        QDRANT_ORPHAN_CLEANUP_CURSOR_FILE,
        Uuid::new_v4()
    ));
    let opened = rustix::fs::openat2(
        queue_dir_handle.as_fd(),
        Path::new(&temporary_name),
        rustix::fs::OFlags::WRONLY
            | rustix::fs::OFlags::CREATE
            | rustix::fs::OFlags::EXCL
            | rustix::fs::OFlags::CLOEXEC
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::NONBLOCK,
        rustix::fs::Mode::from_raw_mode(0o600),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    )
    .map_err(|error| std::io::Error::from_raw_os_error(error.raw_os_error()))
    .with_context(|| "failed to create temporary Qdrant cleanup replay cursor without symlinks")?;
    let mut file = fs::File::from(opened);
    let write_result = file
        .write_all(marker_name)
        .context("failed to write Qdrant cleanup replay cursor")
        .and_then(|()| {
            file.sync_all()
                .context("failed to sync Qdrant cleanup replay cursor")
        });
    drop(file);
    if let Err(error) = write_result {
        let _ = rustix::fs::unlinkat(
            queue_dir_handle.as_fd(),
            Path::new(&temporary_name),
            rustix::fs::AtFlags::empty(),
        );
        return Err(error);
    }
    if let Err(error) = rustix::fs::renameat(
        queue_dir_handle.as_fd(),
        Path::new(&temporary_name),
        queue_dir_handle.as_fd(),
        Path::new(QDRANT_ORPHAN_CLEANUP_CURSOR_FILE),
    ) {
        let _ = rustix::fs::unlinkat(
            queue_dir_handle.as_fd(),
            Path::new(&temporary_name),
            rustix::fs::AtFlags::empty(),
        );
        return Err(anyhow!(std::io::Error::from_raw_os_error(
            error.raw_os_error()
        )))
        .context("failed to atomically publish Qdrant cleanup replay cursor");
    }
    queue_dir_handle.sync_all().with_context(|| {
        format!(
            "failed to sync Qdrant cleanup queue {} after cursor update",
            queue_dir.display()
        )
    })?;
    Ok(())
}

#[derive(Debug, Clone, Default)]
pub(crate) struct QdrantOrphanCleanupReplayStats {
    pub(crate) total_markers: usize,
    pub(crate) selected_markers: usize,
    pub(crate) completed_markers: usize,
    pub(crate) failed_or_deferred_markers: usize,
    pub(crate) pending_markers: usize,
    pub(crate) scan_duration_ms: u64,
    pub(crate) oldest_marker_age_ms: Option<u64>,
    pub(crate) queue_lock_contended: bool,
}

pub(crate) async fn replay_pending_qdrant_orphan_cleanup(
    cfg: &AppConfig,
    db: &mut Client,
    repo_root: &Path,
    max_markers: usize,
) -> Result<usize> {
    Ok(
        replay_pending_qdrant_orphan_cleanup_with_stats(cfg, db, repo_root, max_markers)
            .await?
            .completed_markers,
    )
}

pub(crate) async fn replay_pending_qdrant_orphan_cleanup_with_stats(
    cfg: &AppConfig,
    db: &mut Client,
    repo_root: &Path,
    max_markers: usize,
) -> Result<QdrantOrphanCleanupReplayStats> {
    let max_markers = max_markers.min(QDRANT_ORPHAN_CLEANUP_BATCH_LIMIT);
    if max_markers == 0 {
        return Ok(QdrantOrphanCleanupReplayStats::default());
    }
    let Some((queue_dir, queue_dir_handle)) =
        open_existing_qdrant_orphan_cleanup_queue_dir(repo_root)?
    else {
        return Ok(QdrantOrphanCleanupReplayStats::default());
    };
    let lock_target = queue_dir.join(QDRANT_ORPHAN_CLEANUP_CURSOR_FILE);
    let lock_path = crate::atomic_file::lock_path_for_target(&lock_target)?;
    let Some(_queue_replay_lock) = crate::atomic_file::try_lock_nonblocking(&lock_path)? else {
        tracing::debug!(queue = %queue_dir.display(), "another process owns the Qdrant cleanup replay cursor; skipping this pass");
        return Ok(QdrantOrphanCleanupReplayStats {
            queue_lock_contended: true,
            ..QdrantOrphanCleanupReplayStats::default()
        });
    };
    replay_pending_qdrant_orphan_cleanup_under_lock(
        cfg,
        db,
        queue_dir,
        queue_dir_handle,
        max_markers,
    )
    .await
}

async fn replay_pending_qdrant_orphan_cleanup_under_lock(
    cfg: &AppConfig,
    db: &mut Client,
    queue_dir: PathBuf,
    queue_dir_handle: fs::File,
    max_markers: usize,
) -> Result<QdrantOrphanCleanupReplayStats> {
    // Enumerate through the pinned directory descriptor so a path replacement cannot
    // redirect the queue walk after the no-symlink check.
    let directory_stream_path =
        PathBuf::from(format!("/proc/self/fd/{}", queue_dir_handle.as_raw_fd()));
    let scan_started = Instant::now();
    let entries = fs::read_dir(&directory_stream_path).with_context(|| {
        format!(
            "failed to enumerate pinned Qdrant cleanup queue {}",
            queue_dir.display()
        )
    })?;
    // Bound the number of marker payloads retained in memory and the amount of Qdrant work.
    let cursor = read_qdrant_cleanup_replay_cursor(&queue_dir_handle, &queue_dir)?;
    let mut oldest_marker_modified = None::<SystemTime>;
    let mut marker_metadata_complete = true;
    let marker_entries = entries.map(|entry| {
        let entry = entry.with_context(|| {
            format!(
                "failed to enumerate pinned Qdrant cleanup queue {}",
                queue_dir.display()
            )
        })?;
        let marker_name = entry.file_name();
        if Path::new(&marker_name)
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            match entry.metadata().and_then(|metadata| metadata.modified()) {
                Ok(modified) => {
                    if oldest_marker_modified
                        .as_ref()
                        .is_none_or(|oldest| modified < *oldest)
                    {
                        oldest_marker_modified = Some(modified);
                    }
                }
                Err(_) => marker_metadata_complete = false,
            }
        }
        Ok(marker_name)
    });
    let (marker_names, total_markers) =
        select_fair_qdrant_cleanup_marker_names(marker_entries, cursor.as_deref(), max_markers)?;
    let scan_duration_ms = scan_started.elapsed().as_millis() as u64;
    let oldest_marker_age_ms = if marker_metadata_complete {
        oldest_marker_modified.map(|modified| {
            SystemTime::now()
                .duration_since(modified)
                .unwrap_or_default()
                .as_millis() as u64
        })
    } else {
        None
    };
    if marker_names.is_empty() {
        return Ok(QdrantOrphanCleanupReplayStats {
            total_markers,
            scan_duration_ms,
            oldest_marker_age_ms,
            ..QdrantOrphanCleanupReplayStats::default()
        });
    }
    let selected_markers = marker_names.len();
    let last_selected = marker_names
        .last()
        .expect("non-empty Qdrant cleanup marker batch")
        .clone();
    if cursor.as_deref() != Some(last_selected.as_os_str()) {
        persist_qdrant_cleanup_replay_cursor(
            &queue_dir_handle,
            &queue_dir,
            last_selected.as_os_str(),
        )?;
    }
    tracing::info!(
        total_markers,
        selected_markers,
        scan_duration_ms,
        oldest_marker_age_ms,
        oldest_marker_age_known = oldest_marker_age_ms.is_some(),
        cursor = %last_selected.to_string_lossy(),
        "selected fair Qdrant orphan cleanup replay batch"
    );

    let qdrant_client = qdrant::connect(cfg)?;
    let mut completed = 0usize;
    for marker_name in marker_names {
        let marker_path = queue_dir.join(&marker_name);
        let marker_bytes = match read_bounded_regular_file_at(
            &queue_dir_handle,
            &marker_name,
            &marker_path,
            MAX_QDRANT_ORPHAN_CLEANUP_MARKER_BYTES,
        ) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                tracing::warn!(
                    path = %marker_path.display(),
                    "Qdrant cleanup marker is missing, non-regular, symlinked or over budget; retaining it"
                );
                continue;
            }
            Err(error) => {
                tracing::warn!(
                    path = %marker_path.display(),
                    error = %format!("{error:#}"),
                    "Qdrant cleanup marker could not be read relative to the pinned queue directory; it remains queued"
                );
                continue;
            }
        };
        let marker: QdrantOrphanCleanupMarker = match serde_json::from_slice(&marker_bytes) {
            Ok(marker) => marker,
            Err(error) => {
                tracing::error!(path = %marker_path.display(), error = %error, "Qdrant cleanup marker is malformed; refusing to mutate Qdrant and retaining the marker");
                continue;
            }
        };
        if let Err(error) = validate_qdrant_orphan_cleanup_marker_shape(&marker) {
            tracing::error!(
                path = %marker_path.display(),
                error = %format!("{error:#}"),
                "Qdrant cleanup marker has an invalid identity or source path; refusing to mutate Qdrant"
            );
            continue;
        }
        if marker.collection_alias != cfg.qdrant_alias_code {
            tracing::error!(
                path = %marker_path.display(),
                marker_alias = %marker.collection_alias,
                configured_alias = %cfg.qdrant_alias_code,
                "Qdrant cleanup marker targets a different code alias; refusing to mutate any collection and retaining marker"
            );
            continue;
        }
        let marker_physical_collection = match marker.physical_collection.as_deref() {
            Some(physical) if marker.artifact_version == QDRANT_ORPHAN_CLEANUP_ARTIFACT_VERSION => {
                if physical != cfg.qdrant_collection_code {
                    tracing::error!(
                        path = %marker_path.display(),
                        marker_physical_collection = %physical,
                        configured_physical_collection = %cfg.qdrant_collection_code,
                        "Qdrant cleanup marker physical collection differs from the configured code collection; retaining marker"
                    );
                    continue;
                }
                physical.to_string()
            }
            _ if marker.artifact_version == QDRANT_ORPHAN_CLEANUP_LEGACY_VERSION => {
                match qdrant::resolve_alias_binding(
                    &qdrant_client,
                    &cfg.qdrant_alias_code,
                    &cfg.qdrant_collection_code,
                )
                .await
                {
                    Ok(physical) => physical,
                    Err(error) => {
                        tracing::warn!(path = %marker_path.display(), error = %format!("{error:#}"), "legacy Qdrant cleanup marker cannot resolve its alias; retaining marker");
                        continue;
                    }
                }
            }
            _ => {
                tracing::error!(path = %marker_path.display(), "Qdrant cleanup marker has no pinned physical collection; retaining marker");
                continue;
            }
        };
        if let Err(error) = verify_qdrant_orphan_cleanup_marker_scope(db, &marker).await {
            tracing::warn!(
                path = %marker_path.display(),
                project = %marker.project_code,
                namespace = %marker.namespace_code,
                document_id = %marker.document_id,
                error = %format!("{error:#}"),
                "Qdrant cleanup marker no longer matches the PostgreSQL document identity; retaining it"
            );
            continue;
        }
        let lock_key = document_index_advisory_lock_key(marker.namespace_id, &marker.relative_path);
        let client = qdrant_client.clone();
        let physical_collection_for_lock = marker_physical_collection;
        let marker_for_lock = marker.clone();
        let marker_path_for_lock = marker_path.clone();
        let result = postgres::with_postgres_advisory_lock_mut(
            db,
            lock_key,
            format!(
                "failed to acquire Qdrant cleanup replay lock for {}",
                marker.relative_path
            ),
            format!(
                "failed to release Qdrant cleanup replay lock for {}",
                marker.relative_path
            ),
            move |db| {
                Box::pin(async move {
                    // Lock the authoritative PG tables in a read-only transaction
                    // while checking RLS and fetching live point IDs. This keeps
                    // concurrent ALTER TABLE ... ENABLE ROW LEVEL SECURITY from
                    // changing visibility between the guard and the SELECTs; the
                    // transaction is committed before the Qdrant network mutation.
                    let transaction = db.transaction().await?;
                    transaction
                        .batch_execute(
                            "SET TRANSACTION READ ONLY; LOCK TABLE ami.code_chunks, ami.code_documents, ami.namespaces, ami.projects IN ACCESS SHARE MODE",
                        )
                        .await
                        .context("failed to establish a read-only PostgreSQL cleanup visibility snapshot")?;
                    postgres::ensure_qdrant_cleanup_tables_have_full_visibility(&transaction)
                        .await?;
                    verify_qdrant_orphan_cleanup_marker_scope(&transaction, &marker_for_lock)
                        .await?;
                    let live_point_ids = postgres::list_document_qdrant_point_ids(
                        &transaction,
                        marker_for_lock.project_id,
                        marker_for_lock.namespace_id,
                        marker_for_lock.document_id,
                        &marker_for_lock.collection_alias,
                    )
                    .await?;
                    transaction
                        .commit()
                        .await
                        .context("failed to commit PostgreSQL cleanup visibility snapshot")?;
                    qdrant::prune_document_points_to_ids(
                        &client,
                        &physical_collection_for_lock,
                        marker_for_lock.project_id,
                        &marker_for_lock.project_code,
                        marker_for_lock.namespace_id,
                        &marker_for_lock.namespace_code,
                        marker_for_lock.document_id,
                        &live_point_ids,
                    )
                    .await?;
                    remove_regular_file_no_follow(&marker_path_for_lock)?;
                    Ok(())
                })
            },
        )
        .await;
        match result {
            Ok(()) => {
                completed += 1;
                postgres::observability_profile_log(
                    "maintenance.qdrant_orphan_cleanup_replay",
                    0,
                    &format!(
                        "project={} namespace={} document_id={} ordered_orphan_cleanup=completed marker={}",
                        marker.project_code,
                        marker.namespace_code,
                        marker.document_id,
                        marker_path.display()
                    ),
                );
            }
            Err(error) => tracing::warn!(
                path = %marker_path.display(),
                project = %marker.project_code,
                namespace = %marker.namespace_code,
                document_id = %marker.document_id,
                error = %format!("{error:#}"),
                "Qdrant orphan cleanup replay failed; durable marker remains queued for a later maintenance pass"
            ),
        }
    }
    tracing::info!(
        total_markers,
        selected_markers,
        attempted_markers = selected_markers,
        completed_markers = completed,
        failed_or_deferred_markers = selected_markers.saturating_sub(completed),
        scan_duration_ms,
        oldest_marker_age_ms,
        oldest_marker_age_known = oldest_marker_age_ms.is_some(),
        cursor = %last_selected.to_string_lossy(),
        "Qdrant orphan cleanup replay batch finished"
    );
    Ok(QdrantOrphanCleanupReplayStats {
        total_markers,
        selected_markers,
        completed_markers: completed,
        failed_or_deferred_markers: selected_markers.saturating_sub(completed),
        pending_markers: total_markers.saturating_sub(completed),
        scan_duration_ms,
        oldest_marker_age_ms,
        queue_lock_contended: false,
    })
}

fn should_use_tree_sitter(ast_eligible: bool, source_bytes: usize) -> bool {
    ast_eligible && source_bytes <= MAX_TREE_SITTER_ANALYSIS_BYTES
}

#[derive(Debug, Clone)]
pub struct IndexingStats {
    pub files_indexed: usize,
    pub ast_eligible_files: usize,
    pub files_with_ast: usize,
    pub files_with_lexical_fallback: usize,
    pub files_without_ast_support: usize,
    pub symbols_written: usize,
    pub chunks_written: usize,
    pub vector_points_written: usize,
    pub total_bytes: i64,
    pub elapsed_ms: u128,
    pub files_per_min: f64,
    pub parser_coverage_ratio: f64,
    pub language_breakdown: Value,
}

/// Immutable source inventory for one bounded full-reconciliation generation.
/// Paths are relative to the canonical project root; changed paths are ordered by size then path.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct CodeIndexSnapshot {
    pub root: String,
    pub project_code: String,
    pub namespace_code: String,
    /// Digest of the project path-selection policy used to build this inventory.
    #[serde(default)]
    pub path_policy_sha256: String,
    pub changed_paths: Vec<String>,
    /// Immutable expected identity for every path in this inventory generation.
    pub source_revisions: BTreeMap<String, CodeIndexSourceRevision>,
}

const CODE_INDEX_PATH_POLICY_FILE: &str = ".amai-indexerignore";
const MAX_CODE_INDEX_PATH_POLICY_BYTES: u64 = 64 * 1024;

#[derive(Clone)]
struct CodeIndexPathPolicy {
    matcher: Gitignore,
    sha256: String,
}

impl CodeIndexPathPolicy {
    fn excludes(&self, root: &Path, path: &Path, is_dir: bool) -> Result<bool> {
        let relative = path.strip_prefix(root).map_err(|_| {
            anyhow!(
                "index policy received path {} outside root {}",
                path.display(),
                root.display()
            )
        })?;
        Ok(self
            .matcher
            .matched_path_or_any_parents(relative, is_dir)
            .is_ignore())
    }
}

#[cfg(test)]
pub(crate) fn code_index_path_policy_sha256(root: &Path) -> Result<String> {
    Ok(load_code_index_path_policy(root)?.sha256)
}

fn ensure_code_index_path_policy_revision(root: &Path, expected_sha256: &str) -> Result<()> {
    let observed_sha256 = load_code_index_path_policy(root)?.sha256;
    if observed_sha256 != expected_sha256 {
        return Err(SourcePathPolicyChanged {
            expected_sha256: expected_sha256.to_string(),
            observed_sha256,
        }
        .into());
    }
    Ok(())
}

fn read_policy_file_no_follow(
    root: &Path,
    relative_path: &Path,
    policy_path: &Path,
    optional: bool,
) -> Result<Vec<u8>> {
    if relative_path.is_absolute()
        || relative_path
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        bail!(
            "code-index path policy must be a root-relative canonical path: {}",
            relative_path.display()
        );
    }
    let root_handle = match open_directory_path_no_follow(root) {
        Ok(handle) => handle,
        Err(error)
            if optional
                && error
                    .downcast_ref::<std::io::Error>()
                    .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound) =>
        {
            return Ok(Vec::new());
        }
        Err(error) => {
            return Err(error).with_context(|| {
                format!(
                    "failed to pin root before reading path policy {}",
                    policy_path.display()
                )
            });
        }
    };
    let opened = match rustix::fs::openat2(
        root_handle.as_fd(),
        relative_path,
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::CLOEXEC
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::NONBLOCK,
        rustix::fs::Mode::empty(),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    ) {
        Ok(opened) => opened,
        Err(error)
            if optional && error.raw_os_error() == rustix::io::Errno::NOENT.raw_os_error() =>
        {
            return Ok(Vec::new());
        }
        Err(error) => {
            return Err(std::io::Error::from_raw_os_error(error.raw_os_error())).with_context(
                || {
                    format!(
                        "failed to open code-index path policy without symlinks: {}",
                        policy_path.display()
                    )
                },
            );
        }
    };
    let mut file = fs::File::from(opened);
    let metadata = file.metadata().with_context(|| {
        format!(
            "failed to inspect opened code-index path policy {}",
            policy_path.display()
        )
    })?;
    if !metadata.file_type().is_file() {
        bail!(
            "code-index path policy must be a regular non-symlink file: {}",
            policy_path.display()
        );
    }
    if metadata.len() > MAX_CODE_INDEX_PATH_POLICY_BYTES {
        bail!(
            "code-index path policy exceeds {} bytes: {}",
            MAX_CODE_INDEX_PATH_POLICY_BYTES,
            policy_path.display()
        );
    }
    let mut contents = Vec::with_capacity(metadata.len() as usize);
    (&mut file)
        .take(MAX_CODE_INDEX_PATH_POLICY_BYTES + 1)
        .read_to_end(&mut contents)
        .with_context(|| {
            format!(
                "failed to read code-index path policy {}",
                policy_path.display()
            )
        })?;
    if contents.len() as u64 > MAX_CODE_INDEX_PATH_POLICY_BYTES {
        bail!(
            "code-index path policy grew beyond {} bytes while being read: {}",
            MAX_CODE_INDEX_PATH_POLICY_BYTES,
            policy_path.display()
        );
    }
    let after = file.metadata().with_context(|| {
        format!(
            "failed to re-inspect code-index path policy {}",
            policy_path.display()
        )
    })?;
    use std::os::unix::fs::MetadataExt;
    let current_opened = rustix::fs::openat2(
        root_handle.as_fd(),
        relative_path,
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::CLOEXEC
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::NONBLOCK,
        rustix::fs::Mode::empty(),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    )
    .map_err(|error| std::io::Error::from_raw_os_error(error.raw_os_error()))
    .with_context(|| {
        format!(
            "code-index path policy disappeared or became unsafe while being read: {}",
            policy_path.display()
        )
    })?;
    let current_file = fs::File::from(current_opened);
    let current = current_file.metadata().with_context(|| {
        format!(
            "failed to re-open code-index path policy {}",
            policy_path.display()
        )
    })?;
    if !current.file_type().is_file()
        || metadata.len() != after.len()
        || after.len() != current.len()
        || metadata.modified().ok() != after.modified().ok()
        || after.modified().ok() != current.modified().ok()
        || (
            metadata.dev(),
            metadata.ino(),
            metadata.ctime(),
            metadata.ctime_nsec(),
        ) != (after.dev(), after.ino(), after.ctime(), after.ctime_nsec())
        || (after.dev(), after.ino(), after.ctime(), after.ctime_nsec())
            != (
                current.dev(),
                current.ino(),
                current.ctime(),
                current.ctime_nsec(),
            )
    {
        bail!(
            "code-index path policy changed while being read; refusing an unstable policy snapshot: {}",
            policy_path.display()
        );
    }
    Ok(contents)
}

fn load_code_index_path_policy(root: &Path) -> Result<CodeIndexPathPolicy> {
    let config_root = crate::config::discover_repo_root(None)?;
    load_code_index_path_policy_from_config_root(root, &config_root)
}

fn load_code_index_path_policy_from_config_root(
    root: &Path,
    config_root: &Path,
) -> Result<CodeIndexPathPolicy> {
    let project_policy_path = root.join(CODE_INDEX_PATH_POLICY_FILE);
    let project_contents = read_policy_file_no_follow(
        root,
        Path::new(CODE_INDEX_PATH_POLICY_FILE),
        &project_policy_path,
        true,
    )?;
    let default_relative_path = Path::new("config/code_index_default.ignore");
    let default_policy_path = config_root.join(default_relative_path);
    let default_contents = read_policy_file_no_follow(
        config_root,
        default_relative_path,
        &default_policy_path,
        false,
    )
    .context("failed to load required global code-index path policy")?;
    compile_code_index_path_policy(
        root,
        &default_contents,
        &project_contents,
        &default_policy_path,
        &project_policy_path,
    )
}

fn compile_code_index_path_policy(
    root: &Path,
    default_contents: &[u8],
    project_contents: &[u8],
    default_policy_path: &Path,
    project_policy_path: &Path,
) -> Result<CodeIndexPathPolicy> {
    if default_contents.contains(&0) {
        bail!("global code-index path policy contains a NUL byte");
    }
    if project_contents.contains(&0) {
        bail!(
            "project code-index path policy contains a NUL byte: {}",
            project_policy_path.display()
        );
    }
    let default_text = std::str::from_utf8(default_contents).with_context(|| {
        format!(
            "global code-index path policy is not valid UTF-8: {}",
            default_policy_path.display()
        )
    })?;
    let project_text = std::str::from_utf8(project_contents).with_context(|| {
        format!(
            "project code-index path policy is not valid UTF-8: {}",
            project_policy_path.display()
        )
    })?;
    let mut builder = GitignoreBuilder::new(root);
    for (line_number, line) in default_text.lines().enumerate() {
        builder.add_line(None, line).with_context(|| {
            format!(
                "invalid global code-index path rule at {}:{}",
                default_policy_path.display(),
                line_number + 1
            )
        })?;
    }
    for (line_number, line) in project_text.lines().enumerate() {
        builder
            .add_line(Some(project_policy_path.to_path_buf()), line)
            .with_context(|| {
                format!(
                    "invalid project code-index path rule at {}:{}",
                    project_policy_path.display(),
                    line_number + 1
                )
            })?;
    }
    let matcher = builder
        .build()
        .context("failed to compile code-index path policy")?;
    let mut digest = Sha256::new();
    digest.update(b"amai-code-index-path-policy-v2\0");
    digest.update(default_contents);
    digest.update([0]);
    digest.update(project_contents);
    Ok(CodeIndexPathPolicy {
        matcher,
        sha256: format!("{:x}", digest.finalize()),
    })
}

pub(crate) fn validate_code_index_snapshot(
    snapshot: &CodeIndexSnapshot,
    index_root: &Path,
) -> Result<()> {
    if snapshot.root != index_root.display().to_string() {
        bail!("persisted code-index snapshot root does not match the canonical project root");
    }
    let current_policy = load_code_index_path_policy(index_root)?;
    if snapshot.path_policy_sha256 != current_policy.sha256 {
        return Err(SourcePathPolicyChanged {
            expected_sha256: snapshot.path_policy_sha256.clone(),
            observed_sha256: current_policy.sha256,
        }
        .into());
    }
    if snapshot.source_revisions.len() > MAX_CODE_INDEX_SNAPSHOT_FILES
        || snapshot.changed_paths.len() > MAX_CODE_INDEX_SNAPSHOT_FILES
    {
        bail!("persisted code-index snapshot exceeds the maximum source-file count");
    }
    let mut estimated_metadata_bytes = 0usize;
    for (relative_path, revision) in &snapshot.source_revisions {
        if !is_canonical_relative_source_path(relative_path) {
            bail!(
                "persisted code-index snapshot contains an invalid source path: {relative_path:?}"
            );
        }
        if current_policy.excludes(index_root, &index_root.join(relative_path), false)? {
            bail!(
                "persisted code-index snapshot contains a path excluded by the current policy: {relative_path}"
            );
        }
        if revision.size_bytes > MAX_INDEXED_SOURCE_BYTES {
            bail!("persisted code-index snapshot contains an oversized source: {relative_path}");
        }
        if revision.sha256.len() != 64
            || !revision
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            bail!("persisted code-index snapshot contains an invalid SHA-256 for {relative_path}");
        }
        estimated_metadata_bytes = estimated_metadata_bytes.saturating_add(
            code_index_snapshot_path_metadata_estimate(relative_path.len()),
        );
        ensure_code_index_snapshot_budget(
            snapshot.source_revisions.len(),
            estimated_metadata_bytes,
            relative_path,
        )?;
    }
    let mut seen_changed_paths = BTreeSet::new();
    for relative_path in &snapshot.changed_paths {
        if !seen_changed_paths.insert(relative_path) {
            bail!(
                "persisted code-index snapshot contains a duplicate changed path: {relative_path}"
            );
        }
        if !snapshot.source_revisions.contains_key(relative_path) {
            bail!(
                "persisted code-index snapshot has no source revision for changed path: {relative_path}"
            );
        }
    }
    for pair in snapshot.changed_paths.windows(2) {
        let left_size = snapshot.source_revisions[&pair[0]].size_bytes;
        let right_size = snapshot.source_revisions[&pair[1]].size_bytes;
        if (left_size, pair[0].as_str()) > (right_size, pair[1].as_str()) {
            bail!("persisted code-index snapshot changed paths are not ordered by size then path");
        }
    }
    Ok(())
}

fn is_canonical_relative_source_path(value: &str) -> bool {
    if value.is_empty() || value.contains('\0') {
        return false;
    }
    let path = Path::new(value);
    if path.is_absolute() {
        return false;
    }
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::Normal(segment) => normalized.push(segment),
            _ => return false,
        }
    }
    normalized.to_str() == Some(value)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct CodeIndexSourceRevision {
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone)]
pub(crate) struct SourceRevisionChanged {
    pub relative_path: String,
    pub expected_size_bytes: u64,
    pub observed_size_bytes: u64,
    pub expected_sha256: String,
    pub observed_sha256: String,
}

impl std::fmt::Display for SourceRevisionChanged {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "source revision changed during indexing for {}: expected size={} sha256={}, observed size={} sha256={}",
            self.relative_path,
            self.expected_size_bytes,
            self.expected_sha256,
            self.observed_size_bytes,
            self.observed_sha256
        )
    }
}

impl std::error::Error for SourceRevisionChanged {}

#[derive(Debug, Clone)]
pub(crate) struct SourceInventoryChanged {
    pub relative_path: String,
}

impl std::fmt::Display for SourceInventoryChanged {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "source inventory or path selection changed during reconciliation for {}",
            self.relative_path
        )
    }
}

impl std::error::Error for SourceInventoryChanged {}

#[derive(Debug, Clone)]
pub(crate) struct SourcePathPolicyChanged {
    pub expected_sha256: String,
    pub observed_sha256: String,
}

impl std::fmt::Display for SourcePathPolicyChanged {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "code-index path-selection policy changed during indexing: expected sha256={}, observed sha256={}",
            self.expected_sha256, self.observed_sha256
        )
    }
}

impl std::error::Error for SourcePathPolicyChanged {}

#[derive(Debug, Clone)]
struct AnalyzedFile {
    absolute_path: PathBuf,
    relative_path: String,
    language: Option<String>,
    source_kind: String,
    ast_eligible: bool,
    file_sha256: String,
    line_count: i32,
    byte_count: i64,
    content: String,
    analysis_mode: String,
    metrics: Value,
    structure: Value,
    imports: Value,
    exports: Value,
    diagnostics: Value,
    metadata: Value,
    symbols: Vec<SymbolRecord>,
    chunk_blueprints: Vec<ChunkBlueprint>,
}

#[derive(Debug, Clone)]
struct ChunkBlueprint {
    chunk_index: i32,
    total_chunks: i32,
    start_line: i32,
    end_line: i32,
    start_byte: i32,
    end_byte: i32,
    token_count: usize,
    metadata: Value,
}

enum CodeEmbedderWorkerResult {
    Initialized {
        model_name: String,
        intra_threads: usize,
        result: Result<TextEmbedding>,
    },
    Embedded(TextEmbedding, Result<Vec<Vec<f32>>>, Option<u64>, u128),
}

/// Long-lived embedding model owner for one indexing worker. Keeps a single model
/// initialized across incremental catch-up passes instead of repeatedly constructing ONNX
/// sessions for each bounded queue batch.
pub(crate) fn current_epoch_ms() -> u64 {
    u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis(),
    )
    .unwrap_or(u64::MAX)
}

#[derive(Debug, Clone, Default)]
pub(crate) struct IndexResourceBudget {
    pub enforced: bool,
    pub valid_until_epoch_ms: u64,
    pub heavy_task_admission_open: bool,
    pub cpu_budget_cores: Option<f64>,
    pub memory_budget_bytes: Option<u64>,
    pub io_budget_ratio: Option<f64>,
    pub reasons: Vec<String>,
}

impl IndexResourceBudget {
    pub(crate) fn from_governor(
        enforced: bool,
        valid_until_epoch_ms: u64,
        heavy_task_admission_open: bool,
        cpu_budget_cores: Option<f64>,
        memory_budget_bytes: Option<u64>,
        io_budget_ratio: Option<f64>,
        reasons: Vec<String>,
    ) -> Self {
        Self {
            enforced,
            valid_until_epoch_ms,
            heavy_task_admission_open,
            cpu_budget_cores,
            memory_budget_bytes,
            io_budget_ratio,
            reasons,
        }
    }

    pub(crate) fn unavailable(reason: impl Into<String>) -> Self {
        Self {
            enforced: true,
            valid_until_epoch_ms: 0,
            heavy_task_admission_open: false,
            cpu_budget_cores: None,
            memory_budget_bytes: None,
            io_budget_ratio: None,
            reasons: vec![reason.into()],
        }
    }
}

#[derive(Default)]
pub(crate) struct CodeEmbedderSlot {
    model_name: Option<String>,
    intra_threads: Option<usize>,
    embedder: Option<TextEmbedding>,
    shared_budget: Option<Arc<RwLock<IndexResourceBudget>>>,
    // Direct CLI/benchmark indexing is deliberately unmanaged while enforcement is off.
    // Re-read the canonical policy at each file/repair/inference boundary so a later
    // enforcement transition closes the next unit of direct work without interrupting
    // an already-started cross-store publication transaction.
    direct_policy_guard_repo_root: Option<PathBuf>,
    observed_embedding_bytes_per_work_unit: Option<f64>,
    // Model loading and native inference may outlive a timed-out maintenance future. Keep
    // either worker handle in the slot so the next pass joins it instead of starting a
    // second heavyweight ONNX operation concurrently.
    in_flight: Option<tokio::task::JoinHandle<CodeEmbedderWorkerResult>>,
}

// The pinned local Jina/ONNX profile observed an ~864 MiB cold initialization peak with
// two intra-op threads. Reserve 1 GiB before loading to leave ~18% calibration margin.
const CODE_EMBEDDER_MODEL_LOAD_RESERVATION_BYTES: u64 = 1024 * 1024 * 1024;
// The cold first inference allocates additional ORT workspaces beyond the resident session.
// The local Jina profile observed ~63 MiB for four long chunks; 96 MiB is the bounded
// one-chunk fallback while no shape-specific coefficient is available.
const CODE_EMBEDDER_FIRST_BATCH_RESERVATION_BYTES: u64 = 96 * 1024 * 1024;
// A new maximum-token or batch shape can allocate a fresh ORT workspace even after a small
// first batch. The profile observed ~47 MB when moving from 257 to 495 tokens; reserve this
// fixed per-call base separately from the padded work-unit estimate.
const CODE_EMBEDDER_BATCH_WORKSPACE_BASE_BYTES: u64 = 32 * 1024 * 1024;
// Warm four-long batches observed ~64 bytes per padded token-squared work unit. Keep 50%
// headroom for allocator/runtime variance and model/thread changes.
const CODE_EMBEDDER_STEADY_BYTES_PER_WORK_UNIT_FLOOR: f64 = 96.0;

fn code_embedder_memory_profile_qualified(model_name: &str, intra_threads: usize) -> bool {
    // Only the pinned FastEmbed 5.13.0 Jina code model has been measured across the complete
    // supported 1..=8 intra-op thread range. Other registered model names remain supported in
    // observe-only mode but cannot enter enforced embedding until their own profile is added.
    model_name == "jina_base_code" && (1..=8).contains(&intra_threads)
}

#[derive(Debug)]
pub(crate) struct ResourceGovernorAdmissionClosed {
    pub reason: String,
}

impl std::fmt::Display for ResourceGovernorAdmissionClosed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "Resource Governor closed code-index admission: {}",
            self.reason
        )
    }
}

impl std::error::Error for ResourceGovernorAdmissionClosed {}

impl CodeEmbedderSlot {
    pub(crate) fn set_shared_resource_budget(
        &mut self,
        shared_budget: Arc<RwLock<IndexResourceBudget>>,
    ) {
        self.shared_budget = Some(shared_budget);
    }

    fn set_direct_policy_guard(&mut self, repo_root: PathBuf) {
        self.direct_policy_guard_repo_root = Some(repo_root);
    }

    fn current_resource_budget(&self) -> Option<IndexResourceBudget> {
        let shared = self.shared_budget.as_ref()?;
        match shared.read() {
            Ok(budget) => Some(budget.clone()),
            Err(_) => Some(IndexResourceBudget::unavailable(
                "shared Resource Governor budget lock is poisoned",
            )),
        }
    }

    fn observe_embedding_memory(&mut self, memory_delta_bytes: Option<u64>, work_units: u128) {
        if self.observed_embedding_bytes_per_work_unit.is_none() {
            // The first call after a session build includes cold ORT workspace allocation.
            // It is covered by the fixed first-batch permit and must not be mislearned as a
            // per-work-unit coefficient (which would make later small batches pathological).
            self.observed_embedding_bytes_per_work_unit =
                Some(CODE_EMBEDDER_STEADY_BYTES_PER_WORK_UNIT_FLOOR);
            return;
        }
        let Some(memory_delta_bytes) = memory_delta_bytes.filter(|bytes| *bytes > 0) else {
            return;
        };
        if work_units == 0 {
            return;
        }
        let measured = memory_delta_bytes as f64 / work_units as f64;
        if !measured.is_finite() || measured <= 0.0 {
            return;
        }
        self.observed_embedding_bytes_per_work_unit = Some(
            self.observed_embedding_bytes_per_work_unit
                .map_or(CODE_EMBEDDER_STEADY_BYTES_PER_WORK_UNIT_FLOOR, |previous| {
                    previous.max(measured)
                }),
        );
    }

    fn ensure_resource_admission_open(&self) -> Result<Option<IndexResourceBudget>> {
        if let Some(repo_root) = self.direct_policy_guard_repo_root.as_deref() {
            let resource_policy =
                crate::resource_governor_config::ResourceGovernorConfig::load(repo_root)
                    .context(
                        "failed to reload the canonical Resource Governor policy at a direct-indexer work boundary; refusing because enforcement state is unknown",
                    )?;
            ensure_direct_indexer_policy_allows_run(resource_policy.enforcement_enabled)?;
        }
        let budget = self.current_resource_budget();
        if let Some(budget) = budget.as_ref()
            && budget.enforced
            && (current_epoch_ms() >= budget.valid_until_epoch_ms
                || !budget.heavy_task_admission_open)
        {
            return Err(ResourceGovernorAdmissionClosed {
                reason: if current_epoch_ms() >= budget.valid_until_epoch_ms {
                    "Resource Governor budget snapshot expired; waiting for fresh telemetry".into()
                } else {
                    budget.reasons.join("; ")
                },
            }
            .into());
        }
        Ok(budget)
    }

    fn ensure_file_working_set_budget(
        &self,
        analyzed: &AnalyzedFile,
        budget: Option<&IndexResourceBudget>,
    ) -> Result<()> {
        let Some(budget) = budget.filter(|budget| budget.enforced) else {
            return Ok(());
        };
        let required_bytes = code_index_memory_estimate_bytes(analyzed.byte_count.max(0) as u64);
        let available_bytes = budget.memory_budget_bytes.unwrap_or_default();
        if required_bytes > available_bytes {
            return Err(ResourceGovernorAdmissionClosed {
                reason: format!(
                    "file working-set estimate ({required_bytes} bytes) exceeds current memory budget ({available_bytes} bytes)"
                ),
            }
            .into());
        }
        Ok(())
    }

    async fn apply_io_pacing(&self, operation_elapsed: Duration) {
        let Some(budget) = self
            .current_resource_budget()
            .filter(|budget| budget.enforced)
        else {
            return;
        };
        let ratio = budget.io_budget_ratio.unwrap_or_default().clamp(0.0, 1.0);
        if ratio > 0.0 && ratio < 1.0 {
            let delay_seconds = operation_elapsed.as_secs_f64() * (1.0 / ratio - 1.0);
            if delay_seconds.is_finite() && delay_seconds > 0.0 {
                tokio::time::sleep(Duration::from_secs_f64(delay_seconds)).await;
            }
        }
    }

    fn desired_intra_threads(budget: Option<&IndexResourceBudget>) -> Result<usize> {
        // The Resource Governor already drops CPU budgets immediately and applies the
        // configured per-sample recovery ramp before publishing increases. Keep thread
        // selection a direct projection of that shared budget rather than adding a second,
        // mathematically redundant per-thread threshold here.
        let cpu_budget = budget
            .filter(|budget| budget.enforced)
            .and_then(|budget| budget.cpu_budget_cores);
        crate::config::embedding_intra_threads_for_budget(cpu_budget)
    }

    async fn ensure_model(
        &mut self,
        cfg: &AppConfig,
        budget: Option<&IndexResourceBudget>,
    ) -> Result<()> {
        self.recover_interrupted_batch().await?;
        let desired_threads = Self::desired_intra_threads(budget)?;
        let model_profile_qualified =
            code_embedder_memory_profile_qualified(&cfg.code_embed_model, desired_threads);
        if budget.is_some_and(|budget| budget.enforced) && !model_profile_qualified {
            return Err(ResourceGovernorAdmissionClosed {
                reason: format!(
                    "embedding model {:?} with {desired_threads} ONNX threads has no qualified cold-load/first-inference memory profile; enforcement remains fail-closed",
                    cfg.code_embed_model
                ),
            }
            .into());
        }
        if self.embedder.is_none()
            || self.model_name.as_deref() != Some(cfg.code_embed_model.as_str())
            || self.intra_threads != Some(desired_threads)
        {
            // The measured workspace coefficient belongs to this exact model/session
            // configuration. Recalibrate conservatively after model or thread changes rather
            // than applying a stale coefficient to a different ONNX execution shape.
            self.observed_embedding_bytes_per_work_unit = None;
            // A session owns its ONNX thread pool. Rebuild only after the prior inference has
            // been joined; never keep two model copies alive while changing the CPU budget.
            self.embedder = None;
            self.model_name = None;
            self.intra_threads = None;
            let model_load_permit = if model_profile_qualified {
                try_acquire_code_index_memory_bytes(
                    CODE_EMBEDDER_MODEL_LOAD_RESERVATION_BYTES,
                )?
                .ok_or_else(|| ResourceGovernorAdmissionClosed {
                    reason: format!(
                        "insufficient unreserved Amai memory for the cold ONNX model/session load (required={} bytes, available={:?} bytes)",
                        CODE_EMBEDDER_MODEL_LOAD_RESERVATION_BYTES,
                        available_code_index_memory_bytes()
                    ),
                })?
            } else {
                let budget = Arc::clone(
                    CODE_INDEX_MEMORY_BUDGET
                        .get_or_init(|| Arc::new(DynamicMemoryBudget::default())),
                );
                budget.try_acquire_unknown_model_work()?
            };
            let model_load_guard = ModelWorkPermitGuard::new(model_load_permit);
            let model_name = cfg.code_embed_model.clone();
            self.in_flight = Some(tokio::task::spawn_blocking(move || {
                let result = build_code_embedder(&model_name, desired_threads);
                // The guard moves into the worker so cancellation or dropping the slot cannot
                // release admission while native model construction continues in the background.
                drop(model_load_guard);
                CodeEmbedderWorkerResult::Initialized {
                    result,
                    model_name,
                    intra_threads: desired_threads,
                }
            }));
            self.recover_interrupted_batch().await?;
        }
        Ok(())
    }

    async fn embed_chunks(
        &mut self,
        cfg: &AppConfig,
        analyzed: &mut AnalyzedFile,
    ) -> Result<Vec<Vec<f32>>> {
        let budget = self.ensure_resource_admission_open()?;
        self.ensure_file_working_set_budget(analyzed, budget.as_ref())?;
        if analyzed.chunk_blueprints.is_empty() {
            return Ok(Vec::new());
        }
        self.ensure_model(cfg, budget.as_ref()).await?;
        let tokenizer = &self
            .embedder
            .as_ref()
            .ok_or_else(|| anyhow!("code embedding model initialization produced no model"))?
            .tokenizer;
        let source_tokenizer = tokenizer_for_source_chunking(tokenizer)?;
        enforce_embedding_token_budget(analyzed, |text| {
            let source_encoding = source_tokenizer
                .encode(text, false)
                .map_err(|error| anyhow!("failed to tokenize source code chunk: {error}"))?;
            let model_encoding = source_tokenizer
                .encode(text, true)
                .map_err(|error| anyhow!("failed to count model input tokens: {error}"))?;
            Ok(TokenizedChunk {
                source_offsets: source_encoding.get_offsets().to_vec(),
                model_token_count: model_encoding.get_ids().len(),
            })
        })?;
        let vectors = embed_chunk_vectors(cfg, analyzed, self).await?;
        let current_budget = self.ensure_resource_admission_open()?;
        self.ensure_file_working_set_budget(analyzed, current_budget.as_ref())?;
        Ok(vectors)
    }

    async fn recover_interrupted_batch(&mut self) -> Result<()> {
        let Some(handle) = self.in_flight.as_mut() else {
            return Ok(());
        };
        let joined = (&mut *handle).await;
        self.in_flight = None;
        match joined {
            Ok(CodeEmbedderWorkerResult::Initialized {
                model_name,
                intra_threads,
                result,
            }) => {
                let embedder = match result {
                    Ok(embedder) => embedder,
                    Err(error) => {
                        return Err(error)
                            .context("background code embedding model initialization failed");
                    }
                };
                self.embedder = Some(embedder);
                self.model_name = Some(model_name);
                self.intra_threads = Some(intra_threads);
                Ok(())
            }
            Ok(CodeEmbedderWorkerResult::Embedded(
                embedder,
                discarded_vectors,
                memory_delta_bytes,
                work_units,
            )) => {
                self.observe_embedding_memory(memory_delta_bytes, work_units);
                self.embedder = Some(embedder);
                discarded_vectors
                    .map(|_| ())
                    .context("previous code embedding batch failed after its maintenance future was cancelled")
            }
            Err(error) => {
                self.embedder = None;
                self.model_name = None;
                self.intra_threads = None;
                Err(error).context("background code embedding worker panicked or was cancelled")
            }
        }
    }
}

type TreeSitterAnalysis = (
    Value,
    Value,
    Value,
    Value,
    Value,
    Vec<SymbolRecord>,
    Vec<ChunkBlueprint>,
    Value,
    String,
);

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QdrantPostgresFailureMode {
    BeforeQdrantUpdate,
    ExistingDocumentCommitOutcomeUnknown,
    ExistingDocumentCompensated,
    ExistingDocumentInconsistentState,
    NewDocumentCommitOutcomeUnknown,
    NewDocumentCompensated,
    NewDocumentInconsistentState,
}

#[cfg(test)]
impl QdrantPostgresFailureMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::BeforeQdrantUpdate => "before_qdrant_update",
            Self::ExistingDocumentCommitOutcomeUnknown => {
                "existing_document_commit_outcome_unknown"
            }
            Self::ExistingDocumentCompensated => "existing_document_compensated",
            Self::ExistingDocumentInconsistentState => "existing_document_inconsistent_state",
            Self::NewDocumentCommitOutcomeUnknown => "new_document_commit_outcome_unknown",
            Self::NewDocumentCompensated => "new_document_compensated",
            Self::NewDocumentInconsistentState => "new_document_inconsistent_state",
        }
    }
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QdrantPostgresConsistencyState {
    PostgresFailureBeforeQdrantUpdate,
    CrossStoreConsistencyRestoredByCompensation,
    CrossStoreConsistencyUnknownCommitOutcome,
    CrossStoreInconsistentAfterCompensationFailure,
}

#[cfg(test)]
impl QdrantPostgresConsistencyState {
    fn as_str(self) -> &'static str {
        match self {
            Self::PostgresFailureBeforeQdrantUpdate => "postgres_failure_before_qdrant_update",
            Self::CrossStoreConsistencyRestoredByCompensation => {
                "cross_store_consistency_restored_by_compensation"
            }
            Self::CrossStoreConsistencyUnknownCommitOutcome => {
                "cross_store_consistency_unknown_commit_outcome"
            }
            Self::CrossStoreInconsistentAfterCompensationFailure => {
                "cross_store_inconsistent_after_compensation_failure"
            }
        }
    }
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QdrantPostgresRequiredAction {
    RetryOrInvestigatePostgresBeforeRetryingQdrantMutation,
    NoFurtherCrossStoreRecoveryRequired,
    ManualCrossStoreInvestigationRequired,
}

#[cfg(test)]
impl QdrantPostgresRequiredAction {
    fn as_str(self) -> &'static str {
        match self {
            Self::RetryOrInvestigatePostgresBeforeRetryingQdrantMutation => {
                "retry_or_investigate_postgres_before_retrying_qdrant_mutation"
            }
            Self::NoFurtherCrossStoreRecoveryRequired => "no_further_cross_store_recovery_required",
            Self::ManualCrossStoreInvestigationRequired => {
                "manual_cross_store_investigation_required"
            }
        }
    }
}

#[cfg(test)]
struct QdrantPostgresFailureVerdict {
    mode: QdrantPostgresFailureMode,
    failure_phase: ReplaceDocumentIndexErrorPhase,
    failure_sqlstate: Option<String>,
    compensation_attempted: bool,
    compensation_succeeded: Option<bool>,
    consistency_state: QdrantPostgresConsistencyState,
    required_action: QdrantPostgresRequiredAction,
    remediation_bundle_path: Option<PathBuf>,
    error: Error,
}

#[cfg(test)]
impl QdrantPostgresFailureVerdict {
    fn compensation_succeeded_surface(&self) -> &'static str {
        match self.compensation_succeeded {
            Some(true) => "true",
            Some(false) => "false",
            None => "none",
        }
    }
}

#[cfg(test)]
fn render_qdrant_postgres_failure_verdict_log(
    relative_path: &str,
    document_id: Uuid,
    verdict: &QdrantPostgresFailureVerdict,
) -> String {
    format!(
        "relative_path={} document_id={} failure_mode={} failure_phase={} failure_sqlstate={} compensation_attempted={} compensation_succeeded={} consistency_state={} required_action={} remediation_bundle_path={}",
        relative_path,
        document_id,
        verdict.mode.as_str(),
        verdict.failure_phase.as_str(),
        verdict.failure_sqlstate.as_deref().unwrap_or("none"),
        verdict.compensation_attempted,
        verdict.compensation_succeeded_surface(),
        verdict.consistency_state.as_str(),
        verdict.required_action.as_str(),
        verdict
            .remediation_bundle_path
            .as_deref()
            .and_then(|path| path.to_str())
            .unwrap_or("none"),
    )
}

#[cfg(test)]
fn emit_qdrant_postgres_failure_verdict_log(
    relative_path: &str,
    document_id: Uuid,
    verdict: &QdrantPostgresFailureVerdict,
) {
    postgres::observability_profile_log(
        "index_project.qdrant_postgres_failure_verdict",
        0,
        &render_qdrant_postgres_failure_verdict_log(relative_path, document_id, verdict),
    );
}

pub(crate) const QDRANT_POSTGRES_REMEDIATION_BUNDLE_ARTIFACT_VERSION: &str =
    "qdrant_postgres_remediation_bundle_v1";

pub(crate) fn qdrant_postgres_remediation_bundle_dir(repo_root: &Path) -> PathBuf {
    if let Some(path) = std::env::var_os("AMAI_QDRANT_POSTGRES_REMEDIATION_DIR") {
        PathBuf::from(path)
    } else {
        repo_root
            .join("state")
            .join("incidents")
            .join("qdrant-postgres-remediation")
    }
}

#[cfg(test)]
fn sanitize_relative_path_for_filename(relative_path: &str) -> String {
    relative_path
        .chars()
        .map(|ch| match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '.' | '_' | '-' => ch,
            _ => '_',
        })
        .collect()
}

#[cfg(test)]
fn write_qdrant_postgres_remediation_bundle(
    repo_root: &Path,
    relative_path: &str,
    document_id: Uuid,
    had_existing_document: bool,
    verdict: &QdrantPostgresFailureVerdict,
) -> Result<PathBuf> {
    let bundle_dir = qdrant_postgres_remediation_bundle_dir(repo_root);
    fs::create_dir_all(&bundle_dir)
        .with_context(|| format!("failed to create {}", bundle_dir.display()))?;
    let created_at_epoch_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock before unix epoch")
        .as_millis();
    let bundle_id = Uuid::new_v4();
    let bundle_path = bundle_dir.join(format!(
        "{}__{}__{}.json",
        created_at_epoch_ms,
        sanitize_relative_path_for_filename(relative_path),
        document_id
    ));
    let temp_bundle_path = bundle_dir.join(format!(
        ".{}.tmp-{}",
        bundle_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("remediation-bundle"),
        Uuid::new_v4()
    ));
    let payload = json!({
        "artifact_version": QDRANT_POSTGRES_REMEDIATION_BUNDLE_ARTIFACT_VERSION,
        "bundle_id": bundle_id,
        "created_at_epoch_ms": created_at_epoch_ms,
        "workspace_repo_root": repo_root,
        "incident_kind": "qdrant_postgres_cross_store_manual_recovery",
        "relative_path": relative_path,
        "document_id": document_id,
        "had_existing_document": had_existing_document,
        "failure_mode": verdict.mode.as_str(),
        "failure_phase": verdict.failure_phase.as_str(),
        "failure_sqlstate": verdict.failure_sqlstate,
        "compensation_attempted": verdict.compensation_attempted,
        "compensation_succeeded": verdict.compensation_succeeded,
        "consistency_state": verdict.consistency_state.as_str(),
        "required_action": verdict.required_action.as_str(),
        "operator_summary": "Cross-store state requires explicit operator investigation before any retry or cleanup.",
        "operator_checklist": [
            "Inspect this document_id in PostgreSQL documents/chunks/symbols and compare it to Qdrant points for the same document_id.",
            "Confirm whether the latest authoritative content should come from the pre-failure Postgres state or the already-mutated Qdrant state.",
            "Reconcile the losing side explicitly; do not rerun generic indexing until the cross-store state is understood.",
            "Capture the final reconciliation decision in continuity or incident notes before closing the bundle."
        ],
        "observability_stage": "index_project.qdrant_postgres_failure_verdict"
    });
    fs::write(
        &temp_bundle_path,
        serde_json::to_string_pretty(&payload).expect("serialize remediation bundle"),
    )
    .with_context(|| format!("failed to write {}", temp_bundle_path.display()))?;
    if let Err(error) = fs::rename(&temp_bundle_path, &bundle_path) {
        let _ = fs::remove_file(&temp_bundle_path);
        return Err(error).with_context(|| {
            format!(
                "failed to atomically publish remediation bundle {} -> {}",
                temp_bundle_path.display(),
                bundle_path.display()
            )
        });
    }
    postgres::observability_profile_log(
        "index_project.qdrant_postgres_manual_recovery_bundle",
        0,
        &format!(
            "relative_path={} document_id={} bundle_id={} bundle_path={}",
            relative_path,
            document_id,
            bundle_id,
            bundle_path.display()
        ),
    );
    Ok(bundle_path)
}

#[cfg(test)]
fn attach_context_to_error(error: &mut Error, context: String) {
    let previous = std::mem::replace(error, anyhow!("qdrant/postgres remediation placeholder"));
    *error = previous.context(context);
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QdrantCompensationPolicy {
    AttemptCompensation,
    SkipCompensationCommitOutcomeUnknown,
}

struct IndexProjectFileOutcome {
    files_indexed_delta: usize,
    ast_eligible_files_delta: usize,
    files_with_ast_delta: usize,
    files_with_lexical_fallback_delta: usize,
    files_without_ast_support_delta: usize,
    symbols_written_delta: usize,
    chunks_written_delta: usize,
    vector_points_written_delta: usize,
    total_bytes_delta: i64,
    language_key: String,
}

struct IndexProjectLockedFileCtx {
    project: ProjectRecord,
    namespace: NamespaceRecord,
    analyzed: AnalyzedFile,
    git_commit_sha: Option<String>,
    qdrant_client: Option<qdrant_client::Qdrant>,
    embedded_vectors: Option<Vec<Vec<f32>>>,
    edge_cache_path: PathBuf,
    qdrant_alias_code: String,
    qdrant_collection_code: String,
    path_policy_sha256: String,
    skip_edge_cache_writes: bool,
    memory_permit: CodeIndexMemoryPermit,
}

struct PreparedEdgeCacheRepair {
    content: String,
    _memory_permit: CodeIndexMemoryPermit,
}

#[derive(Clone)]
struct StaleDocumentCleanupCtx {
    index_root: PathBuf,
    project_id: Uuid,
    namespace_id: Uuid,
    project_code: String,
    namespace_code: String,
    document_id: Uuid,
    relative_path: String,
    qdrant_client: Option<qdrant_client::Qdrant>,
    qdrant_alias_code: String,
    qdrant_collection_code: String,
    path_policy_sha256: String,
    edge_cache_path: PathBuf,
}

/// Acquire the shared process-level admission/deployment-exclusion lock used by
/// maintenance and every direct indexing entrypoint. The weighted memory semaphore
/// below is process-local, so all independent indexer processes must serialize here.
pub(crate) fn try_lock_code_index_workload(
    repo_root: &Path,
) -> Result<Option<atomic_file::AdvisoryLock>> {
    let lock_path = repo_root
        .join("state")
        .join("maintenance")
        .join("automatic-code-index-refresh.lock");
    atomic_file::try_lock_nonblocking(&lock_path)
}

fn ensure_direct_indexer_policy_allows_run(enforcement_enabled: bool) -> Result<()> {
    if enforcement_enabled {
        bail!(
            "direct indexer entrypoint is not governed by the maintenance Resource Governor; refusing to bypass enforced policy. Use maintenance-managed indexing; direct CLI/benchmark execution must remain disabled until a governed entrypoint is implemented"
        );
    }
    Ok(())
}

pub async fn index_project(
    cfg: &AppConfig,
    db: &mut Client,
    args: &crate::cli::IndexProjectArgs,
) -> Result<IndexingStats> {
    let repo_root = crate::config::discover_repo_root(None)?;
    let resource_policy = crate::resource_governor_config::ResourceGovernorConfig::load(&repo_root)
        .context(
            "failed to load the canonical Resource Governor policy before direct indexing; refusing because the enforcement state is unknown",
        )?;
    ensure_direct_indexer_policy_allows_run(resource_policy.enforcement_enabled)?;
    tracing::warn!(
        enforcement_enabled = resource_policy.enforcement_enabled,
        "direct indexer entrypoint is an unmanaged operator/benchmark path and does not inherit the maintenance CPU, memory or I/O budget"
    );
    let _workload_lock = try_lock_code_index_workload(&repo_root)?.ok_or_else(|| {
        anyhow!(
            "code-index workload is already active (maintenance, another CLI/benchmark run, or release); retry after it finishes"
        )
    })?;
    let mut embedder_slot = CodeEmbedderSlot::default();
    embedder_slot.set_direct_policy_guard(repo_root.clone());
    if args.incremental && args.limit_files.is_none() && args.paths_file.is_none() {
        // Unbounded manual incremental runs use the same bounded immutable inventory and
        // five-file catch-up slices as maintenance. This avoids materializing a full
        // namespace hash map and a second full filesystem path vector in the legacy path.
        let started = Instant::now();
        let snapshot = build_code_index_snapshot(cfg, db, args).await?;
        let mut start_index = 0usize;
        let mut aggregate = None::<IndexingStats>;
        loop {
            let (batch_stats, pending, consumed, _) =
                index_project_snapshot_batch_with_embedder_slot(
                    cfg,
                    db,
                    args,
                    MANUAL_INCREMENTAL_INDEX_BATCH_FILES,
                    &snapshot,
                    start_index,
                    &mut embedder_slot,
                )
                .await?;
            if let Some(total) = aggregate.as_mut() {
                merge_indexing_stats(total, batch_stats);
            } else {
                aggregate = Some(batch_stats);
            }
            start_index = start_index.saturating_add(consumed);
            if pending == 0 {
                break;
            }
            if consumed == 0 {
                bail!(
                    "manual incremental code-index batch made no progress at cursor {start_index} with {pending} files pending"
                );
            }
        }
        let mut stats = aggregate.unwrap_or_else(empty_indexing_stats);
        stats.elapsed_ms = started.elapsed().as_millis();
        stats.files_per_min = if stats.elapsed_ms == 0 {
            stats.files_indexed as f64 * 60_000.0
        } else {
            stats.files_indexed as f64 * 60_000.0 / stats.elapsed_ms as f64
        };
        return Ok(stats);
    }
    let (stats, _, _) =
        index_project_with_batch_limit(cfg, db, args, None, None, &mut embedder_slot).await?;
    Ok(stats)
}

fn empty_indexing_stats() -> IndexingStats {
    IndexingStats {
        files_indexed: 0,
        ast_eligible_files: 0,
        files_with_ast: 0,
        files_with_lexical_fallback: 0,
        files_without_ast_support: 0,
        symbols_written: 0,
        chunks_written: 0,
        vector_points_written: 0,
        total_bytes: 0,
        elapsed_ms: 0,
        files_per_min: 0.0,
        parser_coverage_ratio: 0.0,
        language_breakdown: json!({}),
    }
}

fn merge_indexing_stats(total: &mut IndexingStats, next: IndexingStats) {
    total.files_indexed = total.files_indexed.saturating_add(next.files_indexed);
    total.ast_eligible_files = total
        .ast_eligible_files
        .saturating_add(next.ast_eligible_files);
    total.files_with_ast = total.files_with_ast.saturating_add(next.files_with_ast);
    total.files_with_lexical_fallback = total
        .files_with_lexical_fallback
        .saturating_add(next.files_with_lexical_fallback);
    total.files_without_ast_support = total
        .files_without_ast_support
        .saturating_add(next.files_without_ast_support);
    total.symbols_written = total.symbols_written.saturating_add(next.symbols_written);
    total.chunks_written = total.chunks_written.saturating_add(next.chunks_written);
    total.vector_points_written = total
        .vector_points_written
        .saturating_add(next.vector_points_written);
    total.total_bytes = total.total_bytes.saturating_add(next.total_bytes);
    let mut language_breakdown = BTreeMap::<String, usize>::new();
    for value in [&total.language_breakdown, &next.language_breakdown] {
        if let Some(entries) = value.as_object() {
            for (language, count) in entries {
                let count = count.as_u64().unwrap_or_default() as usize;
                *language_breakdown.entry(language.clone()).or_default() += count;
            }
        }
    }
    total.language_breakdown = json!(language_breakdown);
    total.parser_coverage_ratio =
        compute_parser_coverage_ratio(total.files_with_ast, total.files_with_lexical_fallback);
}

pub(crate) async fn index_project_batched_with_embedder_slot(
    cfg: &AppConfig,
    db: &mut Client,
    args: &crate::cli::IndexProjectArgs,
    max_files_per_pass: usize,
    embedder_slot: &mut CodeEmbedderSlot,
) -> Result<(IndexingStats, usize, bool)> {
    if max_files_per_pass == 0 {
        return Err(anyhow!("max_files_per_pass must be greater than zero"));
    }
    index_project_with_batch_limit(cfg, db, args, Some(max_files_per_pass), None, embedder_slot)
        .await
}

fn code_index_embedding_vector_bytes(
    chunk_count: usize,
    embedding_dimension: u64,
    relative_path: &str,
) -> Result<usize> {
    let dimension = usize::try_from(embedding_dimension)
        .context("code embedding dimension does not fit the platform usize")?;
    chunk_count
        .checked_mul(dimension)
        .and_then(|values| values.checked_mul(std::mem::size_of::<f32>()))
        .ok_or_else(|| anyhow!("code embedding vector byte estimate overflow for {relative_path}"))
}

fn ensure_code_index_embedding_budget(
    chunk_count: usize,
    embedding_dimension: u64,
    relative_path: &str,
) -> Result<()> {
    let vector_bytes =
        code_index_embedding_vector_bytes(chunk_count, embedding_dimension, relative_path)?;
    if chunk_count > MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT
        || vector_bytes > MAX_CODE_INDEX_EMBEDDING_VECTOR_BYTES
    {
        bail!(
            "code document {relative_path} exceeds the per-document embedding budget: chunks={chunk_count} (max={MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT}), estimated_vector_bytes={vector_bytes} (max={MAX_CODE_INDEX_EMBEDDING_VECTOR_BYTES})"
        );
    }
    Ok(())
}

fn code_index_memory_estimate_bytes(source_size_bytes: u64) -> u64 {
    source_size_bytes
        .max(1)
        .saturating_mul(CODE_INDEX_MEMORY_MULTIPLIER)
}

fn code_index_source_read_reservation_bytes(source_size_bytes: u64) -> u64 {
    code_index_memory_estimate_bytes(source_size_bytes)
        .saturating_add(CODE_INDEX_SOURCE_READ_BUFFER_BYTES)
}

fn code_index_file_memory_reservation_bytes(
    source_size_bytes: u64,
    measured_analysis_peak_delta_bytes: Option<u64>,
    vector_bytes: u64,
) -> u64 {
    code_index_memory_estimate_bytes(source_size_bytes)
        .max(measured_analysis_peak_delta_bytes.unwrap_or_default())
        .saturating_add(vector_bytes)
}

#[derive(Debug, Default)]
struct DynamicMemoryBudgetState {
    enforced: bool,
    capacity_bytes: u64,
    used_bytes: u64,
    unknown_model_reservations: u64,
    valid_until_epoch_ms: u64,
}

#[derive(Debug, Default)]
struct DynamicMemoryBudget {
    state: Mutex<DynamicMemoryBudgetState>,
    changed: Notify,
}

struct CodeIndexMemoryPermit {
    budget: Option<Arc<DynamicMemoryBudget>>,
    reserved_bytes: u64,
    blocks_all_admission: bool,
}

impl CodeIndexMemoryPermit {
    fn available_budget_bytes(&self) -> Option<u64> {
        self.budget
            .as_ref()
            .and_then(|budget| budget.available_bytes())
    }

    fn resize_to(&mut self, reserved_bytes: u64) -> Result<()> {
        let Some(budget) = self.budget.as_ref() else {
            return Ok(());
        };
        let mut state = budget
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if reserved_bytes < self.reserved_bytes {
            let released_bytes = self.reserved_bytes.saturating_sub(reserved_bytes);
            state.used_bytes = state.used_bytes.saturating_sub(released_bytes);
            self.reserved_bytes = reserved_bytes;
            drop(state);
            if released_bytes > 0 {
                budget.changed.notify_waiters();
            }
            return Ok(());
        }
        if reserved_bytes == self.reserved_bytes {
            if state.enforced
                && (current_epoch_ms() >= state.valid_until_epoch_ms
                    || reserved_bytes > state.capacity_bytes
                    || state.used_bytes > state.capacity_bytes)
            {
                return Err(ResourceGovernorAdmissionClosed {
                    reason: "existing file working-set reservation exceeds the current valid Resource Governor capacity".into(),
                }
                .into());
            }
            return Ok(());
        }
        if state.enforced && current_epoch_ms() >= state.valid_until_epoch_ms {
            return Err(ResourceGovernorAdmissionClosed {
                reason: "Resource Governor memory budget snapshot expired during file analysis"
                    .into(),
            }
            .into());
        }
        if state.enforced && state.unknown_model_reservations > 0 {
            return Err(ResourceGovernorAdmissionClosed {
                reason: "unprofiled embedding model work remains in flight; file working-set growth remains blocked until a fresh resource sample accounts for it".into(),
            }
            .into());
        }
        let additional_bytes = reserved_bytes.saturating_sub(self.reserved_bytes);
        if state.enforced
            && (reserved_bytes > state.capacity_bytes
                || state.used_bytes.saturating_add(additional_bytes) > state.capacity_bytes)
        {
            return Err(ResourceGovernorAdmissionClosed {
                reason: format!(
                    "file working-set reservation cannot grow to {reserved_bytes} bytes with current capacity={} and used={} bytes",
                    state.capacity_bytes, state.used_bytes
                ),
            }
            .into());
        }
        state.used_bytes = state.used_bytes.saturating_add(additional_bytes);
        self.reserved_bytes = reserved_bytes;
        drop(state);
        Ok(())
    }
}

fn reserve_tree_sitter_preflight(
    memory_permit: &mut CodeIndexMemoryPermit,
    source_size_bytes: u64,
    preflight: Option<syntax::SyntaxPreflightContext>,
    enforcement_enabled: bool,
) -> bool {
    let Some(estimated_working_set_bytes) =
        preflight.and_then(|context| context.estimated_working_set_bytes)
    else {
        return enforcement_enabled;
    };
    let required =
        code_index_memory_estimate_bytes(source_size_bytes).max(estimated_working_set_bytes);
    memory_permit.resize_to(required).is_err()
}

fn reserve_observed_tree_sitter_growth(
    memory_permit: &mut CodeIndexMemoryPermit,
    source_size_bytes: u64,
    memory_before_analysis: Option<(u64, u64)>,
) -> bool {
    let Some(reading) = process_memory_readings() else {
        return true;
    };
    let observed_delta =
        process_memory_delta(memory_before_analysis, Some(reading)).unwrap_or_default();
    let required = memory_permit
        .reserved_bytes
        .max(code_index_memory_estimate_bytes(source_size_bytes))
        .max(observed_delta);
    memory_permit.resize_to(required).is_err()
}

fn reject_unprofiled_ast_if_enforced(
    memory_permit: &CodeIndexMemoryPermit,
    preflight_has_estimate: bool,
) -> bool {
    memory_permit.available_budget_bytes().is_some() && !preflight_has_estimate
}

impl Drop for CodeIndexMemoryPermit {
    fn drop(&mut self) {
        let Some(budget) = self.budget.as_ref() else {
            return;
        };
        let mut state = budget
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if self.blocks_all_admission {
            state.unknown_model_reservations = state.unknown_model_reservations.saturating_sub(1);
        } else {
            state.used_bytes = state.used_bytes.saturating_sub(self.reserved_bytes);
        }
        drop(state);
        budget.changed.notify_waiters();
    }
}

struct PendingModelWorkPermit {
    completed_at_epoch_ms: u64,
    _permit: CodeIndexMemoryPermit,
}

#[derive(Default)]
struct PendingModelWorkPermitQueue {
    permits: Mutex<Vec<PendingModelWorkPermit>>,
}

impl PendingModelWorkPermitQueue {
    fn enqueue(&self, completed_at_epoch_ms: u64, permit: CodeIndexMemoryPermit) {
        self.permits
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(PendingModelWorkPermit {
                completed_at_epoch_ms,
                _permit: permit,
            });
    }

    fn reconcile(&self, sample_captured_at_epoch_ms: u64, sample_valid_until_epoch_ms: u64) {
        if sample_captured_at_epoch_ms == 0
            || sample_valid_until_epoch_ms <= sample_captured_at_epoch_ms
        {
            return;
        }
        let released = {
            let mut pending = self
                .permits
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut retained = Vec::with_capacity(pending.len());
            let mut released = Vec::new();
            for entry in pending.drain(..) {
                if sample_captured_at_epoch_ms > entry.completed_at_epoch_ms {
                    released.push(entry);
                } else {
                    retained.push(entry);
                }
            }
            *pending = retained;
            released
        };
        // Drop RAII permits outside the queue lock: permit drop acquires the shared ledger lock.
        drop(released);
    }

    #[cfg(test)]
    fn pending_count(&self) -> usize {
        self.permits
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    #[cfg(test)]
    fn first_completion_epoch_ms(&self) -> Option<u64> {
        self.permits
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .first()
            .map(|entry| entry.completed_at_epoch_ms)
    }
}

static PENDING_CODE_EMBEDDER_MODEL_WORK_PERMITS: OnceLock<Arc<PendingModelWorkPermitQueue>> =
    OnceLock::new();

struct ModelWorkPermitGuard {
    permit: Option<CodeIndexMemoryPermit>,
    pending: Arc<PendingModelWorkPermitQueue>,
}

impl ModelWorkPermitGuard {
    fn new(permit: CodeIndexMemoryPermit) -> Self {
        Self {
            permit: Some(permit),
            pending: Arc::clone(
                PENDING_CODE_EMBEDDER_MODEL_WORK_PERMITS
                    .get_or_init(|| Arc::new(PendingModelWorkPermitQueue::default())),
            ),
        }
    }

    #[cfg(test)]
    fn with_queue(
        permit: CodeIndexMemoryPermit,
        pending: Arc<PendingModelWorkPermitQueue>,
    ) -> Self {
        Self {
            permit: Some(permit),
            pending,
        }
    }
}

impl Drop for ModelWorkPermitGuard {
    fn drop(&mut self) {
        if let Some(permit) = self.permit.take() {
            self.pending.enqueue(current_epoch_ms(), permit);
        }
    }
}

pub(crate) fn reconcile_pending_code_embedder_model_work_permits(
    sample_captured_at_epoch_ms: u64,
    sample_valid_until_epoch_ms: u64,
) {
    PENDING_CODE_EMBEDDER_MODEL_WORK_PERMITS
        .get_or_init(|| Arc::new(PendingModelWorkPermitQueue::default()))
        .reconcile(sample_captured_at_epoch_ms, sample_valid_until_epoch_ms);
}

impl DynamicMemoryBudget {
    fn available_bytes(&self) -> Option<u64> {
        let state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.enforced.then(|| {
            if state.unknown_model_reservations > 0
                || current_epoch_ms() >= state.valid_until_epoch_ms
            {
                0
            } else {
                state.capacity_bytes.saturating_sub(state.used_bytes)
            }
        })
    }

    fn try_acquire_bytes(
        self: &Arc<Self>,
        reserved_bytes: u64,
    ) -> Result<Option<CodeIndexMemoryPermit>> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !state.enforced {
            state.used_bytes = state.used_bytes.saturating_add(reserved_bytes);
            return Ok(Some(CodeIndexMemoryPermit {
                budget: Some(Arc::clone(self)),
                reserved_bytes,
                blocks_all_admission: false,
            }));
        }
        if current_epoch_ms() >= state.valid_until_epoch_ms {
            return Err(ResourceGovernorAdmissionClosed {
                reason: "Resource Governor memory budget snapshot expired before batch admission"
                    .into(),
            }
            .into());
        }
        if state.unknown_model_reservations > 0 {
            return Ok(None);
        }
        if reserved_bytes > state.capacity_bytes {
            return Err(ResourceGovernorAdmissionClosed {
                reason: format!(
                    "embedding batch working-set estimate ({reserved_bytes} bytes) exceeds current memory capacity ({} bytes)",
                    state.capacity_bytes
                ),
            }
            .into());
        }
        if state.used_bytes.saturating_add(reserved_bytes) > state.capacity_bytes {
            return Ok(None);
        }
        state.used_bytes = state.used_bytes.saturating_add(reserved_bytes);
        Ok(Some(CodeIndexMemoryPermit {
            budget: Some(Arc::clone(self)),
            reserved_bytes,
            blocks_all_admission: false,
        }))
    }

    fn try_acquire_unknown_model_work(self: &Arc<Self>) -> Result<CodeIndexMemoryPermit> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.enforced {
            return Err(ResourceGovernorAdmissionClosed {
                reason: "cannot run an embedding model operation without a qualified cold-load/first-inference memory profile while Resource Governor enforcement is active".into(),
            }
            .into());
        }
        state.unknown_model_reservations = state.unknown_model_reservations.saturating_add(1);
        Ok(CodeIndexMemoryPermit {
            budget: Some(Arc::clone(self)),
            reserved_bytes: 0,
            blocks_all_admission: true,
        })
    }

    fn update(&self, enforced: bool, capacity_bytes: Option<u64>, valid_until_epoch_ms: u64) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.enforced = enforced;
        state.capacity_bytes = if enforced {
            capacity_bytes.unwrap_or_default()
        } else {
            u64::MAX
        };
        state.valid_until_epoch_ms = valid_until_epoch_ms;
        drop(state);
        self.changed.notify_waiters();
    }

    async fn acquire(self: &Arc<Self>, source_size_bytes: u64) -> Result<CodeIndexMemoryPermit> {
        let reserved_bytes = code_index_memory_estimate_bytes(source_size_bytes);
        loop {
            let notified = self.changed.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            {
                let mut state = self
                    .state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if !state.enforced {
                    state.used_bytes = state.used_bytes.saturating_add(reserved_bytes);
                    return Ok(CodeIndexMemoryPermit {
                        budget: Some(Arc::clone(self)),
                        reserved_bytes,
                        blocks_all_admission: false,
                    });
                }
                if current_epoch_ms() >= state.valid_until_epoch_ms {
                    return Err(ResourceGovernorAdmissionClosed {
                        reason:
                            "Resource Governor memory budget snapshot expired before file admission"
                                .into(),
                    }
                    .into());
                }
                if reserved_bytes > state.capacity_bytes {
                    return Err(ResourceGovernorAdmissionClosed {
                        reason: format!(
                            "file working-set estimate ({reserved_bytes} bytes) exceeds current memory budget ({} bytes)",
                            state.capacity_bytes
                        ),
                    }
                    .into());
                }
                if state.unknown_model_reservations == 0
                    && state.used_bytes.saturating_add(reserved_bytes) <= state.capacity_bytes
                {
                    state.used_bytes = state.used_bytes.saturating_add(reserved_bytes);
                    return Ok(CodeIndexMemoryPermit {
                        budget: Some(Arc::clone(self)),
                        reserved_bytes,
                        blocks_all_admission: false,
                    });
                }
            }
            notified.await;
        }
    }
}

pub(crate) fn update_code_index_memory_budget(
    enforced: bool,
    capacity_bytes: Option<u64>,
    valid_until_epoch_ms: u64,
) {
    let budget = Arc::clone(
        CODE_INDEX_MEMORY_BUDGET.get_or_init(|| Arc::new(DynamicMemoryBudget::default())),
    );
    budget.update(enforced, capacity_bytes, valid_until_epoch_ms);
}

async fn acquire_code_index_memory_permit(source_size_bytes: u64) -> Result<CodeIndexMemoryPermit> {
    let budget = Arc::clone(
        CODE_INDEX_MEMORY_BUDGET.get_or_init(|| Arc::new(DynamicMemoryBudget::default())),
    );
    budget.acquire(source_size_bytes).await
}

fn available_code_index_memory_bytes() -> Option<u64> {
    CODE_INDEX_MEMORY_BUDGET
        .get()
        .and_then(|budget| budget.available_bytes())
}

fn try_acquire_code_index_memory_bytes(
    reserved_bytes: u64,
) -> Result<Option<CodeIndexMemoryPermit>> {
    let budget = Arc::clone(
        CODE_INDEX_MEMORY_BUDGET.get_or_init(|| Arc::new(DynamicMemoryBudget::default())),
    );
    budget.try_acquire_bytes(reserved_bytes)
}

fn code_index_snapshot_path_metadata_estimate(relative_path_len: usize) -> usize {
    // Revision map, changed-path list, keep-path list and final stale-cleanup keep list.
    relative_path_len.saturating_mul(4).saturating_add(512)
}

fn ensure_code_index_snapshot_budget(
    file_count: usize,
    estimated_metadata_bytes: usize,
    relative_path: &str,
) -> Result<()> {
    if file_count > MAX_CODE_INDEX_SNAPSHOT_FILES
        || estimated_metadata_bytes > MAX_CODE_INDEX_SNAPSHOT_METADATA_BYTES
    {
        return Err(anyhow!(
            "code-index inventory exceeds its bounded metadata budget at {}; files={} (max={}), estimated_metadata_bytes={} (max={})",
            relative_path,
            file_count,
            MAX_CODE_INDEX_SNAPSHOT_FILES,
            estimated_metadata_bytes,
            MAX_CODE_INDEX_SNAPSHOT_METADATA_BYTES
        ));
    }
    Ok(())
}

fn code_index_document_metadata_matches(
    stored: &postgres::NamespaceDocumentIndexMetadata,
    expected_sha256: &str,
    expected_repo_root: &str,
    expected_absolute_path: &str,
) -> bool {
    stored.file_sha256 == expected_sha256
        && stored.repo_root == expected_repo_root
        && stored.absolute_path == expected_absolute_path
}

async fn append_code_index_snapshot_hash_batch(
    db: &mut Client,
    namespace_id: Uuid,
    edge_cache_path: &Path,
    index_root: &Path,
    project_repo_root: &str,
    project_code: &str,
    namespace_code: &str,
    batch: &mut Vec<(String, u64, String)>,
    source_revisions: &mut BTreeMap<String, CodeIndexSourceRevision>,
    changed_paths: &mut Vec<(String, u64)>,
) -> Result<()> {
    if batch.is_empty() {
        return Ok(());
    }
    let paths = batch
        .iter()
        .map(|(relative_path, _, _)| relative_path.clone())
        .collect::<Vec<_>>();
    let existing_documents =
        postgres::list_namespace_document_index_metadata_for_paths(db, namespace_id, &paths)
            .await?
            .into_iter()
            .map(|document| (document.relative_path.clone(), document))
            .collect::<BTreeMap<_, _>>();
    let cache_revision_inputs = batch
        .iter()
        .map(|(relative_path, _, sha256)| (relative_path.clone(), sha256.clone()))
        .collect::<Vec<_>>();
    let cache_mismatches = edge_cache::document_revision_mismatches(
        edge_cache_path,
        project_code,
        namespace_code,
        &cache_revision_inputs,
    )?
    .into_iter()
    .collect::<std::collections::BTreeSet<_>>();
    for (relative_path, size_bytes, sha256) in batch.drain(..) {
        source_revisions.insert(
            relative_path.clone(),
            CodeIndexSourceRevision {
                size_bytes,
                sha256: sha256.clone(),
            },
        );
        let expected_absolute_path = index_root.join(&relative_path).display().to_string();
        let stored_document_matches =
            existing_documents
                .get(&relative_path)
                .is_some_and(|stored| {
                    code_index_document_metadata_matches(
                        stored,
                        &sha256,
                        project_repo_root,
                        &expected_absolute_path,
                    )
                });
        if !stored_document_matches || cache_mismatches.contains(&relative_path) {
            changed_paths.push((relative_path, size_bytes));
        }
    }
    Ok(())
}

fn code_index_source_walker(index_root: &Path, policy: &CodeIndexPathPolicy) -> WalkBuilder {
    code_index_source_walker_for_target(index_root, policy, None)
}

/// Build the same policy-aware walker used by inventory scans. When a target is
/// supplied, descend only through its ancestor directories so stale-document
/// revalidation can honor nested .gitignore/.git/info/exclude/global-ignore rules
/// without rescanning every source file in the repository for each deletion.
fn code_index_source_walker_for_target(
    index_root: &Path,
    policy: &CodeIndexPathPolicy,
    target_path: Option<PathBuf>,
) -> WalkBuilder {
    code_index_source_walker_for_targets(
        index_root,
        policy,
        target_path.map(|path| Arc::new(vec![path])),
    )
}

/// Build a policy-aware walker restricted to the union of ancestor branches for
/// a sorted set of explicit source paths. This keeps Git ignore evaluation
/// consistent without starting one filesystem walk per requested file.
fn code_index_source_walker_for_targets(
    index_root: &Path,
    policy: &CodeIndexPathPolicy,
    target_paths: Option<Arc<Vec<PathBuf>>>,
) -> WalkBuilder {
    let filter_root = index_root.to_path_buf();
    let filter_policy = policy.clone();
    let inventory_walk = target_paths.is_none();
    let filter_target_paths = target_paths;
    let mut walker = WalkBuilder::new(index_root);
    walker
        // Global Git excludes are interpreted relative to the indexed worktree,
        // not the maintenance service's process CWD.
        .current_dir(index_root)
        .standard_filters(true)
        .hidden(false)
        .git_ignore(true)
        .git_exclude(true)
        .git_global(true)
        .filter_entry(move |entry| {
            let entry_path = entry.path();
            let target_branch = filter_target_paths.as_ref().is_none_or(|targets| {
                let insertion = targets.partition_point(|target| target.as_path() < entry_path);
                targets.get(insertion).is_some_and(|target| {
                    target.as_path() == entry_path || target.starts_with(entry_path)
                })
            });
            if !target_branch {
                return false;
            }
            let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
            !is_dir
                || !filter_policy
                    .excludes(&filter_root, entry.path(), true)
                    .unwrap_or(true)
        });
    // Deterministic ordering is required for the full inventory snapshot. A
    // targeted stale-path liveness check only needs one path; explicit-path
    // validation walks the union of requested ancestor branches once.
    if inventory_walk {
        walker.sort_by_file_path(|left, right| left.cmp(right));
    }
    walker
}

/// Scan and hash one complete source inventory for reuse across all batches in a full reconcile.
/// Files are traversed deterministically and compared to PostgreSQL and Edge Cache in small
/// pages, avoiding simultaneous whole-repository path and existing-hash vectors during snapshot
/// construction.
pub(crate) async fn build_code_index_snapshot(
    cfg: &AppConfig,
    db: &mut Client,
    args: &crate::cli::IndexProjectArgs,
) -> Result<CodeIndexSnapshot> {
    if args.limit_files.is_some() || args.paths_file.is_some() || !args.incremental {
        return Err(anyhow!(
            "persistent code-index snapshots require an unbounded incremental project inventory"
        ));
    }
    let index_root = canonicalize_existing_dir(&args.path)?;
    let _validated_root = open_directory_path_no_follow(&index_root)?;
    let project = postgres::get_project_by_code(db, &args.code).await?;
    let registered_root = canonicalize_existing_dir(Path::new(&project.repo_root))?;
    if registered_root != index_root {
        return Err(anyhow!(
            "index root {} does not match registered project root {}; refusing cross-root snapshot",
            index_root.display(),
            registered_root.display()
        ));
    }
    if git_checkout_in_progress(&index_root)? {
        return Err(anyhow!(
            "automatic code indexing deferred because a Git worktree mutation lock is present at {}; the prior index is preserved",
            index_root.display()
        ));
    }
    let namespace = postgres::ensure_namespace(
        db,
        project.project_id,
        &args.namespace,
        Some(&args.namespace),
        &cfg.default_retrieval_mode,
    )
    .await?;
    let edge_cache_path = edge_cache::ensure(&cfg.edge_cache_path)?;
    let path_policy = load_code_index_path_policy(&index_root)?;
    let walker = code_index_source_walker(&index_root, &path_policy);
    let mut batch = Vec::with_capacity(CODE_INDEX_SNAPSHOT_HASH_BATCH_SIZE);
    let mut changed_paths = Vec::new();
    let mut source_revisions = BTreeMap::new();
    let mut snapshot_file_count = 0usize;
    let mut estimated_metadata_bytes = 0usize;
    for entry in walker.build() {
        let entry = entry.with_context(|| {
            format!(
                "incomplete source inventory while scanning {}; refusing to reconcile the existing index",
                index_root.display()
            )
        })?;
        if !entry
            .file_type()
            .map(|kind| kind.is_file())
            .unwrap_or(false)
        {
            continue;
        }
        let file = entry.into_path();
        if path_policy.excludes(&index_root, &file, false)? || detect(&file).is_none() {
            continue;
        }
        // Hash through the root-confined descriptor opener. A path-based stat
        // here would follow a swapped parent symlink before the safe open below.
        let relative_path = relative_source_path_string(&index_root, &file)?;
        snapshot_file_count = snapshot_file_count.saturating_add(1);
        // Account for the maximum simultaneous path copies: the revision map,
        // changed-path list, keep-path list and final stale-cleanup keep list,
        // plus the digest, BTreeMap node/key overhead and manifest bookkeeping.
        estimated_metadata_bytes = estimated_metadata_bytes.saturating_add(
            code_index_snapshot_path_metadata_estimate(relative_path.len()),
        );
        ensure_code_index_snapshot_budget(
            snapshot_file_count,
            estimated_metadata_bytes,
            &relative_path,
        )?;
        let (current_hash, byte_count) = match hash_file_sha256(&index_root, &file).await {
            Ok(result) => result,
            Err(error) if source_path_is_missing_or_symlink(&error) => continue,
            Err(error) => {
                return Err(error)
                    .with_context(|| format!("failed to hash source file {}", file.display()));
            }
        };
        batch.push((relative_path, byte_count, current_hash));
        if batch.len() >= CODE_INDEX_SNAPSHOT_HASH_BATCH_SIZE {
            append_code_index_snapshot_hash_batch(
                db,
                namespace.namespace_id,
                &edge_cache_path,
                &index_root,
                &project.repo_root,
                &project.code,
                &namespace.code,
                &mut batch,
                &mut source_revisions,
                &mut changed_paths,
            )
            .await?;
        }
    }
    append_code_index_snapshot_hash_batch(
        db,
        namespace.namespace_id,
        &edge_cache_path,
        &index_root,
        &project.repo_root,
        &project.code,
        &namespace.code,
        &mut batch,
        &mut source_revisions,
        &mut changed_paths,
    )
    .await?;
    changed_paths.sort_by(|(left_path, left_size), (right_path, right_size)| {
        left_size
            .cmp(right_size)
            .then_with(|| left_path.cmp(right_path))
    });
    Ok(CodeIndexSnapshot {
        root: index_root.display().to_string(),
        project_code: project.code,
        namespace_code: namespace.code,
        path_policy_sha256: path_policy.sha256,
        changed_paths: changed_paths.into_iter().map(|(path, _)| path).collect(),
        source_revisions,
    })
}

/// Compatibility wrapper for tests using a fresh embedder. Production maintenance uses the
/// slot-aware entrypoint below to preserve the model across bounded passes.
#[cfg(test)]
pub(crate) async fn index_project_snapshot_batch(
    cfg: &AppConfig,
    db: &mut Client,
    args: &crate::cli::IndexProjectArgs,
    max_files_per_pass: usize,
    snapshot: &CodeIndexSnapshot,
    start_index: usize,
) -> Result<(IndexingStats, usize, usize, bool)> {
    let mut embedder_slot = CodeEmbedderSlot::default();
    index_project_snapshot_batch_with_embedder_slot(
        cfg,
        db,
        args,
        max_files_per_pass,
        snapshot,
        start_index,
        &mut embedder_slot,
    )
    .await
}

pub(crate) async fn index_project_snapshot_batch_with_embedder_slot(
    cfg: &AppConfig,
    db: &mut Client,
    args: &crate::cli::IndexProjectArgs,
    max_files_per_pass: usize,
    snapshot: &CodeIndexSnapshot,
    start_index: usize,
    embedder_slot: &mut CodeEmbedderSlot,
) -> Result<(IndexingStats, usize, usize, bool)> {
    if max_files_per_pass == 0 {
        return Err(anyhow!("max_files_per_pass must be greater than zero"));
    }
    let index_root = canonicalize_existing_dir(&args.path)?;
    let _validated_root = open_directory_path_no_follow(&index_root)?;
    if snapshot.root != index_root.display().to_string()
        || snapshot.project_code != args.code
        || snapshot.namespace_code != args.namespace
    {
        return Err(anyhow!(
            "persisted code-index snapshot identity does not match {}/{} at {}",
            args.code,
            args.namespace,
            index_root.display()
        ));
    }
    validate_code_index_snapshot(snapshot, &index_root)?;
    if start_index > snapshot.changed_paths.len() {
        return Err(anyhow!(
            "persisted code-index cursor {} exceeds snapshot length {}",
            start_index,
            snapshot.changed_paths.len()
        ));
    }
    let (end_index, isolated_large_file) = bounded_snapshot_batch_end(
        &index_root,
        &snapshot.changed_paths,
        start_index,
        max_files_per_pass,
    )?;
    let batch_paths = &snapshot.changed_paths[start_index..end_index];
    let pending_after_batch = snapshot.changed_paths.len().saturating_sub(end_index);
    let consumed = end_index.saturating_sub(start_index);
    let (stats, _, _) = index_project_with_batch_limit(
        cfg,
        db,
        args,
        Some(max_files_per_pass),
        Some((snapshot, batch_paths, pending_after_batch)),
        embedder_slot,
    )
    .await?;
    Ok((stats, pending_after_batch, consumed, isolated_large_file))
}

async fn index_project_with_batch_limit(
    cfg: &AppConfig,
    db: &mut Client,
    args: &crate::cli::IndexProjectArgs,
    max_files_per_pass: Option<usize>,
    precomputed_batch: Option<(&CodeIndexSnapshot, &[String], usize)>,
    embedder_slot: &mut CodeEmbedderSlot,
) -> Result<(IndexingStats, usize, bool)> {
    // The dedicated code-index role is optional during migration, but once its DSN
    // is configured every code-index read/write in this pipeline uses it. A strict
    // deployment can set AMI_REQUIRE_INDEXER_POSTGRES_DSN=1 to forbid admin fallback.
    let mut dedicated_writer_db = postgres::connect_indexer_writer_if_configured().await?;
    let db: &mut Client = dedicated_writer_db.as_mut().unwrap_or(db);
    let started = Instant::now();
    let index_root = canonicalize_existing_dir(&args.path)?;
    let _validated_root = open_directory_path_no_follow(&index_root)?;
    let path_policy = load_code_index_path_policy(&index_root)?;
    if let Some((snapshot, _, _)) = precomputed_batch
        && snapshot.path_policy_sha256 != path_policy.sha256
    {
        return Err(SourcePathPolicyChanged {
            expected_sha256: snapshot.path_policy_sha256.clone(),
            observed_sha256: path_policy.sha256,
        }
        .into());
    }
    let project = postgres::get_project_by_code(db, &args.code).await?;
    let registered_root = canonicalize_existing_dir(Path::new(&project.repo_root))?;
    if registered_root != index_root {
        return Err(anyhow!(
            "index root {} does not match registered project root {}; refusing cross-root index mutation",
            index_root.display(),
            registered_root.display()
        ));
    }
    if git_checkout_in_progress(&index_root)? {
        return Err(anyhow!(
            "automatic code indexing deferred because a Git worktree mutation lock is present at {}; the prior index is preserved",
            index_root.display()
        ));
    }
    let namespace = postgres::ensure_namespace(
        db,
        project.project_id,
        &args.namespace,
        Some(&args.namespace),
        &cfg.default_retrieval_mode,
    )
    .await?;
    let git_commit_sha = resolve_git_commit(&project.repo_root).await.ok();
    let full_inventory =
        precomputed_batch.is_some() || (args.limit_files.is_none() && args.paths_file.is_none());
    let mut manual_files = if precomputed_batch.is_none() && args.incremental {
        Some(collect_files(
            &index_root,
            args.limit_files,
            args.paths_file.as_deref(),
        )?)
    } else {
        None
    };
    let existing_documents = if args.incremental {
        let documents = if let Some((_, batch_paths, _)) = precomputed_batch {
            postgres::list_namespace_document_index_metadata_for_paths(
                db,
                namespace.namespace_id,
                batch_paths,
            )
            .await?
        } else {
            let files = manual_files
                .as_ref()
                .ok_or_else(|| anyhow!("manual incremental inventory was not prepared"))?;
            let paths = files
                .iter()
                .map(|file| relative_source_path_string(&index_root, file))
                .collect::<Result<Vec<_>>>()?;
            postgres::list_namespace_document_index_metadata_for_paths(
                db,
                namespace.namespace_id,
                &paths,
            )
            .await?
        };
        documents
            .into_iter()
            .map(|document| (document.relative_path.clone(), document))
            .collect::<BTreeMap<_, _>>()
    } else {
        BTreeMap::new()
    };
    let mut isolated_large_file = false;
    let (keep_paths, files_to_index, pending_files, cache_repair_files) = if let Some((
        snapshot,
        batch_paths,
        pending,
    )) = precomputed_batch
    {
        if snapshot.root != index_root.display().to_string()
            || snapshot.project_code != args.code
            || snapshot.namespace_code != args.namespace
        {
            return Err(anyhow!(
                "persisted code-index snapshot identity changed during indexing"
            ));
        }
        let mut files_to_index = Vec::with_capacity(batch_paths.len());
        let mut cache_repair_files = Vec::new();
        for relative_path in batch_paths {
            let file = index_root.join(relative_path);
            if path_policy.excludes(&index_root, &file, false)? || detect(&file).is_none() {
                continue;
            }
            let (current_hash, current_size) = match hash_file_sha256(&index_root, &file).await {
                Ok(result) => result,
                Err(error) if source_path_is_missing_or_symlink(&error) => {
                    continue;
                }
                Err(error) => {
                    return Err(error).with_context(|| {
                        format!("failed to hash snapshotted source file {}", file.display())
                    });
                }
            };
            let expected = snapshot.source_revisions.get(relative_path).ok_or_else(|| {
                    anyhow!("persisted code-index snapshot is missing source identity for {relative_path}")
                })?;
            if expected.size_bytes != current_size || expected.sha256 != current_hash {
                return Err(SourceRevisionChanged {
                    relative_path: relative_path.clone(),
                    expected_size_bytes: expected.size_bytes,
                    observed_size_bytes: current_size,
                    expected_sha256: expected.sha256.clone(),
                    observed_sha256: current_hash,
                }
                .into());
            }
            let expected_absolute_path = file.display().to_string();
            if existing_documents.get(relative_path).is_some_and(|stored| {
                code_index_document_metadata_matches(
                    stored,
                    &current_hash,
                    &project.repo_root,
                    &expected_absolute_path,
                )
            }) {
                cache_repair_files.push((file, relative_path.clone(), current_hash, current_size));
                continue;
            }
            files_to_index.push(file);
        }
        (Vec::new(), files_to_index, pending, cache_repair_files)
    } else {
        let files = match manual_files.take() {
            Some(files) => files,
            None => collect_files(&index_root, args.limit_files, args.paths_file.as_deref())?,
        };
        let mut keep_paths = Vec::with_capacity(files.len());
        let mut files_to_index = Vec::with_capacity(files.len());
        let mut cache_repair_files = Vec::new();
        for file in files {
            let relative_path = relative_source_path_string(&index_root, &file)?;
            keep_paths.push(relative_path.clone());
            let file_size = if args.incremental {
                let (current_hash, byte_count) = hash_file_sha256(&index_root, &file)
                    .await
                    .with_context(|| format!("failed to hash source file {}", file.display()))?;
                let expected_absolute_path = file.display().to_string();
                if existing_documents
                    .get(&relative_path)
                    .is_some_and(|stored| {
                        code_index_document_metadata_matches(
                            stored,
                            &current_hash,
                            &project.repo_root,
                            &expected_absolute_path,
                        )
                    })
                {
                    cache_repair_files.push((file, relative_path, current_hash, byte_count));
                    continue;
                }
                byte_count
            } else if max_files_per_pass.is_some() {
                let opened = match open_regular_source_file_no_follow(&index_root, &file).await {
                    Ok(opened) => opened,
                    Err(error) if source_path_is_missing_or_symlink(&error) => continue,
                    Err(error) => return Err(error),
                };
                opened.metadata().await?.len()
            } else {
                0
            };
            files_to_index.push((file, file_size));
        }
        if max_files_per_pass.is_some() {
            // Give small changed files an earlier turn in automatic catch-up. This lets the
            // rotating project scheduler make useful progress before a large file consumes CPU.
            files_to_index.sort_by(|(left_path, left_size), (right_path, right_size)| {
                left_size
                    .cmp(right_size)
                    .then_with(|| left_path.cmp(right_path))
            });
        }
        let pending = if let Some(limit) = max_files_per_pass {
            let sizes = files_to_index
                .iter()
                .map(|(_, size)| *size)
                .collect::<Vec<_>>();
            let (end, isolated) = bounded_file_size_batch_end(&sizes, limit);
            isolated_large_file = isolated;
            let pending = files_to_index.len().saturating_sub(end);
            files_to_index.truncate(end);
            pending
        } else {
            0
        };
        (
            keep_paths,
            files_to_index.into_iter().map(|(path, _)| path).collect(),
            pending,
            cache_repair_files,
        )
    };
    let batch_file_count = files_to_index.len();
    // A partial batch must not delete stale records: another changed file may still be pending,
    // and the complete source inventory is reconciled only once all changed files are indexed.
    let reconcile_stale_documents = full_inventory && pending_files == 0;
    let qdrant_client =
        if !args.skip_embeddings && (!files_to_index.is_empty() || reconcile_stale_documents) {
            Some(qdrant::connect(cfg)?)
        } else {
            None
        };
    let edge_cache_path = edge_cache::ensure(&cfg.edge_cache_path)?;
    let mut edge_cache_candidate_paths = files_to_index.clone();
    edge_cache_candidate_paths.extend(
        cache_repair_files
            .iter()
            .map(|(file, _, _, _)| file.clone()),
    );
    let skip_edge_cache_writes =
        should_skip_edge_cache_documents(args, &edge_cache_candidate_paths);
    if !skip_edge_cache_writes {
        for (file, relative_path, expected_hash, expected_size) in cache_repair_files {
            embedder_slot.ensure_resource_admission_open()?;
            repair_edge_cache_document_if_revision_mismatch_under_registered_root(
                db,
                project.project_id,
                &project.repo_root,
                &edge_cache_path,
                &index_root,
                &file,
                &project.code,
                &namespace.code,
                &relative_path,
                &expected_hash,
                expected_size,
                &path_policy.sha256,
            )
            .await?;
        }
        ensure_code_index_path_policy_revision(&index_root, &path_policy.sha256)
            .context("code-index path policy changed during Edge Cache repair pass")?;
    }
    let mut files_indexed = 0usize;
    let mut ast_eligible_files = 0usize;
    let mut files_with_ast = 0usize;
    let mut files_with_lexical_fallback = 0usize;
    let mut files_without_ast_support = 0usize;
    let mut symbols_written = 0usize;
    let mut chunks_written = 0usize;
    let mut vector_points_written = 0usize;
    let mut total_bytes = 0_i64;
    let mut language_breakdown = BTreeMap::<String, usize>::new();
    let mut files_processed = 0usize;

    for file in files_to_index {
        embedder_slot.ensure_resource_admission_open()?;
        let _relative_path = relative_source_path_string(&index_root, &file)?;
        // Acquire process-wide weighted admission before reading/analysing the source.
        // The permit remains owned by the locked-file context through Qdrant/PG publication.
        let opened_source = match open_regular_source_file_no_follow(&index_root, &file).await {
            Ok(opened) => opened,
            Err(error) if source_path_is_missing_or_symlink(&error) => continue,
            Err(error) => return Err(error),
        };
        let source_metadata = opened_source.metadata().await?;
        let source_size = source_metadata.len();
        drop(opened_source);
        ensure_supported_source_size(&file, source_size)?;
        let mut memory_permit = acquire_code_index_memory_permit(source_size).await?;
        let analyze_started = Instant::now();
        let memory_before_analysis = process_memory_readings();
        let expected_revision = precomputed_batch
            .and_then(|(snapshot, _, _)| snapshot.source_revisions.get(&_relative_path));
        let mut ast_preflight_has_estimate = false;
        let mut ast_admission_cancelled = false;
        let mut reserve_source_read_growth = |observed_size_bytes| {
            memory_permit.resize_to(code_index_source_read_reservation_bytes(
                observed_size_bytes,
            ))
        };
        let source_read_result = read_source_file_with_memory_guard(
            &index_root,
            &file,
            Some(&mut reserve_source_read_growth),
        )
        .await;
        drop(reserve_source_read_growth);
        let source_bytes = source_read_result.with_context(|| {
            format!(
                "failed to read {} within its Resource Governor memory reservation",
                file.display()
            )
        })?;
        // Use the bytes actually read for every subsequent AST/source-relative resize;
        // the earlier inventory metadata may have become stale before the open/read.
        let source_size = source_bytes.len() as u64;
        let mut analysis_memory_guard =
            |phase: syntax::SyntaxProgressPhase,
             preflight: Option<syntax::SyntaxPreflightContext>| {
                // In observe-only mode, preserve the current analysis path. Once enforcement
                // is active, reserve an empirically calibrated source-shape estimate before
                // entering Tree-sitter, then reserve newly observed parser/projection growth.
                // A missing calibration or denied growth cancels AST work and lets the existing
                // lexical fallback finish inside the source-relative permit.
                let budget_enforced = memory_permit.available_budget_bytes().is_some();
                if phase == syntax::SyntaxProgressPhase::Preflight {
                    ast_preflight_has_estimate = preflight
                        .and_then(|context| context.estimated_working_set_bytes)
                        .is_some();
                    if reserve_tree_sitter_preflight(
                        &mut memory_permit,
                        source_size,
                        preflight,
                        budget_enforced,
                    ) {
                        ast_admission_cancelled = true;
                        return true;
                    }
                    return false;
                }
                if !budget_enforced {
                    return false;
                }
                if reject_unprofiled_ast_if_enforced(&memory_permit, ast_preflight_has_estimate) {
                    ast_admission_cancelled = true;
                    return true;
                }
                if reserve_observed_tree_sitter_growth(
                    &mut memory_permit,
                    source_size,
                    memory_before_analysis,
                ) {
                    ast_admission_cancelled = true;
                    true
                } else {
                    false
                }
            };
        let mut analyzed = analyze_file_from_bytes(
            cfg,
            &index_root,
            &file,
            source_bytes,
            git_commit_sha.as_deref(),
            expected_revision,
            Some(&mut analysis_memory_guard),
        )
        .await?;
        drop(analysis_memory_guard);
        let after_analysis_memory = process_memory_readings();
        let measured_analysis_peak_delta_bytes = if ast_admission_cancelled {
            // A cancelled AST's transient VmHWM is historical. Reserve what remains
            // resident after lexical fallback; parser scratch retained by the cache is
            // still reflected in RSS. The denied transient peak did not become an AST.
            process_memory_resident_delta(memory_before_analysis, after_analysis_memory)
        } else {
            process_memory_delta(memory_before_analysis, after_analysis_memory)
        };
        let vector_bytes = if args.skip_embeddings {
            0
        } else {
            ensure_code_index_embedding_budget(
                analyzed.chunk_blueprints.len(),
                cfg.qdrant_code_dim,
                &analyzed.relative_path,
            )?;
            u64::try_from(code_index_embedding_vector_bytes(
                analyzed.chunk_blueprints.len(),
                cfg.qdrant_code_dim,
                &analyzed.relative_path,
            )?)
            .context("code embedding vector byte estimate does not fit u64")?
        };
        // Reconcile the structural estimate with the actual process peak observed during
        // analysis, then reserve exact vector payload separately before inference. The same
        // permit remains held through publication. A larger measured peak is fail-closed if
        // it cannot fit the current shared budget.
        let analyzed_source_bytes = analyzed.byte_count.max(0) as u64;
        let reserved_file_working_set_bytes = code_index_file_memory_reservation_bytes(
            analyzed_source_bytes,
            measured_analysis_peak_delta_bytes,
            vector_bytes,
        );
        // This is the first point where the preflight AST reservation may shrink:
        // analyze_file has returned and the per-file Tree is no longer in use. The
        // retained parser cache and AnalyzedFile payload are still reflected by RSS
        // and the source-relative floor, and exact vector bytes remain reserved below.
        memory_permit.resize_to(reserved_file_working_set_bytes)?;
        postgres::observability_profile_log(
            "index_project.analyze_file",
            analyze_started.elapsed().as_millis(),
            &format!(
                "relative_path={} source_kind={} analysis_mode={} byte_count={} symbols={} chunks={} analysis_peak_delta_bytes={:?} reserved_file_working_set_bytes={}",
                analyzed.relative_path,
                analyzed.source_kind,
                analyzed.analysis_mode,
                analyzed.byte_count,
                analyzed.symbols.len(),
                analyzed.chunk_blueprints.len(),
                measured_analysis_peak_delta_bytes,
                reserved_file_working_set_bytes
            ),
        );
        let advisory_lock_key =
            document_index_advisory_lock_key(namespace.namespace_id, &analyzed.relative_path);
        let advisory_lock_started = Instant::now();
        let progress_relative_path = analyzed.relative_path.clone();
        let progress_chunk_count = analyzed.chunk_blueprints.len();
        let embedded_vectors = if args.skip_embeddings {
            None
        } else {
            Some(embedder_slot.embed_chunks(cfg, &mut analyzed).await?)
        };
        // `AnalyzedFile` owns the full source text plus all chunk strings and symbols. Move it,
        // along with the vector output, into the single-shot advisory-lock closure instead of
        // retaining a second file-sized clone through PostgreSQL/Qdrant publication.
        let file_ctx = IndexProjectLockedFileCtx {
            project: project.clone(),
            namespace: namespace.clone(),
            analyzed,
            git_commit_sha: git_commit_sha.clone(),
            qdrant_client: qdrant_client.clone(),
            embedded_vectors,
            edge_cache_path: edge_cache_path.clone(),
            qdrant_alias_code: cfg.qdrant_alias_code.clone(),
            qdrant_collection_code: cfg.qdrant_collection_code.clone(),
            path_policy_sha256: path_policy.sha256.clone(),
            skip_edge_cache_writes,
            memory_permit,
        };
        let lock_log_relative_path = progress_relative_path.clone();
        let publication_started = Instant::now();
        let file_outcome = postgres::with_postgres_advisory_lock_mut(
            db,
            advisory_lock_key,
            format!(
                "failed to acquire document advisory lock for {}",
                progress_relative_path
            ),
            format!(
                "failed to release document advisory lock for {}",
                progress_relative_path
            ),
            move |db| {
                postgres::observability_profile_log(
                    "index_project.document_update_lock",
                    advisory_lock_started.elapsed().as_millis(),
                    &format!(
                        "relative_path={} advisory_lock_key={}",
                        lock_log_relative_path, advisory_lock_key
                    ),
                );
                Box::pin(index_project_file_under_lock(db, file_ctx))
            },
        )
        .await?;
        let publication_elapsed = publication_started.elapsed();
        embedder_slot.apply_io_pacing(publication_elapsed).await;
        files_indexed += file_outcome.files_indexed_delta;
        ast_eligible_files += file_outcome.ast_eligible_files_delta;
        files_with_ast += file_outcome.files_with_ast_delta;
        files_with_lexical_fallback += file_outcome.files_with_lexical_fallback_delta;
        files_without_ast_support += file_outcome.files_without_ast_support_delta;
        symbols_written += file_outcome.symbols_written_delta;
        chunks_written += file_outcome.chunks_written_delta;
        vector_points_written += file_outcome.vector_points_written_delta;
        total_bytes += file_outcome.total_bytes_delta;
        *language_breakdown
            .entry(file_outcome.language_key)
            .or_default() += 1;
        files_processed += 1;
        if files_processed % 5 == 0 || files_processed == batch_file_count {
            eprintln!(
                "Amai code index progress [{}/{}]: files={}/{} chunks={} vectors={} elapsed_ms={} last_file={} last_file_chunks={}",
                args.code,
                args.namespace,
                files_processed,
                batch_file_count,
                chunks_written,
                vector_points_written,
                started.elapsed().as_millis(),
                progress_relative_path,
                progress_chunk_count
            );
        }
    }

    if reconcile_stale_documents {
        // Stale cleanup is a separate destructive work path (including Qdrant deletion), so
        // direct callers revalidate the canonical policy before entering it and at each page.
        embedder_slot.ensure_resource_admission_open()?;
        // Re-inventory the live tree after this pass has published its changed files. This both
        // revalidates revisions and detects newly-created indexable paths that were absent from
        // the immutable snapshot. Deleted/ignored paths are omitted and become stale candidates.
        let keep_paths_for_cleanup = if let Some((snapshot, _, _)) = precomputed_batch {
            revalidate_snapshot_live_inventory(&index_root, snapshot).await?
        } else {
            keep_paths.clone()
        };
        // Never materialize the complete stale-document set. Fetch and delete in stable
        // keyset pages so a namespace with a very large deleted-file backlog has a fixed
        // database/client working set. relative_path is unique within a namespace.
        const STALE_DOCUMENT_CLEANUP_PAGE_SIZE: i64 = 128;
        let mut after_relative_path = None::<String>;
        loop {
            embedder_slot.ensure_resource_admission_open()?;
            ensure_code_index_path_policy_revision(&index_root, &path_policy.sha256)
                .context("code-index path policy changed before stale-document cleanup page")?;
            let stale_page = postgres::list_namespace_documents_except_paths_page(
                db,
                namespace.namespace_id,
                &keep_paths_for_cleanup,
                after_relative_path.as_deref(),
                STALE_DOCUMENT_CLEANUP_PAGE_SIZE,
            )
            .await?;
            if stale_page.is_empty() {
                break;
            }
            for (document_id, relative_path) in stale_page {
                embedder_slot.ensure_resource_admission_open()?;
                let cleanup_ctx = StaleDocumentCleanupCtx {
                    index_root: index_root.clone(),
                    project_id: project.project_id,
                    namespace_id: namespace.namespace_id,
                    project_code: project.code.clone(),
                    namespace_code: namespace.code.clone(),
                    document_id,
                    relative_path: relative_path.clone(),
                    qdrant_client: qdrant_client.clone(),
                    qdrant_alias_code: cfg.qdrant_alias_code.clone(),
                    qdrant_collection_code: cfg.qdrant_collection_code.clone(),
                    path_policy_sha256: path_policy.sha256.clone(),
                    edge_cache_path: edge_cache_path.clone(),
                };
                let advisory_lock_key =
                    document_index_advisory_lock_key(namespace.namespace_id, &relative_path);
                postgres::with_postgres_advisory_lock_mut(
                    db,
                    advisory_lock_key,
                    format!("failed to acquire stale-document cleanup lock for {relative_path}"),
                    format!("failed to release stale-document cleanup lock for {relative_path}"),
                    move |db| Box::pin(remove_stale_document_under_lock(db, cleanup_ctx)),
                )
                .await?;
                after_relative_path = Some(relative_path);
            }
        }
    }

    embedder_slot.ensure_resource_admission_open()?;
    let touch_project_started = Instant::now();
    postgres::touch_project_updated_at(db, project.project_id).await?;
    postgres::observability_profile_log(
        "index_project.touch_project_updated_at",
        touch_project_started.elapsed().as_millis(),
        &format!(
            "project_code={} namespace_code={}",
            project.code, namespace.code
        ),
    );

    let elapsed_ms = started.elapsed().as_millis();
    let files_per_min = if elapsed_ms == 0 {
        files_indexed as f64 * 60_000.0
    } else {
        files_indexed as f64 * 60_000.0 / elapsed_ms as f64
    };
    let parser_coverage_ratio =
        compute_parser_coverage_ratio(files_with_ast, files_with_lexical_fallback);

    Ok((
        IndexingStats {
            files_indexed,
            ast_eligible_files,
            files_with_ast,
            files_with_lexical_fallback,
            files_without_ast_support,
            symbols_written,
            chunks_written,
            vector_points_written,
            total_bytes,
            elapsed_ms,
            files_per_min,
            parser_coverage_ratio,
            language_breakdown: json!(language_breakdown),
        },
        pending_files,
        isolated_large_file,
    ))
}

/// Open an absolute directory through a root-confined descriptor walk, rejecting every symlink and magic link component.
/// Shared with maintenance state readers so path-based state access uses the same confinement contract.
pub(crate) fn open_directory_path_no_follow(path: &Path) -> Result<fs::File> {
    let relative_path = path
        .strip_prefix("/")
        .map_err(|_| anyhow!("directory path must be absolute: {}", path.display()))?;
    if relative_path.components().any(|component| {
        matches!(
            component,
            std::path::Component::ParentDir | std::path::Component::Prefix(_)
        )
    }) {
        bail!("refusing invalid directory path {}", path.display());
    }
    let filesystem_root = fs::File::open("/")?;
    let path_to_open = if relative_path.as_os_str().is_empty() {
        Path::new(".")
    } else {
        relative_path
    };
    let opened = rustix::fs::openat2(
        filesystem_root.as_fd(),
        path_to_open,
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::DIRECTORY
            | rustix::fs::OFlags::CLOEXEC
            | rustix::fs::OFlags::NOFOLLOW,
        rustix::fs::Mode::empty(),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    )
    .map_err(|error| std::io::Error::from_raw_os_error(error.raw_os_error()))
    .with_context(|| {
        format!(
            "failed to open directory without symlinks: {}",
            path.display()
        )
    })?;
    Ok(fs::File::from(opened))
}

/// Create an absolute directory path one component at a time without following symlinks.
/// The returned descriptor pins the final directory for subsequent descriptor-relative operations.
pub(crate) fn create_directory_path_no_follow(path: &Path, mode: u32) -> Result<fs::File> {
    if path == Path::new("/") {
        bail!("refusing to change permissions on filesystem root");
    }
    let directory = ensure_directory_path_no_follow(path, mode)?;
    rustix::fs::fchmod(directory.as_fd(), rustix::fs::Mode::from_raw_mode(mode))
        .map_err(|error| std::io::Error::from_raw_os_error(error.raw_os_error()))
        .with_context(|| format!("failed to secure directory {}", path.display()))?;
    Ok(directory)
}

fn validate_single_normal_file_name(file_name: &std::ffi::OsStr) -> Result<()> {
    let mut components = Path::new(file_name).components();
    if !matches!(components.next(), Some(std::path::Component::Normal(_)))
        || components.next().is_some()
    {
        bail!("descriptor-relative file operation requires exactly one normal path component");
    }
    Ok(())
}

/// Open or create every directory component without following symlinks; preserve existing modes.
pub(crate) fn ensure_directory_path_no_follow(path: &Path, create_mode: u32) -> Result<fs::File> {
    let relative_path = path
        .strip_prefix("/")
        .map_err(|_| anyhow!("directory path must be absolute: {}", path.display()))?;
    if relative_path.as_os_str().is_empty() {
        return Ok(fs::File::open("/")?);
    }
    let mut directory = fs::File::open("/")?;
    for component in relative_path.components() {
        let std::path::Component::Normal(name) = component else {
            bail!(
                "refusing noncanonical directory path component in {}",
                path.display()
            );
        };
        let component_path = Path::new(name);
        let open_component = || {
            rustix::fs::openat2(
                directory.as_fd(),
                component_path,
                rustix::fs::OFlags::RDONLY
                    | rustix::fs::OFlags::DIRECTORY
                    | rustix::fs::OFlags::CLOEXEC
                    | rustix::fs::OFlags::NOFOLLOW,
                rustix::fs::Mode::empty(),
                rustix::fs::ResolveFlags::BENEATH
                    | rustix::fs::ResolveFlags::NO_SYMLINKS
                    | rustix::fs::ResolveFlags::NO_MAGICLINKS,
            )
        };
        let opened = match open_component() {
            Ok(opened) => opened,
            Err(error) if error == rustix::io::Errno::NOENT => {
                match rustix::fs::mkdirat(
                    directory.as_fd(),
                    component_path,
                    rustix::fs::Mode::from_raw_mode(create_mode),
                ) {
                    Ok(()) => {}
                    Err(error) if error == rustix::io::Errno::EXIST => {}
                    Err(error) => {
                        return Err(anyhow!(std::io::Error::from_raw_os_error(
                            error.raw_os_error()
                        )))
                        .with_context(|| {
                            format!(
                                "failed to create directory component {} under {}",
                                component_path.display(),
                                path.display()
                            )
                        });
                    }
                }
                open_component()
                    .map_err(|error| std::io::Error::from_raw_os_error(error.raw_os_error()))
                    .with_context(|| {
                        format!(
                            "failed to open created directory component {} under {} without symlinks",
                            component_path.display(),
                            path.display()
                        )
                    })?
            }
            Err(error) => {
                return Err(anyhow!(std::io::Error::from_raw_os_error(
                    error.raw_os_error()
                )))
                .with_context(|| {
                    format!(
                        "failed to open directory component {} under {} without symlinks",
                        component_path.display(),
                        path.display()
                    )
                });
            }
        };
        directory = fs::File::from(opened);
    }
    Ok(directory)
}

/// Atomically replace one regular file relative to an already pinned directory descriptor.
pub(crate) fn atomic_write_regular_file_at<F>(
    directory: &fs::File,
    file_name: &std::ffi::OsStr,
    mode: u32,
    write_contents: F,
) -> Result<()>
where
    F: FnOnce(&mut fs::File) -> Result<()>,
{
    validate_single_normal_file_name(file_name)?;
    let temporary_name = std::ffi::OsString::from(format!(
        ".amai-state-{}-{}.tmp",
        std::process::id(),
        Uuid::new_v4()
    ));
    let temporary_path = Path::new(&temporary_name);
    let target_path = Path::new(file_name);
    let mut file = rustix::fs::openat2(
        directory.as_fd(),
        temporary_path,
        rustix::fs::OFlags::WRONLY
            | rustix::fs::OFlags::CREATE
            | rustix::fs::OFlags::EXCL
            | rustix::fs::OFlags::CLOEXEC
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::NONBLOCK,
        rustix::fs::Mode::from_raw_mode(mode),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    )
    .map(fs::File::from)
    .map_err(|error| std::io::Error::from_raw_os_error(error.raw_os_error()))
    .context("failed to create descriptor-relative atomic state temporary file")?;
    let result = (|| -> Result<()> {
        write_contents(&mut file)?;
        file.sync_all()?;
        rustix::fs::renameat(
            directory.as_fd(),
            temporary_path,
            directory.as_fd(),
            target_path,
        )
        .map_err(|error| std::io::Error::from_raw_os_error(error.raw_os_error()))
        .context("failed to publish descriptor-relative atomic state file")?;
        directory.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = rustix::fs::unlinkat(
            directory.as_fd(),
            temporary_path,
            rustix::fs::AtFlags::empty(),
        );
    }
    result
}

/// Read a bounded regular file relative to a pinned directory descriptor without following links.
pub(crate) fn read_bounded_regular_file_at(
    directory: &fs::File,
    file_name: &std::ffi::OsStr,
    display_path: &Path,
    max_bytes: u64,
) -> Result<Option<Vec<u8>>> {
    validate_single_normal_file_name(file_name)?;
    let file = match rustix::fs::openat2(
        directory.as_fd(),
        Path::new(file_name),
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::CLOEXEC
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::NONBLOCK,
        rustix::fs::Mode::empty(),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    ) {
        Ok(opened) => fs::File::from(opened),
        Err(error) if error == rustix::io::Errno::NOENT => return Ok(None),
        Err(error) if error == rustix::io::Errno::LOOP || error == rustix::io::Errno::NOTDIR => {
            eprintln!(
                "Amai bounded file path is not a regular no-symlink file and will be rebuilt or defaulted: {}",
                display_path.display()
            );
            return Ok(None);
        }
        Err(error) => {
            return Err(anyhow!(std::io::Error::from_raw_os_error(
                error.raw_os_error()
            )))
            .with_context(|| {
                format!(
                    "failed to open bounded state without symlinks: {}",
                    display_path.display()
                )
            });
        }
    };
    let metadata = file.metadata()?;
    if !metadata.file_type().is_file() {
        eprintln!(
            "Amai bounded state path is not a regular file and will be rebuilt or defaulted: {}",
            display_path.display()
        );
        return Ok(None);
    }
    let initial_size = metadata.len();
    if initial_size > max_bytes {
        eprintln!(
            "Amai bounded file exceeds its read budget and will be rebuilt or defaulted: path={} size_bytes={} max_bytes={max_bytes}",
            display_path.display(),
            initial_size
        );
        return Ok(None);
    }
    let capacity =
        usize::try_from(initial_size).context("bounded file size exceeds addressable memory")?;
    let mut bytes = Vec::with_capacity(capacity);
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .with_context(|| format!("failed to read bounded file {}", display_path.display()))?;
    if bytes.len() as u64 > max_bytes {
        eprintln!(
            "Amai bounded file grew beyond its read budget and will be rebuilt or defaulted: path={} max_bytes={max_bytes}",
            display_path.display()
        );
        return Ok(None);
    }
    Ok(Some(bytes))
}

pub(crate) fn source_metadata_from_root_handle_no_follow(
    root: &fs::File,
    index_root: &Path,
    relative_path: &Path,
) -> Result<Option<fs::Metadata>> {
    let relative_text = relative_path.to_str().ok_or_else(|| {
        anyhow!(
            "source metadata path is not valid UTF-8: {}",
            relative_path.display()
        )
    })?;
    if !is_canonical_relative_source_path(relative_text) {
        bail!(
            "refusing noncanonical source metadata path: {}",
            relative_path.display()
        );
    }
    let opened = match rustix::fs::openat2(
        root.as_fd(),
        relative_path,
        rustix::fs::OFlags::PATH | rustix::fs::OFlags::CLOEXEC | rustix::fs::OFlags::NOFOLLOW,
        rustix::fs::Mode::empty(),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    ) {
        Ok(file) => file,
        Err(error)
            if error == rustix::io::Errno::NOENT
                || error == rustix::io::Errno::LOOP
                || error == rustix::io::Errno::NOTDIR =>
        {
            return Ok(None);
        }
        Err(error) => {
            return Err(anyhow!(
                "failed to inspect source path with root-confined no-symlink resolution {}: {error}",
                index_root.join(relative_path).display()
            ));
        }
    };
    let file = fs::File::from(opened);
    let metadata = file.metadata()?;
    Ok(metadata.file_type().is_file().then_some(metadata))
}

fn source_metadata_relative_no_follow(
    index_root: &Path,
    relative_path: &Path,
) -> Result<Option<fs::Metadata>> {
    let root = open_directory_path_no_follow(index_root)?;
    source_metadata_from_root_handle_no_follow(&root, index_root, relative_path)
}

fn stale_document_path_is_regular_file(index_root: &Path, relative_path: &Path) -> Result<bool> {
    Ok(source_metadata_relative_no_follow(index_root, relative_path)?.is_some())
}

fn source_path_is_indexable_with_policy(
    index_root: &Path,
    relative_path: &Path,
    policy: &CodeIndexPathPolicy,
) -> Result<bool> {
    let relative_text = relative_path.to_str().ok_or_else(|| {
        anyhow!(
            "source path is not valid UTF-8: {}",
            relative_path.display()
        )
    })?;
    if !is_canonical_relative_source_path(relative_text) {
        return Ok(false);
    }
    let absolute_path = index_root.join(relative_path);
    if policy.excludes(index_root, &absolute_path, false)? || detect(&absolute_path).is_none() {
        return Ok(false);
    }
    if !stale_document_path_is_regular_file(index_root, relative_path)? {
        return Ok(false);
    }
    // Inventory traversal applies both Amai's explicit path policy and Git's
    // standard ignore sources. Reuse that exact walker semantics here: otherwise
    // a path newly excluded by a nested .gitignore (or Git exclude/global ignore)
    // would be omitted from the keep-set but then incorrectly preserved by this
    // second liveness check.
    for entry in
        code_index_source_walker_for_target(index_root, policy, Some(absolute_path.clone())).build()
    {
        let entry = entry.with_context(|| {
            format!(
                "failed to revalidate Git ignore policy for stale source path {}",
                relative_path.display()
            )
        })?;
        if entry.path() == absolute_path
            && entry
                .file_type()
                .is_some_and(|file_type| file_type.is_file())
        {
            // Re-open through the descriptor-relative no-follow path after the
            // walker check so a symlink swap cannot turn the result into a read.
            return stale_document_path_is_regular_file(index_root, relative_path);
        }
    }
    Ok(false)
}

fn source_path_is_indexable_with_current_policy(
    index_root: &Path,
    relative_path: &Path,
    expected_policy_sha256: &str,
) -> Result<bool> {
    let policy = load_code_index_path_policy(index_root)?;
    if policy.sha256 != expected_policy_sha256 {
        return Err(SourcePathPolicyChanged {
            expected_sha256: expected_policy_sha256.to_string(),
            observed_sha256: policy.sha256,
        }
        .into());
    }
    source_path_is_indexable_with_policy(index_root, relative_path, &policy)
}

fn ensure_analyzed_source_selection_is_current(
    index_root: &Path,
    analyzed: &AnalyzedFile,
    expected_policy_sha256: &str,
) -> Result<()> {
    if !source_path_is_indexable_with_current_policy(
        index_root,
        Path::new(&analyzed.relative_path),
        expected_policy_sha256,
    )? {
        return Err(SourceInventoryChanged {
            relative_path: analyzed.relative_path.clone(),
        }
        .into());
    }
    Ok(())
}

async fn remove_stale_document_under_lock(
    db: &mut Client,
    ctx: StaleDocumentCleanupCtx,
) -> Result<()> {
    ensure_code_index_path_policy_revision(&ctx.index_root, &ctx.path_policy_sha256)
        .context("code-index path policy changed before stale-document cleanup")?;
    let relative_path = Path::new(&ctx.relative_path);
    if !is_canonical_relative_source_path(&ctx.relative_path) {
        return Err(anyhow!(
            "refusing automatic cleanup of invalid stored relative path {}",
            ctx.relative_path
        ));
    }
    if source_path_is_indexable_with_current_policy(
        &ctx.index_root,
        relative_path,
        &ctx.path_policy_sha256,
    )? {
        return Ok(());
    }
    let current_document_id = postgres::get_document_id_for_namespace_relative_path(
        db,
        ctx.namespace_id,
        &ctx.relative_path,
    )
    .await?;
    if current_document_id != Some(ctx.document_id) {
        return Ok(());
    }

    // Keep the registered project root stable through the authoritative PG
    // deletion. Otherwise an old-root cleanup could delete a document already
    // refreshed for a newly registered root with the same relative path.
    let expected_repo_root = ctx.index_root.to_str().ok_or_else(|| {
        anyhow!(
            "registered project root is not valid UTF-8 during stale cleanup: {}",
            ctx.index_root.display()
        )
    })?;
    let project_root_guard_transaction = db
        .transaction()
        .await
        .context("failed to begin stale-document project-root guard transaction")?;
    postgres::lock_project_repo_root_for_index_mutation(
        &project_root_guard_transaction,
        ctx.project_id,
        expected_repo_root,
    )
    .await?;

    let amai_repo_root = crate::config::discover_repo_root(None)?;
    let cleanup_marker_path = persist_qdrant_orphan_cleanup_marker(
        &amai_repo_root,
        ctx.project_id,
        &ctx.project_code,
        ctx.namespace_id,
        &ctx.namespace_code,
        ctx.document_id,
        &ctx.qdrant_alias_code,
        &ctx.qdrant_collection_code,
        &ctx.relative_path,
    )?;

    // The filesystem is not covered by the PostgreSQL document lock. Recheck
    // after durable intent is written so a file recreated between the first
    // liveness probe and marker creation is not deleted from the index.
    let source_is_indexable = match source_path_is_indexable_with_current_policy(
        &ctx.index_root,
        relative_path,
        &ctx.path_policy_sha256,
    ) {
        Ok(value) => value,
        Err(policy_error) => {
            remove_regular_file_no_follow(&cleanup_marker_path).with_context(|| {
                format!(
                    "policy validation failed and cleanup marker could not be withdrawn for {}",
                    ctx.relative_path
                )
            })?;
            return Err(policy_error);
        }
    };
    if source_is_indexable {
        remove_regular_file_no_follow(&cleanup_marker_path)?;
        return Ok(());
    }

    if let Err(policy_error) =
        ensure_code_index_path_policy_revision(&ctx.index_root, &ctx.path_policy_sha256)
    {
        remove_regular_file_no_follow(&cleanup_marker_path).with_context(|| {
            format!(
                "path policy changed and durable cleanup marker could not be withdrawn for {}",
                ctx.relative_path
            )
        })?;
        return Err(policy_error)
            .context("code-index path policy changed before stale Edge Cache cleanup");
    }

    edge_cache::delete_document(
        &ctx.edge_cache_path,
        &ctx.project_code,
        &ctx.namespace_code,
        &ctx.relative_path,
    )
    .with_context(|| {
        format!(
            "failed to remove stale edge cache document {} before PostgreSQL deletion",
            ctx.relative_path
        )
    })?;

    // Edge Cache deletion is reversible and can be repaired from the source.
    // Check once more immediately before PostgreSQL removes the authoritative
    // document; if the source reappeared, keep PG/Qdrant intact and let the next
    // pass repair the cache revision.
    let source_is_indexable = match source_path_is_indexable_with_current_policy(
        &ctx.index_root,
        relative_path,
        &ctx.path_policy_sha256,
    ) {
        Ok(value) => value,
        Err(policy_error) => {
            remove_regular_file_no_follow(&cleanup_marker_path).with_context(|| {
                format!(
                    "policy validation failed and cleanup marker could not be withdrawn for {}",
                    ctx.relative_path
                )
            })?;
            return Err(policy_error);
        }
    };
    if source_is_indexable {
        remove_regular_file_no_follow(&cleanup_marker_path)?;
        return Ok(());
    }

    if let Err(policy_error) =
        ensure_code_index_path_policy_revision(&ctx.index_root, &ctx.path_policy_sha256)
    {
        remove_regular_file_no_follow(&cleanup_marker_path).with_context(|| {
            format!(
                "path policy changed and durable cleanup marker could not be withdrawn for {}",
                ctx.relative_path
            )
        })?;
        return Err(policy_error)
            .context("code-index path policy changed before PostgreSQL stale-document deletion");
    }

    postgres::delete_namespace_document(
        &project_root_guard_transaction,
        ctx.namespace_id,
        ctx.document_id,
    )
    .await
    .with_context(|| {
        format!(
            "failed to delete stale document {} from PostgreSQL; its edge-cache entry was already removed",
            ctx.relative_path
        )
    })?;
    project_root_guard_transaction
        .commit()
        .await
        .context("failed to commit stale-document deletion under the registered-root guard")?;

    if let Some(client) = ctx.qdrant_client.as_ref() {
        let physical_collection = qdrant::resolve_alias_binding(
            client,
            &ctx.qdrant_alias_code,
            &ctx.qdrant_collection_code,
        )
        .await?;
        let cleanup_started = Instant::now();
        match qdrant::clear_document_points(
            client,
            &physical_collection,
            ctx.project_id,
            &ctx.project_code,
            ctx.namespace_id,
            &ctx.namespace_code,
            ctx.document_id,
        )
        .await
        {
            Ok(()) => {
                remove_regular_file_no_follow(&cleanup_marker_path)?;
                postgres::observability_profile_log(
                    "index_project.stale_qdrant_cleanup",
                    cleanup_started.elapsed().as_millis(),
                    &format!(
                        "relative_path={} document_id={}",
                        ctx.relative_path, ctx.document_id
                    ),
                );
            }
            Err(error) => tracing::warn!(
                path = %ctx.relative_path,
                document_id = %ctx.document_id,
                cleanup_marker = %cleanup_marker_path.display(),
                error = %format!("{error:#}"),
                "stale PostgreSQL document was deleted; Qdrant cleanup is durably queued for retry and leftover points remain unhydratable"
            ),
        }
    } else {
        tracing::info!(
            path = %ctx.relative_path,
            document_id = %ctx.document_id,
            cleanup_marker = %cleanup_marker_path.display(),
            "stale Qdrant cleanup queued for the next maintenance replay because this pass has no Qdrant client"
        );
    }
    Ok(())
}

async fn upsert_document_points_with_reservation(
    db: &mut Client,
    qdrant_client: &qdrant_client::Qdrant,
    collection_alias: &str,
    physical_collection: &str,
    points: Vec<VectorPoint>,
) -> Result<Vec<Uuid>> {
    upsert_document_points_with_reservation_guarded(
        db,
        qdrant_client,
        collection_alias,
        physical_collection,
        points,
        None,
    )
    .await
}

async fn upsert_document_points_with_reservation_guarded(
    db: &mut Client,
    qdrant_client: &qdrant_client::Qdrant,
    collection_alias: &str,
    physical_collection: &str,
    points: Vec<VectorPoint>,
    path_policy_guard: Option<(&Path, &str)>,
) -> Result<Vec<Uuid>> {
    let candidate_point_ids = points
        .iter()
        .map(|point| point.point_id)
        .collect::<Vec<_>>();
    let lock_keys = postgres::qdrant_point_id_advisory_lock_keys(&candidate_point_ids);
    let reservation_transaction = db
        .transaction()
        .await
        .context("failed to begin Qdrant point-ID reservation transaction")?;
    let reservation_result: Result<Vec<Uuid>> = async {
        // Shared alias lock permits concurrent index writers but excludes the
        // exclusive bootstrap/alias-reconfiguration transaction until this
        // staged write and PostgreSQL reservation have committed or rolled back.
        let alias_lock_key = postgres::qdrant_alias_binding_advisory_lock_key(collection_alias);
        reservation_transaction
            .query_one(
                "SELECT pg_advisory_xact_lock_shared($1)",
                &[&alias_lock_key],
            )
            .await
            .context("failed to acquire shared Qdrant alias-binding transaction lock")?;
        if !lock_keys.is_empty() {
            // Transaction-scoped locks release on COMMIT/ROLLBACK and on
            // connection loss. Sorted keys prevent deadlocks; one SQL call
            // acquires the complete point-ID lock set for this batch.
            let lock_started = Instant::now();
            let rows = reservation_transaction
                .query(
                    "SELECT pg_advisory_xact_lock(lock_key) FROM unnest($1::bigint[]) AS requested(lock_key) ORDER BY lock_key",
                    &[&lock_keys],
                )
                .await
                .context("failed to acquire Qdrant point-ID transaction locks")?;
            let lock_elapsed = lock_started.elapsed();
            postgres::observability_profile_log(
                "index_project.qdrant_point_id_lock_wait",
                lock_elapsed.as_millis(),
                &format!(
                    "elapsed_us={} points={} locks={}",
                    lock_elapsed.as_micros(),
                    candidate_point_ids.len(),
                    lock_keys.len()
                ),
            );
            if rows.len() != lock_keys.len() {
                bail!(
                    "PostgreSQL acquired {} of {} requested Qdrant point-ID transaction locks",
                    rows.len(),
                    lock_keys.len()
                );
            }
        }
        let ownership_check_started = Instant::now();
        let ownership_check = postgres::ensure_qdrant_point_ids_unclaimed(
            &reservation_transaction,
            collection_alias,
            &candidate_point_ids,
        )
        .await;
        let ownership_check_elapsed = ownership_check_started.elapsed();
        postgres::observability_profile_log(
            "index_project.qdrant_point_id_ownership_check",
            ownership_check_elapsed.as_millis(),
            &format!(
                "elapsed_us={} points={} alias={collection_alias}",
                ownership_check_elapsed.as_micros(),
                candidate_point_ids.len()
            ),
        );
        ownership_check?;
        if let Some((policy_root, expected_policy_sha256)) = path_policy_guard {
            ensure_code_index_path_policy_revision(policy_root, expected_policy_sha256)
                .context("code-index path policy changed immediately before Qdrant staging")?;
        }
        let staged_upsert_started = Instant::now();
        let staged_upsert = qdrant::upsert_document_points_staged(
            qdrant_client,
            physical_collection,
            points,
        )
        .await;
        let staged_upsert_elapsed = staged_upsert_started.elapsed();
        postgres::observability_profile_log(
            "index_project.qdrant_point_id_staged_upsert",
            staged_upsert_elapsed.as_millis(),
            &format!(
                "elapsed_us={} points={} alias={collection_alias}",
                staged_upsert_elapsed.as_micros(),
                candidate_point_ids.len()
            ),
        );
        staged_upsert?;
        // The physical collection was pinned before staging. Re-read the alias
        // after the Qdrant write and before releasing the PostgreSQL reservation:
        // if an operator remapped it while the RPC was in flight, do not let the
        // caller publish a pointer that retrieval through the configured alias
        // could no longer reach. The caller's durable orphan marker handles the
        // already-staged points on this error path.
        if collection_alias != physical_collection {
            qdrant::resolve_alias_binding(qdrant_client, collection_alias, physical_collection)
                .await
                .with_context(|| {
                    format!(
                        "Qdrant alias {collection_alias} changed during staged point insertion; refusing PostgreSQL ownership publication"
                    )
                })?;
        }
        Ok(candidate_point_ids)
    }
    .await;
    match reservation_result {
        Ok(point_ids) => {
            let commit_started = Instant::now();
            let commit_result = reservation_transaction.commit().await;
            let commit_elapsed = commit_started.elapsed();
            postgres::observability_profile_log(
                "index_project.qdrant_point_id_reservation_commit",
                commit_elapsed.as_millis(),
                &format!(
                    "elapsed_us={} points={}",
                    commit_elapsed.as_micros(),
                    point_ids.len()
                ),
            );
            commit_result.map(|_| point_ids).map_err(|error| {
                anyhow!(error).context("failed to commit Qdrant point-ID reservation transaction")
            })
        }
        Err(error) => match reservation_transaction.rollback().await {
            Ok(()) => Err(error),
            Err(rollback_error) => Err(anyhow!(
                "{error:#}; additionally failed to roll back Qdrant point-ID reservation transaction: {rollback_error:#}"
            )),
        },
    }
}

#[cfg(test)]
fn mutate_source_after_qdrant_staging_for_tests(analyzed: &AnalyzedFile) -> Result<()> {
    let Ok(target) = std::env::var("AMAI_TEST_SOURCE_DRIFT_AFTER_QDRANT_STAGING_PATH") else {
        return Ok(());
    };
    if Path::new(&target) != analyzed.absolute_path.as_path()
        || !INDEXER_SOURCE_DRIFT_AFTER_QDRANT_STAGING_ARMED
            .swap(false, std::sync::atomic::Ordering::SeqCst)
    {
        return Ok(());
    }

    let before = fs::metadata(&analyzed.absolute_path)?;
    let original_modified = before.modified().ok();
    let mut content = fs::read(&analyzed.absolute_path)?;
    let mutation_index = content
        .iter()
        .rposition(u8::is_ascii_digit)
        .context("source-drift fixture must contain a digit to mutate")?;
    content[mutation_index] = if content[mutation_index] == b'1' {
        b'2'
    } else {
        b'1'
    };
    fs::write(&analyzed.absolute_path, &content)?;
    if let Some(modified) = original_modified {
        let file = fs::OpenOptions::new()
            .write(true)
            .open(&analyzed.absolute_path)?;
        file.set_times(std::fs::FileTimes::new().set_modified(modified))
            .context("failed to restore source mtime in post-Qdrant staging fixture")?;
        file.sync_all()?;
    }
    let after = fs::metadata(&analyzed.absolute_path)?;
    anyhow::ensure!(
        after.len() == before.len(),
        "post-Qdrant source-drift fixture must preserve file size"
    );
    if let Some(modified) = original_modified {
        anyhow::ensure!(
            after.modified()? == modified,
            "post-Qdrant source-drift fixture must restore the previous mtime"
        );
    }
    Ok(())
}

async fn index_project_file_under_lock(
    db: &mut Client,
    mut ctx: IndexProjectLockedFileCtx,
) -> Result<IndexProjectFileOutcome> {
    ensure_code_index_path_policy_revision(
        Path::new(&ctx.project.repo_root),
        &ctx.path_policy_sha256,
    )?;
    // Embedding may take long enough for an editor to replace the source file.
    // Revalidate after embedding and after acquiring the document lock, before
    // any Qdrant side effect can be created from an obsolete in-memory revision.
    ensure_analyzed_source_selection_is_current(
        Path::new(&ctx.project.repo_root),
        &ctx.analyzed,
        &ctx.path_policy_sha256,
    )
    .context("source path selection changed before Qdrant staging")?;
    ensure_analyzed_source_revision_is_current(Path::new(&ctx.project.repo_root), &ctx.analyzed)
        .await?;
    let existing_document_id = postgres::get_document_id_for_namespace_relative_path(
        db,
        ctx.namespace.namespace_id,
        &ctx.analyzed.relative_path,
    )
    .await?;
    let document_id = existing_document_id.unwrap_or_else(Uuid::new_v4);
    let physical_collection = if let Some(qdrant_client) = ctx.qdrant_client.as_ref() {
        Some(
            qdrant::resolve_alias_binding(
                qdrant_client,
                &ctx.qdrant_alias_code,
                &ctx.qdrant_collection_code,
            )
            .await?,
        )
    } else {
        None
    };

    let mut qdrant_update_attempted = false;
    let mut qdrant_cleanup_marker_path = None::<PathBuf>;
    let mut vector_points_written_delta = 0usize;
    let chunk_records = if let (Some(qdrant_client), Some(vectors)) =
        (ctx.qdrant_client.as_ref(), ctx.embedded_vectors)
    {
        if vectors.len() != ctx.analyzed.chunk_blueprints.len() {
            return Err(anyhow!(
                "embedding count mismatch before Qdrant staging for {}: chunks={} vectors={}",
                ctx.analyzed.relative_path,
                ctx.analyzed.chunk_blueprints.len(),
                vectors.len()
            ));
        }
        let points = vector_points_from_embeddings(
            document_id,
            &ctx.project,
            &ctx.namespace,
            &ctx.analyzed,
            vectors,
        );
        // qdrant-client 1.17.0 clones each UpsertPoints request for its retryable
        // channel closure. The staged writer sends at most one bounded point batch
        // per request. Estimate that deep clone from the actual vectors and JSON
        // payload trees (including nested values), plus the matching quorum-read
        // payload and expected-payload buffers, before entering the Qdrant RPC.
        let qdrant_request_clone_reservation_bytes =
            qdrant::staged_request_clone_bytes(&ctx.qdrant_alias_code, &points)?;
        let staging_reservation = ctx
            .memory_permit
            .reserved_bytes
            .saturating_add(qdrant_request_clone_reservation_bytes);
        ctx.memory_permit
            .resize_to(staging_reservation)
            .context("bounded Qdrant request/read-back clone memory could not be admitted before staging; no Qdrant mutation was attempted")?;
        // This sample covers PointStruct/payload construction, request cloning,
        // gRPC staging and quorum read-back. The predicted largest batch workspace
        // is already reserved; only any measured excess is added after the operation.
        let qdrant_staging_memory_before = process_memory_readings();
        vector_points_written_delta = points.len();
        let staged_vector_bytes = points
            .iter()
            .map(|point| {
                point
                    .vector
                    .len()
                    .saturating_mul(std::mem::size_of::<f32>())
            })
            .sum::<usize>();
        let physical_collection = physical_collection
            .as_deref()
            .context("Qdrant code collection binding was not resolved before staging")?;
        let amai_repo_root = crate::config::discover_repo_root(None)?;
        qdrant_cleanup_marker_path = Some(persist_qdrant_orphan_cleanup_marker(
            &amai_repo_root,
            ctx.project.project_id,
            &ctx.project.code,
            ctx.namespace.namespace_id,
            &ctx.namespace.code,
            document_id,
            &ctx.qdrant_alias_code,
            physical_collection,
            &ctx.analyzed.relative_path,
        )?);
        qdrant_update_attempted = true;
        let qdrant_stage_started = Instant::now();
        let point_ids = match upsert_document_points_with_reservation_guarded(
            db,
            qdrant_client,
            &ctx.qdrant_alias_code,
            physical_collection,
            points,
            Some((Path::new(&ctx.project.repo_root), &ctx.path_policy_sha256)),
        )
        .await
        {
            Ok(point_ids) => {
                let qdrant_staging_peak_delta_bytes =
                    process_memory_delta(qdrant_staging_memory_before, process_memory_readings());
                let unreserved_staging_peak_delta_bytes = qdrant_staging_peak_delta_bytes
                    .map(|delta| delta.saturating_sub(qdrant_request_clone_reservation_bytes));
                if let Some(additional_bytes) = unreserved_staging_peak_delta_bytes {
                    let updated_reservation = ctx
                        .memory_permit
                        .reserved_bytes
                        .saturating_add(additional_bytes);
                    ctx.memory_permit
                        .resize_to(updated_reservation)
                        .context("Qdrant points were staged but their measured publication working set could not be admitted; the durable orphan-cleanup marker remains queued and PostgreSQL ownership was not published")?;
                }
                let reserved_memory_bytes = ctx.memory_permit.reserved_bytes;
                postgres::observability_profile_log(
                    "index_project.qdrant_staged_upsert",
                    qdrant_stage_started.elapsed().as_millis(),
                    &format!(
                        "relative_path={} points={} vector_bytes={staged_vector_bytes} request_clone_reserved_bytes={qdrant_request_clone_reservation_bytes} staging_peak_delta_bytes={qdrant_staging_peak_delta_bytes:?} unreserved_staging_peak_delta_bytes={unreserved_staging_peak_delta_bytes:?} reserved_memory_bytes={reserved_memory_bytes}",
                        ctx.analyzed.relative_path,
                        point_ids.len()
                    ),
                );
                point_ids
            }
            Err(upsert_error) => {
                let cleanup_detail = match postgres::list_document_qdrant_point_ids(
                    db,
                    ctx.project.project_id,
                    ctx.namespace.namespace_id,
                    document_id,
                    &ctx.qdrant_alias_code,
                )
                .await
                {
                    Ok(live_point_ids) => match qdrant::prune_document_points_to_ids(
                        qdrant_client,
                        physical_collection,
                        ctx.project.project_id,
                        &ctx.project.code,
                        ctx.namespace.namespace_id,
                        &ctx.namespace.code,
                        document_id,
                        &live_point_ids,
                    )
                    .await
                    {
                        Ok(()) => {
                            let marker_detail = qdrant_cleanup_marker_path
                                .as_deref()
                                .map(remove_regular_file_no_follow)
                                .transpose()
                                .map(|_| "marker_removed".to_string())
                                .unwrap_or_else(|error| format!("marker_remove_failed={error:#}"));
                            format!("ordered_orphan_cleanup=completed {marker_detail}")
                        }
                        Err(error) => format!(
                            "orphan_cleanup_failed={error:#}; durable_marker={}",
                            qdrant_cleanup_marker_path
                                .as_deref()
                                .map(|path| path.display().to_string())
                                .unwrap_or_else(|| "missing".to_string())
                        ),
                    },
                    Err(error) => format!("live_point_id_read_failed={error:#}"),
                };
                postgres::observability_profile_log(
                    "index_project.qdrant_staged_upsert_failure",
                    qdrant_stage_started.elapsed().as_millis(),
                    &format!(
                        "relative_path={} document_id={} cleanup={cleanup_detail}",
                        ctx.analyzed.relative_path, document_id
                    ),
                );
                return Err(upsert_error.context(format!(
                    "failed to stage Qdrant points for {}; prior PostgreSQL-referenced points were preserved; {cleanup_detail}",
                    ctx.analyzed.relative_path
                )));
            }
        };
        #[cfg(test)]
        mutate_source_after_qdrant_staging_for_tests(&ctx.analyzed)?;
        into_chunk_records(
            &ctx.qdrant_alias_code,
            point_ids,
            std::mem::take(&mut ctx.analyzed.chunk_blueprints),
        )?
    } else {
        into_chunk_records_without_vectors(std::mem::take(&mut ctx.analyzed.chunk_blueprints))?
    };

    let document_record = DocumentRecord {
        project_id: ctx.project.project_id,
        namespace_id: ctx.namespace.namespace_id,
        repo_root: ctx.project.repo_root.clone(),
        absolute_path: ctx.analyzed.absolute_path.display().to_string(),
        relative_path: ctx.analyzed.relative_path.clone(),
        language: ctx.analyzed.language.clone(),
        source_kind: ctx.analyzed.source_kind.clone(),
        git_commit_sha: ctx.git_commit_sha.clone(),
        file_sha256: ctx.analyzed.file_sha256.clone(),
        line_count: ctx.analyzed.line_count,
        byte_count: ctx.analyzed.byte_count,
        content: std::mem::take(&mut ctx.analyzed.content),
        // These JSON trees are no longer needed from `AnalyzedFile` after the
        // canonical document record is assembled. Move them instead of cloning
        // potentially large AST/metadata payloads and doubling peak memory for
        // large source documents.
        metrics: std::mem::take(&mut ctx.analyzed.metrics),
        structure: std::mem::take(&mut ctx.analyzed.structure),
        imports: std::mem::take(&mut ctx.analyzed.imports),
        exports: std::mem::take(&mut ctx.analyzed.exports),
        diagnostics: std::mem::take(&mut ctx.analyzed.diagnostics),
        metadata: std::mem::take(&mut ctx.analyzed.metadata),
    };

    // Revalidate the source after Qdrant staging and immediately before
    // PostgreSQL pointer publication. If an editor changed the file during the
    // Qdrant RPC, retain the old canonical PostgreSQL generation and prune only
    // newly staged points; the durable marker remains if cleanup cannot finish.
    let publication_guard = ensure_analyzed_source_revision_is_current(
        Path::new(&ctx.project.repo_root),
        &ctx.analyzed,
    )
    .await
    .and_then(|()| {
        ensure_code_index_path_policy_revision(
            Path::new(&ctx.project.repo_root),
            &ctx.path_policy_sha256,
        )
    })
    .and_then(|()| {
        ensure_analyzed_source_selection_is_current(
            Path::new(&ctx.project.repo_root),
            &ctx.analyzed,
            &ctx.path_policy_sha256,
        )
    });
    if let Err(source_or_policy_error) = publication_guard {
        let cleanup_detail = if qdrant_update_attempted
            && let Some(qdrant_client) = ctx.qdrant_client.as_ref()
            && let Some(physical_collection) = physical_collection.as_deref()
        {
            match postgres::list_document_qdrant_point_ids(
                db,
                ctx.project.project_id,
                ctx.namespace.namespace_id,
                document_id,
                &ctx.qdrant_alias_code,
            )
            .await
            {
                Ok(live_point_ids) => match qdrant::prune_document_points_to_ids(
                    qdrant_client,
                    physical_collection,
                    ctx.project.project_id,
                    &ctx.project.code,
                    ctx.namespace.namespace_id,
                    &ctx.namespace.code,
                    document_id,
                    &live_point_ids,
                )
                .await
                {
                    Ok(()) => {
                        let marker_result = qdrant_cleanup_marker_path
                            .as_deref()
                            .map(remove_regular_file_no_follow)
                            .transpose();
                        match marker_result {
                            Ok(_) => format!("staged Qdrant generation ordered cleanup completed"),
                            Err(error) => format!(
                                "staged Qdrant generation pruned but durable marker removal failed: {error:#}"
                            ),
                        }
                    }
                    Err(error) => {
                        format!("staged Qdrant cleanup failed; durable marker retained: {error:#}")
                    }
                },
                Err(error) => format!(
                    "could not read canonical PostgreSQL point IDs; staged Qdrant points and durable marker retained: {error:#}"
                ),
            }
        } else {
            "no Qdrant staging was performed".to_string()
        };
        return Err(source_or_policy_error.context(format!(
            "source revision or code-index path policy changed after analysis; refusing stale PostgreSQL publication; {cleanup_detail}"
        )));
    }

    // Revalidate the alias at the last point before PostgreSQL publishes the
    // new document/chunk pointers. The reservation helper already checks after
    // the Qdrant RPC; this second check closes the remaining work between that
    // check and the PostgreSQL publication call. On mismatch, keep the durable
    // orphan marker so the next maintenance replay can clean the pinned physical
    // collection without publishing an unreachable pointer.
    if qdrant_update_attempted
        && let (Some(qdrant_client), Some(physical_collection)) =
            (ctx.qdrant_client.as_ref(), physical_collection.as_deref())
    {
        qdrant::resolve_alias_binding(
            qdrant_client,
            &ctx.qdrant_alias_code,
            physical_collection,
        )
        .await
        .with_context(|| {
            format!(
                "Qdrant alias {} changed before PostgreSQL document publication; refusing to publish unreachable point pointers",
                ctx.qdrant_alias_code
            )
        })?;
    }

    let replace_document_index_started = Instant::now();
    let replace_result = postgres::replace_document_index_with_document_id_detailed(
        db,
        &document_record,
        &ctx.analyzed.symbols,
        &chunk_records,
        document_id,
    )
    .await;
    if let Err(error) = replace_result {
        let mut recovery_detail = String::from("no Qdrant mutation was attempted");
        if qdrant_update_attempted
            && let Some(qdrant_client) = ctx.qdrant_client.as_ref()
            && let Some(physical_collection) = physical_collection.as_deref()
        {
            match postgres::list_document_qdrant_point_ids(
                db,
                ctx.project.project_id,
                ctx.namespace.namespace_id,
                document_id,
                &ctx.qdrant_alias_code,
            )
            .await
            {
                Ok(live_point_ids) => {
                    match qdrant::prune_document_points_to_ids(
                        qdrant_client,
                        physical_collection,
                        ctx.project.project_id,
                        &ctx.project.code,
                        ctx.namespace.namespace_id,
                        &ctx.namespace.code,
                        document_id,
                        &live_point_ids,
                    )
                    .await
                    {
                        Ok(()) => {
                            let marker_detail = qdrant_cleanup_marker_path
                                .as_deref()
                                .map(remove_regular_file_no_follow)
                                .transpose()
                                .map(|_| "durable_marker_removed".to_string())
                                .unwrap_or_else(|error| {
                                    format!("durable_marker_remove_failed={error:#}")
                                });
                            recovery_detail = format!(
                                "Qdrant reconciled to the currently committed PostgreSQL point IDs; ordered cleanup completed; {marker_detail}"
                            );
                        }
                        Err(cleanup_error) => {
                            recovery_detail = format!(
                                "Qdrant cleanup failed; old and staged points were left in place and semantic hydration will expose only PostgreSQL-referenced point IDs; durable_marker={}: {cleanup_error:#}",
                                qdrant_cleanup_marker_path
                                    .as_deref()
                                    .map(|path| path.display().to_string())
                                    .unwrap_or_else(|| "missing".to_string())
                            );
                        }
                    }
                }
                Err(read_error) => {
                    recovery_detail = format!(
                        "could not read committed PostgreSQL point IDs after the write error; all Qdrant points were left in place and semantic hydration remains PostgreSQL-authoritative; durable_marker={}: {read_error:#}",
                        qdrant_cleanup_marker_path
                            .as_deref()
                            .map(|path| path.display().to_string())
                            .unwrap_or_else(|| "missing".to_string())
                    );
                }
            }
        }
        postgres::observability_profile_log(
            "index_project.qdrant_staged_publication_failure",
            0,
            &format!(
                "relative_path={} document_id={} failure_phase={} failure_sqlstate={} qdrant_update_attempted={} recovery={}",
                ctx.analyzed.relative_path,
                document_id,
                error.phase.as_str(),
                error.sqlstate_code.as_deref().unwrap_or("none"),
                qdrant_update_attempted,
                recovery_detail
            ),
        );
        return Err(error.error.context(format!(
            "PostgreSQL code-index publication failed for {} document_id={}; staged Qdrant generation recovery: {}",
            ctx.analyzed.relative_path, document_id, recovery_detail
        )));
    }

    if qdrant_update_attempted && let Some(qdrant_client) = ctx.qdrant_client.as_ref() {
        let cleanup_started = Instant::now();
        match postgres::list_document_qdrant_point_ids(
            db,
            ctx.project.project_id,
            ctx.namespace.namespace_id,
            document_id,
            &ctx.qdrant_alias_code,
        )
        .await
        {
            Ok(live_point_ids) => match qdrant::prune_document_points_to_ids(
                qdrant_client,
                physical_collection.as_deref().context(
                    "Qdrant code collection binding disappeared before generation cleanup",
                )?,
                ctx.project.project_id,
                &ctx.project.code,
                ctx.namespace.namespace_id,
                &ctx.namespace.code,
                document_id,
                &live_point_ids,
            )
            .await
            {
                Ok(()) => {
                    let marker_detail = qdrant_cleanup_marker_path
                        .as_deref()
                        .map(remove_regular_file_no_follow)
                        .transpose();
                    postgres::observability_profile_log(
                        "index_project.qdrant_generation_cleanup",
                        cleanup_started.elapsed().as_millis(),
                        &format!(
                            "relative_path={} live_points={} ordered_orphan_cleanup=completed durable_marker_removed={}",
                            ctx.analyzed.relative_path,
                            live_point_ids.len(),
                            marker_detail.is_ok()
                        ),
                    );
                    if let Err(error) = marker_detail {
                        tracing::warn!(
                            path = %ctx.analyzed.relative_path,
                            document_id = %document_id,
                            cleanup_marker = %qdrant_cleanup_marker_path.as_deref().map(|path| path.display().to_string()).unwrap_or_default(),
                            error = %format!("{error:#}"),
                            "Qdrant cleanup completed but durable marker removal failed; replay is safe and idempotent"
                        );
                    }
                }
                Err(error) => tracing::warn!(
                    path = %ctx.analyzed.relative_path,
                    document_id = %document_id,
                    error = %format!("{error:#}"),
                    "PostgreSQL index committed; stale Qdrant points remain unreferenced and will be ignored by semantic hydration"
                ),
            },
            Err(error) => tracing::warn!(
                path = %ctx.analyzed.relative_path,
                document_id = %document_id,
                error = %format!("{error:#}"),
                "PostgreSQL index committed; unable to read live Qdrant point IDs for orphan cleanup"
            ),
        }
    }

    postgres::observability_profile_log(
        "index_project.replace_document_index",
        replace_document_index_started.elapsed().as_millis(),
        &format!(
            "relative_path={} symbols={} chunks={} byte_count={}",
            ctx.analyzed.relative_path,
            ctx.analyzed.symbols.len(),
            chunk_records.len(),
            ctx.analyzed.byte_count
        ),
    );

    let edge_cache_started = Instant::now();
    if ctx.skip_edge_cache_writes {
        postgres::observability_profile_log(
            "index_project.edge_cache_upsert_skipped",
            0,
            &format!("relative_path={}", ctx.analyzed.relative_path),
        );
    } else {
        edge_cache::upsert_document(
            &ctx.edge_cache_path,
            &format!(
                "{}::{}::{}",
                ctx.project.code, ctx.namespace.code, ctx.analyzed.relative_path
            ),
            &ctx.project.code,
            &ctx.namespace.code,
            &ctx.analyzed.relative_path,
            &document_record.file_sha256,
            &document_record.content,
        )?;
        postgres::observability_profile_log(
            "index_project.edge_cache_upsert",
            edge_cache_started.elapsed().as_millis(),
            &format!(
                "relative_path={} content_bytes={}",
                ctx.analyzed.relative_path,
                document_record.content.len()
            ),
        );
    }
    tracing::info!(path = %ctx.analyzed.relative_path, "indexed file");

    Ok(IndexProjectFileOutcome {
        files_indexed_delta: 1,
        ast_eligible_files_delta: usize::from(ctx.analyzed.ast_eligible),
        files_with_ast_delta: usize::from(
            ctx.analyzed.ast_eligible && ctx.analyzed.analysis_mode == "ast",
        ),
        files_with_lexical_fallback_delta: usize::from(
            ctx.analyzed.ast_eligible && ctx.analyzed.analysis_mode != "ast",
        ),
        files_without_ast_support_delta: usize::from(!ctx.analyzed.ast_eligible),
        symbols_written_delta: ctx.analyzed.symbols.len(),
        chunks_written_delta: chunk_records.len(),
        vector_points_written_delta,
        total_bytes_delta: ctx.analyzed.byte_count,
        language_key: ctx
            .analyzed
            .language
            .clone()
            .unwrap_or_else(|| "unknown".to_string()),
    })
}

fn canonicalize_existing_dir(path: &Path) -> Result<PathBuf> {
    let canonical = path
        .canonicalize()
        .with_context(|| format!("failed to canonicalize index root {}", path.display()))?;
    if !canonical.is_dir() {
        return Err(anyhow!(
            "index root is not a directory after canonicalization: {}",
            canonical.display()
        ));
    }
    Ok(canonical)
}

fn should_skip_edge_cache_documents(
    args: &crate::cli::IndexProjectArgs,
    files: &[PathBuf],
) -> bool {
    args.skip_embeddings
        && args.preserve_namespace_documents
        && !files.is_empty()
        && files.iter().all(|file| {
            file.extension()
                .and_then(|value| value.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("md"))
                .unwrap_or(false)
        })
}

fn document_index_advisory_lock_key(namespace_id: Uuid, relative_path: &str) -> i64 {
    let mut hasher = Sha256::new();
    hasher.update(namespace_id.as_bytes());
    hasher.update(relative_path.as_bytes());
    let digest = hasher.finalize();
    let mut bytes = [0_u8; 8];
    bytes.copy_from_slice(&digest[..8]);
    i64::from_be_bytes(bytes)
}

#[cfg(test)]
fn finalize_postgres_failure_without_qdrant_update(
    relative_path: &str,
    document_id: Uuid,
    failure_phase: ReplaceDocumentIndexErrorPhase,
    failure_sqlstate: Option<String>,
    postgres_error: Error,
) -> QdrantPostgresFailureVerdict {
    QdrantPostgresFailureVerdict {
        mode: QdrantPostgresFailureMode::BeforeQdrantUpdate,
        failure_phase,
        failure_sqlstate,
        compensation_attempted: false,
        compensation_succeeded: None,
        consistency_state: QdrantPostgresConsistencyState::PostgresFailureBeforeQdrantUpdate,
        required_action:
            QdrantPostgresRequiredAction::RetryOrInvestigatePostgresBeforeRetryingQdrantMutation,
        remediation_bundle_path: None,
        error: postgres_error.context(format!(
            "postgres index failure before any qdrant update for {} document_id={}",
            relative_path, document_id
        )),
    }
}

#[cfg(test)]
fn qdrant_compensation_policy_for_replace_document_index_phase(
    phase: ReplaceDocumentIndexErrorPhase,
) -> QdrantCompensationPolicy {
    match phase {
        ReplaceDocumentIndexErrorPhase::BeforeCommit => {
            QdrantCompensationPolicy::AttemptCompensation
        }
        ReplaceDocumentIndexErrorPhase::CommitRolledBackAtCommit => {
            QdrantCompensationPolicy::AttemptCompensation
        }
        ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown => {
            QdrantCompensationPolicy::SkipCompensationCommitOutcomeUnknown
        }
    }
}

#[cfg(test)]
async fn handle_replace_document_index_failure_after_qdrant_update<F, Fut>(
    repo_root: &Path,
    relative_path: &str,
    document_id: Uuid,
    had_existing_document: bool,
    error: postgres::ReplaceDocumentIndexError,
    compensation: F,
) -> Error
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<()>>,
{
    let mut verdict = match qdrant_compensation_policy_for_replace_document_index_phase(error.phase)
    {
        QdrantCompensationPolicy::AttemptCompensation => {
            let compensation_started = Instant::now();
            let compensation_result = compensation().await;
            postgres::observability_profile_log(
                "index_project.qdrant_compensation_after_postgres_failure",
                compensation_started.elapsed().as_millis(),
                &format!(
                    "relative_path={} document_id={} had_existing_document={} compensation_ok={}",
                    relative_path,
                    document_id,
                    had_existing_document,
                    compensation_result.is_ok()
                ),
            );
            if had_existing_document {
                finalize_existing_document_postgres_failure_after_qdrant_update(
                    relative_path,
                    document_id,
                    error.phase,
                    error.sqlstate_code.clone(),
                    error.error,
                    compensation_result,
                )
            } else {
                finalize_new_document_postgres_failure_after_qdrant_update(
                    relative_path,
                    document_id,
                    error.phase,
                    error.sqlstate_code.clone(),
                    error.error,
                    compensation_result,
                )
            }
        }
        QdrantCompensationPolicy::SkipCompensationCommitOutcomeUnknown => {
            if had_existing_document {
                finalize_existing_document_commit_outcome_unknown_after_qdrant_update(
                    relative_path,
                    document_id,
                    error.sqlstate_code.clone(),
                    error.error,
                )
            } else {
                finalize_new_document_commit_outcome_unknown_after_qdrant_update(
                    relative_path,
                    document_id,
                    error.sqlstate_code.clone(),
                    error.error,
                )
            }
        }
    };
    if verdict.required_action
        == QdrantPostgresRequiredAction::ManualCrossStoreInvestigationRequired
    {
        match write_qdrant_postgres_remediation_bundle(
            repo_root,
            relative_path,
            document_id,
            had_existing_document,
            &verdict,
        ) {
            Ok(bundle_path) => {
                verdict.remediation_bundle_path = Some(bundle_path.clone());
                attach_context_to_error(
                    &mut verdict.error,
                    format!("remediation_bundle_path={}", bundle_path.display()),
                );
            }
            Err(bundle_write_error) => {
                attach_context_to_error(
                    &mut verdict.error,
                    format!("remediation_bundle_write_failed={bundle_write_error:#}"),
                );
            }
        }
    }
    emit_qdrant_postgres_failure_verdict_log(relative_path, document_id, &verdict);
    verdict.error
}

#[cfg(test)]
fn finalize_new_document_postgres_failure_after_qdrant_update(
    relative_path: &str,
    document_id: Uuid,
    failure_phase: ReplaceDocumentIndexErrorPhase,
    failure_sqlstate: Option<String>,
    postgres_error: Error,
    compensation_result: Result<()>,
) -> QdrantPostgresFailureVerdict {
    match compensation_result {
        Ok(()) => QdrantPostgresFailureVerdict {
            mode: QdrantPostgresFailureMode::NewDocumentCompensated,
            failure_phase,
            failure_sqlstate,
            compensation_attempted: true,
            compensation_succeeded: Some(true),
            consistency_state:
                QdrantPostgresConsistencyState::CrossStoreConsistencyRestoredByCompensation,
            required_action: QdrantPostgresRequiredAction::NoFurtherCrossStoreRecoveryRequired,
            remediation_bundle_path: None,
            error: postgres_error.context(format!(
                "postgres index failure after qdrant update was compensated for {} document_id={}",
                relative_path, document_id
            )),
        },
        Err(compensation_error) => build_qdrant_postgres_inconsistent_state_error(
            relative_path,
            document_id,
            failure_phase,
            failure_sqlstate,
            postgres_error,
            compensation_error,
        ),
    }
}

#[cfg(test)]
fn finalize_new_document_commit_outcome_unknown_after_qdrant_update(
    relative_path: &str,
    document_id: Uuid,
    failure_sqlstate: Option<String>,
    postgres_error: Error,
) -> QdrantPostgresFailureVerdict {
    QdrantPostgresFailureVerdict {
        mode: QdrantPostgresFailureMode::NewDocumentCommitOutcomeUnknown,
        failure_phase: ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown,
        failure_sqlstate,
        compensation_attempted: false,
        compensation_succeeded: None,
        consistency_state: QdrantPostgresConsistencyState::CrossStoreConsistencyUnknownCommitOutcome,
        required_action: QdrantPostgresRequiredAction::ManualCrossStoreInvestigationRequired,
        remediation_bundle_path: None,
        error: postgres_error.context(format!(
            "ambiguous postgres commit outcome after qdrant update for new document {}; qdrant compensation intentionally skipped to avoid cross-store corruption document_id={}",
            relative_path, document_id
        )),
    }
}

#[cfg(test)]
fn finalize_existing_document_postgres_failure_after_qdrant_update(
    relative_path: &str,
    document_id: Uuid,
    failure_phase: ReplaceDocumentIndexErrorPhase,
    failure_sqlstate: Option<String>,
    postgres_error: Error,
    compensation_result: Result<()>,
) -> QdrantPostgresFailureVerdict {
    match compensation_result {
        Ok(()) => QdrantPostgresFailureVerdict {
            mode: QdrantPostgresFailureMode::ExistingDocumentCompensated,
            failure_phase,
            failure_sqlstate,
            compensation_attempted: true,
            compensation_succeeded: Some(true),
            consistency_state:
                QdrantPostgresConsistencyState::CrossStoreConsistencyRestoredByCompensation,
            required_action: QdrantPostgresRequiredAction::NoFurtherCrossStoreRecoveryRequired,
            remediation_bundle_path: None,
            error: postgres_error.context(format!(
                "postgres index failure after qdrant update was compensated by restoring prior qdrant points for existing document {} document_id={}",
                relative_path, document_id
            )),
        },
        Err(compensation_error) => build_existing_document_qdrant_postgres_inconsistent_state_error(
            relative_path,
            document_id,
            failure_phase,
            failure_sqlstate,
            postgres_error,
            compensation_error,
        ),
    }
}

#[cfg(test)]
fn finalize_existing_document_commit_outcome_unknown_after_qdrant_update(
    relative_path: &str,
    document_id: Uuid,
    failure_sqlstate: Option<String>,
    postgres_error: Error,
) -> QdrantPostgresFailureVerdict {
    QdrantPostgresFailureVerdict {
        mode: QdrantPostgresFailureMode::ExistingDocumentCommitOutcomeUnknown,
        failure_phase: ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown,
        failure_sqlstate,
        compensation_attempted: false,
        compensation_succeeded: None,
        consistency_state: QdrantPostgresConsistencyState::CrossStoreConsistencyUnknownCommitOutcome,
        required_action: QdrantPostgresRequiredAction::ManualCrossStoreInvestigationRequired,
        remediation_bundle_path: None,
        error: postgres_error.context(format!(
            "ambiguous postgres commit outcome after qdrant update for existing document {}; qdrant compensation intentionally skipped to avoid cross-store corruption document_id={}",
            relative_path, document_id
        )),
    }
}

#[cfg(test)]
fn build_existing_document_qdrant_postgres_inconsistent_state_error(
    relative_path: &str,
    document_id: Uuid,
    failure_phase: ReplaceDocumentIndexErrorPhase,
    failure_sqlstate: Option<String>,
    postgres_error: Error,
    compensation_error: Error,
) -> QdrantPostgresFailureVerdict {
    QdrantPostgresFailureVerdict {
        mode: QdrantPostgresFailureMode::ExistingDocumentInconsistentState,
        failure_phase,
        failure_sqlstate,
        compensation_attempted: true,
        compensation_succeeded: Some(false),
        consistency_state:
            QdrantPostgresConsistencyState::CrossStoreInconsistentAfterCompensationFailure,
        required_action: QdrantPostgresRequiredAction::ManualCrossStoreInvestigationRequired,
        remediation_bundle_path: None,
        error: anyhow!(
            "inconsistent qdrant/postgres state for existing document after qdrant update and postgres index failure for {} document_id={}: postgres_error={:#}; qdrant_restore_error={:#}",
            relative_path,
            document_id,
            postgres_error,
            compensation_error
        ),
    }
}

#[cfg(test)]
fn build_qdrant_postgres_inconsistent_state_error(
    relative_path: &str,
    document_id: Uuid,
    failure_phase: ReplaceDocumentIndexErrorPhase,
    failure_sqlstate: Option<String>,
    postgres_error: Error,
    compensation_error: Error,
) -> QdrantPostgresFailureVerdict {
    QdrantPostgresFailureVerdict {
        mode: QdrantPostgresFailureMode::NewDocumentInconsistentState,
        failure_phase,
        failure_sqlstate,
        compensation_attempted: true,
        compensation_succeeded: Some(false),
        consistency_state:
            QdrantPostgresConsistencyState::CrossStoreInconsistentAfterCompensationFailure,
        required_action: QdrantPostgresRequiredAction::ManualCrossStoreInvestigationRequired,
        remediation_bundle_path: None,
        error: anyhow!(
            "inconsistent qdrant/postgres state after qdrant update and postgres index failure for {} document_id={}: postgres_error={:#}; qdrant_compensation_error={:#}",
            relative_path,
            document_id,
            postgres_error,
            compensation_error
        ),
    }
}

fn build_code_embedder(model_name: &str, intra_threads: usize) -> Result<TextEmbedding> {
    TextEmbedding::try_new(
        fastembed::InitOptions::new(crate::embed::code_embedding_model(model_name)?)
            .with_show_download_progress(false)
            .with_intra_threads(intra_threads),
    )
}

fn git_checkout_in_progress(root: &Path) -> Result<bool> {
    let dot_git = root.join(".git");
    let git_dir = if dot_git.is_dir() {
        Some(dot_git)
    } else if dot_git.is_file() {
        let metadata = fs::read_to_string(&dot_git).with_context(|| {
            format!(
                "failed to inspect Git worktree metadata {}",
                dot_git.display()
            )
        })?;
        let Some(raw_path) = metadata.trim().strip_prefix("gitdir:") else {
            return Err(anyhow!(
                "invalid Git worktree metadata at {}",
                dot_git.display()
            ));
        };
        let path = PathBuf::from(raw_path.trim());
        Some(if path.is_absolute() {
            path
        } else {
            root.join(path)
        })
    } else {
        None
    };
    let Some(git_dir) = git_dir else {
        return Ok(false);
    };
    let mut metadata_dirs = vec![git_dir.clone()];
    if let Ok(common_dir_text) = fs::read_to_string(git_dir.join("commondir")) {
        let common_dir = PathBuf::from(common_dir_text.trim());
        metadata_dirs.push(if common_dir.is_absolute() {
            common_dir
        } else {
            git_dir.join(common_dir)
        });
    }
    let lock_names = [
        "index.lock",
        "HEAD.lock",
        "config.lock",
        "packed-refs.lock",
        "shallow.lock",
    ];
    Ok(metadata_dirs.iter().any(|dir| {
        lock_names.iter().any(|name| dir.join(name).exists()) || dir.join("logs/HEAD.lock").exists()
    }))
}

pub fn collect_files(
    root: &Path,
    limit: Option<usize>,
    paths_file: Option<&Path>,
) -> Result<Vec<PathBuf>> {
    if let Some(paths_file) = paths_file {
        return collect_explicit_files(root, limit, paths_file);
    }
    let policy = load_code_index_path_policy(root)?;
    let mut builder = WalkBuilder::new(root);
    let filter_root = root.to_path_buf();
    let filter_policy = policy.clone();
    builder
        // Keep global excludes scoped to this registered project root even when
        // maintenance scans it from a different process working directory.
        .current_dir(root)
        .standard_filters(true)
        .hidden(false)
        .git_ignore(true)
        .git_exclude(true)
        .git_global(true)
        // Prune excluded trees before descending into them. Filtering files after traversal
        // still walks multi-gigabyte build/state/vendor trees and makes every index pass slow.
        .filter_entry(move |entry| {
            !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false)
                || !filter_policy
                    .excludes(&filter_root, entry.path(), true)
                    .unwrap_or(true)
        });
    if limit == Some(0) {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    let mut estimated_metadata_bytes = 0usize;
    for entry in builder.build() {
        let entry = entry.with_context(|| {
            format!(
                "incomplete source inventory while scanning {}; refusing to reconcile the existing index",
                root.display()
            )
        })?;
        if !entry
            .file_type()
            .map(|kind| kind.is_file())
            .unwrap_or(false)
        {
            continue;
        }
        let path = entry.into_path();
        if policy.excludes(root, &path, false)? || detect(&path).is_none() {
            continue;
        }
        let relative_path = relative_source_path_string(root, &path)?;
        estimated_metadata_bytes = estimated_metadata_bytes
            .saturating_add(relative_path.len())
            .saturating_add(512);
        ensure_code_index_snapshot_budget(
            files.len().saturating_add(1),
            estimated_metadata_bytes,
            &relative_path,
        )?;
        files.push(path);
        if limit.is_some_and(|maximum| files.len() >= maximum) {
            break;
        }
    }
    Ok(files)
}

fn relative_source_path_string(root: &Path, path: &Path) -> Result<String> {
    let relative = path.strip_prefix(root).map_err(|_| {
        anyhow!(
            "source path {} is outside configured index root {}",
            path.display(),
            root.display()
        )
    })?;
    relative.to_str().map(str::to_owned).ok_or_else(|| {
        anyhow!(
            "source path is not valid UTF-8 and cannot be represented by the PostgreSQL code-index path identity: {}",
            path.display()
        )
    })
}

fn collect_explicit_files(
    root: &Path,
    limit: Option<usize>,
    paths_file: &Path,
) -> Result<Vec<PathBuf>> {
    let policy = load_code_index_path_policy(root)?;
    collect_explicit_files_with_policy(root, limit, paths_file, &policy)
}

fn collect_explicit_files_with_policy(
    root: &Path,
    limit: Option<usize>,
    paths_file: &Path,
    policy: &CodeIndexPathPolicy,
) -> Result<Vec<PathBuf>> {
    let paths_file_size = fs::metadata(paths_file)
        .with_context(|| format!("failed to inspect paths file {}", paths_file.display()))?
        .len();
    ensure_supported_source_size(paths_file, paths_file_size)?;
    let content = fs::read_to_string(paths_file)
        .with_context(|| format!("failed to read paths file {}", paths_file.display()))?;
    let mut unique_paths = BTreeSet::new();
    let mut estimated_metadata_bytes = 0usize;
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if unique_paths.insert(line.to_string()) {
            estimated_metadata_bytes = estimated_metadata_bytes
                .saturating_add(line.len())
                .saturating_add(512);
            ensure_code_index_snapshot_budget(unique_paths.len(), estimated_metadata_bytes, line)?;
        }
    }

    let canonical_root = canonicalize_existing_dir(root)?;
    let mut files = Vec::with_capacity(unique_paths.len());
    for relative_path in unique_paths {
        if !is_canonical_relative_source_path(&relative_path) {
            return Err(anyhow!(
                "paths file {} contains a noncanonical or out-of-root relative path: {}",
                paths_file.display(),
                relative_path
            ));
        }
        let relative = Path::new(&relative_path);
        // Reject symlinks in every path component, not only at the leaf. A
        // parent-directory symlink can otherwise escape the indexed root even
        // when the final path component is an ordinary file.
        let mut component_path = root.to_path_buf();
        for component in relative.components() {
            match component {
                std::path::Component::Normal(segment) => component_path.push(segment),
                std::path::Component::CurDir => continue,
                _ => unreachable!("absolute and parent components rejected above"),
            }
            let component_metadata = match fs::symlink_metadata(&component_path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Err(anyhow!(
                        "paths file {} references missing file {}",
                        paths_file.display(),
                        root.join(&relative_path).display()
                    ));
                }
                Err(error) => {
                    return Err(anyhow!(
                        "paths file {} cannot inspect path component {}: {error}",
                        paths_file.display(),
                        component_path.display()
                    ));
                }
            };
            if component_metadata.file_type().is_symlink() {
                return Err(anyhow!(
                    "paths file {} references a path containing a symlink; symlinks are not indexed: {}",
                    paths_file.display(),
                    component_path.display()
                ));
            }
        }
        let candidate = root.join(relative);
        let canonical_candidate = fs::canonicalize(&candidate).with_context(|| {
            format!(
                "paths file {} references missing file {}",
                paths_file.display(),
                candidate.display()
            )
        })?;
        if !canonical_candidate.starts_with(&canonical_root) {
            return Err(anyhow!(
                "paths file {} references a file outside the canonical index root: {}",
                paths_file.display(),
                candidate.display()
            ));
        }
        let metadata = match fs::symlink_metadata(&candidate) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(anyhow!(
                    "paths file {} references missing file {}",
                    paths_file.display(),
                    candidate.display()
                ));
            }
            Err(error) => {
                return Err(anyhow!(
                    "paths file {} cannot inspect {}: {error}",
                    paths_file.display(),
                    candidate.display()
                ));
            }
        };
        if !metadata.file_type().is_file() {
            return Err(anyhow!(
                "paths file {} references a non-regular file (directories and symlinks are not indexed): {}",
                paths_file.display(),
                candidate.display()
            ));
        }
        if policy.excludes(root, &candidate, false)? {
            return Err(anyhow!(
                "paths file {} references non-indexable path {}",
                paths_file.display(),
                candidate.display()
            ));
        }
        if detect(&candidate).is_none() {
            return Err(anyhow!(
                "paths file {} references unsupported file {}",
                paths_file.display(),
                candidate.display()
            ));
        }
        files.push(candidate);
    }

    if !files.is_empty() {
        files.sort();
        // Validate the explicit list in one targeted filesystem traversal.
        // Running one walker per file would repeatedly enumerate the same
        // ancestor directories for large paths.txt manifests.
        let target_paths = Arc::new(files);
        let builder =
            code_index_source_walker_for_targets(root, policy, Some(Arc::clone(&target_paths)));
        // A compact bit vector avoids materializing a second tree of up to
        // 100,000 PathBuf values while validating a maximum-size manifest.
        let mut discovered = vec![false; target_paths.len()];
        for entry in builder.build() {
            let entry = entry.with_context(|| {
                format!(
                    "incomplete explicit source validation while scanning {}; refusing to index a partial paths.txt selection",
                    root.display()
                )
            })?;
            if entry
                .file_type()
                .map(|kind| kind.is_file())
                .unwrap_or(false)
            {
                let entry_path = entry.path();
                if let Ok(index) =
                    target_paths.binary_search_by(|candidate| candidate.as_path().cmp(entry_path))
                {
                    discovered[index] = true;
                }
            }
        }
        drop(builder);
        for (index, candidate) in target_paths.iter().enumerate() {
            let relative = candidate.strip_prefix(root).map_err(|_| {
                anyhow!(
                    "explicit source path {} escaped index root {}",
                    candidate.display(),
                    root.display()
                )
            })?;
            if !discovered[index] || !stale_document_path_is_regular_file(root, relative)? {
                return Err(anyhow!(
                    "paths file {} references non-indexable path {}",
                    paths_file.display(),
                    candidate.display()
                ));
            }
        }
        files = Arc::try_unwrap(target_paths)
            .map_err(|_| anyhow!("explicit source path set remained shared after validation"))?;
    }

    if let Some(limit) = limit {
        files.truncate(limit);
    }
    Ok(files)
}

fn compute_parser_coverage_ratio(files_with_ast: usize, files_with_lexical_fallback: usize) -> f64 {
    let ast_eligible_files = files_with_ast + files_with_lexical_fallback;
    if ast_eligible_files == 0 {
        return 1.0;
    }
    files_with_ast as f64 / ast_eligible_files as f64
}

fn bounded_snapshot_batch_end(
    index_root: &Path,
    changed_paths: &[String],
    start_index: usize,
    max_files_per_pass: usize,
) -> Result<(usize, bool)> {
    if max_files_per_pass == 0 || start_index > changed_paths.len() {
        return Err(anyhow!("invalid code-index batch range"));
    }
    let proposed_end = start_index
        .saturating_add(max_files_per_pass)
        .min(changed_paths.len());
    let proposed_paths = &changed_paths[start_index..proposed_end];
    for (offset, relative_path) in proposed_paths.iter().enumerate() {
        let relative = Path::new(relative_path);
        if relative.is_absolute()
            || relative
                .components()
                .any(|component| matches!(component, std::path::Component::ParentDir))
        {
            return Err(anyhow!(
                "refusing code-index batch with invalid snapshot path {}",
                relative_path
            ));
        }
        if let Some(metadata) = source_metadata_relative_no_follow(index_root, relative)? {
            if metadata.len() >= LARGE_FILE_BATCH_THRESHOLD_BYTES {
                if offset == 0 {
                    // The next path is itself large, so give it a single-file pass and
                    // persist its cursor before other projects receive another turn.
                    return Ok((start_index.saturating_add(1).min(changed_paths.len()), true));
                }
                // A large file later in the proposed window must not collapse the preceding
                // small-file batch to one item or mark that small batch as an isolated large
                // file. Consume the small prefix now; the large file will be first next pass.
                return Ok((start_index.saturating_add(offset), false));
            }
        }
    }
    Ok((proposed_end, false))
}

fn ensure_supported_source_size(path: &Path, size_bytes: u64) -> Result<()> {
    if size_bytes > MAX_INDEXED_SOURCE_BYTES {
        return Err(anyhow!(
            "source file {} is {size_bytes} bytes; the current in-memory analysis path has a per-file limit of {MAX_INDEXED_SOURCE_BYTES} bytes",
            path.display()
        ));
    }
    Ok(())
}

async fn open_regular_source_file_no_follow(
    index_root: &Path,
    path: &Path,
) -> Result<tokio::fs::File> {
    // Resolve the source relative to a stable project-root descriptor. BENEATH
    // and NO_SYMLINKS apply to every component, so replacing an inventoried
    // parent with a symlink or another directory cannot escape the project.
    let relative_path = path.strip_prefix(index_root).map_err(|_| {
        anyhow!(
            "source path is outside index root {}: {}",
            index_root.display(),
            path.display()
        )
    })?;
    let relative_text = relative_path.to_str().ok_or_else(|| {
        anyhow!(
            "source path is not valid UTF-8: {}",
            relative_path.display()
        )
    })?;
    if !is_canonical_relative_source_path(relative_text) {
        bail!("refusing invalid source path {}", path.display());
    }
    let root = open_directory_path_no_follow(index_root)?;
    let opened = rustix::fs::openat2(
        root.as_fd(),
        relative_path,
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::CLOEXEC
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::NONBLOCK,
        rustix::fs::Mode::empty(),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    )
    .map_err(|error| std::io::Error::from_raw_os_error(error.raw_os_error()))
    .with_context(|| {
        format!(
            "refusing source path with symlink or path escape {}",
            path.display()
        )
    })?;
    let file = fs::File::from(opened);
    if !file.metadata()?.file_type().is_file() {
        bail!(
            "refusing to open a non-regular source path {}",
            path.display()
        );
    }
    Ok(tokio::fs::File::from_std(file))
}

fn source_path_is_missing_or_symlink(error: &anyhow::Error) -> bool {
    error.downcast_ref::<std::io::Error>().is_some_and(|io| {
        io.kind() == std::io::ErrorKind::NotFound
            || io.raw_os_error().is_some_and(|code| {
                code == rustix::io::Errno::LOOP.raw_os_error()
                    || code == rustix::io::Errno::NOTDIR.raw_os_error()
            })
    })
}

#[cfg(test)]
async fn read_source_file(index_root: &Path, path: &Path) -> Result<Vec<u8>> {
    read_source_file_with_memory_guard(index_root, path, None).await
}

async fn read_source_file_with_memory_guard(
    index_root: &Path,
    path: &Path,
    mut reserve_growth: Option<&mut dyn FnMut(u64) -> Result<()>>,
) -> Result<Vec<u8>> {
    let mut file = open_regular_source_file_no_follow(index_root, path).await?;
    let metadata = file.metadata().await?;
    ensure_supported_source_size(path, metadata.len())?;
    let mut reserved_source_bytes = None;
    let reserve_observed_size = |observed_size: u64,
                                 reserved_source_bytes: &mut Option<u64>,
                                 reserve_growth: &mut Option<&mut dyn FnMut(u64) -> Result<()>>|
     -> Result<()> {
        if reserved_source_bytes.is_none_or(|reserved| observed_size > reserved) {
            if let Some(reserve_growth) = reserve_growth.as_deref_mut() {
                reserve_growth(observed_size)?;
            }
            *reserved_source_bytes = Some(observed_size);
        }
        Ok(())
    };
    // Reserve against the opened descriptor's actual length before allocating the
    // source buffer. The inventory/earlier metadata may already be stale.
    reserve_observed_size(
        metadata.len(),
        &mut reserved_source_bytes,
        &mut reserve_growth,
    )?;
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        let next_size = bytes.len().saturating_add(read) as u64;
        ensure_supported_source_size(path, next_size)?;
        // A file may grow after metadata was sampled. Grow the logical reservation
        // before extending the Vec, not after the larger allocation has happened.
        reserve_observed_size(next_size, &mut reserved_source_bytes, &mut reserve_growth)?;
        bytes.extend_from_slice(&buffer[..read]);
        tokio::task::yield_now().await;
    }
    Ok(bytes)
}

async fn prepare_edge_cache_document_repair(
    edge_cache_path: &Path,
    index_root: &Path,
    file: &Path,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
    expected_sha256: &str,
    expected_size_bytes: u64,
) -> Result<Option<PreparedEdgeCacheRepair>> {
    let mut memory_permit = acquire_code_index_memory_permit(expected_size_bytes).await?;
    let mut reserve_read_growth = |observed_size_bytes| {
        memory_permit.resize_to(code_index_source_read_reservation_bytes(
            observed_size_bytes,
        ))
    };
    let read_result =
        read_source_file_with_memory_guard(index_root, file, Some(&mut reserve_read_growth)).await;
    drop(reserve_read_growth);
    let bytes = match read_result {
        Ok(bytes) => bytes,
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound) =>
        {
            return Err(SourceRevisionChanged {
                relative_path: relative_path.to_string(),
                expected_size_bytes,
                observed_size_bytes: 0,
                expected_sha256: expected_sha256.to_string(),
                observed_sha256: "missing".to_string(),
            }
            .into());
        }
        Err(error) => return Err(error),
    };
    let observed_size_bytes = bytes.len() as u64;
    let observed_sha256 = hex_sha256(&bytes);
    if observed_size_bytes != expected_size_bytes || observed_sha256 != expected_sha256 {
        return Err(SourceRevisionChanged {
            relative_path: relative_path.to_string(),
            expected_size_bytes,
            observed_size_bytes,
            expected_sha256: expected_sha256.to_string(),
            observed_sha256,
        }
        .into());
    }
    if edge_cache::document_revision_matches(
        edge_cache_path,
        project_code,
        namespace_code,
        relative_path,
        expected_sha256,
    )? {
        return Ok(None);
    }
    let content = match String::from_utf8(bytes) {
        Ok(content) => content,
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    };
    Ok(Some(PreparedEdgeCacheRepair {
        content,
        _memory_permit: memory_permit,
    }))
}

async fn repair_edge_cache_document_if_revision_mismatch(
    edge_cache_path: &Path,
    index_root: &Path,
    file: &Path,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
    expected_sha256: &str,
    expected_size_bytes: u64,
) -> Result<bool> {
    let Some(prepared) = prepare_edge_cache_document_repair(
        edge_cache_path,
        index_root,
        file,
        project_code,
        namespace_code,
        relative_path,
        expected_sha256,
        expected_size_bytes,
    )
    .await?
    else {
        return Ok(false);
    };
    edge_cache::upsert_document(
        edge_cache_path,
        &format!("{project_code}::{namespace_code}::{relative_path}"),
        project_code,
        namespace_code,
        relative_path,
        expected_sha256,
        &prepared.content,
    )?;
    tracing::info!(
        path = %relative_path,
        file_sha256 = %expected_sha256,
        "repaired unchanged PostgreSQL-backed document in Edge Cache"
    );
    Ok(true)
}

async fn repair_edge_cache_document_if_revision_mismatch_under_registered_root(
    db: &mut Client,
    project_id: Uuid,
    expected_repo_root: &str,
    edge_cache_path: &Path,
    index_root: &Path,
    file: &Path,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
    expected_sha256: &str,
    expected_size_bytes: u64,
    expected_path_policy_sha256: &str,
) -> Result<bool> {
    let Some(prepared) = prepare_edge_cache_document_repair(
        edge_cache_path,
        index_root,
        file,
        project_code,
        namespace_code,
        relative_path,
        expected_sha256,
        expected_size_bytes,
    )
    .await?
    else {
        return Ok(false);
    };

    let transaction = db
        .transaction()
        .await
        .context("failed to begin registered-root guard for Edge Cache repair")?;
    postgres::lock_project_repo_root_for_index_mutation(
        &transaction,
        project_id,
        expected_repo_root,
    )
    .await
    .context("registered project root changed before Edge Cache repair")?;

    // The source may have changed while the PostgreSQL root lock was being
    // acquired. Recheck both the content revision and the full current path
    // selection immediately before the derived cache write.
    let (observed_sha256, observed_size_bytes) = match hash_file_sha256(index_root, file).await {
        Ok(revision) => revision,
        Err(error) if source_path_is_missing_or_symlink(&error) => {
            return Err(SourceRevisionChanged {
                relative_path: relative_path.to_string(),
                expected_size_bytes,
                observed_size_bytes: 0,
                expected_sha256: expected_sha256.to_string(),
                observed_sha256: "missing_or_unsafe".to_string(),
            }
            .into());
        }
        Err(error) => return Err(error),
    };
    if observed_size_bytes != expected_size_bytes || observed_sha256 != expected_sha256 {
        return Err(SourceRevisionChanged {
            relative_path: relative_path.to_string(),
            expected_size_bytes,
            observed_size_bytes,
            expected_sha256: expected_sha256.to_string(),
            observed_sha256,
        }
        .into());
    }
    if !source_path_is_indexable_with_current_policy(
        index_root,
        Path::new(relative_path),
        expected_path_policy_sha256,
    )? {
        return Err(SourceInventoryChanged {
            relative_path: relative_path.to_string(),
        }
        .into());
    }
    ensure_code_index_path_policy_revision(index_root, expected_path_policy_sha256)?;

    edge_cache::upsert_document(
        edge_cache_path,
        &format!("{project_code}::{namespace_code}::{relative_path}"),
        project_code,
        namespace_code,
        relative_path,
        expected_sha256,
        &prepared.content,
    )?;
    transaction
        .commit()
        .await
        .context("failed to commit registered-root guard after Edge Cache repair")?;
    tracing::info!(
        path = %relative_path,
        file_sha256 = %expected_sha256,
        "repaired unchanged PostgreSQL-backed document in Edge Cache under the registered-root guard"
    );
    Ok(true)
}

async fn ensure_analyzed_source_revision_is_current(
    index_root: &Path,
    analyzed: &AnalyzedFile,
) -> Result<()> {
    let expected_size_bytes =
        u64::try_from(analyzed.byte_count).context("analyzed source byte count is negative")?;
    let (observed_sha256, observed_size_bytes) =
        match hash_file_sha256(index_root, &analyzed.absolute_path).await {
            Ok(revision) => revision,
            Err(error) if source_path_is_missing_or_symlink(&error) => {
                return Err(SourceRevisionChanged {
                    relative_path: analyzed.relative_path.clone(),
                    expected_size_bytes,
                    observed_size_bytes: 0,
                    expected_sha256: analyzed.file_sha256.clone(),
                    observed_sha256: "missing_or_unsafe".to_string(),
                }
                .into());
            }
            Err(error) => return Err(error),
        };
    if observed_size_bytes != expected_size_bytes || observed_sha256 != analyzed.file_sha256 {
        return Err(SourceRevisionChanged {
            relative_path: analyzed.relative_path.clone(),
            expected_size_bytes,
            observed_size_bytes,
            expected_sha256: analyzed.file_sha256.clone(),
            observed_sha256,
        }
        .into());
    }
    Ok(())
}

#[cfg(test)]
async fn analyze_file(
    cfg: &AppConfig,
    index_root: &Path,
    absolute_path: &Path,
    git_commit_sha: Option<&str>,
    expected_revision: Option<&CodeIndexSourceRevision>,
    analysis_memory_guard: Option<
        &mut dyn FnMut(syntax::SyntaxProgressPhase, Option<syntax::SyntaxPreflightContext>) -> bool,
    >,
) -> Result<AnalyzedFile> {
    let bytes = read_source_file(index_root, absolute_path).await?;
    analyze_file_from_bytes(
        cfg,
        index_root,
        absolute_path,
        bytes,
        git_commit_sha,
        expected_revision,
        analysis_memory_guard,
    )
    .await
}

async fn analyze_file_from_bytes(
    cfg: &AppConfig,
    index_root: &Path,
    absolute_path: &Path,
    bytes: Vec<u8>,
    git_commit_sha: Option<&str>,
    expected_revision: Option<&CodeIndexSourceRevision>,
    mut analysis_memory_guard: Option<
        &mut dyn FnMut(syntax::SyntaxProgressPhase, Option<syntax::SyntaxPreflightContext>) -> bool,
    >,
) -> Result<AnalyzedFile> {
    let relative_path = relative_source_path_string(index_root, absolute_path)?;
    let descriptor = detect(absolute_path).ok_or_else(|| anyhow!("unsupported file"))?;
    let source_bytes = bytes.len();
    let file_sha256 = hex_sha256(&bytes);
    if let Some(expected) = expected_revision
        && (expected.size_bytes != source_bytes as u64 || expected.sha256 != file_sha256)
    {
        return Err(SourceRevisionChanged {
            relative_path: relative_path.clone(),
            expected_size_bytes: expected.size_bytes,
            observed_size_bytes: source_bytes as u64,
            expected_sha256: expected.sha256.clone(),
            observed_sha256: file_sha256,
        }
        .into());
    }
    let content = match String::from_utf8(bytes) {
        Ok(content) => content,
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    };
    let byte_count = source_bytes as i64;

    let ast_eligible = descriptor
        .parser_language
        .map(syntax::supports)
        .unwrap_or(false);
    let use_tree_sitter = should_use_tree_sitter(ast_eligible, source_bytes);
    let (
        structure,
        imports,
        exports,
        call_references,
        diagnostics,
        symbols,
        chunk_blueprints,
        metrics,
        analysis_mode,
    ) = if let Some(language) = descriptor.parser_language {
        if use_tree_sitter {
            match parse_with_tree_sitter(cfg, language, &content, analysis_memory_guard.take())
                .await
            {
                Ok(parsed) => parsed,
                Err(error)
                    if error
                        .downcast_ref::<syntax::SyntaxAdmissionCancelled>()
                        .is_some() =>
                {
                    // A transient Resource Governor denial is not a successful semantic
                    // degradation. Preserve the previous canonical representation and let
                    // the existing maintenance cursor/requeue contract retry this file.
                    return Err(ResourceGovernorAdmissionClosed {
                        reason: format!(
                            "Tree-sitter analysis for {relative_path} ({language}) was cancelled by memory admission; refusing to publish a lexical-only downgrade and retrying after admission reopens"
                        ),
                    }
                    .into());
                }
                Err(error) => {
                    tracing::warn!(
                        path = %absolute_path.display(),
                        language,
                        error = %error,
                        "tree-sitter analysis unavailable, falling back to lexical-only analysis"
                    );
                    fallback_analysis(cfg, &content).await
                }
            }
        } else {
            if ast_eligible {
                tracing::info!(
                    path = %absolute_path.display(),
                    byte_count = source_bytes,
                    ast_limit_bytes = MAX_TREE_SITTER_ANALYSIS_BYTES,
                    "large source file uses bounded lexical chunking instead of a full syntax tree"
                );
            }
            fallback_analysis(cfg, &content).await
        }
    } else {
        fallback_analysis(cfg, &content).await
    };
    let line_count = metrics["total_lines"]
        .as_u64()
        .unwrap_or_else(|| content.lines().count() as u64) as i32;

    Ok(AnalyzedFile {
        absolute_path: absolute_path.to_path_buf(),
        relative_path,
        language: descriptor.parser_language.map(ToOwned::to_owned),
        source_kind: descriptor.source_kind.to_string(),
        ast_eligible,
        file_sha256,
        line_count,
        byte_count,
        content,
        analysis_mode: analysis_mode.clone(),
        metrics,
        structure,
        imports,
        exports,
        diagnostics,
        metadata: json!({
            "git_commit_sha": git_commit_sha,
            "source_kind": descriptor.source_kind,
            "parser_language": descriptor.parser_language,
            "ast_eligible": ast_eligible,
            "analysis_mode": analysis_mode,
            "call_references": call_references
        }),
        symbols,
        chunk_blueprints,
    })
}

async fn parse_with_tree_sitter(
    cfg: &AppConfig,
    language: &str,
    content: &str,
    analysis_memory_guard: Option<
        &mut dyn FnMut(syntax::SyntaxProgressPhase, Option<syntax::SyntaxPreflightContext>) -> bool,
    >,
) -> Result<TreeSitterAnalysis> {
    let analysis = match analysis_memory_guard {
        Some(guard) => syntax::analyze_with_progress_guard(cfg, language, content, guard)?,
        None => syntax::analyze(cfg, language, content)?,
    };
    let chunk_blueprints = if analysis.chunks.is_empty() {
        fallback_chunks(cfg, content).await
    } else {
        analysis
            .chunks
            .into_iter()
            .map(|chunk| ChunkBlueprint {
                chunk_index: chunk.chunk_index,
                total_chunks: chunk.total_chunks,
                start_line: chunk.start_line,
                end_line: chunk.end_line,
                start_byte: chunk.start_byte,
                end_byte: chunk.end_byte,
                token_count: 0,
                metadata: chunk.metadata,
            })
            .collect::<Vec<_>>()
    };

    Ok((
        analysis.structure,
        analysis.imports,
        analysis.exports,
        analysis.call_references,
        analysis.diagnostics,
        analysis.symbols,
        chunk_blueprints,
        analysis.metrics,
        "ast".to_string(),
    ))
}

async fn fallback_analysis(
    cfg: &AppConfig,
    content: &str,
) -> (
    Value,
    Value,
    Value,
    Value,
    Value,
    Vec<SymbolRecord>,
    Vec<ChunkBlueprint>,
    Value,
    String,
) {
    let mut total_lines = 0usize;
    let mut blank_lines = 0usize;
    for (line_index, line) in content.lines().enumerate() {
        total_lines += 1;
        if line.trim().is_empty() {
            blank_lines += 1;
        }
        if line_index % 4096 == 4095 {
            tokio::task::yield_now().await;
        }
    }
    let metrics = json!({
        "total_lines": total_lines,
        "code_lines": total_lines.saturating_sub(blank_lines),
        "comment_lines": 0,
        "blank_lines": blank_lines,
        "total_bytes": content.len(),
        "node_count": 0,
        "error_count": 0,
        "max_depth": 0
    });
    (
        json!([]),
        json!([]),
        json!([]),
        json!([]),
        json!([]),
        Vec::new(),
        fallback_chunks(cfg, content).await,
        metrics,
        "lexical_fallback".to_string(),
    )
}

async fn fallback_chunks(cfg: &AppConfig, content: &str) -> Vec<ChunkBlueprint> {
    fallback_chunks_for_indexing(
        content,
        cfg.fallback_chunk_lines,
        cfg.fallback_chunk_overlap_lines,
        cfg.chunk_max_bytes.min(MAX_FALLBACK_CHUNK_BYTES),
    )
    .await
}

#[derive(Clone, Copy)]
struct FallbackLineSegment {
    start_byte: usize,
    end_byte: usize,
    line: usize,
}

struct FallbackChunkBuilder<'a> {
    content: &'a str,
    max_lines: usize,
    overlap_lines: usize,
    max_chunk_bytes: usize,
    current_segments: Vec<FallbackLineSegment>,
    chunk_bytes: usize,
    lines_in_chunk: usize,
    last_line: Option<usize>,
    chunks: Vec<ChunkBlueprint>,
}

impl<'a> FallbackChunkBuilder<'a> {
    fn new(
        content: &'a str,
        max_lines: usize,
        overlap_lines: usize,
        max_chunk_bytes: usize,
    ) -> Self {
        Self {
            content,
            max_lines: max_lines.max(1),
            overlap_lines,
            max_chunk_bytes: max_chunk_bytes.max(4),
            current_segments: Vec::new(),
            chunk_bytes: 0,
            lines_in_chunk: 0,
            last_line: None,
            chunks: Vec::new(),
        }
    }

    fn push_segment(&mut self, segment: FallbackLineSegment) {
        let segment_bytes = segment.end_byte.saturating_sub(segment.start_byte);
        if !self.current_segments.is_empty()
            && (self.chunk_bytes.saturating_add(segment_bytes) > self.max_chunk_bytes
                || (self.last_line != Some(segment.line) && self.lines_in_chunk >= self.max_lines))
        {
            self.flush(true);
        }

        self.current_segments.push(segment);
        self.chunk_bytes = self.chunk_bytes.saturating_add(segment_bytes);
        if self.last_line != Some(segment.line) {
            self.lines_in_chunk += 1;
            self.last_line = Some(segment.line);
        }

        if self.chunk_bytes >= self.max_chunk_bytes || self.lines_in_chunk >= self.max_lines {
            self.flush(segment.end_byte < self.content.len());
        }
    }

    fn flush(&mut self, retain_overlap: bool) {
        if self.current_segments.is_empty() {
            return;
        }
        let first = self.current_segments[0];
        let last = *self
            .current_segments
            .last()
            .expect("nonempty fallback chunk segments");
        let chunk_content = &self.content[first.start_byte..last.end_byte];
        if !chunk_content.trim().is_empty() {
            self.chunks.push(ChunkBlueprint {
                chunk_index: self.chunks.len() as i32,
                total_chunks: 0,
                start_line: first.line.saturating_add(1) as i32,
                end_line: last.line.saturating_add(1) as i32,
                start_byte: first.start_byte as i32,
                end_byte: last.end_byte as i32,
                token_count: 0,
                metadata: json!({
                    "language": Value::Null,
                    "node_types": [],
                    "context_path": [],
                    "symbols_defined": [],
                    "has_error_nodes": false
                }),
            });
        }

        if retain_overlap {
            let overlap_target = self
                .overlap_lines
                .min(self.lines_in_chunk.saturating_sub(1));
            let mut cursor = self.current_segments.len();
            let mut distinct_lines = 0usize;
            let mut previous_line = None;
            while cursor > 0 {
                let line = self.current_segments[cursor - 1].line;
                if previous_line != Some(line) {
                    if distinct_lines >= overlap_target {
                        break;
                    }
                    distinct_lines += 1;
                    previous_line = Some(line);
                }
                cursor -= 1;
            }
            if cursor == 0 {
                // Fail toward forward progress if a future chunking change ever
                // makes the overlap consume the entire previous chunk.
                self.current_segments.clear();
            } else {
                self.current_segments.drain(..cursor);
            }
        } else {
            self.current_segments.clear();
        }

        self.chunk_bytes = 0;
        self.lines_in_chunk = 0;
        self.last_line = None;
        for segment in &self.current_segments {
            self.chunk_bytes = self
                .chunk_bytes
                .saturating_add(segment.end_byte.saturating_sub(segment.start_byte));
            if self.last_line != Some(segment.line) {
                self.lines_in_chunk += 1;
                self.last_line = Some(segment.line);
            }
        }
    }

    fn finish(mut self) -> Vec<ChunkBlueprint> {
        self.flush(false);
        let total_chunks = self.chunks.len() as i32;
        self.chunks
            .into_iter()
            .enumerate()
            .map(|(index, mut chunk)| {
                chunk.chunk_index = index as i32;
                chunk.total_chunks = total_chunks;
                chunk
            })
            .collect()
    }
}

async fn fallback_chunks_with_limits(
    content: &str,
    chunk_lines: usize,
    overlap_lines: usize,
    max_chunk_bytes: usize,
) -> Vec<ChunkBlueprint> {
    let mut builder =
        FallbackChunkBuilder::new(content, chunk_lines, overlap_lines, max_chunk_bytes);
    let mut byte_offset = 0usize;
    let mut segment_count = 0usize;
    for (line_index, raw_line) in content.split_inclusive('\n').enumerate() {
        let has_newline = raw_line.ends_with('\n');
        let without_newline = if has_newline {
            &raw_line[..raw_line.len() - 1]
        } else {
            raw_line
        };
        let line = if has_newline {
            without_newline
                .strip_suffix('\r')
                .unwrap_or(without_newline)
        } else {
            without_newline
        };
        let line_start = byte_offset;
        let line_content_end = line_start + line.len();
        let line_end = line_start + raw_line.len();
        if line.is_empty() {
            builder.push_segment(FallbackLineSegment {
                start_byte: line_start,
                end_byte: line_end,
                line: line_index,
            });
            segment_count += 1;
            if segment_count.is_multiple_of(256) {
                tokio::task::yield_now().await;
            }
        } else {
            let mut segment_start = line_start;
            while segment_start < line_content_end {
                let mut segment_end = segment_start
                    .saturating_add(max_chunk_bytes)
                    .min(line_content_end);
                while segment_end > segment_start && !content.is_char_boundary(segment_end) {
                    segment_end -= 1;
                }
                if segment_end == segment_start {
                    segment_end = (segment_start + 1..=line_end)
                        .find(|candidate| content.is_char_boundary(*candidate))
                        .unwrap_or(line_end);
                }
                let segment_end_with_line_ending = if segment_end == line_content_end {
                    line_end
                } else {
                    segment_end
                };
                builder.push_segment(FallbackLineSegment {
                    start_byte: segment_start,
                    end_byte: segment_end_with_line_ending,
                    line: line_index,
                });
                segment_count += 1;
                if segment_count.is_multiple_of(256) {
                    tokio::task::yield_now().await;
                }
                segment_start = segment_end;
            }
        }
        byte_offset += raw_line.len();
        if line_index % 256 == 255 {
            tokio::task::yield_now().await;
        }
    }
    builder.finish()
}

async fn fallback_chunks_for_indexing(
    content: &str,
    configured_chunk_lines: usize,
    overlap_lines: usize,
    max_chunk_bytes: usize,
) -> Vec<ChunkBlueprint> {
    let max_chunk_bytes = max_chunk_bytes.max(4);
    // Keep the byte ceiling authoritative for files with very short lines.
    // Otherwise a configured 100–200 line limit can create hundreds of
    // thousands of tiny chunks for minified/line-oriented data and amplify
    // per-chunk metadata memory far beyond the source-file size.
    let byte_bounded_line_limit = (max_chunk_bytes / 2).max(1);
    fallback_chunks_with_limits(
        content,
        configured_chunk_lines.max(byte_bounded_line_limit),
        overlap_lines,
        max_chunk_bytes,
    )
    .await
}

const MAX_EMBEDDING_TOKENS_PER_CHUNK: usize = 480;
const EMBEDDING_CHUNK_TOKEN_OVERLAP: usize = 32;
fn parse_process_memory_status(contents: &str) -> Option<(u64, u64)> {
    let mut resident_bytes = None;
    let mut peak_bytes = None;
    for line in contents.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        if !matches!(key, "VmRSS" | "VmHWM") {
            continue;
        }
        let bytes = value
            .trim()
            .strip_suffix("kB")
            .and_then(|value| value.trim().parse::<u64>().ok())?
            .saturating_mul(1024);
        match key {
            "VmRSS" => resident_bytes = Some(bytes),
            "VmHWM" => peak_bytes = Some(bytes),
            _ => unreachable!("filtered memory status key"),
        }
    }
    Some((resident_bytes?, peak_bytes?))
}

fn process_memory_readings() -> Option<(u64, u64)> {
    let contents = fs::read_to_string("/proc/self/status").ok()?;
    parse_process_memory_status(&contents)
}

fn process_memory_resident_delta(
    before: Option<(u64, u64)>,
    after: Option<(u64, u64)>,
) -> Option<u64> {
    let (before_rss, _) = before?;
    let (after_rss, _) = after?;
    let delta = after_rss.saturating_sub(before_rss);
    (delta > 0).then_some(delta)
}

// VmHWM is a process-lifetime high-water mark. If an earlier operation already
// established a higher peak, a later transient allocation that is freed before
// sampling is invisible here; preflight admission is therefore the safety gate,
// while this delta is only a post-hoc reservation reconciliation signal.
fn process_memory_delta(before: Option<(u64, u64)>, after: Option<(u64, u64)>) -> Option<u64> {
    let (_, before_peak) = before?;
    let (_, after_peak) = after?;
    Some(
        process_memory_resident_delta(before, after)
            .unwrap_or_default()
            .max(after_peak.saturating_sub(before_peak)),
    )
    .filter(|delta| *delta > 0)
}

fn embedding_batch_work_units(chunks: &[ChunkBlueprint], start: usize, end: usize) -> u128 {
    let Some(slice) = chunks.get(start..end) else {
        return 0;
    };
    let padded_tokens = slice
        .iter()
        .map(|chunk| chunk.token_count.max(1) as u128)
        .max()
        .unwrap_or(1);
    (slice.len() as u128).saturating_mul(padded_tokens.saturating_mul(padded_tokens))
}

fn bounded_embedding_batch_end(
    chunks: &[ChunkBlueprint],
    start: usize,
    memory_budget_bytes: Option<u64>,
    bytes_per_work_unit: Option<f64>,
) -> Result<(usize, usize, u128, u64)> {
    if start >= chunks.len() {
        return Ok((start, 0, 0, 0));
    }
    if memory_budget_bytes == Some(0) {
        return Err(ResourceGovernorAdmissionClosed {
            reason: "no unreserved Amai memory headroom remains for another embedding batch".into(),
        }
        .into());
    }
    let first_work_units = embedding_batch_work_units(chunks, start, start + 1).max(1);
    let max_work_units = match (memory_budget_bytes, bytes_per_work_unit) {
        (Some(memory_budget_bytes), Some(bytes_per_work_unit))
            if bytes_per_work_unit.is_finite() && bytes_per_work_unit > 0.0 =>
        {
            (memory_budget_bytes.saturating_sub(CODE_EMBEDDER_BATCH_WORKSPACE_BASE_BYTES) as f64
                / bytes_per_work_unit)
                .floor()
                .max(0.0)
                .min(u128::MAX as f64) as u128
        }
        _ => first_work_units,
    };
    if bytes_per_work_unit
        .filter(|value| value.is_finite() && *value > 0.0)
        .is_none()
        && memory_budget_bytes
            .is_some_and(|available| available < CODE_EMBEDDER_FIRST_BATCH_RESERVATION_BYTES)
    {
        return Err(ResourceGovernorAdmissionClosed {
            reason: format!(
                "fresh memory headroom ({memory_budget_bytes:?} bytes) is below the conservative cold first-inference reservation ({} bytes)",
                CODE_EMBEDDER_FIRST_BATCH_RESERVATION_BYTES
            ),
        }
        .into());
    }
    if max_work_units < first_work_units {
        let estimated_minimum = bytes_per_work_unit
            .filter(|value| value.is_finite() && *value > 0.0)
            .map(|value| {
                CODE_EMBEDDER_BATCH_WORKSPACE_BASE_BYTES
                    .saturating_add((value * first_work_units as f64).ceil() as u64)
            })
            .unwrap_or_default();
        return Err(ResourceGovernorAdmissionClosed {
            reason: format!(
                "fresh memory budget ({memory_budget_bytes:?} bytes) is below the measured minimum batch working set ({estimated_minimum} bytes)"
            ),
        }
        .into());
    }

    let mut end = start + 1;
    while end < chunks.len() {
        let candidate_work_units = embedding_batch_work_units(chunks, start, end + 1);
        if candidate_work_units > max_work_units {
            break;
        }
        end += 1;
    }
    let source_bytes = chunks[start..end]
        .iter()
        .map(|chunk| {
            usize::try_from(chunk.end_byte.saturating_sub(chunk.start_byte)).unwrap_or(usize::MAX)
        })
        .fold(0usize, usize::saturating_add);
    let work_units = embedding_batch_work_units(chunks, start, end);
    let estimated_memory_bytes = bytes_per_work_unit
        .filter(|value| value.is_finite() && *value > 0.0)
        .map(|value| {
            CODE_EMBEDDER_BATCH_WORKSPACE_BASE_BYTES
                .saturating_add((value * work_units as f64).ceil().min(u64::MAX as f64) as u64)
        })
        .unwrap_or(CODE_EMBEDDER_FIRST_BATCH_RESERVATION_BYTES);
    Ok((end, source_bytes, work_units, estimated_memory_bytes))
}

fn chunk_blueprint_part(source: &ChunkBlueprint, start_byte: i32, end_byte: i32) -> ChunkBlueprint {
    ChunkBlueprint {
        chunk_index: source.chunk_index,
        total_chunks: source.total_chunks,
        start_line: source.start_line,
        end_line: source.end_line,
        start_byte,
        end_byte,
        token_count: 0,
        metadata: source.metadata.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TokenizedChunk {
    source_offsets: Vec<(usize, usize)>,
    model_token_count: usize,
}

fn tokenizer_for_source_chunking(
    tokenizer: &tokenizers::Tokenizer,
) -> Result<tokenizers::Tokenizer> {
    let mut tokenizer = tokenizer.clone();
    tokenizer.with_truncation(None).map_err(|error| {
        anyhow!("failed to disable model truncation for source chunking: {error}")
    })?;
    Ok(tokenizer)
}

fn enforce_embedding_token_budget<F>(
    analyzed: &mut AnalyzedFile,
    mut token_metrics: F,
) -> Result<()>
where
    F: FnMut(&str) -> Result<TokenizedChunk>,
{
    let mut byte_bounded_chunks = Vec::with_capacity(analyzed.chunk_blueprints.len());
    for chunk in analyzed.chunk_blueprints.drain(..) {
        let source_start = usize::try_from(chunk.start_byte)
            .context("negative source start byte in code chunk")?;
        let source_end =
            usize::try_from(chunk.end_byte).context("negative source end byte in code chunk")?;
        let chunk_text = analyzed
            .content
            .get(source_start..source_end)
            .ok_or_else(|| {
                anyhow!(
                    "code chunk source span is invalid: {} [{}..{}]",
                    analyzed.relative_path,
                    source_start,
                    source_end
                )
            })?;
        if chunk_text.len() <= MAX_FALLBACK_CHUNK_BYTES {
            byte_bounded_chunks.push(chunk);
            continue;
        }
        let mut byte_start = 0usize;
        while byte_start < chunk_text.len() {
            let mut byte_end = byte_start
                .saturating_add(MAX_FALLBACK_CHUNK_BYTES)
                .min(chunk_text.len());
            while byte_end > byte_start && !chunk_text.is_char_boundary(byte_end) {
                byte_end -= 1;
            }
            if byte_end == byte_start {
                byte_end = (byte_start + 1..=chunk_text.len())
                    .find(|candidate| chunk_text.is_char_boundary(*candidate))
                    .ok_or_else(|| anyhow!("unable to find UTF-8 boundary in oversized chunk"))?;
            }
            let absolute_start = source_start.saturating_add(byte_start);
            let absolute_end = source_start.saturating_add(byte_end);
            let bounded = chunk_blueprint_part(
                &chunk,
                i32::try_from(absolute_start)
                    .context("byte-bounded chunk start exceeds supported byte range")?,
                i32::try_from(absolute_end)
                    .context("byte-bounded chunk end exceeds supported byte range")?,
            );
            // Line numbers are recomputed in one ordered source scan after all
            // byte/token splits. Avoid allocating one usize per source newline.
            byte_bounded_chunks.push(bounded);
            byte_start = byte_end;
        }
    }

    let mut bounded_chunks = Vec::with_capacity(byte_bounded_chunks.len());
    for mut chunk in byte_bounded_chunks {
        let source_start = usize::try_from(chunk.start_byte)
            .context("negative source start byte in code chunk")?;
        let source_end =
            usize::try_from(chunk.end_byte).context("negative source end byte in code chunk")?;
        let chunk_text = analyzed
            .content
            .get(source_start..source_end)
            .ok_or_else(|| {
                anyhow!(
                    "bounded code chunk source span is invalid: {} [{}..{}]",
                    analyzed.relative_path,
                    source_start,
                    source_end
                )
            })?;
        let tokenized = token_metrics(chunk_text)?;
        let offsets = &tokenized.source_offsets;
        if offsets.len() <= MAX_EMBEDDING_TOKENS_PER_CHUNK {
            chunk.token_count = tokenized.model_token_count;
            bounded_chunks.push(chunk);
            continue;
        }

        let mut token_start = 0usize;
        while token_start < offsets.len() {
            let token_end = token_start
                .saturating_add(MAX_EMBEDDING_TOKENS_PER_CHUNK)
                .min(offsets.len());
            let byte_start = if token_start == 0 {
                0
            } else {
                offsets[token_start].0
            };
            let byte_end = if token_end == offsets.len() {
                chunk_text.len()
            } else {
                offsets[token_end - 1].1.max(offsets[token_end].0)
            };
            if byte_start >= byte_end
                || byte_end > chunk_text.len()
                || !chunk_text.is_char_boundary(byte_start)
                || !chunk_text.is_char_boundary(byte_end)
            {
                return Err(anyhow!(
                    "tokenizer returned invalid byte offsets for {} token range {}..{}",
                    analyzed.relative_path,
                    token_start,
                    token_end
                ));
            }

            let absolute_start = source_start.saturating_add(byte_start);
            let absolute_end = source_start.saturating_add(byte_end);
            let mut bounded = chunk_blueprint_part(
                &chunk,
                i32::try_from(absolute_start)
                    .context("bounded code chunk start exceeds supported byte range")?,
                i32::try_from(absolute_end)
                    .context("bounded code chunk end exceeds supported byte range")?,
            );
            let bounded_text = chunk_text
                .get(byte_start..byte_end)
                .context("token-bounded source span is not a valid UTF-8 slice")?;
            bounded.token_count = token_metrics(bounded_text)?.model_token_count;
            // Line numbers are filled after sorting all final chunks by source offset.
            bounded_chunks.push(bounded);

            if token_end == offsets.len() {
                break;
            }
            let next_start = token_end.saturating_sub(EMBEDDING_CHUNK_TOKEN_OVERLAP);
            if next_start <= token_start {
                return Err(anyhow!(
                    "token-bound chunking made no progress for {}",
                    analyzed.relative_path
                ));
            }
            token_start = next_start;
        }
    }

    bounded_chunks.sort_by_key(|chunk| (chunk.start_byte, chunk.end_byte));
    let mut scanned_until = 0usize;
    let mut newlines_before = 0usize;
    for chunk in &mut bounded_chunks {
        let source_start = usize::try_from(chunk.start_byte)
            .context("negative source start byte in final code chunk")?;
        while scanned_until < source_start {
            if analyzed.content.as_bytes()[scanned_until] == b'\n' {
                newlines_before = newlines_before.saturating_add(1);
            }
            scanned_until += 1;
        }
        let start_line = newlines_before.saturating_add(1);
        let chunk_text = analyzed
            .content
            .get(source_start..chunk.end_byte as usize)
            .ok_or_else(|| {
                anyhow!(
                    "final code chunk source span is invalid: {} [{}..{}]",
                    analyzed.relative_path,
                    source_start,
                    chunk.end_byte
                )
            })?;
        let part_newlines = chunk_text.bytes().filter(|byte| *byte == b'\n').count();
        let ends_with_newline = chunk_text.ends_with('\n');
        chunk.start_line = i32::try_from(start_line)
            .context("code chunk start line exceeds supported signed 32-bit range")?;
        chunk.end_line = i32::try_from(
            (start_line.saturating_sub(1) + part_newlines + usize::from(!ends_with_newline))
                .max(start_line),
        )
        .context("code chunk end line exceeds supported signed 32-bit range")?;
    }

    let total_chunks = i32::try_from(bounded_chunks.len())
        .context("code document contains more than i32::MAX chunks")?;
    for (index, chunk) in bounded_chunks.iter_mut().enumerate() {
        chunk.chunk_index = i32::try_from(index).context("code chunk index overflow")?;
        chunk.total_chunks = total_chunks;
    }
    analyzed.chunk_blueprints = bounded_chunks;
    Ok(())
}

async fn embed_chunk_vectors(
    cfg: &AppConfig,
    analyzed: &AnalyzedFile,
    slot: &mut CodeEmbedderSlot,
) -> Result<Vec<Vec<f32>>> {
    // Keep each ONNX inference call within the explicit chunk-count and byte budgets. Avoid
    // cloning the entire file's chunk text into a second Vec: only one bounded text batch is
    // materialized at a time; returned vectors remain ordered for single-document publication.
    let mut vectors = Vec::with_capacity(analyzed.chunk_blueprints.len());
    let mut batch_start = 0usize;
    while batch_start < analyzed.chunk_blueprints.len() {
        let budget = slot.ensure_resource_admission_open()?;
        slot.ensure_file_working_set_budget(analyzed, budget.as_ref())?;
        slot.ensure_model(cfg, budget.as_ref()).await?;
        let unprofiled_model_batch_guard = if slot
            .model_name
            .as_deref()
            .zip(slot.intra_threads)
            .is_some_and(|(model_name, threads)| {
                !code_embedder_memory_profile_qualified(model_name, threads)
            }) {
            let memory_budget = Arc::clone(
                CODE_INDEX_MEMORY_BUDGET.get_or_init(|| Arc::new(DynamicMemoryBudget::default())),
            );
            Some(ModelWorkPermitGuard::new(
                memory_budget.try_acquire_unknown_model_work()?,
            ))
        } else {
            None
        };
        // The file-level permit and any other Amai reservations already consume part of
        // the shared capacity. Size this inference batch only from the remaining headroom,
        // then reserve its measured temporary workspace before allocating its text batch.
        let memory_budget_bytes = available_code_index_memory_bytes();
        let (batch_end, batch_bytes, work_units, estimated_memory_bytes) =
            bounded_embedding_batch_end(
                &analyzed.chunk_blueprints,
                batch_start,
                memory_budget_bytes,
                slot.observed_embedding_bytes_per_work_unit,
            )?;
        let _batch_memory_permit = try_acquire_code_index_memory_bytes(estimated_memory_bytes)?
            .ok_or_else(|| ResourceGovernorAdmissionClosed {
                reason: format!(
                    "remaining Amai memory headroom changed before reserving the next embedding batch (estimated={estimated_memory_bytes} bytes, available={memory_budget_bytes:?} bytes)"
                ),
            })?;
        if batch_end <= batch_start {
            return Err(anyhow!(
                "code embedding batch made no progress at chunk {} for {}",
                batch_start,
                analyzed.relative_path
            ));
        }
        let chunk_batch = &analyzed.chunk_blueprints[batch_start..batch_end];
        let texts = chunk_batch
            .iter()
            .map(|chunk| {
                let start = usize::try_from(chunk.start_byte)
                    .context("negative chunk start byte before embedding")?;
                let end = usize::try_from(chunk.end_byte)
                    .context("negative chunk end byte before embedding")?;
                analyzed
                    .content
                    .get(start..end)
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        anyhow!(
                            "chunk span is outside source content before embedding: {} [{}..{}]",
                            analyzed.relative_path,
                            start,
                            end
                        )
                    })
            })
            .collect::<Result<Vec<_>>>()?;
        let batch_started = Instant::now();
        let memory_before = process_memory_readings();
        let mut embedder = slot
            .embedder
            .take()
            .ok_or_else(|| anyhow!("code embedding model disappeared before inference"))?;
        slot.in_flight = Some(tokio::task::spawn_blocking(move || {
            let result = embedder.embed(&texts, Some(texts.len()));
            let memory_delta = process_memory_delta(memory_before, process_memory_readings());
            // Keep unprofiled inference admission blocked through the native call and until
            // a later RAM sample can account for its actual working set, even if the slot or
            // maintenance future is dropped while the blocking worker is still running.
            drop(unprofiled_model_batch_guard);
            CodeEmbedderWorkerResult::Embedded(embedder, result, memory_delta, work_units)
        }));
        let joined = match (&mut *slot
            .in_flight
            .as_mut()
            .expect("batch handle was just stored"))
            .await
        {
            Ok(joined) => joined,
            Err(error) => {
                slot.in_flight = None;
                slot.embedder = None;
                slot.model_name = None;
                slot.intra_threads = None;
                return Err(error).context("background code embedding batch failed");
            }
        };
        slot.in_flight = None;
        let mut batch_vectors = match joined {
            CodeEmbedderWorkerResult::Embedded(
                embedder,
                result,
                memory_delta,
                measured_work_units,
            ) => {
                slot.observe_embedding_memory(memory_delta, measured_work_units);
                slot.embedder = Some(embedder);
                result?
            }
            CodeEmbedderWorkerResult::Initialized { .. } => {
                slot.embedder = None;
                slot.model_name = None;
                slot.intra_threads = None;
                return Err(anyhow!(
                    "embedding worker returned model initialization during inference"
                ));
            }
        };
        if batch_vectors.len() != chunk_batch.len() {
            return Err(anyhow!(
                "embedding count mismatch: expected {}, got {}",
                chunk_batch.len(),
                batch_vectors.len()
            ));
        }
        for vector in &batch_vectors {
            if vector.len() as u64 != cfg.qdrant_code_dim {
                return Err(anyhow!(
                    "embedding size mismatch: expected {}, got {}",
                    cfg.qdrant_code_dim,
                    vector.len()
                ));
            }
        }
        vectors.append(&mut batch_vectors);
        let batch_elapsed = batch_started.elapsed();
        eprintln!(
            "Amai code embedding progress: file={} chunks={}/{} source_bytes={} estimated_batch_memory_bytes={} padded_token_work_units={} elapsed_ms={} intra_threads={}",
            analyzed.relative_path,
            batch_end,
            analyzed.chunk_blueprints.len(),
            batch_bytes,
            estimated_memory_bytes,
            work_units,
            batch_elapsed.as_millis(),
            slot.intra_threads.unwrap_or(1)
        );
        if let Some(budget) = slot.current_resource_budget()
            && budget.enforced
        {
            let threads = slot.intra_threads.unwrap_or(1).max(1) as f64;
            let duty_cycle = (budget.cpu_budget_cores.unwrap_or(0.0) / threads).clamp(0.0, 1.0);
            if duty_cycle > 0.0 && duty_cycle < 1.0 {
                let delay_seconds = batch_elapsed.as_secs_f64() * (1.0 / duty_cycle - 1.0);
                if delay_seconds.is_finite() && delay_seconds > 0.0 {
                    tokio::time::sleep(Duration::from_secs_f64(delay_seconds)).await;
                }
            }
        }
        batch_start = batch_end;
        // Let the maintenance timeout/shutdown path run between bounded native inference calls.
        // A single ONNX call is synchronous, but its input is now bounded by the batch byte cap.
        tokio::task::yield_now().await;
    }
    Ok(vectors)
}

fn vector_points_from_embeddings(
    document_id: Uuid,
    project: &ProjectRecord,
    namespace: &NamespaceRecord,
    analyzed: &AnalyzedFile,
    vectors: Vec<Vec<f32>>,
) -> Vec<VectorPoint> {
    analyzed
        .chunk_blueprints
        .iter()
        .zip(vectors)
        .map(|(chunk, vector)| VectorPoint {
            point_id: Uuid::new_v4(),
            vector,
            payload: json!({
                "project_id": project.project_id,
                "project_code": project.code,
                "namespace_id": namespace.namespace_id,
                "namespace_code": namespace.code,
                "repo_root": project.repo_root,
                "relative_path": analyzed.relative_path,
                "absolute_path": analyzed.absolute_path.display().to_string(),
                "language": analyzed.language,
                "source_kind": analyzed.source_kind,
                "document_id": document_id,
                "file_sha256": analyzed.file_sha256,
                "chunk_index": chunk.chunk_index,
                "total_chunks": chunk.total_chunks,
                "start_line": chunk.start_line,
                "end_line": chunk.end_line,
                "trust_level": "local_repo"
            }),
        })
        .collect()
}

#[cfg(test)]
fn to_chunk_records(
    collection_alias: &str,
    points: Vec<VectorPoint>,
    blueprints: &[ChunkBlueprint],
) -> Vec<ChunkRecord> {
    blueprints
        .iter()
        .zip(points)
        .map(|(chunk, point)| ChunkRecord {
            chunk_id: Uuid::new_v4(),
            qdrant_point_id: Some(point.point_id),
            qdrant_collection_alias: Some(collection_alias.to_string()),
            chunk_index: chunk.chunk_index,
            total_chunks: chunk.total_chunks,
            start_line: chunk.start_line,
            end_line: chunk.end_line,
            start_byte: chunk.start_byte,
            end_byte: chunk.end_byte,
            metadata: chunk.metadata.clone(),
        })
        .collect()
}

fn into_chunk_records(
    collection_alias: &str,
    point_ids: Vec<Uuid>,
    blueprints: Vec<ChunkBlueprint>,
) -> Result<Vec<ChunkRecord>> {
    let unique_point_ids = point_ids.iter().copied().collect::<BTreeSet<_>>();
    if unique_point_ids.len() != point_ids.len() {
        bail!("Qdrant returned duplicate point IDs for distinct indexed chunks");
    }
    if point_ids.len() != blueprints.len() {
        return Err(anyhow!(
            "Qdrant point ID count mismatch: expected {} for indexed chunks, got {}",
            blueprints.len(),
            point_ids.len()
        ));
    }
    Ok(blueprints
        .into_iter()
        .zip(point_ids)
        .map(|(chunk, point_id)| ChunkRecord {
            chunk_id: Uuid::new_v4(),
            qdrant_point_id: Some(point_id),
            qdrant_collection_alias: Some(collection_alias.to_string()),
            chunk_index: chunk.chunk_index,
            total_chunks: chunk.total_chunks,
            start_line: chunk.start_line,
            end_line: chunk.end_line,
            start_byte: chunk.start_byte,
            end_byte: chunk.end_byte,
            metadata: chunk.metadata,
        })
        .collect())
}

fn into_chunk_records_without_vectors(blueprints: Vec<ChunkBlueprint>) -> Result<Vec<ChunkRecord>> {
    Ok(blueprints
        .into_iter()
        .map(|chunk| ChunkRecord {
            chunk_id: Uuid::new_v4(),
            qdrant_point_id: None,
            qdrant_collection_alias: None,
            chunk_index: chunk.chunk_index,
            total_chunks: chunk.total_chunks,
            start_line: chunk.start_line,
            end_line: chunk.end_line,
            start_byte: chunk.start_byte,
            end_byte: chunk.end_byte,
            metadata: chunk.metadata,
        })
        .collect())
}

async fn resolve_git_commit(repo_root: &str) -> Result<String> {
    let output = tokio::process::Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .arg("rev-parse")
        .arg("HEAD")
        .output()
        .await?;
    if !output.status.success() {
        return Err(anyhow!("git rev-parse failed for {repo_root}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn hex_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

async fn hash_file_sha256(index_root: &Path, path: &Path) -> Result<(String, u64)> {
    let mut file = open_regular_source_file_no_follow(index_root, path)
        .await
        .with_context(|| format!("failed to open source file for hashing {}", path.display()))?;
    // The inventory metadata may become stale before hashing starts. Validate the
    // opened file and the running byte count to keep snapshot hashing bounded.
    ensure_supported_source_size(path, file.metadata().await?.len())?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut byte_count = 0u64;
    loop {
        let read = file.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        byte_count = byte_count.saturating_add(read as u64);
        ensure_supported_source_size(path, byte_count)?;
        hasher.update(&buffer[..read]);
        tokio::task::yield_now().await;
    }
    Ok((format!("{:x}", hasher.finalize()), byte_count))
}

#[cfg(test)]
async fn snapshot_source_revision_is_current(
    index_root: &Path,
    relative_path: &Path,
    expected: &CodeIndexSourceRevision,
) -> Result<bool> {
    if source_metadata_relative_no_follow(index_root, relative_path)?.is_none() {
        return Ok(false);
    }
    let path = index_root.join(relative_path);
    let (observed_sha256, observed_size_bytes) = match hash_file_sha256(index_root, &path).await {
        Ok(revision) => revision,
        Err(error) if source_path_is_missing_or_symlink(&error) => return Ok(false),
        Err(error) => return Err(error),
    };
    if observed_size_bytes != expected.size_bytes || observed_sha256 != expected.sha256 {
        return Err(SourceRevisionChanged {
            relative_path: relative_path.display().to_string(),
            expected_size_bytes: expected.size_bytes,
            observed_size_bytes,
            expected_sha256: expected.sha256.clone(),
            observed_sha256,
        }
        .into());
    }
    Ok(true)
}

async fn revalidate_snapshot_live_inventory(
    index_root: &Path,
    snapshot: &CodeIndexSnapshot,
) -> Result<Vec<String>> {
    let mut currently_indexable = Vec::with_capacity(snapshot.source_revisions.len());
    let path_policy = load_code_index_path_policy(index_root)?;
    if snapshot.path_policy_sha256 != path_policy.sha256 {
        return Err(SourcePathPolicyChanged {
            expected_sha256: snapshot.path_policy_sha256.clone(),
            observed_sha256: path_policy.sha256,
        }
        .into());
    }
    for entry in code_index_source_walker(index_root, &path_policy).build() {
        let entry = entry.with_context(|| {
            format!(
                "incomplete final source inventory while reconciling {}; refusing stale-document deletion",
                index_root.display()
            )
        })?;
        if !entry
            .file_type()
            .map(|kind| kind.is_file())
            .unwrap_or(false)
        {
            continue;
        }
        let file = entry.into_path();
        if path_policy.excludes(index_root, &file, false)? || detect(&file).is_none() {
            continue;
        }
        let relative_path = relative_source_path_string(index_root, &file)?;
        let (observed_sha256, observed_size_bytes) = match hash_file_sha256(index_root, &file).await
        {
            Ok(revision) => revision,
            Err(error) if source_path_is_missing_or_symlink(&error) => continue,
            Err(error) => return Err(error),
        };
        let Some(expected) = snapshot.source_revisions.get(&relative_path) else {
            return Err(SourceInventoryChanged { relative_path }.into());
        };
        if observed_size_bytes != expected.size_bytes || observed_sha256 != expected.sha256 {
            return Err(SourceRevisionChanged {
                relative_path,
                expected_size_bytes: expected.size_bytes,
                observed_size_bytes,
                expected_sha256: expected.sha256.clone(),
                observed_sha256,
            }
            .into());
        }
        currently_indexable.push(relative_path);
    }
    Ok(currently_indexable)
}

fn bounded_file_size_batch_end(file_sizes: &[u64], max_files: usize) -> (usize, bool) {
    if max_files == 0 || file_sizes.is_empty() {
        return (0, false);
    }
    let proposed_end = max_files.min(file_sizes.len());
    for (offset, size) in file_sizes[..proposed_end].iter().enumerate() {
        if *size >= LARGE_FILE_BATCH_THRESHOLD_BYTES {
            return if offset == 0 {
                (1, true)
            } else {
                (offset, false)
            };
        }
    }
    (proposed_end, false)
}

#[cfg(test)]
pub(super) mod tests {
    use super::{
        AnalyzedFile, CODE_INDEX_PATH_POLICY_FILE, ChunkBlueprint, IndexProjectLockedFileCtx,
        MAX_CODE_INDEX_PATH_POLICY_BYTES, QdrantCompensationPolicy, QdrantPostgresConsistencyState,
        QdrantPostgresFailureMode, QdrantPostgresRequiredAction, SourcePathPolicyChanged,
        SourceRevisionChanged, VectorPoint, acquire_code_index_memory_permit, analyze_file,
        append_code_index_snapshot_hash_batch, build_qdrant_postgres_inconsistent_state_error,
        canonicalize_existing_dir, code_index_path_policy_sha256, collect_explicit_files,
        collect_files, compile_code_index_path_policy, compute_parser_coverage_ratio,
        create_directory_path_no_follow, document_index_advisory_lock_key,
        emit_qdrant_postgres_failure_verdict_log, ensure_code_index_path_policy_revision,
        finalize_existing_document_commit_outcome_unknown_after_qdrant_update,
        finalize_existing_document_postgres_failure_after_qdrant_update,
        finalize_new_document_commit_outcome_unknown_after_qdrant_update,
        finalize_new_document_postgres_failure_after_qdrant_update,
        finalize_postgres_failure_without_qdrant_update,
        handle_replace_document_index_failure_after_qdrant_update, hex_sha256,
        index_project_file_under_lock, load_code_index_path_policy,
        load_code_index_path_policy_from_config_root, open_directory_path_no_follow,
        open_regular_source_file_no_follow, persist_qdrant_cleanup_replay_cursor,
        persist_qdrant_orphan_cleanup_marker,
        qdrant_compensation_policy_for_replace_document_index_phase,
        qdrant_orphan_cleanup_queue_dir, read_bounded_regular_file_at,
        read_qdrant_cleanup_replay_cursor, relative_source_path_string,
        remove_regular_file_no_follow, render_qdrant_postgres_failure_verdict_log,
        repair_edge_cache_document_if_revision_mismatch,
        repair_edge_cache_document_if_revision_mismatch_under_registered_root,
        replay_pending_qdrant_orphan_cleanup, replay_pending_qdrant_orphan_cleanup_with_stats,
        select_fair_qdrant_cleanup_marker_names, should_skip_edge_cache_documents,
        source_metadata_relative_no_follow, source_path_is_indexable_with_policy,
        stale_document_path_is_regular_file, to_chunk_records,
        upsert_document_points_with_reservation, validate_qdrant_orphan_cleanup_marker_shape,
        vector_points_from_embeddings,
    };
    use crate::cli::IndexProjectArgs;
    use crate::config::AppConfig;
    use crate::edge_cache;
    use crate::postgres;
    use crate::postgres::{
        DocumentRecord, NamespaceRecord, ProjectRecord, ReplaceDocumentIndexError,
        ReplaceDocumentIndexErrorPhase, connect_admin, ensure_namespace,
        get_document_id_for_namespace_relative_path, get_project_by_code,
        replace_document_index_with_document_id, take_observability_profile_test_logs,
    };
    use crate::qdrant;
    use anyhow::{Context, Result, anyhow};
    use serde_json::json;
    use std::collections::BTreeMap;
    use std::fs;
    use std::os::fd::AsFd;
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::path::PathBuf;
    use std::sync::OnceLock;
    use std::sync::atomic::AtomicBool;
    pub(super) use std::sync::atomic::Ordering as AtomicOrdering;
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::runtime::Runtime;
    use uuid::Uuid;

    static INDEXER_RUNTIME_FAULT_TEST_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

    fn validate_disposable_postgres_test_dsn(dsn: &str) -> Result<()> {
        let config = dsn
            .parse::<tokio_postgres::Config>()
            .context("invalid AMAI_TEST_POSTGRES_DSN")?;
        anyhow::ensure!(
            config.get_dbname() == Some("amai_test"),
            "indexer integration tests require database amai_test"
        );
        anyhow::ensure!(
            config.get_user() == Some("amai_test"),
            "indexer integration tests require dedicated amai_test user"
        );
        let ports = config.get_ports();
        anyhow::ensure!(
            ports.len() == 1 && ports[0] == 55433,
            "indexer integration tests require dedicated disposable PostgreSQL port 55433"
        );
        let hosts = config.get_hosts();
        anyhow::ensure!(
            hosts.len() == 1,
            "indexer integration tests require one explicit loopback PostgreSQL host"
        );
        match &hosts[0] {
            tokio_postgres::config::Host::Tcp(host) => {
                let address = host.parse::<std::net::IpAddr>().context(
                    "PostgreSQL test host must be a literal loopback IP, not a hostname",
                )?;
                anyhow::ensure!(
                    address.is_loopback(),
                    "refusing non-loopback PostgreSQL test host"
                );
            }
            #[cfg(unix)]
            tokio_postgres::config::Host::Unix(_) => {
                anyhow::bail!("indexer integration tests require explicit TCP loopback PostgreSQL")
            }
        }
        Ok(())
    }

    pub(super) fn validate_disposable_point_id_test_targets(
        dsn: &str,
        qdrant_url: &str,
    ) -> Result<()> {
        let config = dsn
            .parse::<tokio_postgres::Config>()
            .context("invalid AMAI_TEST_POSTGRES_DSN")?;
        anyhow::ensure!(
            config.get_dbname() == Some("amai_test"),
            "point-ID integration tests require database amai_test"
        );
        anyhow::ensure!(
            config.get_user() == Some("amai_test"),
            "point-ID integration tests require the dedicated amai_test database user"
        );
        let ports = config.get_ports();
        anyhow::ensure!(
            ports.len() == 1 && ports[0] == 55433,
            "point-ID integration tests are restricted to the dedicated disposable PostgreSQL port 55433"
        );
        let hosts = config.get_hosts();
        anyhow::ensure!(
            hosts.len() == 1,
            "point-ID integration tests require one explicit loopback PostgreSQL host"
        );
        match &hosts[0] {
            tokio_postgres::config::Host::Tcp(host) => {
                let address = host.parse::<std::net::IpAddr>().context(
                    "PostgreSQL test host must be a literal loopback IP, not a hostname",
                )?;
                anyhow::ensure!(
                    address.is_loopback(),
                    "refusing non-loopback PostgreSQL test host"
                );
            }
            #[cfg(unix)]
            tokio_postgres::config::Host::Unix(_) => {
                anyhow::bail!(
                    "point-ID integration tests require an explicit TCP loopback PostgreSQL host"
                );
            }
        }
        let authority = qdrant_url
            .strip_prefix("http://127.0.0.1:")
            .context("Qdrant test endpoint must be explicit HTTP on 127.0.0.1")?;
        let port_text = authority.split('/').next().unwrap_or_default();
        anyhow::ensure!(
            !port_text.is_empty()
                && !authority.contains('/')
                && !authority.contains('?')
                && !authority.contains('#'),
            "Qdrant test endpoint must not contain path, query, or fragment"
        );
        let port = port_text
            .parse::<u16>()
            .context("invalid Qdrant test port")?;
        anyhow::ensure!(
            (32768..=60999).contains(&port) && !matches!(port, 56333 | 56334),
            "Qdrant integration tests require an ephemeral/high loopback port and reject protected live-service ports; refusing {port}"
        );
        Ok(())
    }

    async fn spawn_postgres_commit_ack_drop_proxy(
        upstream: std::net::SocketAddr,
    ) -> Result<(
        std::net::SocketAddr,
        tokio::sync::oneshot::Receiver<()>,
        tokio::task::JoinHandle<Result<()>>,
    )> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
        let proxy_address = listener.local_addr()?;
        let (dropped_tx, dropped_rx) = tokio::sync::oneshot::channel();
        let proxy_task = tokio::spawn(async move {
            let (client_stream, _) = listener.accept().await?;
            let server_stream = tokio::net::TcpStream::connect(upstream).await?;
            let (mut client_read, mut client_write) = client_stream.into_split();
            let (mut server_read, mut server_write) = server_stream.into_split();
            let client_to_server = tokio::spawn(async move {
                let _ = tokio::io::copy(&mut client_read, &mut server_write).await;
            });
            let mut first_backend_byte = true;
            loop {
                let mut first = [0u8; 1];
                if server_read.read_exact(&mut first).await.is_err() {
                    client_to_server.abort();
                    return Ok::<(), anyhow::Error>(());
                }
                // PostgreSQL may answer the initial SSLRequest with a single-byte N/S
                // before it starts sending framed backend protocol messages.
                if first_backend_byte && matches!(first[0], b'N' | b'S') {
                    client_write.write_all(&first).await?;
                    continue;
                }
                let mut header = [0u8; 5];
                header[0] = first[0];
                server_read.read_exact(&mut header[1..]).await?;
                let message_length =
                    u32::from_be_bytes(header[1..5].try_into().expect("four-byte message length"))
                        as usize;
                anyhow::ensure!(
                    (4..=16 * 1024 * 1024).contains(&message_length),
                    "PostgreSQL backend message length is outside the test proxy bound: {message_length}"
                );
                let mut payload = vec![0u8; message_length - 4];
                server_read.read_exact(&mut payload).await?;
                first_backend_byte = false;
                if header[0] == b'C' && payload.as_slice() == b"COMMIT\0" {
                    let _ = dropped_tx.send(());
                    let _ = client_write.shutdown().await;
                    client_to_server.abort();
                    let _ = client_to_server.await;
                    return Ok(());
                }
                client_write.write_all(&header).await?;
                client_write.write_all(&payload).await?;
            }
        });
        Ok((proxy_address, dropped_rx, proxy_task))
    }

    #[test]
    fn point_id_integration_target_guard_rejects_non_isolated_endpoints() {
        assert!(
            validate_disposable_postgres_test_dsn(
                "host=127.0.0.1 port=55433 dbname=amai_test user=amai_test",
            )
            .is_ok()
        );
        assert!(
            validate_disposable_postgres_test_dsn(
                "host=10.0.0.4 port=55433 dbname=amai_test user=amai_test",
            )
            .is_err()
        );
        assert!(
            validate_disposable_postgres_test_dsn(
                "host=127.0.0.1 port=5432 dbname=amai_test user=amai_test",
            )
            .is_err()
        );
        assert!(
            validate_disposable_postgres_test_dsn(
                "host=127.0.0.1 port=55433 dbname=agent_memory_index user=amai_test",
            )
            .is_err()
        );
        assert!(
            validate_disposable_point_id_test_targets(
                "host=127.0.0.1 port=55433 dbname=amai_test user=amai_test",
                "http://127.0.0.1:56335",
            )
            .is_ok()
        );
        assert!(
            validate_disposable_point_id_test_targets(
                "host=10.0.0.4 port=55433 dbname=amai_test user=amai_test",
                "http://127.0.0.1:56335",
            )
            .is_err()
        );
        assert!(
            validate_disposable_point_id_test_targets(
                "host=127.0.0.1 port=55433 dbname=agent_memory_index user=amai_test",
                "http://127.0.0.1:56335",
            )
            .is_err()
        );
        assert!(
            validate_disposable_point_id_test_targets(
                "host=127.0.0.1 port=55433 dbname=amai_test user=amai_test",
                "http://127.0.0.1:56333",
            )
            .is_err()
        );
        assert!(
            validate_disposable_point_id_test_targets(
                "host=127.0.0.1 port=5432 dbname=amai_test user=amai_test",
                "http://127.0.0.1:56335",
            )
            .is_err()
        );
    }

    fn load_runtime_test_env() {
        if let Ok(env_text) =
            std::fs::read_to_string(".env").or_else(|_| std::fs::read_to_string(".env.example"))
        {
            for line in env_text.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                if let Some((key, value)) = trimmed.split_once('=') {
                    let key = key.trim();
                    // Runtime test fixtures must never inherit production writer or
                    // Qdrant credentials from .env. Tests that exercise those
                    // identities set their own disposable credentials explicitly.
                    if matches!(
                        key,
                        "AMI_INDEXER_POSTGRES_DSN"
                            | "AMI_INDEXER_DB_USER"
                            | "AMI_INDEXER_DB_PASSWORD"
                            | "AMI_REQUIRE_INDEXER_POSTGRES_DSN"
                            | "AMI_QDRANT_API_KEY"
                            | "AMI_REQUIRE_QDRANT_API_KEY"
                    ) {
                        continue;
                    }
                    unsafe {
                        if std::env::var_os(key).is_none() {
                            std::env::set_var(key, value.trim_matches('\"'));
                        }
                    }
                }
            }
        }
    }

    pub(super) struct ScopedEnvVar {
        key: &'static str,
        previous: Option<std::ffi::OsString>,
    }

    impl ScopedEnvVar {
        pub(super) fn set(key: &'static str, value: &str) -> Self {
            let previous = std::env::var_os(key);
            unsafe {
                std::env::set_var(key, value);
            }
            Self { key, previous }
        }

        pub(super) fn remove(key: &'static str) -> Self {
            let previous = std::env::var_os(key);
            unsafe {
                std::env::remove_var(key);
            }
            Self { key, previous }
        }
    }

    impl Drop for ScopedEnvVar {
        fn drop(&mut self) {
            if let Some(previous) = &self.previous {
                unsafe {
                    std::env::set_var(self.key, previous);
                }
            } else {
                unsafe {
                    std::env::remove_var(self.key);
                }
            }
        }
    }

    pub(super) fn configure_disposable_postgres_test_env() -> Result<Vec<ScopedEnvVar>> {
        load_runtime_test_env();
        let test_dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        validate_disposable_postgres_test_dsn(&test_dsn)?;
        Ok(vec![
            ScopedEnvVar::remove("AMAI_TEST_SOURCE_DRIFT_AFTER_QDRANT_STAGING_PATH"),
            ScopedEnvVar::set("AMI_POSTGRES_DSN", &test_dsn),
            ScopedEnvVar::set("AMI_APP_POSTGRES_DSN", &test_dsn),
            ScopedEnvVar::set("AMI_PG_DB", "amai_test"),
            // These tests use their explicitly scoped admin connection. Never
            // inherit a writer DSN or strict-writer flag from the host process.
            ScopedEnvVar::remove("AMI_INDEXER_POSTGRES_DSN"),
            ScopedEnvVar::remove("AMI_INDEXER_DB_USER"),
            ScopedEnvVar::remove("AMI_INDEXER_DB_PASSWORD"),
            ScopedEnvVar::set("AMI_REQUIRE_INDEXER_POSTGRES_DSN", "0"),
        ])
    }

    pub(super) async fn assert_document_qdrant_matches_postgres(
        db: &tokio_postgres::Client,
        qdrant_client: &qdrant_client::Qdrant,
        cfg: &AppConfig,
        project: &ProjectRecord,
        namespace: &NamespaceRecord,
        relative_path: &str,
    ) -> Result<Uuid> {
        let document_id =
            get_document_id_for_namespace_relative_path(db, namespace.namespace_id, relative_path)
                .await?
                .ok_or_else(|| anyhow!("missing PostgreSQL code document for {relative_path}"))?;
        let postgres_point_ids = postgres::list_document_qdrant_point_ids(
            db,
            project.project_id,
            namespace.namespace_id,
            document_id,
            &cfg.qdrant_alias_code,
        )
        .await?;
        let mut qdrant_point_ids = qdrant::snapshot_document_points_for_tests(
            qdrant_client,
            &cfg.qdrant_alias_code,
            project.project_id,
            &project.code,
            namespace.namespace_id,
            &namespace.code,
            document_id,
        )
        .await?
        .into_iter()
        .map(|point| point.point_id)
        .collect::<Vec<_>>();
        qdrant_point_ids.sort_unstable();
        anyhow::ensure!(
            postgres_point_ids == qdrant_point_ids,
            "PostgreSQL/Qdrant point ownership mismatch for {relative_path}: postgres={} qdrant={}",
            postgres_point_ids.len(),
            qdrant_point_ids.len()
        );
        anyhow::ensure!(
            !postgres_point_ids.is_empty(),
            "indexed source file {relative_path} must own at least one Qdrant point"
        );
        Ok(document_id)
    }

    pub(super) async fn assert_document_qdrant_points_absent(
        qdrant_client: &qdrant_client::Qdrant,
        cfg: &AppConfig,
        project: &ProjectRecord,
        namespace: &NamespaceRecord,
        document_id: Uuid,
    ) -> Result<()> {
        let points = qdrant::snapshot_document_points_for_tests(
            qdrant_client,
            &cfg.qdrant_alias_code,
            project.project_id,
            &project.code,
            namespace.namespace_id,
            &namespace.code,
            document_id,
        )
        .await?;
        anyhow::ensure!(
            points.is_empty(),
            "stale Qdrant points remain for retired document {document_id}"
        );
        Ok(())
    }

    pub(super) async fn assert_namespace_qdrant_matches_postgres(
        db: &tokio_postgres::Client,
        qdrant_client: &qdrant_client::Qdrant,
        cfg: &AppConfig,
        project: &ProjectRecord,
        namespace: &NamespaceRecord,
    ) -> Result<()> {
        let rows = db
            .query(
                "SELECT qdrant_collection_alias, qdrant_point_id FROM ami.code_chunks WHERE project_id = $1 AND namespace_id = $2 ORDER BY qdrant_point_id NULLS FIRST",
                &[&project.project_id, &namespace.namespace_id],
            )
            .await?;
        let mut postgres_point_ids = Vec::with_capacity(rows.len());
        for row in rows {
            let collection_alias: Option<String> = row.get(0);
            anyhow::ensure!(
                collection_alias.as_deref() == Some(cfg.qdrant_alias_code.as_str()),
                "PostgreSQL code chunk has an unexpected or missing Qdrant collection alias: expected={}",
                cfg.qdrant_alias_code
            );
            let point_id: Option<Uuid> = row.get(1);
            postgres_point_ids.push(point_id.ok_or_else(|| {
                anyhow!("PostgreSQL code chunk is missing its canonical Qdrant point ID")
            })?);
        }
        let mut qdrant_point_ids = qdrant::snapshot_namespace_point_ids_for_tests(
            qdrant_client,
            &cfg.qdrant_alias_code,
            project.project_id,
            namespace.namespace_id,
        )
        .await?;
        postgres_point_ids.sort_unstable();
        qdrant_point_ids.sort_unstable();
        anyhow::ensure!(
            postgres_point_ids == qdrant_point_ids,
            "namespace-wide PostgreSQL/Qdrant point set mismatch: postgres={} qdrant={}",
            postgres_point_ids.len(),
            qdrant_point_ids.len()
        );

        // The namespace filter cannot find a Qdrant point whose ownership payload
        // is missing or corrupt. The disposable service fixture therefore also
        // compares the entire code collection against every PostgreSQL owner.
        let collection_rows = db
            .query(
                "SELECT qdrant_point_id FROM ami.code_chunks WHERE qdrant_collection_alias = $1 ORDER BY qdrant_point_id NULLS FIRST",
                &[&cfg.qdrant_alias_code],
            )
            .await?;
        let mut collection_postgres_ids = Vec::with_capacity(collection_rows.len());
        for row in collection_rows {
            let point_id: Option<Uuid> = row.get(0);
            collection_postgres_ids.push(point_id.ok_or_else(|| {
                anyhow!("PostgreSQL code chunk in the code collection is missing its canonical Qdrant point ID")
            })?);
        }
        let mut collection_qdrant_ids =
            qdrant::snapshot_collection_point_ids_for_tests(qdrant_client, &cfg.qdrant_alias_code)
                .await?;
        collection_postgres_ids.sort_unstable();
        collection_qdrant_ids.sort_unstable();
        anyhow::ensure!(
            collection_postgres_ids == collection_qdrant_ids,
            "collection-wide PostgreSQL/Qdrant point set mismatch (including unowned or malformed Qdrant points): postgres={} qdrant={}",
            collection_postgres_ids.len(),
            collection_qdrant_ids.len()
        );
        Ok(())
    }

    pub(super) async fn assert_source_inventory_matches_postgres_and_qdrant(
        cfg: &AppConfig,
        db: &tokio_postgres::Client,
        qdrant_client: &qdrant_client::Qdrant,
        project: &ProjectRecord,
        namespace: &NamespaceRecord,
        index_root: &Path,
    ) -> Result<()> {
        let index_root = canonicalize_existing_dir(index_root)?;
        let files = collect_files(&index_root, None, None)?;
        let mut expected_documents = BTreeMap::new();
        for file in files {
            let relative_path = relative_source_path_string(&index_root, &file)?;
            let analyzed = analyze_file(cfg, &index_root, &file, None, None, None).await?;
            anyhow::ensure!(
                expected_documents
                    .insert(relative_path.clone(), analyzed)
                    .is_none(),
                "source oracle found duplicate relative path {relative_path}"
            );
        }

        let document_rows = db
            .query(
                "SELECT document_id, relative_path, repo_root, absolute_path, file_sha256, byte_count, line_count, content FROM ami.code_documents WHERE project_id = $1 AND namespace_id = $2 ORDER BY relative_path",
                &[&project.project_id, &namespace.namespace_id],
            )
            .await?;
        let mut actual_documents = BTreeMap::new();
        for row in document_rows {
            let relative_path: String = row.get(1);
            let document = (
                row.get::<_, Uuid>(0),
                row.get::<_, String>(2),
                row.get::<_, String>(3),
                row.get::<_, String>(4),
                row.get::<_, i64>(5),
                row.get::<_, i32>(6),
                row.get::<_, String>(7),
            );
            anyhow::ensure!(
                actual_documents
                    .insert(relative_path.clone(), document)
                    .is_none(),
                "PostgreSQL contains duplicate source identity {relative_path}"
            );
        }
        anyhow::ensure!(
            actual_documents.keys().eq(expected_documents.keys()),
            "filesystem/PostgreSQL source identity sets differ: filesystem={} postgres={}",
            expected_documents.len(),
            actual_documents.len()
        );

        for (relative_path, analyzed) in expected_documents {
            let (
                document_id,
                repo_root,
                absolute_path,
                file_sha256,
                byte_count,
                line_count,
                content,
            ) = actual_documents
                .get(&relative_path)
                .context("PostgreSQL source identity disappeared during oracle comparison")?;
            anyhow::ensure!(
                repo_root == &index_root.display().to_string()
                    && absolute_path == &analyzed.absolute_path.display().to_string()
                    && file_sha256 == &analyzed.file_sha256
                    && *byte_count == analyzed.byte_count
                    && *line_count == analyzed.line_count
                    && content == &analyzed.content,
                "PostgreSQL document source revision/identity differs from filesystem oracle for {relative_path}"
            );

            let chunk_rows = db
                .query(
                    "SELECT chunk_index, total_chunks, start_line, end_line, start_byte, end_byte, qdrant_point_id, qdrant_collection_alias, content, metadata FROM ami.code_chunks WHERE document_id = $1 ORDER BY chunk_index",
                    &[document_id],
                )
                .await?;
            anyhow::ensure!(
                chunk_rows.len() == analyzed.chunk_blueprints.len(),
                "PostgreSQL chunk count differs from deterministic analyzer for {relative_path}: postgres={} expected={}",
                chunk_rows.len(),
                analyzed.chunk_blueprints.len()
            );
            let qdrant_points = qdrant::snapshot_document_points_for_tests(
                qdrant_client,
                &cfg.qdrant_alias_code,
                project.project_id,
                &project.code,
                namespace.namespace_id,
                &namespace.code,
                *document_id,
            )
            .await?;
            let mut points_by_id = BTreeMap::new();
            for point in qdrant_points {
                anyhow::ensure!(
                    points_by_id.insert(point.point_id, point).is_none(),
                    "Qdrant returned duplicate point ID for {relative_path}"
                );
            }
            anyhow::ensure!(
                points_by_id.len() == chunk_rows.len(),
                "Qdrant point count differs from PostgreSQL chunks for {relative_path}"
            );

            for (expected_index, (row, blueprint)) in chunk_rows
                .iter()
                .zip(analyzed.chunk_blueprints.iter())
                .enumerate()
            {
                let chunk_index: i32 = row.get(0);
                let total_chunks: i32 = row.get(1);
                let start_line: i32 = row.get(2);
                let end_line: i32 = row.get(3);
                let start_byte: i32 = row.get(4);
                let end_byte: i32 = row.get(5);
                let point_id: Uuid = row
                    .get::<_, Option<Uuid>>(6)
                    .context("PostgreSQL chunk is missing its Qdrant point ID")?;
                let collection_alias: String = row
                    .get::<_, Option<String>>(7)
                    .context("PostgreSQL chunk is missing its Qdrant collection alias")?;
                let chunk_content: String = row.get(8);
                let chunk_metadata: serde_json::Value = row.get(9);
                anyhow::ensure!(
                    chunk_index == expected_index as i32
                        && chunk_index == blueprint.chunk_index
                        && total_chunks == blueprint.total_chunks
                        && start_line == blueprint.start_line
                        && end_line == blueprint.end_line
                        && start_byte == blueprint.start_byte
                        && end_byte == blueprint.end_byte
                        && collection_alias == cfg.qdrant_alias_code
                        && chunk_metadata == blueprint.metadata,
                    "PostgreSQL chunk metadata differs from deterministic analyzer for {relative_path} chunk {expected_index}"
                );
                let expected_chunk_content = analyzed
                    .content
                    .get(start_byte as usize..end_byte as usize)
                    .context("deterministic analyzer produced an invalid UTF-8 chunk span")?;
                anyhow::ensure!(
                    chunk_content == expected_chunk_content,
                    "PostgreSQL chunk content differs from source span for {relative_path} chunk {expected_index}"
                );

                let point = points_by_id
                    .get(&point_id)
                    .context("PostgreSQL chunk point ID is absent from Qdrant")?;
                let document_id_text = document_id.to_string();
                let project_id_text = project.project_id.to_string();
                let namespace_id_text = namespace.namespace_id.to_string();
                anyhow::ensure!(
                    point
                        .payload
                        .get("document_id")
                        .and_then(|value| value.as_str())
                        == Some(document_id_text.as_str())
                        && point
                            .payload
                            .get("project_id")
                            .and_then(|value| value.as_str())
                            == Some(project_id_text.as_str())
                        && point
                            .payload
                            .get("project_code")
                            .and_then(|value| value.as_str())
                            == Some(project.code.as_str())
                        && point
                            .payload
                            .get("namespace_id")
                            .and_then(|value| value.as_str())
                            == Some(namespace_id_text.as_str())
                        && point
                            .payload
                            .get("namespace_code")
                            .and_then(|value| value.as_str())
                            == Some(namespace.code.as_str())
                        && point
                            .payload
                            .get("repo_root")
                            .and_then(|value| value.as_str())
                            == Some(index_root.display().to_string().as_str())
                        && point
                            .payload
                            .get("relative_path")
                            .and_then(|value| value.as_str())
                            == Some(relative_path.as_str())
                        && point
                            .payload
                            .get("absolute_path")
                            .and_then(|value| value.as_str())
                            == Some(analyzed.absolute_path.display().to_string().as_str())
                        && point
                            .payload
                            .get("file_sha256")
                            .and_then(|value| value.as_str())
                            == Some(analyzed.file_sha256.as_str())
                        && point
                            .payload
                            .get("chunk_index")
                            .and_then(|value| value.as_i64())
                            == Some(i64::from(blueprint.chunk_index))
                        && point
                            .payload
                            .get("total_chunks")
                            .and_then(|value| value.as_i64())
                            == Some(i64::from(blueprint.total_chunks))
                        && point
                            .payload
                            .get("start_line")
                            .and_then(|value| value.as_i64())
                            == Some(i64::from(blueprint.start_line))
                        && point
                            .payload
                            .get("end_line")
                            .and_then(|value| value.as_i64())
                            == Some(i64::from(blueprint.end_line)),
                    "Qdrant payload differs from deterministic source/chunk oracle for {relative_path} chunk {expected_index}"
                );
            }
        }

        assert_namespace_qdrant_matches_postgres(db, qdrant_client, cfg, project, namespace)
            .await?;
        Ok(())
    }

    fn runtime_test_vectors(chunk_count: usize, dim: u64, seed: f32) -> Vec<Vec<f32>> {
        (0..chunk_count)
            .map(|index| vec![seed + index as f32; dim as usize])
            .collect()
    }

    fn build_runtime_test_analyzed_file(
        relative_path: &str,
        absolute_path: &Path,
        content: &str,
    ) -> AnalyzedFile {
        let line_count = content.lines().count() as i32;
        let byte_count = content.len() as i64;
        let chunk = ChunkBlueprint {
            chunk_index: 0,
            total_chunks: 1,
            start_line: 0,
            end_line: line_count,
            start_byte: 0,
            end_byte: content.len() as i32,
            token_count: 0,
            metadata: json!({
                "language": "rust",
                "node_types": [],
                "context_path": [],
                "symbols_defined": [],
                "has_error_nodes": false
            }),
        };
        AnalyzedFile {
            absolute_path: absolute_path.to_path_buf(),
            relative_path: relative_path.to_string(),
            language: Some("rust".to_string()),
            source_kind: "git".to_string(),
            ast_eligible: false,
            file_sha256: hex_sha256(content.as_bytes()),
            line_count,
            byte_count,
            content: content.to_string(),
            analysis_mode: "lexical_fallback".to_string(),
            metrics: json!({"total_lines": line_count, "total_bytes": byte_count}),
            structure: json!({}),
            imports: json!([]),
            exports: json!([]),
            diagnostics: json!([]),
            metadata: json!({"runtime_fault_test": true}),
            symbols: Vec::new(),
            chunk_blueprints: vec![chunk],
        }
    }

    fn build_runtime_test_document_record(
        project: &ProjectRecord,
        namespace: &NamespaceRecord,
        analyzed: &AnalyzedFile,
        git_commit_sha: Option<String>,
    ) -> DocumentRecord {
        DocumentRecord {
            project_id: project.project_id,
            namespace_id: namespace.namespace_id,
            repo_root: project.repo_root.clone(),
            absolute_path: analyzed.absolute_path.display().to_string(),
            relative_path: analyzed.relative_path.clone(),
            language: analyzed.language.clone(),
            source_kind: analyzed.source_kind.clone(),
            git_commit_sha,
            file_sha256: analyzed.file_sha256.clone(),
            line_count: analyzed.line_count,
            byte_count: analyzed.byte_count,
            content: analyzed.content.clone(),
            metrics: analyzed.metrics.clone(),
            structure: analyzed.structure.clone(),
            imports: analyzed.imports.clone(),
            exports: analyzed.exports.clone(),
            diagnostics: analyzed.diagnostics.clone(),
            metadata: analyzed.metadata.clone(),
        }
    }

    #[test]
    fn code_index_path_policy_is_generic_and_root_scoped() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-policy-{unique}"));
        fs::create_dir_all(&root)?;
        fs::write(
            root.join(CODE_INDEX_PATH_POLICY_FILE),
            "**/*EXECUTION_TRACKER*.md\n/notes/INDEXER_WORKING_MEMORY.md\n**/.env\n**/*.env\n/config/code_index_default.ignore\n",
        )?;
        let policy = load_code_index_path_policy(&root)?;
        for excluded in [
            "state/runtime.json",
            "target/debug/app",
            "vendor/lib/src.rs",
            "notes/INDEXER_WORLD_CLASS_EXECUTION_TRACKER.md",
            "notes/INDEXER_WORKING_MEMORY.md",
            ".env",
            "configs/runtime.env",
            "old-project-backup-2026/src/lib.rs",
            "BACKUP-2026/src/old.rs",
            "project-ARCHIVE-BACKUP-2026/src/old.rs",
            ".amai-indexerignore",
            "config/code_index_default.ignore",
        ] {
            assert!(
                policy.excludes(&root, &root.join(excluded), false)?,
                "configured rule should exclude {excluded}"
            );
        }
        for included in [
            "src/backup_policy.rs",
            "src/backup-helper.rs",
            "notes/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md",
        ] {
            assert!(
                !policy.excludes(&root, &root.join(included), false)?,
                "unmatched source should remain indexable: {included}"
            );
        }
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn collect_files_prunes_excluded_runtime_trees_before_descending() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-prune-test-{unique}"));
        fs::create_dir_all(root.join("src")).expect("create src");
        fs::create_dir_all(root.join("notes")).expect("create notes");
        fs::create_dir_all(root.join("configs")).expect("create configs");
        fs::write(
            root.join(CODE_INDEX_PATH_POLICY_FILE),
            "vendor/\n.opencode/\n**/*-backup-*/\nbackups/\n**/*EXECUTION_TRACKER*.md\n/notes/INDEXER_WORKING_MEMORY.md\n**/.env\n**/*.env\n",
        )
        .expect("write project index policy");
        fs::create_dir_all(root.join("vendor/lib/src")).expect("create vendor");
        fs::create_dir_all(root.join(".opencode/cache")).expect("create opencode cache");
        fs::create_dir_all(root.join("chimera-pq-v0243-backup-20260731/tests"))
            .expect("create backup tree");
        fs::create_dir_all(root.join("backups/old/src")).expect("create backups tree");
        fs::create_dir_all(root.join("Bug-Bounty/evidence/avito-web"))
            .expect("create evidence tree");
        fs::write(root.join("src/lib.rs"), "pub fn kept() {}\n").expect("write source");
        fs::write(
            root.join("notes/PROJECT_EXECUTION_TRACKER.md"),
            "# volatile execution journal",
        )
        .expect("write tracker");
        fs::write(
            root.join("notes/INDEXER_WORKING_MEMORY.md"),
            "# volatile operational working memory",
        )
        .expect("write operational working memory");
        fs::write(
            root.join("notes/STABLE_STANDARD.md"),
            "# stable technical standard",
        )
        .expect("write stable docs");
        fs::write(root.join("configs/mesh.side_a.env"), "SECRET=not-read\n")
            .expect("write env fixture");
        fs::write(root.join(".env"), "SECRET=not-read\n").expect("write root env fixture");
        fs::write(
            root.join("src/backup-helper.rs"),
            "pub fn backup_helper() {}\n",
        )
        .expect("write backup-named source file");
        fs::write(root.join("vendor/lib/src/lib.rs"), "pub fn vendor() {}\n")
            .expect("write vendor source");
        fs::write(
            root.join(".opencode/cache/hidden.rs"),
            "pub fn hidden() {}\n",
        )
        .expect("write tool cache source");
        fs::write(
            root.join("chimera-pq-v0243-backup-20260731/tests/fixture.rs"),
            "pub fn backup_fixture() {}\n",
        )
        .expect("write backup source");
        fs::write(
            root.join("backups/old/src/old.rs"),
            "pub fn old_backup() {}\n",
        )
        .expect("write backups source");
        fs::write(
            root.join("Bug-Bounty/evidence/avito-web/probe.json"),
            r#"{"evidence":"must remain searchable"}"#,
        )
        .expect("write evidence JSON");

        let files = collect_files(&root, None, None).expect("collect source files");
        let relative = files
            .iter()
            .map(|path| {
                path.strip_prefix(&root)
                    .expect("relative path")
                    .to_path_buf()
            })
            .collect::<Vec<_>>();
        assert_eq!(relative.len(), 4);
        assert!(relative.contains(&PathBuf::from("src/lib.rs")));
        assert!(!relative.contains(&PathBuf::from("notes/PROJECT_EXECUTION_TRACKER.md")));
        assert!(!relative.contains(&PathBuf::from("notes/INDEXER_WORKING_MEMORY.md")));
        assert!(!relative.contains(&PathBuf::from("configs/mesh.side_a.env")));
        assert!(!relative.contains(&PathBuf::from(".env")));
        assert!(relative.contains(&PathBuf::from("notes/STABLE_STANDARD.md")));
        assert!(relative.contains(&PathBuf::from("src/backup-helper.rs")));
        assert!(relative.contains(&PathBuf::from("Bug-Bounty/evidence/avito-web/probe.json")));
        fs::remove_dir_all(root).expect("cleanup fixture");
    }

    #[test]
    fn code_index_workload_lock_serializes_independent_callers() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-code-index-workload-lock-{unique}"));
        fs::create_dir_all(&root)?;

        let first = super::try_lock_code_index_workload(&root)?
            .ok_or_else(|| anyhow!("first code-index workload lock should be available"))?;
        assert!(
            super::try_lock_code_index_workload(&root)?.is_none(),
            "an independent caller must fail fast while the shared workload lock is held"
        );
        drop(first);

        let after_release = super::try_lock_code_index_workload(&root)?;
        assert!(
            after_release.is_some(),
            "the shared workload lock must become available after its owner exits"
        );
        drop(after_release);
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn global_ignore_patterns_are_relative_to_indexed_root() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-global-ignore-root-{unique}"));
        let service_cwd = root.join("service-cwd");
        fs::create_dir_all(root.join("build"))?;
        fs::create_dir_all(root.join("src"))?;
        fs::create_dir_all(&service_cwd)?;
        fs::write(root.join("build/generated.rs"), "pub fn generated() {}\\n")?;
        fs::write(root.join("src/kept.rs"), "pub fn kept() {}\\n")?;
        let global_ignore = root.join("global.ignore");
        fs::write(&global_ignore, "/build\n")?;

        let mut correctly_scoped = ignore::WalkBuilder::new(&root);
        correctly_scoped.current_dir(&root);
        assert!(
            correctly_scoped.add_ignore(&global_ignore).is_none(),
            "the anchored global ignore fixture must parse"
        );
        let correctly_scoped_paths = correctly_scoped
            .build()
            .map(|entry| entry.map(|entry| entry.path().to_path_buf()))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        assert!(
            !correctly_scoped_paths.contains(&root.join("build/generated.rs")),
            "an anchored global /build rule must match relative to the indexed root"
        );
        assert!(correctly_scoped_paths.contains(&root.join("src/kept.rs")));

        let mut incorrectly_scoped = ignore::WalkBuilder::new(&root);
        incorrectly_scoped.current_dir(&service_cwd);
        assert!(
            incorrectly_scoped.add_ignore(&global_ignore).is_none(),
            "the same global ignore fixture must parse with a different CWD"
        );
        let incorrectly_scoped_paths = incorrectly_scoped
            .build()
            .map(|entry| entry.map(|entry| entry.path().to_path_buf()))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        assert!(
            incorrectly_scoped_paths.contains(&root.join("build/generated.rs")),
            "the regression fixture must demonstrate the CWD-relative matcher failure"
        );

        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn code_index_path_policy_reloads_runtime_defaults_and_changes_snapshot_digest() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-policy-defaults-{unique}"));
        let config_root = root.join("amai-config");
        let project_root = root.join("project");
        fs::create_dir_all(&project_root)?;
        fs::create_dir_all(config_root.join("config"))?;
        let project_policy_path = project_root.join(CODE_INDEX_PATH_POLICY_FILE);
        fs::write(&project_policy_path, "private/\n")?;
        let default_path = config_root.join("config/code_index_default.ignore");
        fs::write(&default_path, "generated/\n")?;

        let first = load_code_index_path_policy_from_config_root(&project_root, &config_root)?;
        assert!(first.excludes(
            &project_root,
            &project_root.join("generated/file.rs"),
            false
        )?);
        assert!(!first.excludes(&project_root, &project_root.join("cache/output.rs"), false)?);

        // Runtime file edits are observed without rebuilding or changing the project policy.
        fs::write(&default_path, "generated/\ncache/\n")?;
        let second = load_code_index_path_policy_from_config_root(&project_root, &config_root)?;
        assert_ne!(first.sha256, second.sha256);
        assert!(second.excludes(&project_root, &project_root.join("cache/output.rs"), false)?);
        assert!(second.excludes(&project_root, &project_root.join("private/notes.md"), false)?);
        assert!(!second.excludes(&project_root, &project_root.join("src/lib.rs"), false)?);
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn code_index_path_policy_requires_global_defaults_and_rejects_global_symlinks() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-policy-global-{unique}"));
        let config_root = root.join("config-root");
        let project_root = root.join("project");
        fs::create_dir_all(&project_root)?;
        fs::create_dir_all(config_root.join("config"))?;
        let default_path = config_root.join("config/code_index_default.ignore");
        assert!(load_code_index_path_policy_from_config_root(&project_root, &config_root).is_err());

        let external = root.join("external.ignore");
        fs::write(&external, "private/\n")?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(&external, &default_path)?;
        #[cfg(unix)]
        assert!(load_code_index_path_policy_from_config_root(&project_root, &config_root).is_err());
        #[cfg(unix)]
        fs::remove_file(&default_path)?;
        fs::write(&default_path, "private/\n")?;
        assert!(load_code_index_path_policy_from_config_root(&project_root, &config_root).is_ok());
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn excluded_existing_source_is_stale_for_cleanup_but_included_source_is_preserved() -> Result<()>
    {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-policy-stale-{unique}"));
        fs::create_dir_all(root.join(".git"))?;
        fs::create_dir_all(root.join("ignored"))?;
        fs::create_dir_all(root.join("src"))?;
        fs::write(root.join("ignored/old.rs"), "pub fn old() {}\n")?;
        fs::write(root.join("src/current.rs"), "pub fn current() {}\n")?;
        fs::write(root.join("src/.gitignore"), "ignored-by-git.rs\n")?;
        fs::write(
            root.join("src/ignored-by-git.rs"),
            "pub fn ignored_by_git() {}\n",
        )?;
        fs::write(
            root.join("src/unknown.extension-not-indexable"),
            "opaque data",
        )?;
        fs::create_dir_all(root.join("notes"))?;
        fs::create_dir_all(root.join("configs"))?;
        fs::write(
            root.join("notes/INDEXER_WORKING_MEMORY.md"),
            "# volatile operational working memory",
        )?;
        fs::write(root.join("configs/runtime.env"), "SECRET=not-read\n")?;
        let policy = compile_code_index_path_policy(
            &root,
            b"ignored/\n/notes/INDEXER_WORKING_MEMORY.md\n**/.env\n**/*.env\n",
            b"",
            &root.join("config/code_index_default.ignore"),
            &root.join(CODE_INDEX_PATH_POLICY_FILE),
        )?;
        assert!(
            !source_path_is_indexable_with_policy(&root, Path::new("ignored/old.rs"), &policy)?,
            "an existing file excluded by policy must be eligible for stale-index cleanup"
        );
        assert!(
            !source_path_is_indexable_with_policy(
                &root,
                Path::new("notes/INDEXER_WORKING_MEMORY.md"),
                &policy,
            )?,
            "operational working memory excluded by policy must be eligible for stale-index cleanup"
        );
        assert!(
            !source_path_is_indexable_with_policy(
                &root,
                Path::new("configs/runtime.env"),
                &policy
            )?,
            "environment files excluded by policy must be eligible for stale-index cleanup"
        );
        assert!(
            source_path_is_indexable_with_policy(&root, Path::new("src/current.rs"), &policy)?,
            "an existing file not excluded by policy must be preserved"
        );
        assert!(
            !source_path_is_indexable_with_policy(
                &root,
                Path::new("src/ignored-by-git.rs"),
                &policy,
            )?,
            "a file excluded by nested .gitignore must be eligible for stale-index cleanup"
        );
        assert!(
            !source_path_is_indexable_with_policy(
                &root,
                Path::new("src/unknown.extension-not-indexable"),
                &policy,
            )?,
            "an existing file no longer recognized as an indexable source must be eligible for cleanup"
        );
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn code_index_path_policy_change_blocks_file_publication_guard() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-policy-publication-{unique}"));
        fs::create_dir_all(&root)?;
        let policy_path = root.join(CODE_INDEX_PATH_POLICY_FILE);
        fs::write(&policy_path, "state/\n")?;
        let expected = load_code_index_path_policy(&root)?.sha256;
        ensure_code_index_path_policy_revision(&root, &expected)?;
        fs::write(&policy_path, "target/\n")?;
        let error = ensure_code_index_path_policy_revision(&root, &expected)
            .expect_err("a changed policy must block a file publication");
        let changed = error
            .downcast_ref::<super::SourcePathPolicyChanged>()
            .expect("path policy drift must be classified as recoverable source-selection change");
        assert_eq!(changed.expected_sha256, expected);
        assert_ne!(changed.expected_sha256, changed.observed_sha256);
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn code_index_path_policy_rejects_oversized_and_non_regular_files() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-policy-bounds-{unique}"));
        let config_root = root.join("config-root");
        let project_root = root.join("project");
        fs::create_dir_all(&project_root)?;
        fs::create_dir_all(config_root.join("config"))?;
        let default_path = config_root.join("config/code_index_default.ignore");
        fs::write(
            &default_path,
            vec![b'x'; MAX_CODE_INDEX_PATH_POLICY_BYTES as usize + 1],
        )?;
        assert!(load_code_index_path_policy_from_config_root(&project_root, &config_root).is_err());

        fs::write(&default_path, "target/\n")?;
        fs::write(
            project_root.join(CODE_INDEX_PATH_POLICY_FILE),
            vec![b'x'; MAX_CODE_INDEX_PATH_POLICY_BYTES as usize + 1],
        )?;
        assert!(load_code_index_path_policy_from_config_root(&project_root, &config_root).is_err());

        fs::remove_file(project_root.join(CODE_INDEX_PATH_POLICY_FILE))?;
        fs::create_dir(project_root.join(CODE_INDEX_PATH_POLICY_FILE))?;
        assert!(load_code_index_path_policy_from_config_root(&project_root, &config_root).is_err());
        fs::remove_dir(project_root.join(CODE_INDEX_PATH_POLICY_FILE))?;
        fs::write(
            project_root.join(CODE_INDEX_PATH_POLICY_FILE),
            b"bad\0rule\n",
        )?;
        assert!(
            load_code_index_path_policy_from_config_root(&project_root, &config_root).is_err(),
            "NUL bytes in policy data must fail closed"
        );
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn code_index_path_policy_rejects_non_utf8_configuration() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-policy-invalid-{unique}"));
        fs::create_dir_all(&root)?;
        fs::write(root.join(CODE_INDEX_PATH_POLICY_FILE), [0xff, 0xfe])?;
        assert!(load_code_index_path_policy(&root).is_err());
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn code_index_path_policy_rejects_symlink_configuration() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-policy-symlink-{unique}"));
        let external = root.with_extension("ignore");
        fs::create_dir_all(&root)?;
        fs::write(&external, "state/\n")?;
        std::os::unix::fs::symlink(&external, root.join(CODE_INDEX_PATH_POLICY_FILE))?;
        assert!(load_code_index_path_policy(&root).is_err());
        fs::remove_dir_all(root)?;
        fs::remove_file(external)?;
        Ok(())
    }

    #[test]
    fn code_index_path_policy_keeps_unmatched_project_sources() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-policy-keep-{unique}"));
        fs::create_dir_all(&root)?;
        fs::write(root.join(CODE_INDEX_PATH_POLICY_FILE), "target/\nstate/\n")?;
        let policy = load_code_index_path_policy(&root)?;
        for included in [
            "src/postgres.rs",
            "README.md",
            "fixtures/project_alpha/src/lib.rs",
            "Bug-Bounty/evidence/probe.json",
            "src/backup-helper.rs",
        ] {
            assert!(!policy.excludes(&root, &root.join(included), false)?);
        }
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn canonicalize_existing_dir_resolves_relative_segments() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("amai-indexer-canonical-root-{unique}"));
        let nested = root.join("nested");
        fs::create_dir_all(&nested).expect("create nested");
        let raw = nested.join("..").join("nested").join(".");

        let canonical = canonicalize_existing_dir(&raw).expect("canonical root");
        assert_eq!(canonical, nested);

        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn parser_coverage_ignores_non_ast_capable_files() {
        assert_eq!(compute_parser_coverage_ratio(55, 0), 1.0);
    }

    #[test]
    fn parser_coverage_penalizes_real_ast_fallbacks() {
        assert!((compute_parser_coverage_ratio(3, 2) - 0.6).abs() < f64::EPSILON);
    }

    #[test]
    fn explicit_paths_file_is_deterministic_and_ignores_comments() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("amai-indexer-explicit-paths-{unique}"));
        fs::create_dir_all(root.join("src")).expect("create src");
        fs::write(root.join("src/lib.rs"), "pub fn alpha() {}\n").expect("write lib");
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"demo\"\n").expect("write cargo");
        let paths_file = root.join("paths.txt");
        fs::write(
            &paths_file,
            "# comment\nCargo.toml\nsrc/lib.rs\nCargo.toml\n\n",
        )
        .expect("write paths");

        let files = collect_explicit_files(&root, None, &paths_file).expect("collect");
        assert_eq!(
            files,
            vec![root.join("Cargo.toml"), root.join("src/lib.rs")]
        );

        fs::remove_dir_all(&root).expect("cleanup temp root");
    }

    #[test]
    fn explicit_paths_cannot_bypass_project_path_policy() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-explicit-policy-{unique}"));
        fs::create_dir_all(root.join(".git"))?;
        fs::create_dir_all(root.join("notes"))?;
        fs::create_dir_all(root.join("configs"))?;
        fs::write(
            root.join(CODE_INDEX_PATH_POLICY_FILE),
            "**/*EXECUTION_TRACKER*.md\n/notes/INDEXER_WORKING_MEMORY.md\n**/.env\n**/*.env\n",
        )?;
        let excluded = root.join("notes/PROJECT_EXECUTION_TRACKER.md");
        fs::write(&excluded, "# volatile journal")?;
        fs::write(
            root.join("notes/INDEXER_WORKING_MEMORY.md"),
            "# volatile operational working memory",
        )?;
        fs::write(root.join("configs/runtime.env"), "SECRET=not-read\n")?;
        let paths_file = root.join("paths.txt");
        fs::write(&paths_file, "configs/runtime.env\n")?;
        let error = collect_explicit_files(&root, None, &paths_file)
            .expect_err("explicit paths must not bypass environment-file exclusion");
        assert!(error.to_string().contains("non-indexable path"));
        fs::write(
            &paths_file,
            "notes/PROJECT_EXECUTION_TRACKER.md\nnotes/INDEXER_WORKING_MEMORY.md\n",
        )?;
        let error = collect_explicit_files(&root, None, &paths_file)
            .expect_err("explicit paths must obey the same working-memory policy");
        assert!(error.to_string().contains("non-indexable path"));

        // Explicit paths must obey the same nested Git ignore rules as the
        // ordinary inventory and targeted stale-path revalidation walkers.
        fs::write(root.join("configs/.gitignore"), "runtime.rs\n")?;
        fs::write(
            root.join("configs/runtime.rs"),
            "pub fn ignored_runtime() {}\n",
        )?;
        fs::write(&paths_file, "configs/runtime.rs\n")?;
        let git_ignored = collect_explicit_files(&root, None, &paths_file)
            .expect_err("explicit paths must not bypass nested .gitignore rules");
        assert!(git_ignored.to_string().contains("non-indexable path"));
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn explicit_path_symlinks_are_rejected_and_stale_cleanup_does_not_follow_them() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("amai-indexer-explicit-symlink-{unique}"));
        let outside_target = root.with_extension("outside.rs");
        let outside_dir = root.with_extension("outside-dir");
        fs::create_dir_all(root.join("src")).expect("create src");
        fs::create_dir_all(&outside_dir).expect("create outside directory");
        fs::write(&outside_target, "pub fn outside_root() {}\n").expect("write target");
        fs::write(
            outside_dir.join("nested.rs"),
            "pub fn nested_outside() {}\n",
        )
        .expect("write nested target");
        std::os::unix::fs::symlink(&outside_target, root.join("src/external.rs"))
            .expect("create external symlink");
        std::os::unix::fs::symlink(&outside_dir, root.join("src/external-dir"))
            .expect("create external directory symlink");
        fs::write(root.join("regular.rs"), "pub fn regular() {}\n").expect("write regular file");

        assert!(
            stale_document_path_is_regular_file(&root, Path::new("regular.rs"))
                .expect("inspect regular source")
        );
        assert!(
            !stale_document_path_is_regular_file(&root, Path::new("src/external.rs"))
                .expect("inspect symlink without following it")
        );
        assert!(
            !stale_document_path_is_regular_file(&root, Path::new("src/external-dir/nested.rs"))
                .expect("inspect file below a symlinked parent without following it")
        );
        let root_symlink = root.with_extension("root-link");
        std::os::unix::fs::symlink(&outside_dir, &root_symlink)
            .expect("create symlink for index root");
        assert!(
            stale_document_path_is_regular_file(&root_symlink, Path::new("nested.rs")).is_err(),
            "a symlink substituted for the index root must fail closed"
        );
        fs::remove_file(&root_symlink).expect("remove root symlink");
        assert!(
            !stale_document_path_is_regular_file(&root, Path::new("missing.rs"))
                .expect("missing source is stale")
        );

        let paths_file = root.join("paths.txt");
        fs::write(&paths_file, "src/external.rs\n").expect("write explicit paths");
        let error = collect_explicit_files(&root, None, &paths_file)
            .expect_err("explicit paths must not escape the root through a symlink");
        assert!(error.to_string().contains("symlinks are not indexed"));

        fs::write(&paths_file, "src/external-dir/nested.rs\n").expect("write parent-symlink path");
        let parent_symlink_error = collect_explicit_files(&root, None, &paths_file)
            .expect_err("a symlinked parent directory must not escape the index root");
        assert!(
            parent_symlink_error
                .to_string()
                .contains("symlinks are not indexed")
        );

        fs::write(&paths_file, "../outside.rs\n").expect("write traversal path");
        let traversal_error = collect_explicit_files(&root, None, &paths_file)
            .expect_err("parent traversal must be rejected");
        assert!(
            traversal_error
                .to_string()
                .contains("noncanonical or out-of-root relative path")
        );

        for noncanonical in ["./regular.rs", "regular.rs/", "src//regular.rs"] {
            fs::write(&paths_file, format!("{noncanonical}\n"))
                .expect("write noncanonical explicit path");
            assert!(
                collect_explicit_files(&root, None, &paths_file).is_err(),
                "noncanonical explicit path must be rejected: {noncanonical}"
            );
        }

        fs::write(&paths_file, format!("{}\n", outside_target.display()))
            .expect("write absolute path");
        let absolute_error = collect_explicit_files(&root, None, &paths_file)
            .expect_err("absolute paths must be rejected");
        assert!(
            absolute_error
                .to_string()
                .contains("noncanonical or out-of-root relative path")
        );

        fs::remove_dir_all(&root).expect("cleanup root");
        fs::remove_file(&outside_target).expect("cleanup outside target");
        fs::remove_dir_all(&outside_dir).expect("cleanup outside directory");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn source_open_rejects_parent_symlink_swapped_after_inventory() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("amai-indexer-parent-swap-{unique}"));
        let outside = root.with_extension("outside");
        fs::create_dir_all(root.join("src")).expect("create source directory");
        fs::create_dir_all(&outside).expect("create outside directory");
        fs::write(root.join("src/lib.rs"), "pub fn inside() {}\n").expect("write inside file");
        fs::write(outside.join("lib.rs"), "pub fn outside() {}\n").expect("write outside file");

        // Inventory sees an ordinary file. Replace its parent directory before
        // the descriptor-relative open; the outside file must never be read.
        let source = root.join("src/lib.rs");
        assert!(
            fs::symlink_metadata(&source)
                .expect("inventory metadata")
                .is_file()
        );
        fs::rename(root.join("src"), root.join("src-original"))
            .expect("move inventoried directory");
        std::os::unix::fs::symlink(&outside, root.join("src")).expect("swap parent for symlink");

        let result = open_regular_source_file_no_follow(&root, &source).await;
        assert!(
            result.is_err(),
            "open must reject a parent symlink introduced after inventory"
        );
        let outside_file = outside.join("lib.rs");
        let root_escape = open_regular_source_file_no_follow(&root, &outside_file).await;
        assert!(
            root_escape.is_err(),
            "an absolute source path outside the project root must be rejected"
        );

        fs::remove_dir_all(&root).expect("cleanup root");
        fs::remove_dir_all(&outside).expect("cleanup outside directory");
    }

    #[tokio::test]
    async fn source_metadata_rejects_noncanonical_relative_paths() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-source-metadata-path-{unique}"));
        fs::create_dir_all(&root)?;
        fs::write(root.join("file.rs"), "pub fn safe() {}\n")?;
        for invalid in [
            "./file.rs",
            "file.rs/",
            "sub//file.rs",
            "../outside.rs",
            "/etc/passwd",
        ] {
            assert!(
                source_metadata_relative_no_follow(&root, Path::new(invalid)).is_err(),
                "noncanonical metadata path must fail closed: {invalid}"
            );
            if invalid == "../outside.rs" || invalid == "/etc/passwd" {
                let candidate = if Path::new(invalid).is_absolute() {
                    PathBuf::from(invalid)
                } else {
                    PathBuf::from(format!("{}/{}", root.display(), invalid))
                };
                assert!(
                    open_regular_source_file_no_follow(&root, &candidate)
                        .await
                        .is_err(),
                    "noncanonical source open must fail closed: {invalid}"
                );
            }
        }
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn concurrent_parent_symlink_swap_never_reads_outside_source() -> anyhow::Result<()> {
        use std::sync::atomic::{AtomicBool, Ordering};
        use tokio::io::AsyncReadExt as _;

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("amai-indexer-parent-race-{unique}"));
        let outside = root.with_extension("outside");
        let source_dir = root.join("src");
        fs::create_dir_all(&source_dir).expect("create source directory");
        fs::create_dir_all(&outside).expect("create outside directory");
        fs::write(source_dir.join("lib.rs"), "inside-tree\n").expect("write inside");
        fs::write(outside.join("lib.rs"), "outside-tree-secret\n").expect("write outside");

        let source = root.join("src/lib.rs");
        let mut baseline_file = open_regular_source_file_no_follow(&root, &source)
            .await
            .expect("open baseline in-root source");
        let mut baseline_contents = String::new();
        baseline_file
            .read_to_string(&mut baseline_contents)
            .await
            .expect("read baseline source");
        assert_eq!(baseline_contents, "inside-tree\n");

        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let swap_stop = stop.clone();
        let swap_root = root.clone();
        let swap_outside = outside.clone();
        let swapper = std::thread::spawn(move || {
            while !swap_stop.load(Ordering::Acquire) {
                if fs::rename(swap_root.join("src"), swap_root.join("src-held")).is_err() {
                    std::thread::yield_now();
                    continue;
                }
                if std::os::unix::fs::symlink(&swap_outside, swap_root.join("src")).is_ok() {
                    let _ = fs::remove_file(swap_root.join("src"));
                }
                let _ = fs::rename(swap_root.join("src-held"), swap_root.join("src"));
            }
        });

        let mut successful_reads = 1usize;
        for _ in 0..2_000 {
            if let Ok(mut file) = open_regular_source_file_no_follow(&root, &source).await {
                let mut contents = String::new();
                file.read_to_string(&mut contents)
                    .await
                    .expect("read opened source");
                assert_eq!(
                    contents, "inside-tree\n",
                    "descriptor-relative no-symlink open must never follow a swapped parent"
                );
                successful_reads += 1;
            }
            tokio::task::yield_now().await;
        }
        stop.store(true, Ordering::Release);
        swapper.join().expect("join parent swapper");
        assert!(
            successful_reads > 0,
            "race test should observe valid source reads"
        );
        fs::remove_dir_all(&root).expect("cleanup root");
        fs::remove_dir_all(&outside).expect("cleanup outside");
        Ok::<(), anyhow::Error>(())
    }

    #[test]
    fn explicit_paths_file_rejects_missing_entries() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("amai-indexer-explicit-missing-{unique}"));
        fs::create_dir_all(root.join("src")).expect("create src");
        fs::write(root.join("src/lib.rs"), "pub fn alpha() {}\n").expect("write lib");
        let paths_file = root.join("paths.txt");
        fs::write(&paths_file, "src/lib.rs\nmissing.rs\n").expect("write paths");

        let error = collect_explicit_files(&root, None, &paths_file).expect_err("must fail");
        assert!(error.to_string().contains("references missing file"));

        fs::remove_dir_all(&root).expect("cleanup temp root");
    }

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL database named amai_test"]
    async fn namespace_hash_lookup_pages_large_explicit_path_lists() -> anyhow::Result<()> {
        let _test_env = configure_disposable_postgres_test_env()?;
        let cfg = AppConfig::from_env()?;
        let temp_root = std::env::temp_dir().join(format!("amai-hash-page-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root)?;
        let client = connect_admin(&cfg).await?;
        postgres::bootstrap_schema(&client, &cfg).await?;
        postgres::upsert_project(
            &client,
            "project_alpha",
            "Project Alpha",
            &temp_root.display().to_string(),
            None,
            "default",
            "project_shared",
            &cfg.default_retrieval_mode,
        )
        .await?;
        let project = get_project_by_code(&client, "project_alpha").await?;
        let namespace = ensure_namespace(
            &client,
            project.project_id,
            "indexer_hash_page_probe",
            Some("indexer_hash_page_probe"),
            "local_strict",
        )
        .await?;
        let paths = (0..300)
            .map(|index| format!("src/missing_{index:03}.rs"))
            .collect::<Vec<_>>();
        let hashes = postgres::list_namespace_document_hashes_for_paths(
            &client,
            namespace.namespace_id,
            &paths,
        )
        .await?;
        assert!(hashes.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn unchanged_source_repairs_edge_cache_revision_without_reindexing() -> anyhow::Result<()>
    {
        let root = std::env::temp_dir().join(format!("amai-edge-cache-repair-{}", Uuid::new_v4()));
        fs::create_dir_all(root.join("src"))?;
        let file = root.join("src/lib.rs");
        let cache_path = root.join("edge-cache.sqlite");
        crate::edge_cache::ensure(&cache_path)?;
        let content = "pub fn cache_repair_probe() -> usize { 42 }\n";
        fs::write(&file, content)?;
        let file_hash = hex_sha256(content.as_bytes());
        let file_size = content.len() as u64;

        assert!(
            repair_edge_cache_document_if_revision_mismatch(
                &cache_path,
                &root,
                &file,
                "project",
                "namespace",
                "src/lib.rs",
                &file_hash,
                file_size,
            )
            .await?
        );
        assert!(crate::edge_cache::document_revision_matches(
            &cache_path,
            "project",
            "namespace",
            "src/lib.rs",
            &file_hash,
        )?);
        assert_eq!(
            crate::edge_cache::get_cached_document_snippet_by_path(
                &cache_path,
                "project",
                "namespace",
                "src/lib.rs",
                2000,
            )?
            .as_deref(),
            Some(content)
        );
        assert!(
            !repair_edge_cache_document_if_revision_mismatch(
                &cache_path,
                &root,
                &file,
                "project",
                "namespace",
                "src/lib.rs",
                &file_hash,
                file_size,
            )
            .await?,
            "a matching cache revision must not trigger another Edge Cache upsert"
        );

        crate::edge_cache::upsert_document(
            &cache_path,
            "project::namespace::src/lib.rs",
            "project",
            "namespace",
            "src/lib.rs",
            "stale-hash",
            "stale cached content",
        )?;
        assert!(
            repair_edge_cache_document_if_revision_mismatch(
                &cache_path,
                &root,
                &file,
                "project",
                "namespace",
                "src/lib.rs",
                &file_hash,
                file_size,
            )
            .await?,
            "a stale cache hash must be repaired from the current source revision"
        );
        assert_eq!(
            crate::edge_cache::get_cached_document_snippet_by_path(
                &cache_path,
                "project",
                "namespace",
                "src/lib.rs",
                2000,
            )?
            .as_deref(),
            Some(content)
        );

        let changed_content = "pub fn cache_repair_probe() -> usize { 43 }\n";
        fs::write(&file, changed_content)?;
        let error = repair_edge_cache_document_if_revision_mismatch(
            &cache_path,
            &root,
            &file,
            "project",
            "namespace",
            "src/lib.rs",
            &file_hash,
            file_size,
        )
        .await
        .expect_err("a source revision change during cache repair must fail closed");
        assert!(error.downcast_ref::<SourceRevisionChanged>().is_some());
        assert!(
            crate::edge_cache::document_revision_matches(
                &cache_path,
                "project",
                "namespace",
                "src/lib.rs",
                &file_hash,
            )?,
            "a changed source must not overwrite the previously committed cache revision"
        );

        fs::remove_file(&file)?;
        let missing_error = repair_edge_cache_document_if_revision_mismatch(
            &cache_path,
            &root,
            &file,
            "project",
            "namespace",
            "src/lib.rs",
            &file_hash,
            file_size,
        )
        .await
        .expect_err("a source deleted after the snapshot must invalidate that snapshot");
        assert!(
            missing_error
                .downcast_ref::<SourceRevisionChanged>()
                .is_some()
        );
        assert!(
            crate::edge_cache::document_revision_matches(
                &cache_path,
                "project",
                "namespace",
                "src/lib.rs",
                &file_hash,
            )?,
            "a missing source must not overwrite the previously committed cache revision"
        );

        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL database named amai_test"]
    async fn dedicated_indexer_writer_captures_code_evidence_without_graph_table_privileges()
    -> Result<()> {
        let _test_lock = INDEXER_RUNTIME_FAULT_TEST_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .lock()
            .await;
        load_runtime_test_env();
        let test_dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        validate_disposable_postgres_test_dsn(&test_dsn)?;
        let _test_dsn = ScopedEnvVar::set("AMI_POSTGRES_DSN", &test_dsn);
        let _test_app_dsn = ScopedEnvVar::set("AMI_APP_POSTGRES_DSN", &test_dsn);
        let _test_pg_db = ScopedEnvVar::set("AMI_PG_DB", "amai_test");
        let cfg = AppConfig::from_env()?;
        let admin = connect_admin(&cfg).await?;
        admin
            .batch_execute("DROP SCHEMA IF EXISTS ami CASCADE")
            .await
            .context("reset disposable evidence-trigger schema")?;
        postgres::bootstrap_schema(&admin, &cfg).await?;
        anyhow::ensure!(
            postgres::read_only_schema_contract_is_current(&admin, &cfg).await?,
            "bootstrap must materialize the fixed-search-path evidence trigger owner contract"
        );

        // Multiple maintenance jobs can enter schema bootstrap concurrently. The
        // trigger-owner reconciler must serialize role/function DDL across connections.
        let admin_2 = postgres::connect_admin(&cfg).await?;
        let admin_3 = postgres::connect_admin(&cfg).await?;
        let admin_4 = postgres::connect_admin(&cfg).await?;
        tokio::try_join!(
            postgres::bootstrap_schema(&admin, &cfg),
            postgres::bootstrap_schema(&admin_2, &cfg),
            postgres::bootstrap_schema(&admin_3, &cfg),
            postgres::bootstrap_schema(&admin_4, &cfg),
        )
        .context(
            "concurrent schema bootstrap must serialize evidence-trigger owner reconciliation",
        )?;

        let suffix = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let writer_role = format!("amai_evidence_writer_test_{suffix}");
        let writer_password = Uuid::new_v4().to_string();
        postgres::ensure_indexer_writer_role(&admin, "amai_test", &writer_role, &writer_password)
            .await?;

        let (scheme, dsn_remainder) = test_dsn
            .split_once("://")
            .context("disposable PostgreSQL DSN must use a URL scheme")?;
        let (_, host_and_database) = dsn_remainder
            .split_once('@')
            .context("disposable PostgreSQL DSN must contain host and database")?;
        let writer_dsn = format!("{scheme}://{writer_role}:{writer_password}@{host_and_database}");
        let _writer_dsn = ScopedEnvVar::set("AMI_INDEXER_POSTGRES_DSN", &writer_dsn);
        let _writer_user = ScopedEnvVar::set("AMI_INDEXER_DB_USER", &writer_role);
        let _writer_password = ScopedEnvVar::set("AMI_INDEXER_DB_PASSWORD", &writer_password);
        let _require_writer = ScopedEnvVar::set("AMI_REQUIRE_INDEXER_POSTGRES_DSN", "1");
        let mut writer = postgres::connect_indexer_writer_if_configured()
            .await?
            .context("strict dedicated indexer writer connection must be available")?;

        let writer_graph_access_is_denied: bool = writer
            .query_one(
                "SELECT NOT has_table_privilege(current_user, 'ami.evidence_nodes', 'SELECT') AND NOT has_table_privilege(current_user, 'ami.evidence_nodes', 'INSERT') AND NOT has_table_privilege(current_user, 'ami.task_nodes', 'SELECT') AND NOT has_table_privilege(current_user, 'ami.task_evidence_edges', 'INSERT') AND NOT has_table_privilege(current_user, 'ami.task_evidence_edge_events', 'SELECT') AND NOT has_table_privilege(current_user, 'ami.task_evidence_edge_events', 'INSERT')",
                &[],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            writer_graph_access_is_denied,
            "dedicated indexer writer must not receive direct evidence/task graph table privileges, including edge-event access"
        );

        let root = std::env::temp_dir().join(format!("amai-evidence-trigger-{suffix}"));
        fs::create_dir_all(root.join("src"))?;
        let source_path = root.join("src/evidence_trigger.rs");
        let content_v1 = "pub fn evidence_trigger_probe() -> usize { 1 }\n";
        fs::write(&source_path, content_v1)?;
        let project = postgres::ensure_project_for_repo_root(
            &admin,
            root.to_str()
                .context("evidence-trigger test root is not UTF-8")?,
            "local_strict",
        )
        .await?;
        let namespace_code = format!("idx_evidence_trigger_{suffix}");
        let namespace = ensure_namespace(
            &admin,
            project.project_id,
            &namespace_code,
            Some(&namespace_code),
            "local_strict",
        )
        .await?;

        let document_id = Uuid::new_v4();
        let analyzed_v1 =
            build_runtime_test_analyzed_file("src/evidence_trigger.rs", &source_path, content_v1);
        let document_v1 =
            build_runtime_test_document_record(&project, &namespace, &analyzed_v1, None);
        let points_v1 = vector_points_from_embeddings(
            document_id,
            &project,
            &namespace,
            &analyzed_v1,
            runtime_test_vectors(
                analyzed_v1.chunk_blueprints.len(),
                cfg.qdrant_code_dim,
                0.31,
            ),
        );
        let chunks_v1 = to_chunk_records(
            &cfg.qdrant_alias_code,
            points_v1,
            &analyzed_v1.chunk_blueprints,
        );
        let inserted_id = replace_document_index_with_document_id(
            &mut writer,
            &document_v1,
            &analyzed_v1.symbols,
            &chunks_v1,
            document_id,
        )
        .await?;
        anyhow::ensure!(
            inserted_id == document_id,
            "writer insert changed the canonical document ID"
        );

        let evidence_v1: i64 = admin
            .query_one(
                "SELECT count(*) FROM ami.evidence_nodes WHERE entity_kind = 'code_document' AND entity_id = $1",
                &[&document_id],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            evidence_v1 == 1,
            "code-document insert through the least-privilege writer must atomically materialize one evidence node; found {evidence_v1}"
        );

        let content_v2 = "pub fn evidence_trigger_probe() -> usize { 2 }\n";
        fs::write(&source_path, content_v2)?;
        let analyzed_v2 =
            build_runtime_test_analyzed_file("src/evidence_trigger.rs", &source_path, content_v2);
        let document_v2 =
            build_runtime_test_document_record(&project, &namespace, &analyzed_v2, None);
        let points_v2 = vector_points_from_embeddings(
            document_id,
            &project,
            &namespace,
            &analyzed_v2,
            runtime_test_vectors(
                analyzed_v2.chunk_blueprints.len(),
                cfg.qdrant_code_dim,
                0.41,
            ),
        );
        let chunks_v2 = to_chunk_records(
            &cfg.qdrant_alias_code,
            points_v2,
            &analyzed_v2.chunk_blueprints,
        );
        let updated_id = replace_document_index_with_document_id(
            &mut writer,
            &document_v2,
            &analyzed_v2.symbols,
            &chunks_v2,
            document_id,
        )
        .await?;
        anyhow::ensure!(
            updated_id == document_id,
            "writer update changed the canonical document ID"
        );

        let evidence_revisions: i64 = admin
            .query_one(
                "SELECT count(*) FROM ami.evidence_nodes WHERE entity_kind = 'code_document' AND entity_id = $1",
                &[&document_id],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            evidence_revisions == 2,
            "code-document update through the least-privilege writer must preserve both immutable evidence revisions; found {evidence_revisions}"
        );

        let deleted_rows = writer
            .execute(
                "DELETE FROM ami.code_documents WHERE document_id = $1",
                &[&document_id],
            )
            .await?;
        anyhow::ensure!(
            deleted_rows == 1,
            "code-document delete through the least-privilege writer must reach the canonical delete trigger"
        );
        let evidence_after_delete: i64 = admin
            .query_one(
                "SELECT count(*) FROM ami.evidence_nodes WHERE entity_kind = 'code_document' AND entity_id = $1",
                &[&document_id],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            evidence_after_delete == 2,
            "canonical evidence revisions must remain append-only after code-document deletion; found {evidence_after_delete}"
        );

        let owner_contract: bool = admin
            .query_one(
                "SELECT count(*) = 2 AND bool_and(NOT EXISTS (SELECT 1 FROM aclexplode(COALESCE(function_row.proacl, acldefault('f', function_row.proowner))) acl WHERE acl.grantee = 0 AND acl.privilege_type = 'EXECUTE')) FROM pg_proc function_row JOIN pg_namespace namespace_row ON namespace_row.oid = function_row.pronamespace JOIN pg_roles owner_role ON owner_role.oid = function_row.proowner WHERE namespace_row.nspname = 'ami' AND function_row.proname IN ('auto_capture_canonical_evidence', 'auto_audit_deleted_evidence_source') AND owner_role.rolname = 'amai_evidence_trigger_owner' AND function_row.prosecdef AND function_row.proconfig @> ARRAY['search_path=pg_catalog, ami']::text[]",
                &[],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            owner_contract,
            "canonical evidence trigger functions must be owned by the isolated NOLOGIN definer role with a fixed search_path and no PUBLIC EXECUTE"
        );
        let owner_event_access: bool = admin
            .query_one(
                "SELECT has_table_privilege('amai_evidence_trigger_owner', 'ami.task_evidence_edge_events', 'SELECT') AND has_table_privilege('amai_evidence_trigger_owner', 'ami.task_evidence_edge_events', 'INSERT')",
                &[],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            owner_event_access,
            "trigger owner must have only the audited SELECT/INSERT edge-event access required by the nested trigger chain"
        );

        admin
            .batch_execute("GRANT DELETE ON ami.evidence_nodes TO amai_evidence_trigger_owner")
            .await?;
        postgres::bootstrap_schema(&admin, &cfg).await?;
        let owner_privilege_drift_repaired: bool = admin
            .query_one(
                "SELECT NOT has_table_privilege('amai_evidence_trigger_owner', 'ami.evidence_nodes', 'DELETE')",
                &[],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            owner_privilege_drift_repaired,
            "cached bootstrap path must repair drift in the isolated evidence-trigger owner's exact table grants"
        );

        drop(writer);
        admin
            .batch_execute(&format!(
                "DROP SCHEMA IF EXISTS ami CASCADE; REVOKE ALL PRIVILEGES ON DATABASE amai_test FROM {writer_role}; DROP ROLE IF EXISTS {writer_role}; DROP ROLE IF EXISTS amai_evidence_trigger_owner;"
            ))
            .await
            .context("clean up disposable evidence-trigger schema and roles")?;
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL database named amai_test"]
    async fn scoped_qdrant_candidate_hydration_enforces_pointer_hash_and_duplicate_rules()
    -> anyhow::Result<()> {
        let _test_lock = INDEXER_RUNTIME_FAULT_TEST_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .lock()
            .await;
        load_runtime_test_env();
        let test_dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        validate_disposable_postgres_test_dsn(&test_dsn)?;
        let _test_dsn = ScopedEnvVar::set("AMI_POSTGRES_DSN", &test_dsn);
        let _test_app_dsn = ScopedEnvVar::set("AMI_APP_POSTGRES_DSN", &test_dsn);
        let _test_pg_db = ScopedEnvVar::set("AMI_PG_DB", "amai_test");
        let cfg = AppConfig::from_env()?;
        let mut client = connect_admin(&cfg).await?;
        client
            .batch_execute("DROP SCHEMA IF EXISTS ami CASCADE")
            .await
            .context("reset disposable scoped-hydration schema")?;
        postgres::bootstrap_schema(&client, &cfg).await?;
        let suffix = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let temp_root = std::env::temp_dir().join(format!("amai-scoped-hydration-{suffix}"));
        let alpha_root = temp_root.join("alpha");
        let beta_root = temp_root.join("beta");
        fs::create_dir_all(alpha_root.join("src"))?;
        fs::create_dir_all(beta_root.join("src"))?;
        let source_alpha = alpha_root.join("src/shared.rs");
        let source_beta = beta_root.join("src/shared.rs");
        let source_moved = alpha_root.join("src/moved.rs");
        let content = "pub fn scoped_hydration_probe() -> usize { 7 }\n";
        fs::write(&source_alpha, content)?;
        fs::write(&source_beta, content)?;
        fs::write(&source_moved, content)?;
        let project_alpha = postgres::ensure_project_for_repo_root(
            &client,
            alpha_root.to_str().context("alpha root is not UTF-8")?,
            "local_strict",
        )
        .await?;
        let project_beta = postgres::ensure_project_for_repo_root(
            &client,
            beta_root.to_str().context("beta root is not UTF-8")?,
            "local_strict",
        )
        .await?;
        let namespace_alpha_code = format!("idx_hydrate_a_{suffix}");
        let namespace_beta_code = format!("idx_hydrate_b_{suffix}");
        let namespace_alpha = ensure_namespace(
            &client,
            project_alpha.project_id,
            &namespace_alpha_code,
            Some(&namespace_alpha_code),
            "local_strict",
        )
        .await?;
        let namespace_beta = ensure_namespace(
            &client,
            project_beta.project_id,
            &namespace_beta_code,
            Some(&namespace_beta_code),
            "local_strict",
        )
        .await?;
        let seed_scope = async |client: &mut tokio_postgres::Client,
                                project: &ProjectRecord,
                                namespace: &NamespaceRecord,
                                path: &str,
                                source: &Path|
               -> anyhow::Result<(Uuid, String, Uuid, Uuid)> {
            let analyzed = build_runtime_test_analyzed_file(path, source, content);
            let document_id = Uuid::new_v4();
            let points = vector_points_from_embeddings(
                document_id,
                project,
                namespace,
                &analyzed,
                runtime_test_vectors(analyzed.chunk_blueprints.len(), cfg.qdrant_code_dim, 0.25),
            );
            let point_id = points[0].point_id;
            let chunks =
                to_chunk_records(&cfg.qdrant_alias_code, points, &analyzed.chunk_blueprints);
            let document = build_runtime_test_document_record(project, namespace, &analyzed, None);
            replace_document_index_with_document_id(
                client,
                &document,
                &analyzed.symbols,
                &chunks,
                document_id,
            )
            .await?;
            Ok((
                document_id,
                analyzed.file_sha256,
                chunks[0].chunk_id,
                point_id,
            ))
        };

        let (document_alpha, hash_alpha, chunk_alpha, point_alpha) = seed_scope(
            &mut client,
            &project_alpha,
            &namespace_alpha,
            "src/shared.rs",
            &source_alpha,
        )
        .await?;
        let (document_beta, hash_beta, _chunk_beta, point_beta) = seed_scope(
            &mut client,
            &project_beta,
            &namespace_beta,
            "src/shared.rs",
            &source_beta,
        )
        .await?;
        let (document_moved, hash_moved, _chunk_moved, point_moved) = seed_scope(
            &mut client,
            &project_alpha,
            &namespace_alpha,
            "src/moved.rs",
            &source_moved,
        )
        .await?;
        assert_ne!(
            point_alpha, point_beta,
            "same relative path and identical content in different projects must receive distinct point IDs"
        );
        assert_ne!(
            point_alpha, point_moved,
            "moving identical source content to a new path must allocate a distinct point ID"
        );
        let candidate_alpha = postgres::ScopedQdrantPointCandidate {
            point_id: point_alpha,
            project_id: project_alpha.project_id,
            namespace_id: namespace_alpha.namespace_id,
            document_id: document_alpha,
            collection_alias: cfg.qdrant_alias_code.clone(),
            file_sha256: Some(hash_alpha.clone()),
        };
        let candidate_beta = postgres::ScopedQdrantPointCandidate {
            point_id: point_beta,
            project_id: project_beta.project_id,
            namespace_id: namespace_beta.namespace_id,
            document_id: document_beta,
            collection_alias: cfg.qdrant_alias_code.clone(),
            file_sha256: Some(hash_beta.clone()),
        };
        let candidate_moved = postgres::ScopedQdrantPointCandidate {
            point_id: point_moved,
            project_id: project_alpha.project_id,
            namespace_id: namespace_alpha.namespace_id,
            document_id: document_moved,
            collection_alias: cfg.qdrant_alias_code.clone(),
            file_sha256: Some(hash_moved),
        };
        let hydrated = postgres::list_chunks_by_scoped_qdrant_candidates(
            &client,
            &[
                candidate_alpha.clone(),
                candidate_beta.clone(),
                candidate_moved.clone(),
            ],
        )
        .await?;
        assert_eq!(
            hydrated.len(),
            3,
            "same-path cross-project and same-project move identities must hydrate their own independently allocated point IDs"
        );
        let cross_project_collision = postgres::ScopedQdrantPointCandidate {
            project_id: project_beta.project_id,
            namespace_id: namespace_beta.namespace_id,
            document_id: document_beta,
            file_sha256: Some(hash_beta),
            ..candidate_alpha.clone()
        };
        assert!(
            postgres::list_chunks_by_scoped_qdrant_candidates(&client, &[cross_project_collision],)
                .await?
                .is_empty(),
            "a point owned by project alpha must never hydrate under project beta's identity"
        );
        let stale_hash = postgres::ScopedQdrantPointCandidate {
            file_sha256: Some("f".repeat(64)),
            ..candidate_alpha.clone()
        };
        assert!(
            postgres::list_chunks_by_scoped_qdrant_candidates(&client, &[stale_hash])
                .await?
                .is_empty()
        );
        let legacy_hashless = postgres::ScopedQdrantPointCandidate {
            file_sha256: None,
            ..candidate_alpha.clone()
        };
        assert_eq!(
            postgres::list_chunks_by_scoped_qdrant_candidates(&client, &[legacy_hashless])
                .await?
                .len(),
            1
        );
        let missing_pointer = postgres::ScopedQdrantPointCandidate {
            point_id: Uuid::new_v4(),
            ..candidate_alpha.clone()
        };
        assert!(
            postgres::list_chunks_by_scoped_qdrant_candidates(&client, &[missing_pointer])
                .await?
                .is_empty()
        );

        let duplicate_chunk_id = Uuid::new_v4();
        let duplicate_pointer_error = client
            .execute(
                "INSERT INTO ami.code_chunks (chunk_id, document_id, project_id, namespace_id, qdrant_point_id, qdrant_collection_alias, chunk_index, total_chunks, start_line, end_line, start_byte, end_byte, content, metadata) SELECT $1, document_id, project_id, namespace_id, qdrant_point_id, qdrant_collection_alias, chunk_index, total_chunks, start_line, end_line, start_byte, end_byte, content, metadata FROM ami.code_chunks WHERE chunk_id = $2",
                &[&duplicate_chunk_id, &chunk_alpha],
            )
            .await
            .expect_err("global point-ID unique index must reject a second owner row");
        assert_eq!(
            duplicate_pointer_error
                .as_db_error()
                .and_then(|error| error.constraint()),
            Some("uq_ami_code_chunks_qdrant_point_id_global"),
            "duplicate pointer must be rejected by the global point-ID index: {duplicate_pointer_error:?}"
        );
        let still_unambiguous =
            postgres::list_chunks_by_scoped_qdrant_candidates(&client, &[candidate_alpha]).await?;
        assert_eq!(
            still_unambiguous.len(),
            1,
            "a rejected duplicate pointer must leave the original owner unambiguous"
        );
        fs::remove_dir_all(&temp_root)?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable AMAI_TEST_POSTGRES_DSN amai_test and local AMAI_TEST_QDRANT_URL"]
    async fn runtime_staged_qdrant_generation_is_pruned_after_postgres_failure() {
        let _cleanup_env_lock = super::INDEXER_CLEANUP_QUEUE_ENV_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .lock()
            .await;
        let _test_lock = INDEXER_RUNTIME_FAULT_TEST_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .lock()
            .await;
        load_runtime_test_env();
        let test_dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .expect("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test");
        let test_qdrant_url = std::env::var("AMAI_TEST_QDRANT_URL")
            .expect("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant");
        validate_disposable_point_id_test_targets(&test_dsn, &test_qdrant_url)
            .expect("runtime fault test must reject non-isolated database and Qdrant targets");
        let _test_dsn = ScopedEnvVar::set("AMI_POSTGRES_DSN", &test_dsn);
        let _test_app_dsn = ScopedEnvVar::set("AMI_APP_POSTGRES_DSN", &test_dsn);
        let _test_pg_db = ScopedEnvVar::set("AMI_PG_DB", "amai_test");
        let _test_qdrant_url = ScopedEnvVar::set("AMI_QDRANT_URL", &test_qdrant_url);

        let mut cfg = AppConfig::from_env().expect("config");
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let temp_root = std::env::temp_dir().join(format!("amai-indexer-runtime-fault-{suffix}"));
        let _cleanup_queue_env = ScopedEnvVar::set(
            "AMAI_QDRANT_ORPHAN_CLEANUP_DIR",
            temp_root.join("qdrant-cleanup").to_string_lossy().as_ref(),
        );
        let source_dir = temp_root.join("src");
        fs::create_dir_all(&source_dir).expect("create source dir");
        let edge_cache_path = temp_root.join("edge-cache");
        fs::create_dir_all(&edge_cache_path).expect("create edge cache");
        cfg.edge_cache_path = edge_cache_path.clone();

        let absolute_path = source_dir.join("lib.rs");
        let relative_path = "src/lib.rs";
        fs::write(
            &absolute_path,
            "pub fn forced_runtime_fault() -> usize { 1 }\n",
        )
        .expect("write source file");

        let mut client = connect_admin(&cfg).await.expect("postgres");
        postgres::bootstrap_schema(&client, &cfg)
            .await
            .expect("bootstrap disposable PostgreSQL schema");
        postgres::upsert_project(
            &client,
            "project_alpha",
            "Project Alpha",
            &temp_root.display().to_string(),
            None,
            "default",
            "project_shared",
            &cfg.default_retrieval_mode,
        )
        .await
        .expect("seed isolated project_alpha fixture");
        let qdrant_client = qdrant::connect(&cfg).expect("qdrant");
        qdrant::bootstrap_collections(&qdrant_client, &cfg, &mut client)
            .await
            .expect("bootstrap qdrant");

        let project = get_project_by_code(&client, "project_alpha")
            .await
            .expect("project_alpha");
        let namespace_code = format!("idx_runtime_fault_{suffix}");
        let namespace = ensure_namespace(
            &client,
            project.project_id,
            &namespace_code,
            Some(&namespace_code),
            "local_strict",
        )
        .await
        .expect("namespace");

        let existing_document_id = Uuid::new_v4();
        let seeded = build_runtime_test_analyzed_file(
            relative_path,
            &absolute_path,
            "pub fn seeded_version() -> usize { 1 }\n",
        );
        let seeded_vectors =
            runtime_test_vectors(seeded.chunk_blueprints.len(), cfg.qdrant_code_dim, 1.0);
        let seeded_points = vector_points_from_embeddings(
            existing_document_id,
            &project,
            &namespace,
            &seeded,
            seeded_vectors,
        );
        qdrant::replace_document_points(
            &qdrant_client,
            &cfg.qdrant_alias_code,
            project.project_id,
            &project.code,
            namespace.namespace_id,
            &namespace_code,
            existing_document_id,
            &seeded_points,
        )
        .await
        .expect("seed qdrant points");
        let seeded_chunks = to_chunk_records(
            &cfg.qdrant_alias_code,
            seeded_points.clone(),
            &seeded.chunk_blueprints,
        );
        replace_document_index_with_document_id(
            &mut client,
            &build_runtime_test_document_record(
                &project,
                &namespace,
                &seeded,
                Some(format!("seed-{suffix}")),
            ),
            &seeded.symbols,
            &seeded_chunks,
            existing_document_id,
        )
        .await
        .expect("seed postgres document");

        let updated = build_runtime_test_analyzed_file(
            relative_path,
            &absolute_path,
            "pub fn updated_version() -> usize { 2 }\n",
        );
        fs::write(&absolute_path, "pub fn updated_version() -> usize { 2 }\n")
            .expect("publish matching updated source before forced PostgreSQL failure");
        let updated_vectors =
            runtime_test_vectors(updated.chunk_blueprints.len(), cfg.qdrant_code_dim, 9.0);
        let _clear_logs = take_observability_profile_test_logs();
        let _replace_failure = ScopedEnvVar::set(
            "AMAI_TEST_FORCE_REPLACE_DOCUMENT_INDEX_FAILURE",
            "before_commit:23514",
        );
        let error = match index_project_file_under_lock(
            &mut client,
            IndexProjectLockedFileCtx {
                project: project.clone(),
                namespace: namespace.clone(),
                analyzed: updated,
                git_commit_sha: Some(format!("update-{suffix}")),
                qdrant_client: Some(qdrant_client.clone()),
                embedded_vectors: Some(updated_vectors.clone()),
                edge_cache_path: edge_cache_path.clone(),
                qdrant_alias_code: cfg.qdrant_alias_code.clone(),
                qdrant_collection_code: cfg.qdrant_collection_code.clone(),
                path_policy_sha256: code_index_path_policy_sha256(Path::new(&project.repo_root))
                    .expect("isolated code-index path policy digest"),
                skip_edge_cache_writes: false,
                memory_permit: acquire_code_index_memory_permit(1)
                    .await
                    .expect("isolated indexer test should acquire its memory permit"),
            },
        )
        .await
        {
            Ok(_) => panic!("expected forced PostgreSQL publication failure"),
            Err(error) => error,
        };
        let rendered = format!("{error:#}");
        assert!(
            rendered.contains("PostgreSQL code-index publication failed"),
            "unexpected failure classification: {rendered}"
        );
        assert!(rendered.contains("forced replace_document_index failure for tests"));
        assert!(rendered.contains("sqlstate=23514"));
        assert!(rendered.contains("ordered cleanup completed"));

        let persisted_document_id = get_document_id_for_namespace_relative_path(
            &client,
            namespace.namespace_id,
            relative_path,
        )
        .await
        .expect("load persisted id")
        .expect("existing document id");
        assert_eq!(persisted_document_id, existing_document_id);

        let qdrant_points = qdrant::snapshot_document_points_for_tests(
            &qdrant_client,
            &cfg.qdrant_alias_code,
            project.project_id,
            &project.code,
            namespace.namespace_id,
            &namespace_code,
            existing_document_id,
        )
        .await
        .expect("snapshot qdrant points");
        assert_eq!(qdrant_points.len(), 1);
        assert_eq!(
            qdrant_points[0].payload["relative_path"],
            json!(relative_path)
        );
        assert_eq!(
            qdrant_points[0].payload["document_id"],
            json!(existing_document_id)
        );

        let logs = take_observability_profile_test_logs().join("\n");
        assert!(logs.contains("stage=index_project.qdrant_staged_publication_failure"));
        assert!(logs.contains("qdrant_update_attempted=true"));
        assert!(logs.contains("ordered_orphan_cleanup=completed"));
        assert!(!logs.contains("stage=index_project.qdrant_postgres_manual_recovery_bundle"));

        let seeded_vector_norm = seeded_points[0]
            .vector
            .iter()
            .map(|value| value * value)
            .sum::<f32>()
            .sqrt();
        let expected_cosine_vector = seeded_points[0]
            .vector
            .iter()
            .map(|value| value / seeded_vector_norm)
            .collect::<Vec<_>>();
        assert_eq!(qdrant_points[0].vector, expected_cosine_vector);

        qdrant::clear_document_points(
            &qdrant_client,
            &cfg.qdrant_alias_code,
            project.project_id,
            &project.code,
            namespace.namespace_id,
            &namespace_code,
            existing_document_id,
        )
        .await
        .expect("cleanup seeded qdrant document points");
        // The failed publication intentionally leaves the newly staged document
        // generation for durable orphan cleanup. This test verifies the marker
        // and compensation above, then removes every point owned by its unique
        // namespace so the disposable Qdrant collection is reusable by later tests.
        qdrant_client
            .delete_points(
                qdrant_client::qdrant::DeletePointsBuilder::new(&cfg.qdrant_alias_code)
                    .wait(true)
                    .points(qdrant_client::qdrant::Filter::must([
                        qdrant_client::qdrant::Condition::matches(
                            "project_id",
                            project.project_id.to_string(),
                        ),
                        qdrant_client::qdrant::Condition::matches(
                            "project_code",
                            project.code.clone(),
                        ),
                        qdrant_client::qdrant::Condition::matches(
                            "namespace_id",
                            namespace.namespace_id.to_string(),
                        ),
                        qdrant_client::qdrant::Condition::matches(
                            "namespace_code",
                            namespace_code.clone(),
                        ),
                    ])),
            )
            .await
            .expect("cleanup all Qdrant points from isolated fault-test namespace");
        client
            .execute(
                "DELETE FROM ami.namespaces WHERE namespace_id = $1",
                &[&namespace.namespace_id],
            )
            .await
            .expect("cleanup isolated fault-test namespace and cascading PostgreSQL fixtures");
        fs::remove_dir_all(&temp_root).expect("cleanup temp root");
    }

    #[test]
    fn synthetic_markdown_runtime_skips_edge_cache_writes() {
        let args = IndexProjectArgs {
            code: "benchrt_demo".to_string(),
            path: PathBuf::from("/tmp/demo"),
            namespace: "ns".to_string(),
            limit_files: None,
            paths_file: Some(PathBuf::from("/tmp/demo/paths.txt")),
            skip_embeddings: true,
            preserve_namespace_documents: true,
            incremental: false,
        };
        let files = vec![
            PathBuf::from("/tmp/demo/001_window.md"),
            PathBuf::from("/tmp/demo/002_window.md"),
        ];
        assert!(should_skip_edge_cache_documents(&args, &files));
    }

    #[test]
    fn non_markdown_or_non_runtime_paths_keep_edge_cache_writes() {
        let args = IndexProjectArgs {
            code: "benchrt_demo".to_string(),
            path: PathBuf::from("/tmp/demo"),
            namespace: "ns".to_string(),
            limit_files: None,
            paths_file: Some(PathBuf::from("/tmp/demo/paths.txt")),
            skip_embeddings: true,
            preserve_namespace_documents: true,
            incremental: false,
        };
        assert!(!should_skip_edge_cache_documents(
            &args,
            &[PathBuf::from("/tmp/demo/src/lib.rs")]
        ));
        let args_without_preserve = IndexProjectArgs {
            code: "benchrt_demo".to_string(),
            path: PathBuf::from("/tmp/demo"),
            namespace: "ns".to_string(),
            limit_files: None,
            paths_file: Some(PathBuf::from("/tmp/demo/paths.txt")),
            skip_embeddings: true,
            preserve_namespace_documents: false,
            incremental: false,
        };
        assert!(!should_skip_edge_cache_documents(
            &args_without_preserve,
            &[PathBuf::from("/tmp/demo/001_window.md")]
        ));
    }

    #[test]
    fn inconsistent_state_error_mentions_both_failures() {
        let verdict = build_qdrant_postgres_inconsistent_state_error(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            None,
            anyhow!("postgres write failed"),
            anyhow!("qdrant cleanup failed"),
        );
        assert_eq!(
            verdict.mode,
            QdrantPostgresFailureMode::NewDocumentInconsistentState
        );
        assert!(verdict.compensation_attempted);
        assert_eq!(verdict.compensation_succeeded, Some(false));
        let rendered = format!("{:#}", verdict.error);
        assert!(rendered.contains("inconsistent qdrant/postgres state"));
        assert!(rendered.contains("after qdrant update and postgres index failure"));
        assert!(rendered.contains("postgres write failed"));
        assert!(rendered.contains("qdrant cleanup failed"));
        assert!(rendered.contains("document_id=00000000-0000-0000-0000-000000000000"));
    }

    #[test]
    fn finalize_postgres_failure_marks_compensated_qdrant_update() {
        let verdict = finalize_new_document_postgres_failure_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            None,
            anyhow!("postgres write failed"),
            Ok(()),
        );
        assert_eq!(
            verdict.mode,
            QdrantPostgresFailureMode::NewDocumentCompensated
        );
        assert!(verdict.compensation_attempted);
        assert_eq!(verdict.compensation_succeeded, Some(true));
        let rendered = format!("{:#}", verdict.error);
        assert!(rendered.contains("postgres index failure after qdrant update was compensated"));
        assert!(rendered.contains("postgres write failed"));
        assert!(rendered.contains("document_id=00000000-0000-0000-0000-000000000000"));
    }

    #[test]
    fn finalize_postgres_failure_marks_inconsistent_state_when_compensation_fails() {
        let verdict = finalize_new_document_postgres_failure_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            None,
            anyhow!("postgres write failed"),
            Err(anyhow!("qdrant cleanup failed")),
        );
        assert_eq!(
            verdict.mode,
            QdrantPostgresFailureMode::NewDocumentInconsistentState
        );
        assert_eq!(
            verdict.failure_phase,
            ReplaceDocumentIndexErrorPhase::BeforeCommit
        );
        assert!(verdict.compensation_attempted);
        assert_eq!(verdict.compensation_succeeded, Some(false));
        let rendered = format!("{:#}", verdict.error);
        assert!(rendered.contains("inconsistent qdrant/postgres state"));
        assert!(rendered.contains("postgres write failed"));
        assert!(rendered.contains("qdrant cleanup failed"));
    }

    #[test]
    fn new_document_commit_outcome_unknown_skips_compensation() {
        let verdict = finalize_new_document_commit_outcome_unknown_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            Some("40003".to_string()),
            anyhow!("postgres commit outcome unknown"),
        );
        assert_eq!(
            verdict.mode,
            QdrantPostgresFailureMode::NewDocumentCommitOutcomeUnknown
        );
        assert!(!verdict.compensation_attempted);
        assert_eq!(verdict.compensation_succeeded, None);
        assert_eq!(
            verdict.consistency_state,
            QdrantPostgresConsistencyState::CrossStoreConsistencyUnknownCommitOutcome
        );
        assert_eq!(
            verdict.required_action,
            QdrantPostgresRequiredAction::ManualCrossStoreInvestigationRequired
        );
        let rendered = format!("{:#}", verdict.error);
        assert!(rendered.contains("ambiguous postgres commit outcome after qdrant update"));
        assert!(rendered.contains("compensation intentionally skipped"));
        assert!(rendered.contains("postgres commit outcome unknown"));
    }

    #[test]
    fn before_commit_phase_requires_qdrant_compensation_attempt() {
        assert_eq!(
            qdrant_compensation_policy_for_replace_document_index_phase(
                ReplaceDocumentIndexErrorPhase::BeforeCommit
            ),
            QdrantCompensationPolicy::AttemptCompensation
        );
    }

    #[test]
    fn commit_rolled_back_at_commit_phase_requires_qdrant_compensation_attempt() {
        assert_eq!(
            qdrant_compensation_policy_for_replace_document_index_phase(
                ReplaceDocumentIndexErrorPhase::CommitRolledBackAtCommit
            ),
            QdrantCompensationPolicy::AttemptCompensation
        );
    }

    #[test]
    fn commit_outcome_unknown_phase_skips_qdrant_compensation_attempt() {
        assert_eq!(
            qdrant_compensation_policy_for_replace_document_index_phase(
                ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown
            ),
            QdrantCompensationPolicy::SkipCompensationCommitOutcomeUnknown
        );
    }

    #[test]
    fn compensation_succeeded_surface_is_tristate() {
        let before = finalize_postgres_failure_without_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            None,
            anyhow!("postgres write failed"),
        );
        assert_eq!(before.compensation_succeeded_surface(), "none");

        let compensated = finalize_new_document_postgres_failure_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            None,
            anyhow!("postgres write failed"),
            Ok(()),
        );
        assert_eq!(compensated.compensation_succeeded_surface(), "true");

        let inconsistent = finalize_new_document_postgres_failure_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            None,
            anyhow!("postgres write failed"),
            Err(anyhow!("qdrant cleanup failed")),
        );
        assert_eq!(inconsistent.compensation_succeeded_surface(), "false");
    }

    #[test]
    fn qdrant_postgres_failure_verdict_log_uses_shared_tristate_contract() {
        let before = finalize_postgres_failure_without_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            Some("23514".to_string()),
            anyhow!("postgres write failed"),
        );
        let rendered = render_qdrant_postgres_failure_verdict_log(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            &before,
        );
        assert!(rendered.contains("failure_mode=before_qdrant_update"));
        assert!(rendered.contains("failure_phase=before_commit"));
        assert!(rendered.contains("failure_sqlstate=23514"));
        assert!(rendered.contains("compensation_attempted=false"));
        assert!(rendered.contains("compensation_succeeded=none"));
        assert!(rendered.contains("consistency_state=postgres_failure_before_qdrant_update"));
        assert!(rendered.contains(
            "required_action=retry_or_investigate_postgres_before_retrying_qdrant_mutation"
        ));

        let compensated = finalize_new_document_postgres_failure_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::CommitRolledBackAtCommit,
            Some("40P01".to_string()),
            anyhow!("postgres write failed"),
            Ok(()),
        );
        let rendered = render_qdrant_postgres_failure_verdict_log(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            &compensated,
        );
        assert!(rendered.contains("failure_mode=new_document_compensated"));
        assert!(rendered.contains("failure_phase=commit_rolled_back_at_commit"));
        assert!(rendered.contains("failure_sqlstate=40P01"));
        assert!(rendered.contains("compensation_attempted=true"));
        assert!(rendered.contains("compensation_succeeded=true"));
        assert!(
            rendered.contains("consistency_state=cross_store_consistency_restored_by_compensation")
        );
        assert!(rendered.contains("required_action=no_further_cross_store_recovery_required"));

        let inconsistent = finalize_new_document_postgres_failure_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            None,
            anyhow!("postgres write failed"),
            Err(anyhow!("qdrant cleanup failed")),
        );
        let rendered = render_qdrant_postgres_failure_verdict_log(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            &inconsistent,
        );
        assert!(rendered.contains("failure_mode=new_document_inconsistent_state"));
        assert!(rendered.contains("failure_phase=before_commit"));
        assert!(rendered.contains("failure_sqlstate=none"));
        assert!(rendered.contains("compensation_attempted=true"));
        assert!(rendered.contains("compensation_succeeded=false"));
        assert!(
            rendered
                .contains("consistency_state=cross_store_inconsistent_after_compensation_failure")
        );
        assert!(rendered.contains("required_action=manual_cross_store_investigation_required"));

        let unknown = finalize_new_document_commit_outcome_unknown_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            Some("40003".to_string()),
            anyhow!("postgres commit outcome unknown"),
        );
        let rendered = render_qdrant_postgres_failure_verdict_log(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            &unknown,
        );
        assert!(rendered.contains("failure_mode=new_document_commit_outcome_unknown"));
        assert!(rendered.contains("failure_phase=commit_outcome_unknown"));
        assert!(rendered.contains("failure_sqlstate=40003"));
        assert!(rendered.contains("compensation_attempted=false"));
        assert!(rendered.contains("compensation_succeeded=none"));
        assert!(
            rendered.contains("consistency_state=cross_store_consistency_unknown_commit_outcome")
        );
        assert!(rendered.contains("required_action=manual_cross_store_investigation_required"));
    }

    #[test]
    fn existing_document_postgres_failure_after_qdrant_update_is_compensated_when_restore_succeeds()
    {
        let verdict = finalize_existing_document_postgres_failure_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::CommitRolledBackAtCommit,
            Some("40001".to_string()),
            anyhow!("postgres write failed"),
            Ok(()),
        );
        assert_eq!(
            verdict.mode,
            QdrantPostgresFailureMode::ExistingDocumentCompensated
        );
        assert_eq!(
            verdict.failure_phase,
            ReplaceDocumentIndexErrorPhase::CommitRolledBackAtCommit
        );
        assert!(verdict.compensation_attempted);
        assert_eq!(verdict.compensation_succeeded, Some(true));
        let rendered = format!("{:#}", verdict.error);
        assert!(rendered.contains(
            "postgres index failure after qdrant update was compensated by restoring prior qdrant points for existing document"
        ));
        assert!(rendered.contains("postgres write failed"));
        assert!(!rendered.contains("inconsistent qdrant/postgres state"));
    }

    #[test]
    fn existing_document_postgres_failure_after_qdrant_update_is_inconsistent_when_restore_fails() {
        let verdict = finalize_existing_document_postgres_failure_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            None,
            anyhow!("postgres write failed"),
            Err(anyhow!("qdrant restore failed")),
        );
        assert_eq!(
            verdict.mode,
            QdrantPostgresFailureMode::ExistingDocumentInconsistentState
        );
        assert_eq!(
            verdict.failure_phase,
            ReplaceDocumentIndexErrorPhase::BeforeCommit
        );
        assert!(verdict.compensation_attempted);
        assert_eq!(verdict.compensation_succeeded, Some(false));
        let rendered = format!("{:#}", verdict.error);
        assert!(rendered.contains("inconsistent qdrant/postgres state for existing document"));
        assert!(rendered.contains("postgres write failed"));
        assert!(rendered.contains("qdrant restore failed"));
        assert!(!rendered.contains("was compensated"));
    }

    #[test]
    fn existing_document_commit_outcome_unknown_skips_compensation() {
        let verdict = finalize_existing_document_commit_outcome_unknown_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            Some("40003".to_string()),
            anyhow!("postgres commit outcome unknown"),
        );
        assert_eq!(
            verdict.mode,
            QdrantPostgresFailureMode::ExistingDocumentCommitOutcomeUnknown
        );
        assert!(!verdict.compensation_attempted);
        assert_eq!(verdict.compensation_succeeded, None);
        assert_eq!(
            verdict.consistency_state,
            QdrantPostgresConsistencyState::CrossStoreConsistencyUnknownCommitOutcome
        );
        assert_eq!(
            verdict.required_action,
            QdrantPostgresRequiredAction::ManualCrossStoreInvestigationRequired
        );
        let rendered = format!("{:#}", verdict.error);
        assert!(rendered.contains("ambiguous postgres commit outcome after qdrant update"));
        assert!(rendered.contains("compensation intentionally skipped"));
        assert!(rendered.contains("postgres commit outcome unknown"));
    }

    #[test]
    fn qdrant_postgres_failure_verdict_recovery_contract_is_explicit_across_branch_classes() {
        let before = finalize_postgres_failure_without_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            Some("23514".to_string()),
            anyhow!("postgres write failed"),
        );
        assert_eq!(
            before.consistency_state,
            QdrantPostgresConsistencyState::PostgresFailureBeforeQdrantUpdate
        );
        assert_eq!(
            before.required_action,
            QdrantPostgresRequiredAction::RetryOrInvestigatePostgresBeforeRetryingQdrantMutation
        );

        let compensated = finalize_new_document_postgres_failure_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::CommitRolledBackAtCommit,
            Some("40P01".to_string()),
            anyhow!("postgres write failed"),
            Ok(()),
        );
        assert_eq!(
            compensated.consistency_state,
            QdrantPostgresConsistencyState::CrossStoreConsistencyRestoredByCompensation
        );
        assert_eq!(
            compensated.required_action,
            QdrantPostgresRequiredAction::NoFurtherCrossStoreRecoveryRequired
        );

        let unknown = finalize_new_document_commit_outcome_unknown_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            Some("40003".to_string()),
            anyhow!("postgres commit outcome unknown"),
        );
        assert_eq!(
            unknown.consistency_state,
            QdrantPostgresConsistencyState::CrossStoreConsistencyUnknownCommitOutcome
        );
        assert_eq!(
            unknown.required_action,
            QdrantPostgresRequiredAction::ManualCrossStoreInvestigationRequired
        );

        let inconsistent = finalize_new_document_postgres_failure_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            None,
            anyhow!("postgres write failed"),
            Err(anyhow!("qdrant cleanup failed")),
        );
        assert_eq!(
            inconsistent.consistency_state,
            QdrantPostgresConsistencyState::CrossStoreInconsistentAfterCompensationFailure
        );
        assert_eq!(
            inconsistent.required_action,
            QdrantPostgresRequiredAction::ManualCrossStoreInvestigationRequired
        );
    }

    #[test]
    fn live_failure_emitter_surfaces_recovery_contract_in_observability_log() {
        let _ = take_observability_profile_test_logs();
        let verdict = finalize_new_document_commit_outcome_unknown_after_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            Some("40003".to_string()),
            anyhow!("postgres commit outcome unknown"),
        );
        emit_qdrant_postgres_failure_verdict_log(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            &verdict,
        );
        let logs = take_observability_profile_test_logs();
        let joined = logs.join("\n");
        assert!(joined.contains("stage=index_project.qdrant_postgres_failure_verdict"));
        assert!(joined.contains("failure_mode=new_document_commit_outcome_unknown"));
        assert!(joined.contains("failure_phase=commit_outcome_unknown"));
        assert!(joined.contains("failure_sqlstate=40003"));
        assert!(
            joined.contains("consistency_state=cross_store_consistency_unknown_commit_outcome")
        );
        assert!(joined.contains("required_action=manual_cross_store_investigation_required"));
    }

    #[test]
    fn forced_post_qdrant_failure_branch_skips_compensation_for_commit_outcome_unknown() {
        let _ = take_observability_profile_test_logs();
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let temp_root =
            std::env::temp_dir().join(format!("amai-indexer-remediation-unknown-{unique}"));
        let compensation_called = AtomicBool::new(false);
        let error = ReplaceDocumentIndexError {
            phase: ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown,
            sqlstate_code: Some("40003".to_string()),
            error: anyhow!("postgres commit outcome unknown"),
        };
        let returned = Runtime::new().expect("runtime").block_on(
            handle_replace_document_index_failure_after_qdrant_update(
                &temp_root,
                "fixtures/runtime/001_window.md",
                Uuid::nil(),
                false,
                error,
                || async {
                    compensation_called.store(true, AtomicOrdering::SeqCst);
                    Ok(())
                },
            ),
        );
        assert!(!compensation_called.load(AtomicOrdering::SeqCst));
        let rendered = format!("{:#}", returned);
        assert!(rendered.contains("ambiguous postgres commit outcome after qdrant update"));
        assert!(rendered.contains("remediation_bundle_path="));
        let joined = take_observability_profile_test_logs().join("\n");
        assert!(joined.contains("stage=index_project.qdrant_postgres_manual_recovery_bundle"));
        assert!(joined.contains("stage=index_project.qdrant_postgres_failure_verdict"));
        assert!(joined.contains("failure_mode=new_document_commit_outcome_unknown"));
        assert!(joined.contains("remediation_bundle_path="));
        assert!(!joined.contains("stage=index_project.qdrant_compensation_after_postgres_failure"));
        let remediation_dir = temp_root.join("state/incidents/qdrant-postgres-remediation");
        let bundle_paths = fs::read_dir(&remediation_dir)
            .expect("read remediation dir")
            .map(|entry| entry.expect("dir entry").path())
            .collect::<Vec<_>>();
        assert_eq!(bundle_paths.len(), 1);
        fs::remove_dir_all(&temp_root).expect("cleanup temporary repository root");
    }

    #[test]
    fn forced_post_qdrant_failure_branch_attempts_compensation_and_emits_both_logs() {
        let _ = take_observability_profile_test_logs();
        let compensation_called = AtomicBool::new(false);
        let error = ReplaceDocumentIndexError {
            phase: ReplaceDocumentIndexErrorPhase::BeforeCommit,
            sqlstate_code: Some("23514".to_string()),
            error: anyhow!("postgres write failed"),
        };
        let returned = Runtime::new().expect("runtime").block_on(
            handle_replace_document_index_failure_after_qdrant_update(
                Path::new("."),
                "fixtures/runtime/001_window.md",
                Uuid::nil(),
                false,
                error,
                || async {
                    compensation_called.store(true, AtomicOrdering::SeqCst);
                    Ok(())
                },
            ),
        );
        assert!(compensation_called.load(AtomicOrdering::SeqCst));
        let rendered = format!("{:#}", returned);
        assert!(rendered.contains("postgres index failure after qdrant update was compensated"));
        let joined = take_observability_profile_test_logs().join("\n");
        assert!(joined.contains("stage=index_project.qdrant_compensation_after_postgres_failure"));
        assert!(joined.contains("compensation_ok=true"));
        assert!(joined.contains("stage=index_project.qdrant_postgres_failure_verdict"));
        assert!(
            joined.contains("consistency_state=cross_store_consistency_restored_by_compensation")
        );
    }

    #[test]
    fn forced_existing_document_post_qdrant_failure_branch_skips_compensation_for_commit_outcome_unknown()
     {
        let _ = take_observability_profile_test_logs();
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let temp_root = std::env::temp_dir().join(format!(
            "amai-indexer-existing-remediation-unknown-{unique}"
        ));
        let compensation_called = AtomicBool::new(false);
        let error = ReplaceDocumentIndexError {
            phase: ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown,
            sqlstate_code: Some("40003".to_string()),
            error: anyhow!("postgres commit outcome unknown"),
        };
        let returned = Runtime::new().expect("runtime").block_on(
            handle_replace_document_index_failure_after_qdrant_update(
                &temp_root,
                "fixtures/runtime/001_window.md",
                Uuid::nil(),
                true,
                error,
                || async {
                    compensation_called.store(true, AtomicOrdering::SeqCst);
                    Ok(())
                },
            ),
        );
        assert!(!compensation_called.load(AtomicOrdering::SeqCst));
        let rendered = format!("{:#}", returned);
        assert!(rendered.contains(
            "ambiguous postgres commit outcome after qdrant update for existing document"
        ));
        let joined = take_observability_profile_test_logs().join("\n");
        assert!(joined.contains("stage=index_project.qdrant_postgres_failure_verdict"));
        assert!(joined.contains("failure_mode=existing_document_commit_outcome_unknown"));
        assert!(!joined.contains("stage=index_project.qdrant_compensation_after_postgres_failure"));
        let remediation_dir = temp_root.join("state/incidents/qdrant-postgres-remediation");
        let bundle_paths = fs::read_dir(&remediation_dir)
            .expect("read remediation dir")
            .map(|entry| entry.expect("dir entry").path())
            .collect::<Vec<_>>();
        assert_eq!(bundle_paths.len(), 1);
        fs::remove_dir_all(&temp_root).expect("cleanup temporary repository root");
    }

    #[test]
    fn forced_existing_document_post_qdrant_failure_branch_attempts_restore_and_emits_both_logs() {
        let _ = take_observability_profile_test_logs();
        let compensation_called = AtomicBool::new(false);
        let error = ReplaceDocumentIndexError {
            phase: ReplaceDocumentIndexErrorPhase::CommitRolledBackAtCommit,
            sqlstate_code: Some("40P01".to_string()),
            error: anyhow!("postgres write failed"),
        };
        let returned = Runtime::new().expect("runtime").block_on(
            handle_replace_document_index_failure_after_qdrant_update(
                Path::new("."),
                "fixtures/runtime/001_window.md",
                Uuid::nil(),
                true,
                error,
                || async {
                    compensation_called.store(true, AtomicOrdering::SeqCst);
                    Ok(())
                },
            ),
        );
        assert!(compensation_called.load(AtomicOrdering::SeqCst));
        let rendered = format!("{:#}", returned);
        assert!(rendered.contains(
            "postgres index failure after qdrant update was compensated by restoring prior qdrant points for existing document"
        ));
        let joined = take_observability_profile_test_logs().join("\n");
        assert!(joined.contains("stage=index_project.qdrant_compensation_after_postgres_failure"));
        assert!(joined.contains("compensation_ok=true"));
        assert!(joined.contains("stage=index_project.qdrant_postgres_failure_verdict"));
        assert!(joined.contains("failure_mode=existing_document_compensated"));
        assert!(
            joined.contains("consistency_state=cross_store_consistency_restored_by_compensation")
        );
    }

    #[test]
    fn manual_recovery_bundle_write_failure_is_surfaced_in_error() {
        let _ = take_observability_profile_test_logs();
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let temp_root =
            std::env::temp_dir().join(format!("amai-indexer-remediation-write-failure-{unique}"));
        fs::create_dir_all(&temp_root).expect("create temp root");
        let blocking_file = temp_root.join("state");
        fs::write(&blocking_file, "x").expect("create blocking file");
        let error = ReplaceDocumentIndexError {
            phase: ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown,
            sqlstate_code: Some("40003".to_string()),
            error: anyhow!("postgres commit outcome unknown"),
        };
        let returned = Runtime::new().expect("runtime").block_on(
            handle_replace_document_index_failure_after_qdrant_update(
                &temp_root,
                "fixtures/runtime/001_window.md",
                Uuid::nil(),
                false,
                error,
                || async { Ok(()) },
            ),
        );
        let rendered = format!("{returned:#}");
        assert!(rendered.contains("remediation_bundle_write_failed="));
        assert!(!rendered.contains("remediation_bundle_path="));
        let joined = take_observability_profile_test_logs().join("\n");
        assert!(joined.contains("stage=index_project.qdrant_postgres_failure_verdict"));
        assert!(!joined.contains("stage=index_project.qdrant_postgres_manual_recovery_bundle"));
        fs::remove_dir_all(&temp_root).expect("cleanup temp root");
    }

    #[test]
    fn postgres_failure_without_qdrant_update_is_not_labeled_compensated() {
        let verdict = finalize_postgres_failure_without_qdrant_update(
            "fixtures/runtime/001_window.md",
            Uuid::nil(),
            ReplaceDocumentIndexErrorPhase::BeforeCommit,
            None,
            anyhow!("postgres write failed"),
        );
        assert_eq!(verdict.mode, QdrantPostgresFailureMode::BeforeQdrantUpdate);
        assert_eq!(
            verdict.failure_phase,
            ReplaceDocumentIndexErrorPhase::BeforeCommit
        );
        assert!(!verdict.compensation_attempted);
        assert_eq!(verdict.compensation_succeeded, None);
        let rendered = format!("{:#}", verdict.error);
        assert!(rendered.contains("postgres index failure before any qdrant update"));
        assert!(rendered.contains("postgres write failed"));
        assert!(!rendered.contains("was compensated"));
        assert!(!rendered.contains("inconsistent qdrant/postgres state"));
    }

    #[test]
    fn qdrant_orphan_cleanup_marker_persists_exact_scope_and_removes_idempotently() {
        let root =
            std::env::temp_dir().join(format!("amai-qdrant-cleanup-marker-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create temporary marker root");
        let project_id = Uuid::new_v4();
        let namespace_id = Uuid::new_v4();
        let document_id = Uuid::new_v4();
        let marker_path = persist_qdrant_orphan_cleanup_marker(
            &root,
            project_id,
            "bug_bounty",
            namespace_id,
            "default",
            document_id,
            "code_alias_v1",
            "code_chunks_v1",
            "evidence/avito-web/probe.json",
        )
        .expect("persist durable marker");
        let marker: super::QdrantOrphanCleanupMarker =
            serde_json::from_slice(&fs::read(&marker_path).expect("read durable marker"))
                .expect("parse durable marker");
        assert_eq!(
            fs::metadata(qdrant_orphan_cleanup_queue_dir(&root))
                .expect("inspect private queue directory")
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        assert_eq!(
            fs::metadata(&marker_path)
                .expect("inspect private marker file")
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        assert_eq!(
            marker.artifact_version,
            super::QDRANT_ORPHAN_CLEANUP_ARTIFACT_VERSION
        );
        assert_eq!(marker.project_id, project_id);
        assert_eq!(marker.project_code, "bug_bounty");
        assert_eq!(marker.namespace_id, namespace_id);
        assert_eq!(marker.namespace_code, "default");
        assert_eq!(marker.document_id, document_id);
        assert_eq!(marker.collection_alias, "code_alias_v1");
        assert_eq!(
            marker.physical_collection.as_deref(),
            Some("code_chunks_v1")
        );
        assert_eq!(marker.relative_path, "evidence/avito-web/probe.json");

        // The same logical document and alias may still have cleanup work
        // pinned to an older physical collection when an operator performs a
        // collection migration. A new generation must not atomically overwrite
        // and lose that earlier durable obligation.
        let migrated_marker_path = persist_qdrant_orphan_cleanup_marker(
            &root,
            project_id,
            "bug_bounty",
            namespace_id,
            "default",
            document_id,
            "code_alias_v1",
            "code_chunks_v2",
            "evidence/avito-web/probe.json",
        )
        .expect("persist marker for the second pinned physical collection");
        assert_ne!(
            marker_path, migrated_marker_path,
            "different physical collection pins require distinct durable marker keys"
        );
        assert!(
            marker_path.exists(),
            "the old collection marker must remain queued"
        );
        let migrated_marker: super::QdrantOrphanCleanupMarker = serde_json::from_slice(
            &fs::read(&migrated_marker_path).expect("read migrated-collection marker"),
        )
        .expect("parse migrated-collection marker");
        assert_eq!(
            migrated_marker.physical_collection.as_deref(),
            Some("code_chunks_v2")
        );
        let legacy_marker: super::QdrantOrphanCleanupMarker = serde_json::from_value(json!({
            "artifact_version": super::QDRANT_ORPHAN_CLEANUP_LEGACY_VERSION,
            "created_at_epoch_ms": 1,
            "project_id": project_id,
            "project_code": "bug_bounty",
            "namespace_id": namespace_id,
            "namespace_code": "default",
            "document_id": document_id,
            "collection_alias": "code_alias_v1",
            "relative_path": "evidence/legacy.rs"
        }))
        .expect("v1 marker without pinned physical collection remains readable");
        assert_eq!(legacy_marker.physical_collection, None);
        assert!(
            qdrant_orphan_cleanup_queue_dir(&root)
                .join(marker_path.file_name().unwrap())
                .exists()
        );
        remove_regular_file_no_follow(&marker_path).expect("remove completed marker");
        remove_regular_file_no_follow(&marker_path).expect("repeat removal is idempotent");
        assert!(!marker_path.exists());
        fs::remove_dir_all(&root).expect("remove temporary marker root");
    }

    #[test]
    fn qdrant_cleanup_marker_shape_rejects_invalid_scope_and_path() -> Result<()> {
        let marker = super::QdrantOrphanCleanupMarker {
            artifact_version: super::QDRANT_ORPHAN_CLEANUP_ARTIFACT_VERSION.to_string(),
            created_at_epoch_ms: 1,
            project_id: Uuid::new_v4(),
            project_code: "test-project".to_string(),
            namespace_id: Uuid::new_v4(),
            namespace_code: "continuity".to_string(),
            document_id: Uuid::new_v4(),
            collection_alias: "code_chunks_active".to_string(),
            physical_collection: Some("code_chunks_v1".to_string()),
            relative_path: "src/lib.rs".to_string(),
        };
        validate_qdrant_orphan_cleanup_marker_shape(&marker)?;

        let mut invalid_path = marker.clone();
        invalid_path.relative_path = "../outside.rs".to_string();
        assert!(validate_qdrant_orphan_cleanup_marker_shape(&invalid_path).is_err());

        let mut nil_identity = marker.clone();
        nil_identity.document_id = Uuid::nil();
        assert!(validate_qdrant_orphan_cleanup_marker_shape(&nil_identity).is_err());

        let mut unpinned_v2 = marker.clone();
        unpinned_v2.physical_collection = None;
        assert!(validate_qdrant_orphan_cleanup_marker_shape(&unpinned_v2).is_err());

        let mut legacy = marker;
        legacy.artifact_version = super::QDRANT_ORPHAN_CLEANUP_LEGACY_VERSION.to_string();
        legacy.physical_collection = None;
        validate_qdrant_orphan_cleanup_marker_shape(&legacy)?;
        Ok(())
    }

    #[test]
    fn qdrant_cleanup_replay_selector_rotates_fairly_with_bounded_batches() {
        let names = (0..40)
            .map(|index| std::ffi::OsString::from(format!("{index:02}.json")))
            .collect::<Vec<_>>();
        let first = select_fair_qdrant_cleanup_marker_names(
            names.clone().into_iter().map(Ok::<_, anyhow::Error>),
            None,
            16,
        )
        .expect("first batch");
        assert_eq!(first.1, 40);
        assert_eq!(first.0.len(), 16);
        assert_eq!(
            first.0.first().unwrap(),
            &std::ffi::OsString::from("00.json")
        );
        assert_eq!(
            first.0.last().unwrap(),
            &std::ffi::OsString::from("15.json")
        );

        let second = select_fair_qdrant_cleanup_marker_names(
            names.clone().into_iter().map(Ok::<_, anyhow::Error>),
            Some(std::ffi::OsStr::new("15.json")),
            16,
        )
        .expect("second batch");
        assert_eq!(
            second.0.first().unwrap(),
            &std::ffi::OsString::from("16.json")
        );
        assert_eq!(
            second.0.last().unwrap(),
            &std::ffi::OsString::from("31.json")
        );

        let third = select_fair_qdrant_cleanup_marker_names(
            names.clone().into_iter().map(Ok::<_, anyhow::Error>),
            Some(std::ffi::OsStr::new("31.json")),
            16,
        )
        .expect("third batch");
        assert_eq!(third.0.len(), 16);
        assert_eq!(
            third.0.first().unwrap(),
            &std::ffi::OsString::from("32.json")
        );
        assert_eq!(third.0[7], std::ffi::OsString::from("39.json"));
        assert_eq!(
            third.0.last().unwrap(),
            &std::ffi::OsString::from("07.json")
        );

        let wrapped = select_fair_qdrant_cleanup_marker_names(
            names.clone().into_iter().map(Ok::<_, anyhow::Error>),
            Some(std::ffi::OsStr::new("39.json")),
            16,
        )
        .expect("wrapped batch");
        assert_eq!(
            wrapped.0.first().unwrap(),
            &std::ffi::OsString::from("00.json")
        );
        assert_eq!(
            wrapped.0.last().unwrap(),
            &std::ffi::OsString::from("15.json")
        );

        let sparse = select_fair_qdrant_cleanup_marker_names(
            ["a.json", "c.json", "e.json"]
                .into_iter()
                .map(std::ffi::OsString::from)
                .map(Ok::<_, anyhow::Error>),
            Some(std::ffi::OsStr::new("b.json")),
            16,
        )
        .expect("sparse batch");
        assert_eq!(
            sparse.0,
            ["c.json", "e.json", "a.json"].map(std::ffi::OsString::from)
        );
        assert_eq!(sparse.1, 3);

        let removed_cursor = select_fair_qdrant_cleanup_marker_names(
            names.into_iter().map(Ok::<_, anyhow::Error>),
            Some(std::ffi::OsStr::new("14.json")),
            16,
        )
        .expect("removed cursor batch");
        assert_eq!(
            removed_cursor.0.first().unwrap(),
            &std::ffi::OsString::from("15.json")
        );
        assert_eq!(removed_cursor.0.len(), 16);

        let non_utf8_name = std::ffi::OsString::from_vec(vec![0xff, b'.', b'j', b's', b'o', b'n']);
        let non_utf8_batch = select_fair_qdrant_cleanup_marker_names(
            [Ok::<_, anyhow::Error>(non_utf8_name.clone())],
            None,
            1,
        )
        .expect("non-UTF8 marker filename remains selectable");
        assert_eq!(non_utf8_batch.0, vec![non_utf8_name]);
    }

    #[test]
    fn qdrant_cleanup_queue_lock_is_exclusive_and_released_on_drop() -> Result<()> {
        let root = std::env::temp_dir().join(format!("amai-qdrant-queue-lock-{}", Uuid::new_v4()));
        fs::create_dir_all(&root)?;
        let queue_dir = create_directory_path_no_follow(&root.join("queue"), 0o700)?;
        let lock_target = root
            .join("queue")
            .join(super::QDRANT_ORPHAN_CLEANUP_CURSOR_FILE);
        let lock_path = crate::atomic_file::lock_path_for_target(&lock_target)?;
        let first = crate::atomic_file::try_lock_nonblocking(&lock_path)?
            .expect("first replay must acquire the queue lock");
        assert!(
            crate::atomic_file::try_lock_nonblocking(&lock_path)?.is_none(),
            "a concurrent replay must skip while the queue lock is held"
        );
        drop(first);
        let second = crate::atomic_file::try_lock_nonblocking(&lock_path)?
            .expect("queue lock must be released after the prior replay owner drops");
        drop(second);
        drop(queue_dir);
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[test]
    fn qdrant_cleanup_replay_cursor_is_bounded_and_no_follow() -> Result<()> {
        let root = std::env::temp_dir().join(format!("amai-qdrant-cursor-{}", Uuid::new_v4()));
        fs::create_dir_all(&root)?;
        let queue_dir = root.join("queue");
        let queue_handle = create_directory_path_no_follow(&queue_dir, 0o700)?;
        assert_eq!(
            read_qdrant_cleanup_replay_cursor(&queue_handle, &queue_dir)?,
            None
        );
        persist_qdrant_cleanup_replay_cursor(
            &queue_handle,
            &queue_dir,
            std::ffi::OsStr::new("abc.json"),
        )?;
        assert_eq!(
            read_qdrant_cleanup_replay_cursor(&queue_handle, &queue_dir)?,
            Some(std::ffi::OsString::from("abc.json"))
        );

        let outside = root.join("outside-cursor");
        fs::write(&outside, "sentinel")?;
        fs::remove_file(queue_dir.join(super::QDRANT_ORPHAN_CLEANUP_CURSOR_FILE))?;
        std::os::unix::fs::symlink(
            &outside,
            queue_dir.join(super::QDRANT_ORPHAN_CLEANUP_CURSOR_FILE),
        )?;
        assert_eq!(
            read_qdrant_cleanup_replay_cursor(&queue_handle, &queue_dir)?,
            None
        );
        persist_qdrant_cleanup_replay_cursor(
            &queue_handle,
            &queue_dir,
            std::ffi::OsStr::new("next.json"),
        )?;
        assert_eq!(fs::read_to_string(&outside)?, "sentinel");
        assert_eq!(
            read_qdrant_cleanup_replay_cursor(&queue_handle, &queue_dir)?,
            Some(std::ffi::OsString::from("next.json"))
        );
        let non_utf8_cursor = vec![0xff, b'.', b'j', b's', b'o', b'n'];
        persist_qdrant_cleanup_replay_cursor(
            &queue_handle,
            &queue_dir,
            std::ffi::OsStr::from_bytes(&non_utf8_cursor),
        )?;
        assert_eq!(
            read_qdrant_cleanup_replay_cursor(&queue_handle, &queue_dir)?,
            Some(std::ffi::OsString::from_vec(non_utf8_cursor))
        );

        let cursor_path = queue_dir.join(super::QDRANT_ORPHAN_CLEANUP_CURSOR_FILE);
        fs::remove_file(&cursor_path)?;
        rustix::fs::mkfifoat(
            queue_handle.as_fd(),
            super::QDRANT_ORPHAN_CLEANUP_CURSOR_FILE,
            rustix::fs::Mode::from_raw_mode(0o600),
        )?;
        assert_eq!(
            read_qdrant_cleanup_replay_cursor(&queue_handle, &queue_dir)?,
            None
        );
        persist_qdrant_cleanup_replay_cursor(
            &queue_handle,
            &queue_dir,
            std::ffi::OsStr::new("fifo-replaced.json"),
        )?;

        fs::write(&cursor_path, vec![b'x'; 256])?;
        assert_eq!(
            read_qdrant_cleanup_replay_cursor(&queue_handle, &queue_dir)?,
            None
        );
        persist_qdrant_cleanup_replay_cursor(
            &queue_handle,
            &queue_dir,
            std::ffi::OsStr::new("oversized-replaced.json"),
        )?;

        fs::remove_file(&cursor_path)?;
        fs::create_dir(&cursor_path)?;
        assert!(
            persist_qdrant_cleanup_replay_cursor(
                &queue_handle,
                &queue_dir,
                std::ffi::OsStr::new("write-failure.json"),
            )
            .is_err()
        );
        assert!(cursor_path.is_dir());
        assert!(fs::read_dir(&queue_dir)?.all(|entry| {
            !entry
                .expect("queue entry")
                .file_name()
                .to_string_lossy()
                .starts_with(".replay-cursor-v1.tmp-")
        }));
        fs::remove_dir(&cursor_path)?;
        persist_qdrant_cleanup_replay_cursor(
            &queue_handle,
            &queue_dir,
            std::ffi::OsStr::new("final.json"),
        )?;
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[test]
    fn qdrant_cleanup_queue_reads_are_pinned_bounded_and_no_follow() -> Result<()> {
        let root =
            std::env::temp_dir().join(format!("amai-qdrant-cleanup-queue-fs-{}", Uuid::new_v4()));
        fs::create_dir_all(&root)?;
        let queue_dir = root.join("queue");
        let queue_handle = create_directory_path_no_follow(&queue_dir, 0o700)?;
        let outside_dir = root.join("outside");
        fs::create_dir_all(&outside_dir)?;
        fs::write(queue_dir.join("regular.json"), b"inside")?;
        fs::write(outside_dir.join("outside.json"), b"outside")?;

        let symlink_path = queue_dir.join("linked.json");
        std::os::unix::fs::symlink(outside_dir.join("outside.json"), &symlink_path)?;
        assert!(
            read_bounded_regular_file_at(
                &queue_handle,
                std::ffi::OsStr::new("linked.json"),
                &symlink_path,
                1024
            )?
            .is_none(),
            "cleanup marker reader must reject leaf symlinks"
        );
        assert!(
            remove_regular_file_no_follow(&symlink_path).is_err(),
            "cleanup marker removal must reject symlinks rather than unlinking a redirected target"
        );
        assert!(outside_dir.join("outside.json").exists());

        let fifo_path = queue_dir.join("fifo.json");
        rustix::fs::mkfifoat(
            queue_handle.as_fd(),
            "fifo.json",
            rustix::fs::Mode::from_raw_mode(0o600),
        )?;
        assert!(
            read_bounded_regular_file_at(
                &queue_handle,
                std::ffi::OsStr::new("fifo.json"),
                &fifo_path,
                1024
            )?
            .is_none(),
            "cleanup marker reader must reject FIFOs without blocking"
        );

        let race_queue = root.join("race-queue");
        let race_parked = root.join("race-queue-parked");
        let outside_queue = root.join("outside-queue");
        fs::create_dir_all(&race_queue)?;
        fs::create_dir_all(&outside_queue)?;
        fs::write(race_queue.join("marker.json"), b"pinned-inside")?;
        fs::write(outside_queue.join("marker.json"), b"redirected-outside")?;
        let race_handle = open_directory_path_no_follow(&race_queue)?;
        fs::rename(&race_queue, &race_parked)?;
        std::os::unix::fs::symlink(&outside_queue, &race_queue)?;
        let pinned_bytes = read_bounded_regular_file_at(
            &race_handle,
            std::ffi::OsStr::new("marker.json"),
            &race_queue.join("marker.json"),
            1024,
        )?
        .expect("pinned directory descriptor still exposes its original marker");
        assert_eq!(pinned_bytes, b"pinned-inside");
        fs::remove_file(&race_queue)?;
        fs::rename(&race_parked, &race_queue)?;

        let linked_parent = root.join("linked-parent");
        std::os::unix::fs::symlink(&outside_queue, &linked_parent)?;
        assert!(
            create_directory_path_no_follow(&linked_parent.join("new-queue"), 0o700).is_err(),
            "queue directory creation must reject a symlinked ancestor"
        );
        assert!(!outside_queue.join("new-queue").exists());

        drop(race_handle);
        drop(queue_handle);
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[test]
    fn code_index_document_metadata_matches_root_identity() {
        let stored = super::postgres::NamespaceDocumentIndexMetadata {
            relative_path: "src/lib.rs".to_string(),
            file_sha256: "a".repeat(64),
            repo_root: "/old/worktree".to_string(),
            absolute_path: "/old/worktree/src/lib.rs".to_string(),
        };
        assert!(super::code_index_document_metadata_matches(
            &stored,
            &"a".repeat(64),
            "/old/worktree",
            "/old/worktree/src/lib.rs",
        ));
        assert!(
            !super::code_index_document_metadata_matches(
                &stored,
                &"a".repeat(64),
                "/new/worktree",
                "/new/worktree/src/lib.rs",
            ),
            "same bytes at a different registered root must be reindexed"
        );
        assert!(
            !super::code_index_document_metadata_matches(
                &stored,
                &"a".repeat(64),
                "/old/worktree",
                "/other/src/lib.rs",
            ),
            "a stale absolute source path must be reindexed"
        );
        assert!(
            !super::code_index_document_metadata_matches(
                &stored,
                &"a".repeat(64),
                "/different-registered-root",
                "/old/worktree/src/lib.rs",
            ),
            "a registered-root mismatch must be detected independently of the absolute path"
        );
    }

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL database named amai_test"]
    async fn snapshot_hash_batch_compares_only_the_current_path_page() -> anyhow::Result<()> {
        let _test_env = configure_disposable_postgres_test_env()?;
        let cfg = AppConfig::from_env()?;
        let mut db = connect_admin(&cfg).await?;
        db.batch_execute(
            "CREATE SCHEMA IF NOT EXISTS ami; DROP TABLE IF EXISTS ami.code_documents; CREATE TABLE ami.code_documents (namespace_id uuid NOT NULL, relative_path text NOT NULL, file_sha256 text NOT NULL, repo_root text NOT NULL, absolute_path text NOT NULL)",
        )
        .await?;
        let namespace_id = Uuid::from_u128(606);
        let unchanged_hash = "a".repeat(64);
        db.execute(
            "INSERT INTO ami.code_documents (namespace_id, relative_path, file_sha256, repo_root, absolute_path) VALUES ($1, $2, $3, $4, $5)",
            &[&namespace_id, &"unchanged.rs", &unchanged_hash, &"/fixture", &"/fixture/unchanged.rs"],
        )
        .await?;
        db.execute(
            "INSERT INTO ami.code_documents (namespace_id, relative_path, file_sha256, repo_root, absolute_path) VALUES ($1, $2, $3, $4, $5)",
            &[&namespace_id, &"moved_root.rs", &unchanged_hash, &"/old-fixture", &"/old-fixture/moved_root.rs"],
        )
        .await?;

        let cache_root =
            std::env::temp_dir().join(format!("amai-snapshot-cache-{}", Uuid::new_v4()));
        fs::create_dir_all(&cache_root)?;
        let cache_path = edge_cache::ensure(&cache_root.join("edge-cache.sqlite"))?;
        edge_cache::upsert_document(
            &cache_path,
            "project::continuity::unchanged.rs",
            "project",
            "continuity",
            "unchanged.rs",
            &unchanged_hash,
            "unchanged source",
        )?;
        edge_cache::upsert_document(
            &cache_path,
            "project::continuity::moved_root.rs",
            "project",
            "continuity",
            "moved_root.rs",
            &unchanged_hash,
            "same bytes at old root",
        )?;
        let mut batch = vec![
            ("unchanged.rs".to_string(), 10, unchanged_hash.clone()),
            ("moved_root.rs".to_string(), 10, unchanged_hash.clone()),
            ("changed.rs".to_string(), 20, "b".repeat(64)),
            ("new.rs".to_string(), 30, "c".repeat(64)),
        ];
        let mut source_revisions = BTreeMap::new();
        let mut changed_paths = Vec::new();
        append_code_index_snapshot_hash_batch(
            &mut db,
            namespace_id,
            &cache_path,
            Path::new("/fixture"),
            "/fixture",
            "project",
            "continuity",
            &mut batch,
            &mut source_revisions,
            &mut changed_paths,
        )
        .await?;
        anyhow::ensure!(batch.is_empty());
        anyhow::ensure!(source_revisions.len() == 4);
        anyhow::ensure!(
            changed_paths
                == vec![
                    ("moved_root.rs".to_string(), 10),
                    ("changed.rs".to_string(), 20),
                    ("new.rs".to_string(), 30),
                ],
            "only source-hash, root-identity or Edge Cache mismatches must enter the changed-file queue"
        );
        db.batch_execute("DROP TABLE IF EXISTS ami.code_documents")
            .await?;
        fs::remove_dir_all(cache_root)?;
        Ok(())
    }

    fn synthetic_point_id(seed: &str, profile: &str, client_index: usize) -> Uuid {
        use sha2::Digest;

        let mut hasher = sha2::Sha256::new();
        hasher.update(b"amai:indexer:point-id-load:v1:");
        hasher.update(seed.as_bytes());
        hasher.update(b":");
        hasher.update(profile.as_bytes());
        hasher.update(b":");
        hasher.update((client_index as u64).to_be_bytes());
        let digest = hasher.finalize();
        let mut bytes = [0_u8; 16];
        bytes.copy_from_slice(&digest[..16]);
        Uuid::from_bytes(bytes)
    }

    #[test]
    fn synthetic_point_id_seed_is_repeatable_and_profile_scoped() {
        let first = synthetic_point_id("seed-a", "distinct-id-burst-clients-32", 7);
        let repeated = synthetic_point_id("seed-a", "distinct-id-burst-clients-32", 7);
        let different_seed = synthetic_point_id("seed-b", "distinct-id-clients-32", 7);
        let different_profile = synthetic_point_id("seed-a", "distinct-id-burst-clients-128", 7);
        let open_loop_profile = synthetic_point_id("seed-a", "distinct-id-open-loop-clients-32", 7);
        let different_client = synthetic_point_id("seed-a", "distinct-id-burst-clients-32", 8);
        let burst_profile = synthetic_point_id("seed-a", "distinct-id-burst-clients-32", 7);
        assert_eq!(first, repeated);
        assert_ne!(first, different_seed);
        assert_ne!(burst_profile, different_profile);
        assert_ne!(burst_profile, open_loop_profile);
        assert_ne!(burst_profile, different_client);
    }

    fn synthetic_zipf_hot_key_index(
        seed: &str,
        profile: &str,
        virtual_client: usize,
        hot_key_count: usize,
    ) -> usize {
        use sha2::Digest;

        assert!(hot_key_count > 0);
        let mut hasher = sha2::Sha256::new();
        hasher.update(b"amai:indexer:point-id-zipf-arrival:v1:");
        hasher.update(seed.as_bytes());
        hasher.update(b":");
        hasher.update(profile.as_bytes());
        hasher.update((virtual_client as u64).to_be_bytes());
        let digest = hasher.finalize();
        let sample = u64::from_be_bytes(digest[..8].try_into().expect("sha256 prefix"));
        let unit = sample as f64 / (u64::MAX as f64 + 1.0);
        let weights = (1..=hot_key_count)
            .map(|rank| 1.0 / (rank as f64).powf(1.1))
            .collect::<Vec<_>>();
        let total = weights.iter().sum::<f64>();
        let mut cumulative = 0.0;
        for (index, weight) in weights.iter().enumerate() {
            cumulative += weight / total;
            if unit < cumulative || index + 1 == hot_key_count {
                return index;
            }
        }
        hot_key_count - 1
    }

    #[test]
    fn synthetic_zipf_hot_key_distribution_is_repeatable_and_skewed() {
        let first = (0..20_000)
            .map(|client| synthetic_zipf_hot_key_index("seed", "zipf-16", client, 16))
            .collect::<Vec<_>>();
        let repeated = (0..20_000)
            .map(|client| synthetic_zipf_hot_key_index("seed", "zipf-16", client, 16))
            .collect::<Vec<_>>();
        assert_eq!(first, repeated);
        assert!(first.iter().all(|key| *key < 16));
        let hottest = first.iter().filter(|key| **key == 0).count();
        let coldest = first.iter().filter(|key| **key == 15).count();
        assert!(hottest > coldest * 3, "hot={hottest} cold={coldest}");
    }

    struct SyntheticPointIdProfile {
        collection: String,
        virtual_clients: usize,
        same_point_id: bool,
        seed: String,
        arrival_interval_micros: Option<u64>,
        zipf_hot_key_count: Option<usize>,
    }

    async fn run_synthetic_point_id_profile(
        pool: std::sync::Arc<Vec<tokio::sync::Mutex<tokio_postgres::Client>>>,
        qdrant: qdrant_client::Qdrant,
        profile: SyntheticPointIdProfile,
    ) -> Result<()> {
        use sha2::Digest;
        use std::time::Instant;

        let SyntheticPointIdProfile {
            collection,
            virtual_clients,
            same_point_id,
            seed,
            arrival_interval_micros,
            zipf_hot_key_count,
        } = profile;

        anyhow::ensure!(virtual_clients >= 2);
        anyhow::ensure!(!pool.is_empty());
        let arrival_mode = if arrival_interval_micros.is_some() {
            "open-loop"
        } else {
            "burst"
        };
        let profile_name = format!(
            "{}-{arrival_mode}-clients-{virtual_clients}",
            if let Some(hot_key_count) = zipf_hot_key_count {
                format!("zipf-hot-{hot_key_count}")
            } else if same_point_id {
                "same-id".to_string()
            } else {
                "distinct-id".to_string()
            }
        );
        let shared_id = synthetic_point_id(&seed, &profile_name, 0);
        let key_indexes = (0..virtual_clients)
            .map(|index| {
                zipf_hot_key_count
                    .map(|count| synthetic_zipf_hot_key_index(&seed, &profile_name, index, count))
            })
            .collect::<Vec<_>>();
        let point_ids = (0..virtual_clients)
            .map(|index| {
                if let Some(key_index) = key_indexes[index] {
                    synthetic_point_id(&seed, &profile_name, key_index)
                } else if same_point_id {
                    shared_id
                } else {
                    synthetic_point_id(&seed, &profile_name, index)
                }
            })
            .collect::<Vec<_>>();
        let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(virtual_clients + 1));
        // Anchor open-loop arrivals to one barrier-release instant. Measuring only
        // after sleep() wakes would hide timer/scheduler delay (coordinated omission).
        let arrival_origin = std::sync::Arc::new(std::sync::OnceLock::<Instant>::new());
        let active_reservations = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let peak_active_reservations = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut tasks = tokio::task::JoinSet::new();
        for (virtual_client, point_id) in point_ids.iter().copied().enumerate() {
            let pool = pool.clone();
            let qdrant = qdrant.clone();
            let collection = collection.clone();
            let barrier = barrier.clone();
            let arrival_origin = arrival_origin.clone();
            let active_reservations = active_reservations.clone();
            let peak_active_reservations = peak_active_reservations.clone();
            tasks.spawn(async move {
                let barrier_result = barrier.wait().await;
                let (started, scheduled_offset_us, scheduler_lag_us) =
                    if let Some(interval_micros) = arrival_interval_micros {
                        if barrier_result.is_leader() {
                            let _ = arrival_origin.set(Instant::now());
                        }
                        let origin = loop {
                            if let Some(origin) = arrival_origin.get() {
                                break *origin;
                            }
                            tokio::task::yield_now().await;
                        };
                        let scheduled_offset_us =
                            interval_micros.saturating_mul(virtual_client as u64);
                        let scheduled_arrival = origin
                            + std::time::Duration::from_micros(scheduled_offset_us);
                        tokio::time::sleep_until(tokio::time::Instant::from_std(
                            scheduled_arrival,
                        ))
                        .await;
                        // Start at the scheduled arrival, not at actual wake-up. Any
                        // scheduler/timer lag is part of client-observed tail latency.
                        let actual_start = Instant::now();
                        (
                            scheduled_arrival,
                            scheduled_offset_us,
                            actual_start
                                .saturating_duration_since(scheduled_arrival)
                                .as_micros(),
                        )
                    } else {
                        (Instant::now(), 0, 0)
                    };
                let slot = virtual_client % pool.len();
                let mut db = pool[slot].lock().await;
                let active_now = active_reservations.fetch_add(1, AtomicOrdering::SeqCst) + 1;
                peak_active_reservations.fetch_max(active_now, AtomicOrdering::SeqCst);
                let write_result = upsert_document_points_with_reservation(
                    &mut db,
                    &qdrant,
                    &collection,
                    &collection,
                    vec![VectorPoint {
                        point_id,
                        vector: vec![virtual_client as f32 + 1.0, 1.0],
                        payload: json!({"virtual_client": virtual_client}),
                    }],
                )
                .await;
                active_reservations.fetch_sub(1, AtomicOrdering::SeqCst);
                let outcome = match write_result {
                    Ok(ids) => {
                        if ids != vec![point_id] {
                            Err(format!("writer {virtual_client}: returned point IDs differ"))
                        } else {
                            db.execute(
                                "INSERT INTO ami.code_chunks (qdrant_point_id, qdrant_collection_alias) VALUES ($1, $2)",
                                &[&point_id, &collection],
                            )
                            .await
                            .map(|_| ())
                            .map_err(|error| format!("writer {virtual_client}: PostgreSQL pointer insert failed: {error}"))
                        }
                    }
                    Err(error) => Err(format!("{error:#}")),
                };
                (
                    virtual_client,
                    point_id,
                    outcome,
                    scheduled_offset_us,
                    scheduler_lag_us,
                    started.elapsed().as_micros(),
                )
            });
        }

        let wall_started = Instant::now();
        barrier.wait().await;
        let mut latencies_us = Vec::with_capacity(virtual_clients);
        let mut raw_sample_rows = Vec::with_capacity(virtual_clients);
        let mut successes = Vec::new();
        let mut failures = Vec::new();
        while let Some(joined) = tasks.join_next().await {
            let (
                virtual_client,
                point_id,
                outcome,
                scheduled_offset_us,
                scheduler_lag_us,
                elapsed_us,
            ) = joined.context("synthetic point-ID virtual client task panicked")?;
            latencies_us.push(elapsed_us);
            let (outcome_label, error_detail) = match &outcome {
                Ok(()) => ("success", ""),
                Err(error) => ("rejected", error.as_str()),
            };
            let csv_error = format!("\"{}\"", error_detail.replace('\"', "\"\""));
            raw_sample_rows.push(format!(
                "{virtual_client},{point_id},{scheduled_offset_us},{scheduler_lag_us},{elapsed_us},{outcome_label},{csv_error}\n"
            ));
            match outcome {
                Ok(()) => successes.push(virtual_client),
                Err(error) => failures.push((virtual_client, error)),
            }
        }
        let wall_elapsed = wall_started.elapsed();
        latencies_us.sort_unstable();
        if let Ok(artifact_dir) = std::env::var("AMAI_TEST_POINT_ID_ARTIFACT_DIR") {
            std::fs::create_dir_all(&artifact_dir).with_context(|| {
                format!("failed to create synthetic point-ID artifact directory {artifact_dir}")
            })?;
            std::fs::write(
                std::path::Path::new(&artifact_dir).join(format!("{profile_name}-raw.csv")),
                format!(
                    "virtual_client,point_id,scheduled_offset_us,scheduler_lag_us,latency_us,outcome,error\n{}",
                    raw_sample_rows.concat()
                ),
            )
            .with_context(|| format!("failed to persist raw latency samples for {profile_name}"))?;
            let sorted_samples = latencies_us
                .iter()
                .enumerate()
                .map(|(rank, latency_us)| format!("{rank},{latency_us}\n"))
                .collect::<String>();
            std::fs::write(
                std::path::Path::new(&artifact_dir).join(format!("{profile_name}-sorted.csv")),
                format!("sorted_rank,latency_us\n{sorted_samples}"),
            )
            .with_context(|| {
                format!("failed to persist sorted latency samples for {profile_name}")
            })?;
        }
        let percentile = |p: f64| -> u128 {
            let index = ((latencies_us.len() as f64 * p).ceil() as usize)
                .saturating_sub(1)
                .min(latencies_us.len().saturating_sub(1));
            latencies_us.get(index).copied().unwrap_or_default()
        };

        let expected_point_id_set = point_ids
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let expected_successes = expected_point_id_set.len();
        anyhow::ensure!(
            successes.len() == expected_successes,
            "point-ID profile same_id={same_point_id} clients={virtual_clients}: expected {expected_successes} successes, got {}; failures={failures:?}",
            successes.len()
        );
        if same_point_id || zipf_hot_key_count.is_some() {
            anyhow::ensure!(
                failures.len() == virtual_clients - expected_successes
                    && failures.iter().all(|(client, error)| {
                        error.contains(&point_ids[*client].to_string())
                            && (error.contains("refusing Qdrant upsert")
                                || error.contains("already referenced by PostgreSQL")
                                || error.contains(
                                    "already exists with a different payload/vector fingerprint",
                                ))
                    }),
                "hot-key contention must reject every losing writer on its exact ID: {failures:?}"
            );
        } else {
            anyhow::ensure!(
                failures.is_empty(),
                "distinct-ID profile unexpectedly rejected writers: {failures:?}"
            );
        }

        let expected_point_ids = expected_point_id_set.into_iter().collect::<Vec<_>>();
        let stored = qdrant
            .get_points(
                qdrant_client::qdrant::GetPointsBuilder::new(
                    &collection,
                    expected_point_ids
                        .iter()
                        .map(|id| {
                            qdrant_client::qdrant::PointId::from(
                                qdrant_client::qdrant::point_id::PointIdOptions::Uuid(
                                    id.to_string(),
                                ),
                            )
                        })
                        .collect::<Vec<_>>(),
                )
                .with_payload(true)
                .with_vectors(false),
            )
            .await?;
        anyhow::ensure!(
            stored.result.len() == expected_point_ids.len(),
            "Qdrant stored {} points, expected {}",
            stored.result.len(),
            expected_point_ids.len()
        );
        let db_count: i64 = pool[0]
            .lock()
            .await
            .query_one(
                "SELECT count(*) FROM ami.code_chunks WHERE qdrant_collection_alias = $1 AND qdrant_point_id = ANY($2::uuid[])",
                &[&collection, &expected_point_ids],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            db_count == expected_point_ids.len() as i64,
            "PostgreSQL pointer count {db_count} differs from expected {}",
            expected_point_ids.len()
        );

        if same_point_id || zipf_hot_key_count.is_some() {
            for stored_point in &stored.result {
                let point_id = stored_point
                    .id
                    .as_ref()
                    .and_then(|id| id.point_id_options.as_ref())
                    .and_then(|id| match id {
                        qdrant_client::qdrant::point_id::PointIdOptions::Uuid(value) => {
                            Uuid::parse_str(value).ok()
                        }
                        qdrant_client::qdrant::point_id::PointIdOptions::Num(_) => None,
                    })
                    .context("Qdrant returned an invalid point ID in hot-key profile")?;
                let stored_owner = stored_point
                    .payload
                    .get("virtual_client")
                    .and_then(|value| value.as_integer())
                    .and_then(|value| usize::try_from(value).ok());
                anyhow::ensure!(
                    stored_owner.is_some_and(
                        |owner| successes.contains(&owner) && point_ids[owner] == point_id
                    ),
                    "Qdrant owner payload does not match a successful writer for point {point_id}"
                );
            }
        }

        let wall_seconds = wall_elapsed.as_secs_f64().max(0.000_001);
        let offered_ops_s = virtual_clients as f64 / wall_seconds;
        let successful_ops_s = successes.len() as f64 / wall_seconds;
        let seed_fingerprint = sha2::Sha256::digest(seed.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        eprintln!(
            "synthetic_qdrant_point_id_load seed_sha256={seed_fingerprint} profile={profile_name} arrival_mode={arrival_mode} arrival_interval_us={} same_id={same_point_id} zipf_hot_keys={} virtual_clients={virtual_clients} db_session_pool={} reservation_in_flight_limit={} max_active_reservations={} qdrant_transport_channel_pool={} offered_ops={} successful_ops={} rejected_ops={} wall_ms={} offered_ops_s={offered_ops_s:.2} successful_ops_s={successful_ops_s:.2} sample_count={} latency_us_p50={} p95={} p99={} max={}",
            arrival_interval_micros.unwrap_or_default(),
            zipf_hot_key_count.unwrap_or_default(),
            pool.len(),
            pool.len(),
            peak_active_reservations.load(AtomicOrdering::SeqCst),
            qdrant.config.pool_size,
            virtual_clients,
            successes.len(),
            failures.len(),
            wall_elapsed.as_millis(),
            latencies_us.len(),
            percentile(0.50),
            percentile(0.95),
            percentile(0.99),
            latencies_us.last().copied().unwrap_or_default(),
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable AMAI_TEST_POSTGRES_DSN amai_test and local AMAI_TEST_QDRANT_URL; creates 32 DB sessions and up to 4096 virtual clients"]
    async fn synthetic_point_id_contention_and_distinct_id_load_profiles() -> Result<()> {
        use std::time::Duration;

        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        let qdrant_url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
        validate_disposable_point_id_test_targets(&dsn, &qdrant_url)?;
        let seed = std::env::var("AMAI_TEST_POINT_ID_SEED")
            .unwrap_or_else(|_| "amai-point-id-load-v1".to_string());

        let (setup_db, setup_connection) =
            tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = setup_connection.await {
                eprintln!("synthetic point-ID load setup connection ended: {error}");
            }
        });
        setup_db
            .batch_execute(
                "DROP SCHEMA IF EXISTS ami CASCADE; CREATE SCHEMA ami; CREATE TABLE ami.code_chunks (qdrant_point_id uuid NOT NULL, qdrant_collection_alias text NOT NULL); CREATE UNIQUE INDEX synthetic_point_id_owner ON ami.code_chunks (qdrant_collection_alias, qdrant_point_id)",
            )
            .await?;

        let pool_size = std::env::var("AMAI_TEST_POINT_ID_POOL_SIZE")
            .ok()
            .map(|value| value.parse::<usize>())
            .transpose()
            .context("AMAI_TEST_POINT_ID_POOL_SIZE must be an integer")?
            .unwrap_or(32);
        anyhow::ensure!(
            (2..=32).contains(&pool_size),
            "AMAI_TEST_POINT_ID_POOL_SIZE must be in 2..=32"
        );
        let mut pool = Vec::with_capacity(pool_size);
        for _ in 0..pool_size {
            let (client, connection) = tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
            tokio::spawn(async move {
                if let Err(error) = connection.await {
                    eprintln!("synthetic point-ID load pool connection ended: {error}");
                }
            });
            pool.push(tokio::sync::Mutex::new(client));
        }
        let pool = std::sync::Arc::new(pool);
        let qdrant = qdrant_client::Qdrant::from_url(&qdrant_url).build()?;
        let collection = format!("amai_point_id_load_{}", Uuid::new_v4().simple());
        qdrant
            .create_collection(
                qdrant_client::qdrant::CreateCollectionBuilder::new(&collection).vectors_config(
                    qdrant_client::qdrant::VectorParamsBuilder::new(
                        2,
                        qdrant_client::qdrant::Distance::Cosine,
                    ),
                ),
            )
            .await?;

        let test_result: Result<()> = async {
            for virtual_clients in [2_usize, 32, 128, 512] {
                for same_point_id in [true, false] {
                    tokio::time::timeout(
                        Duration::from_secs(300),
                        run_synthetic_point_id_profile(
                            pool.clone(),
                            qdrant.clone(),
                            SyntheticPointIdProfile {
                                collection: collection.clone(),
                                virtual_clients,
                                same_point_id,
                                seed: seed.clone(),
                                arrival_interval_micros: None,
                                zipf_hot_key_count: None,
                            },
                        ),
                    )
                    .await
                    .with_context(|| {
                        format!(
                            "synthetic point-ID load profile timed out: clients={virtual_clients} same_id={same_point_id}"
                        )
                    })??;
                }
            }
            // Fixed-rate open-loop offers are scheduled independently of completion.
            // Latency starts at each client's scheduled arrival, not at the common barrier.
            for virtual_clients in [32_usize, 128, 512] {
                tokio::time::timeout(
                    Duration::from_secs(300),
                    run_synthetic_point_id_profile(
                        pool.clone(),
                        qdrant.clone(),
                        SyntheticPointIdProfile {
                            collection: collection.clone(),
                            virtual_clients,
                            same_point_id: false,
                            seed: seed.clone(),
                            arrival_interval_micros: Some(100),
                            zipf_hot_key_count: None,
                        },
                    ),
                )
                .await
                .with_context(|| {
                    format!(
                        "synthetic open-loop point-ID profile timed out: clients={virtual_clients}"
                    )
                })??;
            }
            for virtual_clients in [128_usize, 512] {
                tokio::time::timeout(
                    Duration::from_secs(300),
                    run_synthetic_point_id_profile(
                        pool.clone(),
                        qdrant.clone(),
                        SyntheticPointIdProfile {
                            collection: collection.clone(),
                            virtual_clients,
                            same_point_id: false,
                            seed: seed.clone(),
                            arrival_interval_micros: Some(100),
                            zipf_hot_key_count: Some(16),
                        },
                    ),
                )
                .await
                .with_context(|| format!("synthetic Zipf hot-key profile timed out: clients={virtual_clients}"))??;
            }
            // A 60-second paced-arrival soak at ~33 offered operations/s. This
            // matches the measured disposable-stack sustainable throughput
            // (~32 operations/s) and avoids queuing 10,000 tasks behind an
            // eight-session pool, which turns a soak into an unbounded backlog.
            tokio::time::timeout(
                Duration::from_secs(300),
                run_synthetic_point_id_profile(
                    pool.clone(),
                    qdrant.clone(),
                    SyntheticPointIdProfile {
                        collection: collection.clone(),
                        virtual_clients: 2_000,
                        same_point_id: false,
                        seed: seed.clone(),
                        arrival_interval_micros: Some(30_000),
                        zipf_hot_key_count: None,
                    },
                ),
            )
            .await
            .context("synthetic 60-second point-ID soak timed out")??;
            Ok(())
        }
        .await;

        let qdrant_cleanup = qdrant.delete_collection(&collection).await;
        let postgres_cleanup = setup_db
            .batch_execute("DROP SCHEMA IF EXISTS ami CASCADE")
            .await;
        test_result?;
        qdrant_cleanup?;
        postgres_cleanup?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable AMAI_TEST_POSTGRES_DSN amai_test and local AMAI_TEST_QDRANT_URL"]
    async fn concurrent_same_point_id_writers_cannot_overwrite_qdrant_owner() -> Result<()> {
        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        let qdrant_url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
        validate_disposable_point_id_test_targets(&dsn, &qdrant_url)?;

        let (mut first_db, first_connection) =
            tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = first_connection.await {
                eprintln!("first isolated point-ID writer connection ended: {error}");
            }
        });
        let (mut second_db, second_connection) =
            tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = second_connection.await {
                eprintln!("second isolated point-ID writer connection ended: {error}");
            }
        });

        let qdrant = qdrant_client::Qdrant::from_url(&qdrant_url).build()?;
        let collection = format!("amai_point_id_race_{}", Uuid::new_v4().simple());
        qdrant
            .create_collection(
                qdrant_client::qdrant::CreateCollectionBuilder::new(&collection).vectors_config(
                    qdrant_client::qdrant::VectorParamsBuilder::new(
                        2,
                        qdrant_client::qdrant::Distance::Cosine,
                    ),
                ),
            )
            .await?;

        let test_result: Result<()> = async {
            first_db
                .batch_execute(
                    "DROP SCHEMA IF EXISTS ami CASCADE; CREATE SCHEMA ami; CREATE TABLE ami.code_chunks (qdrant_point_id uuid, qdrant_collection_alias text)",
                )
                .await?;

            let point_id = Uuid::from_u128(0xdecafbad);
            let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(2));
            let first_barrier = barrier.clone();
            let second_barrier = barrier.clone();
            let first_qdrant = qdrant.clone();
            let second_qdrant = qdrant.clone();
            let first_collection = collection.clone();
            let second_collection = collection.clone();
            let first = async {
                first_barrier.wait().await;
                upsert_document_points_with_reservation(
                    &mut first_db,
                    &first_qdrant,
                    &first_collection,
                    &first_collection,
                    vec![VectorPoint {
                        point_id,
                        vector: vec![1.0, 0.0],
                        payload: json!({"writer": "first"}),
                    }],
                )
                .await
            };
            let second = async {
                second_barrier.wait().await;
                upsert_document_points_with_reservation(
                    &mut second_db,
                    &second_qdrant,
                    &second_collection,
                    &second_collection,
                    vec![VectorPoint {
                        point_id,
                        vector: vec![0.0, 1.0],
                        payload: json!({"writer": "second"}),
                    }],
                )
                .await
            };
            let (first_result, second_result) = tokio::time::timeout(
                std::time::Duration::from_secs(30),
                async { tokio::join!(first, second) },
            )
            .await
            .context("two-writer point-ID reservation test timed out (possible lock-ordering regression)")?;
            let winner = match (&first_result, &second_result) {
                (Ok(_), Err(error)) => {
                    let detail = format!("{error:#}");
                    anyhow::ensure!(
                        detail.contains(&point_id.to_string())
                            && (detail.contains("refusing Qdrant upsert")
                                || detail.contains("already referenced by PostgreSQL")
                                || detail.contains("already exists with a different payload/vector fingerprint")),
                        "losing writer must fail closed on this exact point ID: {detail}"
                    );
                    "first"
                }
                (Err(error), Ok(_)) => {
                    let detail = format!("{error:#}");
                    anyhow::ensure!(
                        detail.contains(&point_id.to_string())
                            && (detail.contains("refusing Qdrant upsert")
                                || detail.contains("already referenced by PostgreSQL")
                                || detail.contains("already exists with a different payload/vector fingerprint")),
                        "losing writer must fail closed on this exact point ID: {detail}"
                    );
                    "second"
                }
                (Ok(_), Ok(_)) => anyhow::bail!(
                    "both concurrent writers succeeded for the same Qdrant point ID"
                ),
                (Err(first_error), Err(second_error)) => anyhow::bail!(
                    "both concurrent writers failed: first={first_error:#}; second={second_error:#}"
                ),
            };

            let stored = qdrant
                .get_points(
                    qdrant_client::qdrant::GetPointsBuilder::new(
                        &collection,
                        [qdrant_client::qdrant::PointId::from(
                            qdrant_client::qdrant::point_id::PointIdOptions::Uuid(
                                point_id.to_string(),
                            ),
                        )],
                    )
                    .with_payload(true)
                    .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(stored.result.len() == 1, "winning Qdrant point must remain present");
            let stored_owner = stored.result[0]
                .payload
                .get("writer")
                .and_then(|value| value.as_str())
                .map(String::as_str);
            anyhow::ensure!(
                stored_owner == Some(winner),
                "Qdrant point owner changed after the losing writer: expected={winner}, actual={stored_owner:?}"
            );
            Ok(())
        }
        .await;

        let qdrant_cleanup = qdrant.delete_collection(&collection).await;
        let postgres_cleanup = first_db
            .batch_execute("DROP SCHEMA IF EXISTS ami CASCADE")
            .await;
        test_result?;
        qdrant_cleanup?;
        postgres_cleanup?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable loopback PostgreSQL amai_test and a dedicated local Qdrant 1.17.0 endpoint"]
    async fn post_qdrant_ack_crash_leaves_durable_orphan_marker_and_recovery_removes_only_orphan_points()
    -> Result<()> {
        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        let qdrant_url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
        validate_disposable_point_id_test_targets(&dsn, &qdrant_url)?;
        let (db, connection) = tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        let connection_task = tokio::spawn(async move { connection.await });
        db.batch_execute(
            "DROP SCHEMA IF EXISTS ami CASCADE; CREATE SCHEMA ami; CREATE TABLE ami.projects (project_id uuid PRIMARY KEY, code text NOT NULL); CREATE TABLE ami.namespaces (namespace_id uuid PRIMARY KEY, project_id uuid NOT NULL, code text NOT NULL); CREATE TABLE ami.code_documents (document_id uuid PRIMARY KEY, project_id uuid NOT NULL, namespace_id uuid NOT NULL, relative_path text NOT NULL); CREATE TABLE ami.code_chunks (qdrant_point_id uuid, project_id uuid NOT NULL, namespace_id uuid NOT NULL, document_id uuid NOT NULL, qdrant_collection_alias text NOT NULL)",
        ).await?;
        let qdrant = qdrant_client::Qdrant::from_url(&qdrant_url).build()?;
        let collection = format!("amai_point_crash_recovery_{}", Uuid::new_v4().simple());
        let rogue_collection = format!("amai_point_crash_rogue_{}", Uuid::new_v4().simple());
        let code_alias = format!("amai_point_crash_alias_{}", Uuid::new_v4().simple());
        for target in [&collection, &rogue_collection] {
            qdrant
                .create_collection(
                    qdrant_client::qdrant::CreateCollectionBuilder::new(target).vectors_config(
                        qdrant_client::qdrant::VectorParamsBuilder::new(
                            2,
                            qdrant_client::qdrant::Distance::Cosine,
                        ),
                    ),
                )
                .await?;
        }
        qdrant
            .create_alias(qdrant_client::qdrant::CreateAliasBuilder::new(
                &collection,
                &code_alias,
            ))
            .await?;
        let marker_root =
            std::env::temp_dir().join(format!("amai-point-crash-marker-{}", Uuid::new_v4()));
        fs::create_dir_all(&marker_root)?;
        let project_id = Uuid::from_u128(0xabc001);
        let namespace_id = Uuid::from_u128(0xabc002);
        let document_id = Uuid::from_u128(0xabc003);
        let point_id = Uuid::from_u128(0xabc004);
        db.execute(
            "INSERT INTO ami.projects (project_id, code) VALUES ($1, $2)",
            &[&project_id, &"crash_project"],
        )
        .await?;
        db.execute(
            "INSERT INTO ami.namespaces (namespace_id, project_id, code) VALUES ($1, $2, $3)",
            &[&namespace_id, &project_id, &"default"],
        )
        .await?;
        db.execute(
            "INSERT INTO ami.code_documents (document_id, project_id, namespace_id, relative_path) VALUES ($1, $2, $3, $4)",
            &[&document_id, &project_id, &namespace_id, &"src/crash.rs"],
        )
        .await?;
        let test_result: Result<()> = async {
            // This durable marker is written by the production flow before its Qdrant stage.
            let marker_path = persist_qdrant_orphan_cleanup_marker(
                &marker_root, project_id, "crash_project", namespace_id, "default",
                document_id, &code_alias, &collection, "src/crash.rs",
            )?;
            // Simulate process death after Qdrant acknowledges InsertOnly but before PG pointer commit.
            qdrant::upsert_document_points_staged(
                &qdrant, &collection, vec![VectorPoint {
                    point_id,
                    vector: vec![1.0, 0.0],
                    payload: json!({
                        "project_id": project_id.to_string(),
                        "project_code": "crash_project",
                        "namespace_id": namespace_id.to_string(),
                        "namespace_code": "default",
                        "document_id": document_id.to_string(),
                        "relative_path": "src/crash.rs",
                    }),
                }],
            ).await?;
            drop(db);
            connection_task.abort();
            let qdrant_after_crash = qdrant.get_points(
                qdrant_client::qdrant::GetPointsBuilder::new(
                    &collection,
                    [qdrant_client::qdrant::PointId::from(
                        qdrant_client::qdrant::point_id::PointIdOptions::Uuid(point_id.to_string()),
                    )],
                ).with_payload(true).with_vectors(false),
            ).await?;
            anyhow::ensure!(qdrant_after_crash.result.len() == 1, "acknowledged Qdrant point should exist in simulated crash window");
            anyhow::ensure!(marker_path.exists(), "durable orphan marker must survive simulated process death");
            let (mut verify_db, verify_connection) = tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
            let verify_task = tokio::spawn(async move { verify_connection.await });
            let pg_pointer_count: i64 = verify_db.query_one(
                "SELECT count(*) FROM ami.code_chunks WHERE qdrant_point_id = $1 AND qdrant_collection_alias = $2",
                &[&point_id, &code_alias],
            ).await?.get(0);
            anyhow::ensure!(pg_pointer_count == 0, "simulated process death must leave no committed PostgreSQL pointer");
            // Remap the alias after the crash. Recovery must use the physical
            // collection pinned in the durable marker, not the new alias target.
            qdrant.delete_alias(&code_alias).await?;
            qdrant
                .create_alias(qdrant_client::qdrant::CreateAliasBuilder::new(
                    &rogue_collection,
                    &code_alias,
                ))
                .await?;
            let cfg = AppConfig {
                stack_name: "amai-point-crash-proof".into(),
                pg_db: "amai_test".into(),
                app_db_user: "amai_test".into(),
                app_db_password: "proof-only".into(),
                postgres_dsn: dsn.clone(),
                app_postgres_dsn: dsn.clone(),
                qdrant_url: qdrant_url.clone(),
                qdrant_http_url: qdrant_url.replace("56335", "56336"),
                qdrant_collection_code: collection.clone(),
                benchmark_qdrant_http_url: None,
                benchmark_qdrant_collection_code: None,
                qdrant_alias_code: code_alias.clone(),
                qdrant_collection_memory: "proof_memory_collection".into(),
                qdrant_alias_memory: "proof_memory_alias".into(),
                qdrant_code_dim: 2,
                qdrant_memory_dim: 2,
                qdrant_distance: "cosine".into(),
                s3_endpoint: "http://127.0.0.1:1".into(),
                s3_region: "local".into(),
                s3_access_key: "proof".into(),
                s3_secret_key: "proof".into(),
                s3_bucket_artifacts: "proof".into(),
                s3_bucket_transcripts: "proof".into(),
                s3_bucket_context: "proof".into(),
                nats_url: "nats://127.0.0.1:1".into(),
                nats_http_url: "http://127.0.0.1:1".into(),
                code_embed_model: "proof".into(),
                memory_embed_model: "proof".into(),
                chunk_max_bytes: 1024,
                fallback_chunk_lines: 20,
                fallback_chunk_overlap_lines: 2,
                edge_cache_path: marker_root.join("edge-cache.sqlite"),
                default_retrieval_mode: "lexical".into(),
                local_fast_cache_ttl_ms: 0,
            };
            let replayed = replay_pending_qdrant_orphan_cleanup(
                &cfg, &mut verify_db, &marker_root, 16,
            ).await?;
            anyhow::ensure!(replayed == 1, "production cleanup replay must process the durable crash marker exactly once; got {replayed}");
            verify_task.abort();
            let after_recovery = qdrant.get_points(
                qdrant_client::qdrant::GetPointsBuilder::new(
                    &collection,
                    [qdrant_client::qdrant::PointId::from(
                        qdrant_client::qdrant::point_id::PointIdOptions::Uuid(point_id.to_string()),
                    )],
                ).with_payload(true).with_vectors(false),
            ).await?;
            anyhow::ensure!(after_recovery.result.is_empty(), "recovery replay must remove the orphaned Qdrant point from its pinned physical collection");
            let rogue_after_recovery = qdrant.get_points(
                qdrant_client::qdrant::GetPointsBuilder::new(
                    &rogue_collection,
                    [qdrant_client::qdrant::PointId::from(
                        qdrant_client::qdrant::point_id::PointIdOptions::Uuid(point_id.to_string()),
                    )],
                ).with_payload(true).with_vectors(false),
            ).await?;
            anyhow::ensure!(
                rogue_after_recovery.result.is_empty(),
                "alias-remapped cleanup must never touch the rogue alias target"
            );
            anyhow::ensure!(!marker_path.exists(), "completed recovery must remove the durable marker");
            let wrong_alias_marker = persist_qdrant_orphan_cleanup_marker(
                &marker_root,
                project_id,
                "crash_project",
                namespace_id,
                "default",
                Uuid::from_u128(0xabc099),
                "unexpected_code_alias",
                &collection,
                "src/wrong-alias.rs",
            )?;
            let wrong_physical_marker = persist_qdrant_orphan_cleanup_marker(
                &marker_root,
                project_id,
                "crash_project",
                namespace_id,
                "default",
                Uuid::from_u128(0xabc098),
                &code_alias,
                &rogue_collection,
                "src/wrong-physical.rs",
            )?;
            let wrong_alias_replay = replay_pending_qdrant_orphan_cleanup(
                &cfg,
                &mut verify_db,
                &marker_root,
                16,
            ).await?;
            anyhow::ensure!(
                wrong_alias_replay == 0
                    && wrong_alias_marker.exists()
                    && wrong_physical_marker.exists(),
                "cleanup replay must retain markers with a mismatched alias or physical collection"
            );
            Ok(())
        }.await;
        let alias_cleanup = qdrant.delete_alias(&code_alias).await;
        let collection_cleanup = qdrant.delete_collection(&collection).await;
        let rogue_cleanup = qdrant.delete_collection(&rogue_collection).await;
        let marker_cleanup = fs::remove_dir_all(&marker_root);
        test_result?;
        alias_cleanup?;
        collection_cleanup?;
        rogue_cleanup?;
        marker_cleanup?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable loopback PostgreSQL amai_test and a dedicated local Qdrant 1.17.0 endpoint"]
    async fn point_id_reservation_is_alias_independent_for_aliases_of_one_physical_collection()
    -> Result<()> {
        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        let qdrant_url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
        validate_disposable_point_id_test_targets(&dsn, &qdrant_url)?;
        let (mut db, connection) = tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = connection.await {
                eprintln!("Qdrant alias identity test connection ended: {error}");
            }
        });
        db.batch_execute(
            "DROP SCHEMA IF EXISTS ami CASCADE; CREATE SCHEMA ami; CREATE TABLE ami.code_chunks (qdrant_point_id uuid, qdrant_collection_alias text)",
        ).await?;
        let qdrant = qdrant_client::Qdrant::from_url(&qdrant_url).build()?;
        let physical_collection = format!("amai_point_alias_physical_{}", Uuid::new_v4().simple());
        let rogue_collection = format!("amai_point_alias_rogue_{}", Uuid::new_v4().simple());
        let alias_a = format!("amai_point_alias_a_{}", Uuid::new_v4().simple());
        let alias_b = format!("amai_point_alias_b_{}", Uuid::new_v4().simple());
        for collection in [&physical_collection, &rogue_collection] {
            qdrant
                .create_collection(
                    qdrant_client::qdrant::CreateCollectionBuilder::new(collection).vectors_config(
                        qdrant_client::qdrant::VectorParamsBuilder::new(
                            2,
                            qdrant_client::qdrant::Distance::Cosine,
                        ),
                    ),
                )
                .await?;
        }
        let test_result: Result<()> = async {
            qdrant.create_alias(qdrant_client::qdrant::CreateAliasBuilder::new(
                &physical_collection, &alias_a,
            )).await?;
            qdrant.create_alias(qdrant_client::qdrant::CreateAliasBuilder::new(
                &physical_collection, &alias_b,
            )).await?;
            let aliases = qdrant.list_aliases().await?;
            let target_a = aliases.aliases.iter().find(|entry| entry.alias_name == alias_a)
                .map(|entry| entry.collection_name.as_str());
            let target_b = aliases.aliases.iter().find(|entry| entry.alias_name == alias_b)
                .map(|entry| entry.collection_name.as_str());
            anyhow::ensure!(
                target_a == Some(physical_collection.as_str())
                    && target_b == Some(physical_collection.as_str()),
                "test aliases must both resolve to the same physical Qdrant collection"
            );

            let point_id = Uuid::from_u128(0xfeed_a11a5);
            let first_ids = upsert_document_points_with_reservation(
                &mut db, &qdrant, &alias_a, &physical_collection,
                vec![VectorPoint {
                    point_id, vector: vec![1.0, 0.0],
                    payload: json!({"writer": "alias-a"}),
                }],
            ).await?;
            anyhow::ensure!(first_ids == vec![point_id]);
            db.execute(
                "INSERT INTO ami.code_chunks (qdrant_point_id, qdrant_collection_alias) VALUES ($1, $2)",
                &[&point_id, &alias_a],
            ).await?;
            let rejected = upsert_document_points_with_reservation(
                &mut db, &qdrant, &alias_b, &physical_collection,
                vec![VectorPoint {
                    point_id, vector: vec![0.0, 1.0],
                    payload: json!({"writer": "alias-b-must-not-overwrite"}),
                }],
            ).await.expect_err("the same UUID must not acquire a second alias owner");
            let detail = format!("{rejected:#}");
            anyhow::ensure!(
                detail.contains(&point_id.to_string())
                    && detail.contains("already referenced by PostgreSQL"),
                "cross-alias point-ID collision must fail closed with the exact owner ID: {detail}"
            );
            let stored = qdrant.get_points(
                qdrant_client::qdrant::GetPointsBuilder::new(
                    &alias_b,
                    [qdrant_client::qdrant::PointId::from(
                        qdrant_client::qdrant::point_id::PointIdOptions::Uuid(point_id.to_string()),
                    )],
                ).with_payload(true).with_vectors(false),
            ).await?;
            anyhow::ensure!(stored.result.len() == 1, "aliased physical point must remain present");
            anyhow::ensure!(
                stored.result[0]
                    .payload
                    .get("writer")
                    .and_then(|value| value.kind.as_ref())
                    .is_some_and(|kind| matches!(
                        kind,
                        qdrant_client::qdrant::value::Kind::StringValue(value) if value == "alias-a"
                    )),
                "second alias must not overwrite the point in the shared physical collection"
            );

            // Model an alias remap after the writer has resolved and pinned the
            // original physical collection but before it publishes a PostgreSQL
            // owner. The staged Qdrant write may land in the pinned collection;
            // the post-stage alias recheck must reject it before reservation
            // commit, leaving no PostgreSQL pointer for the caller to publish.
            let pinned_before_remap =
                qdrant::resolve_alias_binding(&qdrant, &alias_a, &physical_collection).await?;
            qdrant.delete_alias(&alias_a).await?;
            qdrant
                .create_alias(qdrant_client::qdrant::CreateAliasBuilder::new(
                    &rogue_collection,
                    &alias_a,
                ))
                .await?;
            let remap_point_id = Uuid::from_u128(0xfeed_a11a6);
            let remap_error = upsert_document_points_with_reservation(
                &mut db,
                &qdrant,
                &alias_a,
                &pinned_before_remap,
                vec![VectorPoint {
                    point_id: remap_point_id,
                    vector: vec![0.5, 0.5],
                    payload: json!({"writer": "must-not-publish-after-alias-remap"}),
                }],
            )
            .await
            .expect_err("alias remap during the pinned write must block PostgreSQL ownership publication");
            let remap_detail = format!("{remap_error:#}");
            anyhow::ensure!(
                remap_detail.contains(&alias_a)
                    && remap_detail.contains("changed during staged point insertion"),
                "alias remap race must fail with an explicit fail-closed error: {remap_detail}"
            );
            let pointer_count: i64 = db
                .query_one(
                    "SELECT count(*) FROM ami.code_chunks WHERE qdrant_point_id = $1",
                    &[&remap_point_id],
                )
                .await?
                .get(0);
            anyhow::ensure!(
                pointer_count == 0,
                "alias remap must not publish a PostgreSQL point owner"
            );
            let pinned_orphan = qdrant
                .get_points(
                    qdrant_client::qdrant::GetPointsBuilder::new(
                        &physical_collection,
                        [qdrant_client::qdrant::PointId::from(
                            qdrant_client::qdrant::point_id::PointIdOptions::Uuid(
                                remap_point_id.to_string(),
                            ),
                        )],
                    )
                    .with_payload(true)
                    .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(
                pinned_orphan.result.len() == 1,
                "the pinned physical collection should contain only an orphan for the caller's durable cleanup path"
            );
            qdrant
                .delete_points(
                    qdrant_client::qdrant::DeletePointsBuilder::new(&physical_collection)
                        .points(qdrant_client::qdrant::PointsIdsList {
                            ids: vec![qdrant_client::qdrant::PointId::from(
                                qdrant_client::qdrant::point_id::PointIdOptions::Uuid(
                                    remap_point_id.to_string(),
                                ),
                            )],
                        })
                        .wait(true),
                )
                .await?;
            qdrant.delete_alias(&alias_a).await?;
            qdrant
                .create_alias(qdrant_client::qdrant::CreateAliasBuilder::new(
                    &physical_collection,
                    &alias_a,
                ))
                .await?;
            Ok(())
        }.await;
        let physical_cleanup = qdrant.delete_collection(&physical_collection).await;
        let rogue_cleanup = qdrant.delete_collection(&rogue_collection).await;
        let postgres_cleanup = db.batch_execute("DROP SCHEMA IF EXISTS ami CASCADE").await;
        test_result?;
        physical_cleanup?;
        rogue_cleanup?;
        postgres_cleanup?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable loopback PostgreSQL amai_test and a dedicated local Qdrant 1.17.0 endpoint"]
    async fn point_id_reservation_and_global_owner_insert_work_without_superuser() -> Result<()> {
        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        let qdrant_url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
        validate_disposable_point_id_test_targets(&dsn, &qdrant_url)?;

        let (admin, admin_connection) =
            tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        let admin_task = tokio::spawn(async move { admin_connection.await });
        let role = format!("amai_point_writer_{}", Uuid::new_v4().simple());
        let password = Uuid::new_v4().to_string();
        admin.batch_execute(
            "DROP SCHEMA IF EXISTS ami CASCADE; CREATE SCHEMA ami; CREATE TABLE ami.projects (project_id uuid PRIMARY KEY, updated_at timestamptz); CREATE TABLE ami.namespaces (namespace_id uuid PRIMARY KEY, display_name text, retrieval_mode text, updated_at timestamptz); CREATE TABLE ami.code_documents (document_id uuid PRIMARY KEY, project_id uuid, repo_root text, absolute_path text, relative_path text, language text, source_kind text, git_commit_sha text, file_sha256 text, line_count integer, byte_count bigint, content text, metrics jsonb, structure jsonb, imports jsonb, exports jsonb, diagnostics jsonb, metadata jsonb, indexed_at timestamptz); CREATE TABLE ami.code_symbols (symbol_id uuid PRIMARY KEY); CREATE TABLE ami.code_chunks (qdrant_point_id uuid NOT NULL, qdrant_collection_alias text NOT NULL); CREATE UNIQUE INDEX qdrant_point_id_global_owner ON ami.code_chunks (qdrant_point_id)",
        ).await?;
        postgres::ensure_indexer_writer_role(&admin, "amai_test", &role, &password).await?;
        let role_membership_grant = format!("amai_point_writer_grant_{}", Uuid::new_v4().simple());
        let role_membership_member =
            format!("amai_point_writer_member_{}", Uuid::new_v4().simple());
        admin
            .batch_execute(&format!(
                "CREATE ROLE {role_membership_grant} NOLOGIN; CREATE ROLE {role_membership_member} NOLOGIN; GRANT {role_membership_grant} TO {role}; GRANT {role} TO {role_membership_member};"
            ))
            .await?;
        postgres::ensure_indexer_writer_role(&admin, "amai_test", &role, &password).await?;
        let role_memberships_repaired: bool = admin
            .query_one(
                "SELECT NOT EXISTS (SELECT 1 FROM pg_auth_members membership WHERE membership.member = (SELECT oid FROM pg_roles WHERE rolname = $1) OR membership.roleid = (SELECT oid FROM pg_roles WHERE rolname = $1))",
                &[&role],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            role_memberships_repaired,
            "least-privilege writer provisioning must revoke both incoming and outgoing role memberships"
        );
        admin
            .batch_execute(&format!(
                "DROP ROLE {role_membership_member}; DROP ROLE {role_membership_grant};"
            ))
            .await?;
        let default_acl_owner = format!("amai_point_writer_owner_{}", Uuid::new_v4().simple());
        let default_acl_drift = format!(
            "CREATE ROLE {default_acl_owner} NOLOGIN; ALTER DEFAULT PRIVILEGES IN SCHEMA ami GRANT INSERT ON TABLES TO {role}; ALTER DEFAULT PRIVILEGES IN SCHEMA ami GRANT USAGE ON SEQUENCES TO {role}; ALTER DEFAULT PRIVILEGES FOR ROLE {default_acl_owner} IN SCHEMA ami GRANT UPDATE ON TABLES TO {role};"
        );
        admin.batch_execute(&default_acl_drift).await?;
        postgres::ensure_indexer_writer_role(&admin, "amai_test", &role, &password).await?;
        let default_acl_clean: bool = admin
            .query_one(
                "SELECT NOT EXISTS (SELECT 1 FROM pg_default_acl d CROSS JOIN LATERAL aclexplode(COALESCE(d.defaclacl, '{}'::aclitem[])) acl WHERE (d.defaclnamespace = 0 OR d.defaclnamespace = 'ami'::regnamespace) AND acl.grantee = (SELECT oid FROM pg_roles WHERE rolname = $1))",
                &[&role],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            default_acl_clean,
            "least-privilege writer role must have no default table or sequence privileges from any owner"
        );
        admin
            .batch_execute(
                "ALTER DEFAULT PRIVILEGES IN SCHEMA ami GRANT INSERT ON TABLES TO PUBLIC",
            )
            .await?;
        let public_default_acl_rejected =
            postgres::ensure_indexer_writer_role(&admin, "amai_test", &role, &password)
                .await
                .is_err();
        admin
            .batch_execute(
                "ALTER DEFAULT PRIVILEGES IN SCHEMA ami REVOKE INSERT ON TABLES FROM PUBLIC",
            )
            .await?;
        anyhow::ensure!(
            public_default_acl_rejected,
            "least-privilege writer provisioning must fail closed when PUBLIC receives future-table write privileges"
        );
        postgres::ensure_indexer_writer_role(&admin, "amai_test", &role, &password).await?;
        let drop_default_acl_owner = format!("DROP ROLE {default_acl_owner};");
        admin.batch_execute(&drop_default_acl_owner).await?;

        let (scheme, dsn_remainder) = dsn
            .split_once("://")
            .context("isolated test DSN must use a URL scheme")?;
        let (_, host_and_database) = dsn_remainder
            .split_once('@')
            .context("isolated test DSN must contain host and database")?;
        let writer_dsn = format!("{scheme}://{role}:{password}@{host_and_database}");
        let previous_writer_dsn = std::env::var_os("AMI_INDEXER_POSTGRES_DSN");
        let previous_writer_user = std::env::var_os("AMI_INDEXER_DB_USER");
        let previous_writer_password = std::env::var_os("AMI_INDEXER_DB_PASSWORD");
        let previous_pg_database = std::env::var_os("AMI_PG_DB");
        let previous_require_writer = std::env::var_os("AMI_REQUIRE_INDEXER_POSTGRES_DSN");
        unsafe {
            std::env::set_var("AMI_INDEXER_POSTGRES_DSN", &writer_dsn);
            std::env::set_var("AMI_INDEXER_DB_USER", &role);
            std::env::set_var("AMI_INDEXER_DB_PASSWORD", &password);
            std::env::set_var("AMI_PG_DB", "amai_test");
            std::env::set_var("AMI_REQUIRE_INDEXER_POSTGRES_DSN", "1");
        }
        let writer = postgres::connect_indexer_writer_if_configured()
            .await?
            .context("strict least-privilege mode must connect using AMI_INDEXER_POSTGRES_DSN")?;
        let writer_application_name = writer
            .query_one("SELECT current_setting('application_name')", &[])
            .await?
            .get::<_, String>(0);
        anyhow::ensure!(
            writer_application_name == format!("amai-indexer-writer:{}", std::process::id()),
            "dedicated writer session must expose the maintenance process PID for live provenance"
        );
        drop(writer);
        admin
            .batch_execute(
                "ALTER DEFAULT PRIVILEGES IN SCHEMA ami GRANT INSERT ON TABLES TO PUBLIC",
            )
            .await?;
        let runtime_default_acl_drift_rejected = postgres::connect_indexer_writer_if_configured()
            .await
            .is_err();
        admin
            .batch_execute(
                "ALTER DEFAULT PRIVILEGES IN SCHEMA ami REVOKE INSERT ON TABLES FROM PUBLIC",
            )
            .await?;
        postgres::ensure_indexer_writer_role(&admin, "amai_test", &role, &password).await?;
        anyhow::ensure!(
            runtime_default_acl_drift_rejected,
            "dedicated writer connection must reject unexpected PUBLIC default write privileges"
        );
        let writer = postgres::connect_indexer_writer_if_configured()
            .await?
            .context("dedicated writer must reconnect after ACL drift is repaired")?;
        drop(writer);
        let unexpected_column_update =
            format!("GRANT UPDATE (project_id) ON ami.projects TO {role};");
        admin.batch_execute(&unexpected_column_update).await?;
        let unexpected_column_privilege_rejected = postgres::connect_indexer_writer_if_configured()
            .await
            .is_err();
        let revoke_unexpected_column_update =
            format!("REVOKE UPDATE (project_id) ON ami.projects FROM {role};");
        admin
            .batch_execute(&revoke_unexpected_column_update)
            .await?;
        anyhow::ensure!(
            unexpected_column_privilege_rejected,
            "dedicated writer connection must reject column UPDATE outside the exact allowlist"
        );
        let unexpected_table_update = format!("GRANT UPDATE ON ami.projects TO {role};");
        admin.batch_execute(&unexpected_table_update).await?;
        let unexpected_table_privilege_rejected = postgres::connect_indexer_writer_if_configured()
            .await
            .is_err();
        let revoke_unexpected_table_update = format!("REVOKE UPDATE ON ami.projects FROM {role};");
        admin.batch_execute(&revoke_unexpected_table_update).await?;
        postgres::ensure_indexer_writer_role(&admin, "amai_test", &role, &password).await?;
        anyhow::ensure!(
            unexpected_table_privilege_rejected,
            "dedicated writer connection must reject table-wide UPDATE privileges"
        );
        let mut writer = postgres::connect_indexer_writer_if_configured()
            .await?
            .context("dedicated writer must reconnect after unexpected privileges are revoked")?;

        let qdrant = qdrant_client::Qdrant::from_url(&qdrant_url).build()?;
        let collection = format!("amai_point_non_superuser_{}", Uuid::new_v4().simple());
        qdrant
            .create_collection(
                qdrant_client::qdrant::CreateCollectionBuilder::new(&collection).vectors_config(
                    qdrant_client::qdrant::VectorParamsBuilder::new(
                        2,
                        qdrant_client::qdrant::Distance::Cosine,
                    ),
                ),
            )
            .await?;

        let test_result: Result<()> = async {
            let role_flags = writer.query_one(
                "SELECT r.rolsuper, r.rolcreatedb, r.rolcreaterole, r.rolreplication, r.rolbypassrls FROM pg_roles r WHERE r.rolname = current_user",
                &[],
            ).await?;
            for index in 0..5 {
                anyhow::ensure!(
                    !role_flags.get::<_, bool>(index),
                    "point-ID writer role must have no elevated PostgreSQL capability at column {index}"
                );
            }
            let column_privileges = writer.query_one(
                "SELECT has_column_privilege(current_user, 'ami.projects', 'updated_at', 'UPDATE'), NOT has_column_privilege(current_user, 'ami.projects', 'project_id', 'UPDATE'), has_column_privilege(current_user, 'ami.code_documents', 'project_id', 'UPDATE'), NOT has_column_privilege(current_user, 'ami.code_documents', 'relative_path', 'UPDATE'), NOT has_table_privilege(current_user, 'ami.code_chunks', 'TRUNCATE'), NOT has_schema_privilege(current_user, 'ami', 'CREATE')",
                &[],
            ).await?;
            let observed_column_contract = (0..6)
                .map(|index| column_privileges.get::<_, bool>(index))
                .collect::<Vec<_>>();
            tracing::info!(?observed_column_contract, "dedicated writer column/table/schema privilege contract");
            for index in 0..6 {
                anyhow::ensure!(
                    observed_column_contract[index],
                    "point-ID writer role violates the narrow column/table/schema privilege contract at column {index}: observed={observed_column_contract:?}"
                );
            }

            let point_id = Uuid::from_u128(0xa11c_e001);
            let reserved = upsert_document_points_with_reservation(
                &mut writer,
                &qdrant,
                &collection,
                &collection,
                vec![VectorPoint {
                    point_id,
                    vector: vec![1.0, 0.0],
                    payload: json!({"writer": "least-privilege"}),
                }],
            ).await?;
            anyhow::ensure!(
                reserved == vec![point_id],
                "least-privilege writer must reserve the exact Qdrant point ID"
            );
            writer.execute(
                "INSERT INTO ami.code_chunks (qdrant_point_id, qdrant_collection_alias) VALUES ($1, $2)",
                &[&point_id, &collection],
            ).await?;

            let duplicate = writer.execute(
                "INSERT INTO ami.code_chunks (qdrant_point_id, qdrant_collection_alias) VALUES ($1, $2)",
                &[&point_id, &"different-alias"],
            ).await;
            anyhow::ensure!(
                duplicate.is_err(),
                "global point-ID owner index must reject duplicate mapping from a non-superuser writer"
            );
            let owner_count: i64 = writer.query_one(
                "SELECT count(*) FROM ami.code_chunks WHERE qdrant_point_id = $1",
                &[&point_id],
            ).await?.get(0);
            anyhow::ensure!(owner_count == 1, "exactly one PostgreSQL point owner must remain");

            let stored = qdrant.get_points(
                qdrant_client::qdrant::GetPointsBuilder::new(
                    &collection,
                    [qdrant_client::qdrant::PointId::from(
                        qdrant_client::qdrant::point_id::PointIdOptions::Uuid(point_id.to_string()),
                    )],
                ).with_payload(true).with_vectors(false),
            ).await?;
            anyhow::ensure!(stored.result.len() == 1, "Qdrant InsertOnly write must survive least-privilege pointer publication");
            Ok(())
        }.await;

        unsafe {
            std::env::remove_var("AMI_INDEXER_POSTGRES_DSN");
        }
        let strict_missing_dsn = postgres::connect_indexer_writer_if_configured().await;
        let strict_missing_dsn_rejected = strict_missing_dsn.is_err();
        unsafe {
            if let Some(value) = previous_writer_dsn {
                std::env::set_var("AMI_INDEXER_POSTGRES_DSN", value);
            } else {
                std::env::remove_var("AMI_INDEXER_POSTGRES_DSN");
            }
            if let Some(value) = previous_writer_user {
                std::env::set_var("AMI_INDEXER_DB_USER", value);
            } else {
                std::env::remove_var("AMI_INDEXER_DB_USER");
            }
            if let Some(value) = previous_writer_password {
                std::env::set_var("AMI_INDEXER_DB_PASSWORD", value);
            } else {
                std::env::remove_var("AMI_INDEXER_DB_PASSWORD");
            }
            if let Some(value) = previous_pg_database {
                std::env::set_var("AMI_PG_DB", value);
            } else {
                std::env::remove_var("AMI_PG_DB");
            }
            if let Some(value) = previous_require_writer {
                std::env::set_var("AMI_REQUIRE_INDEXER_POSTGRES_DSN", value);
            } else {
                std::env::remove_var("AMI_REQUIRE_INDEXER_POSTGRES_DSN");
            }
        }
        anyhow::ensure!(
            strict_missing_dsn_rejected,
            "strict least-privilege mode must refuse the implicit admin-role fallback"
        );
        drop(writer);
        admin
            .batch_execute(&format!("DROP OWNED BY {role}; DROP ROLE {role}"))
            .await?;
        admin_task.abort();
        let collection_cleanup = qdrant.delete_collection(&collection).await;
        test_result?;
        collection_cleanup?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable loopback PostgreSQL amai_test and a dedicated unused Qdrant test port"]
    async fn point_id_reservation_rolls_back_and_releases_lock_when_qdrant_is_unavailable()
    -> Result<()> {
        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        let unused_qdrant_url = "http://127.0.0.1:56337";
        validate_disposable_point_id_test_targets(&dsn, unused_qdrant_url)?;
        let qdrant_port = std::net::SocketAddr::from(([127, 0, 0, 1], 56337));
        anyhow::ensure!(
            std::net::TcpStream::connect_timeout(
                &qdrant_port,
                std::time::Duration::from_millis(100)
            )
            .is_err(),
            "fault-injection Qdrant port 56337 must be closed before running the unavailable-server test"
        );

        let (mut first_db, first_connection) =
            tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = first_connection.await {
                eprintln!("Qdrant-unavailable test connection ended: {error}");
            }
        });
        let (second_db, second_connection) =
            tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = second_connection.await {
                eprintln!("Qdrant-unavailable lock-probe connection ended: {error}");
            }
        });
        first_db.batch_execute(
            "DROP SCHEMA IF EXISTS ami CASCADE; CREATE SCHEMA ami; CREATE TABLE ami.code_chunks (qdrant_point_id uuid, qdrant_collection_alias text)",
        ).await?;

        let point_id = Uuid::from_u128(0xfeed_56337);
        let lock_key = postgres::qdrant_point_id_advisory_lock_key(point_id);
        let unavailable_qdrant = qdrant_client::Qdrant::from_url(unused_qdrant_url).build()?;
        let failed_write = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            upsert_document_points_with_reservation(
                &mut first_db,
                &unavailable_qdrant,
                "unavailable-test-collection",
                "unavailable-test-collection",
                vec![VectorPoint {
                    point_id,
                    vector: vec![1.0, 0.0],
                    payload: json!({"fault_injection": "qdrant_unavailable"}),
                }],
            ),
        )
        .await
        .context("Qdrant-unavailable reservation fault injection timed out")?;
        let error = failed_write.expect_err("Qdrant unavailability must fail the staged write");
        let detail = format!("{error:#}");
        anyhow::ensure!(
            detail.contains("failed to inspect Qdrant replication/write-consistency settings")
                || detail.contains("failed to verify Qdrant insert_only support"),
            "unexpected Qdrant-unavailable failure: {detail}"
        );
        let lock_reacquired = second_db
            .query_one("SELECT pg_try_advisory_lock($1)", &[&lock_key])
            .await?;
        anyhow::ensure!(
            lock_reacquired.get::<_, bool>(0),
            "Qdrant failure must roll back the reservation transaction and release its point-ID lock"
        );
        let unlock = second_db
            .query_one("SELECT pg_advisory_unlock($1)", &[&lock_key])
            .await?;
        anyhow::ensure!(
            unlock.get::<_, bool>(0),
            "fault-injection lock probe must release its session lock"
        );
        let owner_count: i64 = first_db
            .query_one(
                "SELECT count(*) FROM ami.code_chunks WHERE qdrant_point_id = $1",
                &[&point_id],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            owner_count == 0,
            "failed Qdrant stage must not create a PostgreSQL point owner"
        );
        first_db.batch_execute("DROP SCHEMA ami CASCADE").await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable loopback PostgreSQL amai_test and an unused local TCP port for a stalled Qdrant RPC"]
    async fn point_id_reservation_cancellation_releases_lock_during_inflight_qdrant_request()
    -> Result<()> {
        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        // Let the kernel allocate an ephemeral loopback port. A hard-coded port
        // range collides with unrelated local services and leaves TIME_WAIT-sensitive
        // flakes; retaining the bound listener makes the selected port race-free.
        let listener = tokio::time::timeout(
            std::time::Duration::from_secs(2),
            tokio::net::TcpListener::bind(("127.0.0.1", 0)),
        )
        .await
        .context("timed out binding an ephemeral stalled-Qdrant test port")??;
        let stalled_qdrant_url = format!("http://{}", listener.local_addr()?);
        validate_disposable_point_id_test_targets(&dsn, &stalled_qdrant_url)?;
        let (accepted_tx, accepted_rx) = tokio::sync::oneshot::channel();
        let stalled_server = tokio::spawn(async move {
            let mut accepted_tx = Some(accepted_tx);
            let mut held_streams = Vec::new();
            while let Ok((stream, _)) = listener.accept().await {
                held_streams.push(stream);
                if let Some(accepted_tx) = accepted_tx.take() {
                    let _ = accepted_tx.send(());
                }
            }
            drop(held_streams);
        });

        let (first_db, first_connection) =
            tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = first_connection.await {
                eprintln!("Qdrant-cancellation writer connection ended: {error}");
            }
        });
        let (second_db, second_connection) =
            tokio_postgres::connect(&dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = second_connection.await {
                eprintln!("Qdrant-cancellation lock-probe connection ended: {error}");
            }
        });
        first_db.batch_execute(
            "DROP SCHEMA IF EXISTS ami CASCADE; CREATE SCHEMA ami; CREATE TABLE ami.code_chunks (qdrant_point_id uuid, qdrant_collection_alias text)",
        ).await?;

        let point_id = Uuid::new_v4();
        let lock_key = postgres::qdrant_point_id_advisory_lock_key(point_id);
        let alias = "stalled-test-collection";
        let alias_lock_key = postgres::qdrant_alias_binding_advisory_lock_key(alias);
        let qdrant = qdrant_client::Qdrant::from_url(&stalled_qdrant_url)
            .skip_compatibility_check()
            .timeout(std::time::Duration::from_secs(60))
            .build()?;
        let shared_db = std::sync::Arc::new(tokio::sync::Mutex::new(first_db));
        let task_db = shared_db.clone();
        let writer = tokio::spawn(async move {
            let mut db = task_db.lock().await;
            upsert_document_points_with_reservation(
                &mut db,
                &qdrant,
                alias,
                alias,
                vec![VectorPoint {
                    point_id,
                    vector: vec![1.0, 0.0],
                    payload: json!({"fault_injection": "cancel_inflight_qdrant"}),
                }],
            )
            .await
        });
        tokio::time::timeout(std::time::Duration::from_secs(5), accepted_rx)
            .await
            .context("reservation never reached the stalled Qdrant TCP endpoint")?
            .context("stalled Qdrant listener exited before accepting the request")?;

        let held = second_db
            .query_one("SELECT pg_try_advisory_lock($1)", &[&lock_key])
            .await?;
        anyhow::ensure!(
            !held.get::<_, bool>(0),
            "point-ID lock must remain held while the Qdrant RPC is in flight"
        );
        let alias_held = second_db
            .query_one("SELECT pg_try_advisory_lock($1)", &[&alias_lock_key])
            .await?;
        anyhow::ensure!(
            !alias_held.get::<_, bool>(0),
            "exclusive alias-reconfiguration lock must remain blocked while an index writer holds the shared alias lock"
        );
        writer.abort();
        let _ = writer.await;

        let mut reacquired = false;
        for _ in 0..100 {
            let probe = second_db
                .query_one("SELECT pg_try_advisory_lock($1)", &[&lock_key])
                .await?;
            if probe.get::<_, bool>(0) {
                reacquired = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        anyhow::ensure!(
            reacquired,
            "cancelling an in-flight Qdrant RPC must roll back the transaction and release its point-ID lock"
        );
        let mut alias_reacquired = false;
        for _ in 0..100 {
            let probe = second_db
                .query_one("SELECT pg_try_advisory_lock($1)", &[&alias_lock_key])
                .await?;
            if probe.get::<_, bool>(0) {
                alias_reacquired = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        anyhow::ensure!(
            alias_reacquired,
            "cancelling an in-flight Qdrant RPC must release the shared alias-binding lock"
        );
        let unlock = second_db
            .query_one(
                "SELECT pg_advisory_unlock($1), pg_advisory_unlock($2)",
                &[&lock_key, &alias_lock_key],
            )
            .await?;
        anyhow::ensure!(
            unlock.get::<_, bool>(0) && unlock.get::<_, bool>(1),
            "cancellation lock probe must release its point-ID and alias session locks"
        );
        stalled_server.abort();
        let _ = stalled_server.await;
        shared_db
            .lock()
            .await
            .batch_execute("DROP SCHEMA ami CASCADE")
            .await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL amai_test and Qdrant 1.17.0 endpoints"]
    async fn durable_cleanup_replay_survives_qdrant_failure_and_serializes_retries()
    -> anyhow::Result<()> {
        let _test_env = configure_disposable_postgres_test_env()?;
        let test_dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")?;
        let test_qdrant_url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
        validate_disposable_point_id_test_targets(&test_dsn, &test_qdrant_url)?;
        let _test_qdrant_url = ScopedEnvVar::set("AMI_QDRANT_URL", &test_qdrant_url);
        let cfg = AppConfig::from_env()?;
        let root = PathBuf::from(std::env::var("AMAI_TEST_TEMP_ROOT")?);
        fs::create_dir_all(&root)?;
        let queue_dir = qdrant_orphan_cleanup_queue_dir(&root);
        fs::create_dir_all(&queue_dir)?;
        let mut db = connect_admin(&cfg).await?;
        let mut second_db = connect_admin(&cfg).await?;
        db.batch_execute(
            "CREATE SCHEMA IF NOT EXISTS ami; DROP TABLE IF EXISTS ami.code_chunks; DROP TABLE IF EXISTS ami.code_documents; DROP TABLE IF EXISTS ami.namespaces; DROP TABLE IF EXISTS ami.projects; CREATE TABLE ami.projects (project_id uuid PRIMARY KEY, code text NOT NULL); CREATE TABLE ami.namespaces (namespace_id uuid PRIMARY KEY, project_id uuid NOT NULL, code text NOT NULL); CREATE TABLE ami.code_documents (document_id uuid PRIMARY KEY, project_id uuid NOT NULL, namespace_id uuid NOT NULL, relative_path text NOT NULL); CREATE TABLE ami.code_chunks (qdrant_point_id uuid, project_id uuid NOT NULL, namespace_id uuid NOT NULL, document_id uuid NOT NULL, qdrant_collection_alias text NOT NULL)",
        )
        .await?;

        let client = qdrant_client::Qdrant::from_url(&cfg.qdrant_url).build()?;
        let collection = format!("amai_cleanup_replay_{}", Uuid::new_v4().simple());
        let code_alias = format!("amai_cleanup_alias_{}", Uuid::new_v4().simple());
        client
            .create_collection(
                qdrant_client::qdrant::CreateCollectionBuilder::new(&collection).vectors_config(
                    qdrant_client::qdrant::VectorParamsBuilder::new(
                        2,
                        qdrant_client::qdrant::Distance::Cosine,
                    ),
                ),
            )
            .await?;
        client
            .create_alias(qdrant_client::qdrant::CreateAliasBuilder::new(
                &collection,
                &code_alias,
            ))
            .await?;
        let mut replay_cfg = cfg.clone();
        replay_cfg.qdrant_collection_code = collection.clone();
        replay_cfg.qdrant_alias_code = code_alias.clone();

        let project_id = Uuid::from_u128(501);
        let namespace_id = Uuid::from_u128(502);
        let first_document_id = Uuid::from_u128(503);
        let second_document_id = Uuid::from_u128(504);
        let live_point_ids = (30..=600)
            .step_by(30)
            .map(Uuid::from_u128)
            .collect::<Vec<_>>();
        let result = async {
            let mut points = Vec::with_capacity(620);
            for value in 1..=600u128 {
                let point_id = Uuid::from_u128(value);
                let payload: qdrant_client::Payload = json!({
                    "project_id": project_id.to_string(),
                    "project_code": "cleanup-test-project",
                    "namespace_id": namespace_id.to_string(),
                    "namespace_code": "cleanup-test-namespace",
                    "document_id": first_document_id.to_string(),
                })
                .try_into()?;
                points.push(qdrant_client::qdrant::PointStruct::new(
                    point_id.to_string(),
                    vec![1.0, 0.0],
                    payload,
                ));
            }
            for value in 1001..=1020u128 {
                let point_id = Uuid::from_u128(value);
                let payload: qdrant_client::Payload = json!({
                    "project_id": project_id.to_string(),
                    "project_code": "cleanup-test-project",
                    "namespace_id": namespace_id.to_string(),
                    "namespace_code": "cleanup-test-namespace",
                    "document_id": second_document_id.to_string(),
                })
                .try_into()?;
                points.push(qdrant_client::qdrant::PointStruct::new(
                    point_id.to_string(),
                    vec![0.0, 1.0],
                    payload,
                ));
            }
            client
                .upsert_points(
                    qdrant_client::qdrant::UpsertPointsBuilder::new(&collection, points)
                        .wait(true),
                )
                .await?;

            db.execute(
                "INSERT INTO ami.projects (project_id, code) VALUES ($1, $2)",
                &[&project_id, &"cleanup-test-project"],
            )
            .await?;
            db.execute(
                "INSERT INTO ami.namespaces (namespace_id, project_id, code) VALUES ($1, $2, $3)",
                &[&namespace_id, &project_id, &"cleanup-test-namespace"],
            )
            .await?;
            db.execute(
                "INSERT INTO ami.code_documents (document_id, project_id, namespace_id, relative_path) VALUES ($1, $2, $3, $4)",
                &[&first_document_id, &project_id, &namespace_id, &"src/large.rs"],
            )
            .await?;
            for point_id in &live_point_ids {
                db.execute(
                    "INSERT INTO ami.code_chunks (qdrant_point_id, project_id, namespace_id, document_id, qdrant_collection_alias) VALUES ($1, $2, $3, $4, $5)",
                    &[point_id, &project_id, &namespace_id, &first_document_id, &code_alias],
                )
                .await?;
            }
            let first_marker = persist_qdrant_orphan_cleanup_marker(
                &root,
                project_id,
                "cleanup-test-project",
                namespace_id,
                "cleanup-test-namespace",
                first_document_id,
                &code_alias,
                &collection,
                "src/large.rs",
            )?;
            let second_marker = persist_qdrant_orphan_cleanup_marker(
                &root,
                project_id,
                "cleanup-test-project",
                namespace_id,
                "cleanup-test-namespace",
                second_document_id,
                &code_alias,
                &collection,
                "src/removed.rs",
            )?;
            // A permanently malformed lexical prefix must not starve valid markers
            // beyond the first bounded batch.
            let mut malformed_prefix = Vec::new();
            for index in 1..=20u128 {
                let path = queue_dir.join(format!("{}__invalid.json", Uuid::from_u128(index)));
                fs::write(&path, b"{not-json")?;
                malformed_prefix.push(path);
            }
            let malformed_marker = queue_dir.join("malformed.json");
            fs::write(&malformed_marker, b"{not-json")?;

            // Simulate an outage after durable intent is recorded: replay must leave both
            // valid markers in place, and a later process must be able to retry them.
            let mut unavailable_cfg = replay_cfg.clone();
            unavailable_cfg.qdrant_url = "http://127.0.0.1:1".to_string();
            let failed_replay = replay_pending_qdrant_orphan_cleanup(
                &unavailable_cfg,
                &mut db,
                &root,
                16,
            )
            .await?;
            anyhow::ensure!(failed_replay == 0);
            anyhow::ensure!(first_marker.exists() && second_marker.exists());

            // A document that moved after the marker was written must not authorize
            // deletion of points belonging to its previous source identity.
            db.execute(
                "UPDATE ami.code_documents SET relative_path = $1 WHERE document_id = $2",
                &[&"src/moved.rs", &first_document_id],
            )
            .await?;
            let stale_identity_replay =
                replay_pending_qdrant_orphan_cleanup(&replay_cfg, &mut db, &root, 16).await?;
            anyhow::ensure!(stale_identity_replay == 1, "fair rotation should reach and clean the missing second document while retaining the moved first document");
            anyhow::ensure!(!second_marker.exists());
            anyhow::ensure!(
                first_marker.exists(),
                "a moved document must retain its stale cleanup marker"
            );
            let stale_identity_points = client
                .scroll(
                    qdrant_client::qdrant::ScrollPointsBuilder::new(&collection)
                        .filter(qdrant_client::qdrant::Filter::all([
                            qdrant_client::qdrant::Condition::matches("project_id", project_id.to_string()),
                            qdrant_client::qdrant::Condition::matches("namespace_id", namespace_id.to_string()),
                            qdrant_client::qdrant::Condition::matches("document_id", first_document_id.to_string()),
                        ]))
                        .limit(1000)
                        .with_payload(false)
                        .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(
                stale_identity_points.result.len() == 600,
                "stale document identity must not prune Qdrant points"
            );
            db.execute(
                "UPDATE ami.code_documents SET relative_path = $1 WHERE document_id = $2",
                &[&"src/large.rs", &first_document_id],
            )
            .await?;

            // Concurrent maintenance replays must serialize cursor advancement. The first
            // call may consume only the malformed prefix; a subsequent pass must wrap/advance
            // and reach the valid marker without deleting any malformed entry.
            let (left, right) = tokio::join!(
                replay_pending_qdrant_orphan_cleanup(&replay_cfg, &mut db, &root, 16),
                replay_pending_qdrant_orphan_cleanup(&replay_cfg, &mut second_db, &root, 16),
            );
            let concurrent_completed = left?.saturating_add(right?);
            let next_completed = replay_pending_qdrant_orphan_cleanup(
                &replay_cfg,
                &mut db,
                &root,
                16,
            )
            .await?;
            let completed = concurrent_completed.saturating_add(next_completed);
            anyhow::ensure!(completed >= 1, "fair rotation failed to reach the valid cleanup marker after the malformed prefix");
            anyhow::ensure!(!first_marker.exists() && !second_marker.exists());
            anyhow::ensure!(malformed_marker.exists(), "malformed marker must fail closed and remain queued");
            anyhow::ensure!(malformed_prefix.iter().all(|path| path.exists()), "malformed prefix markers must be retained");

            let first_response = client
                .scroll(
                    qdrant_client::qdrant::ScrollPointsBuilder::new(&collection)
                        .filter(qdrant_client::qdrant::Filter::all([
                            qdrant_client::qdrant::Condition::matches("project_id", project_id.to_string()),
                            qdrant_client::qdrant::Condition::matches("namespace_id", namespace_id.to_string()),
                            qdrant_client::qdrant::Condition::matches("document_id", first_document_id.to_string()),
                        ]))
                        .limit(1000)
                        .with_payload(false)
                        .with_vectors(false),
                )
                .await?;
            let remaining_first = first_response
                .result
                .into_iter()
                .filter_map(|point| point.id.and_then(|id| id.point_id_options))
                .map(|id| match id {
                    qdrant_client::qdrant::point_id::PointIdOptions::Uuid(value) => {
                        Uuid::parse_str(&value).map_err(Into::into)
                    }
                    qdrant_client::qdrant::point_id::PointIdOptions::Num(value) => {
                        Err(anyhow::anyhow!("unexpected numeric Qdrant ID {value}"))
                    }
                })
                .collect::<anyhow::Result<std::collections::HashSet<_>>>()?;
            anyhow::ensure!(
                remaining_first == live_point_ids.into_iter().collect(),
                "cleanup replay did not preserve exactly the authoritative PostgreSQL point IDs"
            );
            let second_response = client
                .scroll(
                    qdrant_client::qdrant::ScrollPointsBuilder::new(&collection)
                        .filter(qdrant_client::qdrant::Filter::all([
                            qdrant_client::qdrant::Condition::matches("project_id", project_id.to_string()),
                            qdrant_client::qdrant::Condition::matches("namespace_id", namespace_id.to_string()),
                            qdrant_client::qdrant::Condition::matches("document_id", second_document_id.to_string()),
                        ]))
                        .limit(1000)
                        .with_payload(false)
                        .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(second_response.result.is_empty(), "deleted-document orphan points remain in Qdrant");
            Ok::<(), anyhow::Error>(())
        }
        .await;

        let _ = client.delete_collection(&collection).await;
        let _ = db
            .batch_execute(
                "DROP TABLE IF EXISTS ami.code_chunks; DROP TABLE IF EXISTS ami.code_documents; DROP TABLE IF EXISTS ami.namespaces; DROP TABLE IF EXISTS ami.projects",
            )
            .await;
        let _ = fs::remove_dir_all(&root);
        result
    }

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL amai_test and Qdrant 1.17.0 endpoints"]
    async fn durable_replay_resolves_real_commit_ack_loss_and_precommit_backend_termination()
    -> Result<()> {
        let dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")
            .context("AMAI_TEST_POSTGRES_DSN must point to disposable amai_test")?;
        let qdrant_url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
        validate_disposable_point_id_test_targets(&dsn, &qdrant_url)?;
        let root = PathBuf::from(std::env::var("AMAI_TEST_TEMP_ROOT")?);
        fs::create_dir_all(&root)?;
        let cfg = AppConfig {
            stack_name: "amai-commit-ack-proof".into(),
            pg_db: "amai_test".into(),
            app_db_user: "amai_test".into(),
            app_db_password: "proof-only".into(),
            postgres_dsn: dsn.clone(),
            app_postgres_dsn: dsn.clone(),
            qdrant_url: qdrant_url.clone(),
            qdrant_http_url: qdrant_url.replace("56335", "56336"),
            qdrant_collection_code: "amai_commit_ack_placeholder".into(),
            benchmark_qdrant_http_url: None,
            benchmark_qdrant_collection_code: None,
            qdrant_alias_code: "amai_commit_ack_placeholder_alias".into(),
            qdrant_collection_memory: "proof_memory_collection".into(),
            qdrant_alias_memory: "proof_memory_alias".into(),
            qdrant_code_dim: 2,
            qdrant_memory_dim: 2,
            qdrant_distance: "cosine".into(),
            s3_endpoint: "http://127.0.0.1:1".into(),
            s3_region: "local".into(),
            s3_access_key: "proof".into(),
            s3_secret_key: "proof".into(),
            s3_bucket_artifacts: "proof".into(),
            s3_bucket_transcripts: "proof".into(),
            s3_bucket_context: "proof".into(),
            nats_url: "nats://127.0.0.1:1".into(),
            nats_http_url: "http://127.0.0.1:1".into(),
            code_embed_model: "proof".into(),
            memory_embed_model: "proof".into(),
            chunk_max_bytes: 1024,
            fallback_chunk_lines: 20,
            fallback_chunk_overlap_lines: 2,
            edge_cache_path: root.join("edge-cache.sqlite"),
            default_retrieval_mode: "lexical".into(),
            local_fast_cache_ttl_ms: 0,
        };
        let queue_dir = qdrant_orphan_cleanup_queue_dir(&root);
        fs::create_dir_all(&queue_dir)?;

        let mut db = connect_admin(&cfg).await?;
        let mut probe_db = connect_admin(&cfg).await?;
        db.batch_execute(
            "CREATE SCHEMA IF NOT EXISTS ami; DROP TABLE IF EXISTS ami.code_chunks; DROP TABLE IF EXISTS ami.code_documents; DROP TABLE IF EXISTS ami.namespaces; DROP TABLE IF EXISTS ami.projects; CREATE TABLE ami.projects (project_id uuid PRIMARY KEY, code text NOT NULL); CREATE TABLE ami.namespaces (namespace_id uuid PRIMARY KEY, project_id uuid NOT NULL, code text NOT NULL); CREATE TABLE ami.code_documents (document_id uuid PRIMARY KEY, project_id uuid NOT NULL, namespace_id uuid NOT NULL, relative_path text NOT NULL); CREATE TABLE ami.code_chunks (qdrant_point_id uuid, project_id uuid NOT NULL, namespace_id uuid NOT NULL, document_id uuid NOT NULL, qdrant_collection_alias text NOT NULL)",
        )
        .await?;

        let client = qdrant_client::Qdrant::from_url(&cfg.qdrant_url).build()?;
        let collection = format!("amai_commit_ack_replay_{}", Uuid::new_v4().simple());
        let code_alias = format!("amai_commit_ack_alias_{}", Uuid::new_v4().simple());
        client
            .create_collection(
                qdrant_client::qdrant::CreateCollectionBuilder::new(&collection).vectors_config(
                    qdrant_client::qdrant::VectorParamsBuilder::new(
                        2,
                        qdrant_client::qdrant::Distance::Cosine,
                    ),
                ),
            )
            .await?;
        client
            .create_alias(qdrant_client::qdrant::CreateAliasBuilder::new(
                &collection,
                &code_alias,
            ))
            .await?;
        let mut replay_cfg = cfg.clone();
        replay_cfg.qdrant_collection_code = collection.clone();
        replay_cfg.qdrant_alias_code = code_alias.clone();

        let project_id = Uuid::from_u128(6501);
        let namespace_id = Uuid::from_u128(6502);
        db.execute(
            "INSERT INTO ami.projects (project_id, code) VALUES ($1, $2)",
            &[&project_id, &"commit-ack-project"],
        )
        .await?;
        db.execute(
            "INSERT INTO ami.namespaces (namespace_id, project_id, code) VALUES ($1, $2, $3)",
            &[&namespace_id, &project_id, &"commit-ack-namespace"],
        )
        .await?;

        let ack_document_id = Uuid::from_u128(6503);
        let ack_live_point_id = Uuid::from_u128(2001);
        let ack_orphan_point_id = Uuid::from_u128(2002);
        let ack_relative_path = "src/commit-ack-lost.rs";
        let ack_marker = persist_qdrant_orphan_cleanup_marker(
            &root,
            project_id,
            "commit-ack-project",
            namespace_id,
            "commit-ack-namespace",
            ack_document_id,
            &code_alias,
            &collection,
            ack_relative_path,
        )?;
        let ack_points = [ack_live_point_id, ack_orphan_point_id]
            .into_iter()
            .map(|point_id| {
                let payload: qdrant_client::Payload = json!({
                    "project_id": project_id.to_string(),
                    "project_code": "commit-ack-project",
                    "namespace_id": namespace_id.to_string(),
                    "namespace_code": "commit-ack-namespace",
                    "document_id": ack_document_id.to_string(),
                })
                .try_into()?;
                Ok::<_, anyhow::Error>(qdrant_client::qdrant::PointStruct::new(
                    point_id.to_string(),
                    vec![1.0, 0.0],
                    payload,
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        client
            .upsert_points(
                qdrant_client::qdrant::UpsertPointsBuilder::new(&collection, ack_points).wait(true),
            )
            .await?;

        // The proxy forwards the actual COMMIT to PostgreSQL, waits until the server
        // emits CommandComplete("COMMIT"), then drops that acknowledgement before the
        // client can receive it. This is a real committed/ack-lost transaction, not the
        // test-only forced error that returns before transaction.commit().
        let authority = dsn
            .split_once("://")
            .map(|(_, rest)| rest)
            .and_then(|rest| rest.split_once('@').map(|(_, authority)| authority))
            .and_then(|authority| authority.split('/').next())
            .context("AMAI_TEST_POSTGRES_DSN must contain an explicit TCP authority")?;
        let upstream: std::net::SocketAddr = authority.parse()?;
        let (proxy_address, ack_dropped, proxy_task) =
            spawn_postgres_commit_ack_drop_proxy(upstream).await?;
        let proxy_dsn = dsn.replacen(authority, &format!("127.0.0.1:{}", proxy_address.port()), 1);
        let (mut proxy_db, proxy_connection) =
            tokio_postgres::connect(&proxy_dsn, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            if let Err(error) = proxy_connection.await {
                eprintln!("commit-ack-loss proxy PostgreSQL connection ended: {error}");
            }
        });
        let transaction = proxy_db.transaction().await?;
        transaction
            .execute(
                "INSERT INTO ami.code_documents (document_id, project_id, namespace_id, relative_path) VALUES ($1, $2, $3, $4)",
                &[&ack_document_id, &project_id, &namespace_id, &ack_relative_path],
            )
            .await?;
        transaction
            .execute(
                "INSERT INTO ami.code_chunks (qdrant_point_id, project_id, namespace_id, document_id, qdrant_collection_alias) VALUES ($1, $2, $3, $4, $5)",
                &[&ack_live_point_id, &project_id, &namespace_id, &ack_document_id, &code_alias],
            )
            .await?;
        let commit_error = transaction
            .commit()
            .await
            .expect_err("proxy must drop the server's COMMIT acknowledgement");
        let classified =
            postgres::index_maintenance_test_support::classify_commit_error_for_tests(commit_error);
        anyhow::ensure!(
            classified.phase == ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown,
            "lost COMMIT acknowledgement must classify as unknown: {:?}",
            classified.phase
        );
        tokio::time::timeout(std::time::Duration::from_secs(5), ack_dropped)
            .await
            .context("proxy did not observe PostgreSQL CommandComplete(COMMIT)")??;
        tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task)
            .await
            .context("commit-ack-loss proxy did not finish")???;
        anyhow::ensure!(
            postgres::list_document_qdrant_point_ids(
                &proxy_db,
                project_id,
                namespace_id,
                ack_document_id,
                &code_alias,
            )
            .await
            .is_err(),
            "the client connection should be unusable after its COMMIT acknowledgement was dropped"
        );
        let committed_ids = postgres::list_document_qdrant_point_ids(
            &db,
            project_id,
            namespace_id,
            ack_document_id,
            &code_alias,
        )
        .await?;
        anyhow::ensure!(
            committed_ids == vec![ack_live_point_id],
            "PostgreSQL must have committed the live point despite the lost client acknowledgement"
        );
        anyhow::ensure!(
            ack_marker.exists(),
            "durable cleanup intent must survive the lost acknowledgement"
        );
        let ack_replay_stats =
            replay_pending_qdrant_orphan_cleanup_with_stats(&replay_cfg, &mut db, &root, 16)
                .await?;
        anyhow::ensure!(
            ack_replay_stats.total_markers == 1
                && ack_replay_stats.completed_markers == 1
                && ack_replay_stats.pending_markers == 0
                && !ack_marker.exists(),
            "lost-COMMIT-ack replay stats or marker lifecycle are inconsistent: {ack_replay_stats:?}"
        );

        let ack_response = client
            .scroll(
                qdrant_client::qdrant::ScrollPointsBuilder::new(&collection)
                    .filter(qdrant_client::qdrant::Filter::all([
                        qdrant_client::qdrant::Condition::matches(
                            "project_id",
                            project_id.to_string(),
                        ),
                        qdrant_client::qdrant::Condition::matches(
                            "namespace_id",
                            namespace_id.to_string(),
                        ),
                        qdrant_client::qdrant::Condition::matches(
                            "document_id",
                            ack_document_id.to_string(),
                        ),
                    ]))
                    .limit(100)
                    .with_payload(false)
                    .with_vectors(false),
            )
            .await?;
        let ack_remaining = ack_response
            .result
            .into_iter()
            .filter_map(|point| point.id.and_then(|id| id.point_id_options))
            .map(|id| match id {
                qdrant_client::qdrant::point_id::PointIdOptions::Uuid(value) => {
                    Uuid::parse_str(&value).map_err(Into::into)
                }
                qdrant_client::qdrant::point_id::PointIdOptions::Num(value) => {
                    Err(anyhow!("unexpected numeric Qdrant ID {value}"))
                }
            })
            .collect::<anyhow::Result<std::collections::HashSet<_>>>()?;
        anyhow::ensure!(
            ack_remaining == [ack_live_point_id].into_iter().collect(),
            "replay after commit acknowledgement loss must preserve exactly the committed PostgreSQL generation"
        );

        // The opposite outcome: terminate a PostgreSQL backend after its transactional
        // writes but before the client submits COMMIT. The transaction cannot be applied;
        // replay must therefore remove all staged Qdrant points.
        let aborted_document_id = Uuid::from_u128(6504);
        let aborted_live_candidate = Uuid::from_u128(2011);
        let aborted_orphan_candidate = Uuid::from_u128(2012);
        let aborted_relative_path = "src/commit-not-applied.rs";
        let aborted_marker = persist_qdrant_orphan_cleanup_marker(
            &root,
            project_id,
            "commit-ack-project",
            namespace_id,
            "commit-ack-namespace",
            aborted_document_id,
            &code_alias,
            &collection,
            aborted_relative_path,
        )?;
        let aborted_points = [aborted_live_candidate, aborted_orphan_candidate]
            .into_iter()
            .map(|point_id| {
                let payload: qdrant_client::Payload = json!({
                    "project_id": project_id.to_string(),
                    "project_code": "commit-ack-project",
                    "namespace_id": namespace_id.to_string(),
                    "namespace_code": "commit-ack-namespace",
                    "document_id": aborted_document_id.to_string(),
                })
                .try_into()?;
                Ok::<_, anyhow::Error>(qdrant_client::qdrant::PointStruct::new(
                    point_id.to_string(),
                    vec![0.0, 1.0],
                    payload,
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        client
            .upsert_points(
                qdrant_client::qdrant::UpsertPointsBuilder::new(&collection, aborted_points)
                    .wait(true),
            )
            .await?;
        let mut terminated_db = connect_admin(&cfg).await?;
        let transaction = terminated_db.transaction().await?;
        let backend_pid: i32 = transaction
            .query_one("SELECT pg_backend_pid()", &[])
            .await?
            .get(0);
        transaction
            .execute(
                "INSERT INTO ami.code_documents (document_id, project_id, namespace_id, relative_path) VALUES ($1, $2, $3, $4)",
                &[&aborted_document_id, &project_id, &namespace_id, &aborted_relative_path],
            )
            .await?;
        transaction
            .execute(
                "INSERT INTO ami.code_chunks (qdrant_point_id, project_id, namespace_id, document_id, qdrant_collection_alias) VALUES ($1, $2, $3, $4, $5)",
                &[&aborted_live_candidate, &project_id, &namespace_id, &aborted_document_id, &code_alias],
            )
            .await?;
        let termination_requested: bool = probe_db
            .query_one("SELECT pg_terminate_backend($1)", &[&backend_pid])
            .await?
            .get(0);
        anyhow::ensure!(
            termination_requested,
            "could not terminate pre-COMMIT test backend"
        );
        let mut backend_still_alive = true;
        for _ in 0..100 {
            backend_still_alive = probe_db
                .query_one(
                    "SELECT EXISTS(SELECT 1 FROM pg_stat_activity WHERE pid = $1)",
                    &[&backend_pid],
                )
                .await?
                .get(0);
            if !backend_still_alive {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        anyhow::ensure!(
            !backend_still_alive,
            "pre-COMMIT backend did not terminate in time"
        );
        let precommit_error = transaction
            .commit()
            .await
            .expect_err("terminated backend cannot commit the transaction");
        let precommit_classified =
            postgres::index_maintenance_test_support::classify_commit_error_for_tests(
                precommit_error,
            );
        anyhow::ensure!(
            precommit_classified.phase == ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown,
            "backend termination before COMMIT must be conservatively classified as unknown"
        );
        let document_exists: bool = db
            .query_one(
                "SELECT EXISTS(SELECT 1 FROM ami.code_documents WHERE document_id = $1)",
                &[&aborted_document_id],
            )
            .await?
            .get(0);
        anyhow::ensure!(
            !document_exists,
            "terminated pre-COMMIT transaction must not be visible"
        );
        let aborted_replay_stats =
            replay_pending_qdrant_orphan_cleanup_with_stats(&replay_cfg, &mut db, &root, 16)
                .await?;
        anyhow::ensure!(
            aborted_replay_stats.total_markers == 1
                && aborted_replay_stats.completed_markers == 1
                && aborted_replay_stats.pending_markers == 0
                && !aborted_marker.exists(),
            "pre-COMMIT termination replay stats or marker lifecycle are inconsistent: {aborted_replay_stats:?}"
        );
        let aborted_response = client
            .scroll(
                qdrant_client::qdrant::ScrollPointsBuilder::new(&collection)
                    .filter(qdrant_client::qdrant::Filter::all([
                        qdrant_client::qdrant::Condition::matches(
                            "project_id",
                            project_id.to_string(),
                        ),
                        qdrant_client::qdrant::Condition::matches(
                            "namespace_id",
                            namespace_id.to_string(),
                        ),
                        qdrant_client::qdrant::Condition::matches(
                            "document_id",
                            aborted_document_id.to_string(),
                        ),
                    ]))
                    .limit(100)
                    .with_payload(false)
                    .with_vectors(false),
            )
            .await?;
        anyhow::ensure!(
            aborted_response.result.is_empty(),
            "replay after pre-COMMIT backend termination must remove every uncommitted Qdrant point"
        );

        let _ = client.delete_collection(&collection).await;
        let _ = db
            .batch_execute(
                "DROP TABLE IF EXISTS ami.code_chunks; DROP TABLE IF EXISTS ami.code_documents; DROP TABLE IF EXISTS ami.namespaces; DROP TABLE IF EXISTS ami.projects",
            )
            .await;
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn document_index_advisory_lock_key_is_stable_for_same_scope() {
        let namespace_id = Uuid::nil();
        let key1 = document_index_advisory_lock_key(namespace_id, "src/lib.rs");
        let key2 = document_index_advisory_lock_key(namespace_id, "src/lib.rs");
        assert_eq!(key1, key2);
    }

    #[test]
    fn document_index_advisory_lock_key_changes_with_scope() {
        let namespace_id = Uuid::nil();
        let key_a = document_index_advisory_lock_key(namespace_id, "src/lib.rs");
        let key_b = document_index_advisory_lock_key(namespace_id, "src/main.rs");
        let key_c = document_index_advisory_lock_key(Uuid::from_u128(1), "src/lib.rs");
        assert_ne!(key_a, key_b);
        assert_ne!(key_a, key_c);
    }
}

#[cfg(test)]
mod bounded_indexing_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn special_token_test_tokenizer(max_length: usize) -> Result<tokenizers::Tokenizer> {
        let model: tokenizers::models::wordlevel::WordLevel = serde_json::from_str(
            r#"{"type":"WordLevel","vocab":{"[UNK]":0},"unk_token":"[UNK]"}"#,
        )?;
        let processor = tokenizers::processors::template::TemplateProcessing::builder()
            .try_single("[CLS] $A [SEP]")
            .map_err(|error| anyhow!("test tokenizer template: {error}"))?
            .special_tokens(vec![("[CLS]", 1), ("[SEP]", 2)])
            .build()
            .map_err(|error| anyhow!("test tokenizer special tokens: {error}"))?;
        let mut tokenizer = tokenizers::Tokenizer::new(model);
        tokenizer.with_pre_tokenizer(Some(tokenizers::pre_tokenizers::whitespace::Whitespace));
        tokenizer.with_post_processor(Some(processor));
        tokenizer
            .with_truncation(Some(tokenizers::TruncationParams {
                max_length,
                ..Default::default()
            }))
            .map_err(|error| anyhow!("test tokenizer truncation: {error}"))?;
        Ok(tokenizer)
    }

    #[test]
    fn tree_sitter_is_bypassed_for_oversized_files() {
        assert!(should_use_tree_sitter(true, MAX_TREE_SITTER_ANALYSIS_BYTES));
        assert!(!should_use_tree_sitter(
            true,
            MAX_TREE_SITTER_ANALYSIS_BYTES + 1
        ));
        assert!(!should_use_tree_sitter(false, 1));
    }

    #[test]
    fn embedding_batch_budget_uses_measured_working_set_and_padded_token_shape() {
        let make_chunk = |index: usize, size: usize, tokens: usize| ChunkBlueprint {
            chunk_index: index as i32,
            total_chunks: 4,
            start_line: 1,
            end_line: 1,
            start_byte: (index * size) as i32,
            end_byte: ((index + 1) * size) as i32,
            token_count: tokens,
            metadata: json!({}),
        };
        let chunks = vec![
            make_chunk(0, 100, 2),
            make_chunk(1, 100, 4),
            make_chunk(2, 100, 3),
            make_chunk(3, 100, 5),
        ];

        // Without a measured runtime working-set coefficient, stay at one chunk.
        assert_eq!(
            bounded_embedding_batch_end(&chunks, 0, Some(200 * 1024 * 1024), None).unwrap(),
            (1, 100, 4, CODE_EMBEDDER_FIRST_BATCH_RESERVATION_BYTES)
        );
        assert!(
            bounded_embedding_batch_end(
                &chunks,
                0,
                Some(CODE_EMBEDDER_FIRST_BATCH_RESERVATION_BYTES - 1),
                None
            )
            .is_err(),
            "an uncalibrated first inference must not enter the ledger with a zero-byte reservation"
        );

        // FastEmbed pads a batch to its longest sequence: B * max_tokens^2
        // is the conservative adaptive work unit, not the sum of token lengths.
        assert_eq!(
            bounded_embedding_batch_end(
                &chunks,
                0,
                Some(CODE_EMBEDDER_BATCH_WORKSPACE_BASE_BYTES + 80),
                Some(1.0)
            )
            .unwrap(),
            (3, 300, 48, CODE_EMBEDDER_BATCH_WORKSPACE_BASE_BYTES + 48)
        );
        assert!(
            bounded_embedding_batch_end(
                &chunks,
                0,
                Some(CODE_EMBEDDER_BATCH_WORKSPACE_BASE_BYTES + 3),
                Some(1.0)
            )
            .is_err(),
            "a measured minimum chunk larger than the available memory budget must be deferred"
        );
        assert!(
            bounded_embedding_batch_end(&chunks, 0, Some(0), None).is_err(),
            "zero remaining headroom must not admit even the one-chunk calibration fallback"
        );

        let long_chunk = make_chunk(0, 100, 495);
        let (_, _, long_work_units, long_estimate) = bounded_embedding_batch_end(
            &[long_chunk],
            0,
            Some(CODE_EMBEDDER_BATCH_WORKSPACE_BASE_BYTES + 64 * 1024 * 1024),
            Some(CODE_EMBEDDER_STEADY_BYTES_PER_WORK_UNIT_FLOOR),
        )
        .unwrap();
        assert_eq!(long_work_units, 495 * 495);
        assert!(
            long_estimate >= 47_046_656,
            "a later transition from a short first chunk to a long chunk must reserve the observed shape-growth workspace"
        );
    }

    #[test]
    fn model_load_permit_survives_worker_and_slot_drop_until_a_later_fresh_sample() {
        let memory_budget = Arc::new(DynamicMemoryBudget::default());
        memory_budget.update(true, Some(100), u64::MAX);
        let permit = memory_budget
            .try_acquire_bytes(80)
            .expect("model load reservation should be valid")
            .expect("model load reservation should fit");
        let pending = Arc::new(PendingModelWorkPermitQueue::default());
        let worker_guard = ModelWorkPermitGuard::with_queue(permit, Arc::clone(&pending));
        let slot = CodeEmbedderSlot::default();
        drop(slot); // The native worker/guard is independent of the owning maintenance slot.
        drop(worker_guard); // Simulate the blocking worker completing after owner cancellation.
        let completed_at = pending
            .first_completion_epoch_ms()
            .expect("worker completion enqueues its permit");
        assert_eq!(pending.pending_count(), 1);
        assert_eq!(memory_budget.available_bytes(), Some(20));
        pending.reconcile(completed_at, completed_at);
        assert_eq!(pending.pending_count(), 1);
        assert_eq!(memory_budget.available_bytes(), Some(20));
        pending.reconcile(
            completed_at.saturating_add(1),
            completed_at.saturating_add(1_000),
        );
        assert_eq!(memory_budget.available_bytes(), Some(100));
        assert_eq!(pending.pending_count(), 0);
    }

    #[test]
    fn stale_governor_publication_does_not_release_model_load_reservation() {
        let memory_budget = Arc::new(DynamicMemoryBudget::default());
        memory_budget.update(true, Some(100), u64::MAX);
        let permit = memory_budget
            .try_acquire_bytes(80)
            .expect("model load reservation should be valid")
            .expect("model load reservation should fit");
        let pending = Arc::new(PendingModelWorkPermitQueue::default());
        drop(ModelWorkPermitGuard::with_queue(
            permit,
            Arc::clone(&pending),
        ));
        pending.reconcile(0, 0);
        assert_eq!(memory_budget.available_bytes(), Some(20));
        assert_eq!(pending.pending_count(), 1);
    }

    #[test]
    fn observe_only_sample_must_also_be_newer_before_releasing_model_load_reservation() {
        let memory_budget = Arc::new(DynamicMemoryBudget::default());
        memory_budget.update(false, None, u64::MAX);
        let permit = memory_budget
            .try_acquire_bytes(80)
            .expect("observe-only model reservation should be valid")
            .expect("observe-only reservation is unbounded");
        let pending = Arc::new(PendingModelWorkPermitQueue::default());
        drop(ModelWorkPermitGuard::with_queue(
            permit,
            Arc::clone(&pending),
        ));
        let completed_at = pending.first_completion_epoch_ms().unwrap();
        pending.reconcile(
            completed_at.saturating_add(1),
            completed_at.saturating_add(1_000),
        );
        assert_eq!(pending.pending_count(), 0);
        assert_eq!(
            memory_budget
                .state
                .lock()
                .expect("memory budget lock")
                .used_bytes,
            0
        );
    }

    #[test]
    fn stale_infrastructure_gate_does_not_hide_a_fresh_resource_sample() {
        let memory_budget = Arc::new(DynamicMemoryBudget::default());
        memory_budget.update(true, Some(100), u64::MAX);
        let permit = memory_budget
            .try_acquire_bytes(80)
            .expect("model load reservation should be valid")
            .expect("model load reservation should fit");
        let pending = Arc::new(PendingModelWorkPermitQueue::default());
        drop(ModelWorkPermitGuard::with_queue(
            permit,
            Arc::clone(&pending),
        ));
        let completed_at = pending.first_completion_epoch_ms().unwrap();
        // The reconciler receives resource-only sample validity, never the combined
        // PostgreSQL/Qdrant infrastructure admission deadline.
        pending.reconcile(
            completed_at.saturating_add(1),
            completed_at.saturating_add(1_000),
        );
        assert_eq!(pending.pending_count(), 0);
        assert_eq!(memory_budget.available_bytes(), Some(100));
    }

    #[test]
    fn unprofiled_model_load_blocks_new_admission_across_enforcement_transition() {
        let memory_budget = Arc::new(DynamicMemoryBudget::default());
        let mut file_permit = memory_budget
            .try_acquire_bytes(10)
            .expect("observe-only file reservation should be valid")
            .expect("observe-only file reservation is unbounded");
        let permit = memory_budget
            .try_acquire_unknown_model_work()
            .expect("observe-only mode may load an unprofiled model");
        let pending = Arc::new(PendingModelWorkPermitQueue::default());
        let worker_guard = ModelWorkPermitGuard::with_queue(permit, Arc::clone(&pending));
        memory_budget.update(true, Some(100), u64::MAX);
        assert_eq!(memory_budget.available_bytes(), Some(0));
        assert!(
            memory_budget
                .try_acquire_bytes(1)
                .expect("admission remains well-formed")
                .is_none()
        );
        file_permit
            .resize_to(5)
            .expect("shrinking an existing reservation remains safe under an unknown blocker");
        assert!(file_permit.resize_to(20).is_err());
        drop(worker_guard);
        let completed_at = pending.first_completion_epoch_ms().unwrap();
        pending.reconcile(
            completed_at.saturating_add(1),
            completed_at.saturating_add(1_000),
        );
        assert_eq!(memory_budget.available_bytes(), Some(95));
        file_permit
            .resize_to(20)
            .expect("file reservation may grow after the fresh-sample blocker is released");
        assert_eq!(memory_budget.available_bytes(), Some(80));
        drop(file_permit);
        assert_eq!(memory_budget.available_bytes(), Some(100));
        assert!(
            memory_budget.try_acquire_unknown_model_work().is_err(),
            "an unprofiled model must not initialize after enforcement starts"
        );
    }

    #[test]
    fn only_the_measured_jina_model_has_a_qualified_thread_profile() {
        for threads in 1..=8 {
            assert!(code_embedder_memory_profile_qualified(
                "jina_base_code",
                threads
            ));
        }
        assert!(!code_embedder_memory_profile_qualified("jina_base_code", 0));
        assert!(!code_embedder_memory_profile_qualified(
            "multilingual_e5_small",
            2
        ));
        assert!(!code_embedder_memory_profile_qualified(
            "multilingual_e5_base",
            2
        ));
    }

    #[test]
    fn stale_memory_snapshot_allows_permit_release_but_rejects_growth() {
        let memory_budget = Arc::new(DynamicMemoryBudget::default());
        let mut permit = memory_budget
            .try_acquire_bytes(80)
            .expect("observe-only reservation should be valid")
            .expect("observe-only reservation is unbounded");
        memory_budget.update(true, Some(100), current_epoch_ms().saturating_sub(1));

        permit
            .resize_to(40)
            .expect("releasing an existing reservation is safe even with stale telemetry");
        assert!(permit.resize_to(60).is_err());
        assert_eq!(memory_budget.available_bytes(), Some(0));
    }

    #[test]
    fn cold_first_inference_is_not_mislearned_as_a_steady_state_batch_coefficient() {
        let mut slot = CodeEmbedderSlot::default();
        slot.observe_embedding_memory(Some(96 * 1024 * 1024), 1);
        assert_eq!(
            slot.observed_embedding_bytes_per_work_unit,
            Some(CODE_EMBEDDER_STEADY_BYTES_PER_WORK_UNIT_FLOOR)
        );

        slot.observe_embedding_memory(Some(100 * 1024), 1_000);
        assert_eq!(
            slot.observed_embedding_bytes_per_work_unit,
            Some(100.0 * 1024.0 / 1_000.0)
        );
        slot.observe_embedding_memory(Some(200 * 1024), 1_000);
        assert_eq!(
            slot.observed_embedding_bytes_per_work_unit,
            Some(200.0 * 1024.0 / 1_000.0)
        );
    }

    #[test]
    #[ignore = "manual fresh-process FastEmbed 5.13.0 Jina model/session/batch memory profile; requires the exact local cache and HF_HUB_OFFLINE=1"]
    fn profile_code_embedder_jina_model_and_batch_memory() -> Result<()> {
        const MODEL_SNAPSHOT: &str = ".fastembed_cache/models--jinaai--jina-embeddings-v2-base-code/snapshots/516f4baf13dec4ddddda8631e019b5737c8bc250";
        const MODEL_FILE_BYTES: u64 = 641_517_466;

        let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let cache_root = repo_root.join(".fastembed_cache");
        let snapshot = repo_root.join(MODEL_SNAPSHOT);
        let model_path = snapshot.join("onnx/model.onnx");
        let tokenizer_path = snapshot.join("tokenizer.json");
        anyhow::ensure!(
            std::env::var("HF_HUB_OFFLINE").as_deref() == Ok("1"),
            "this profile must run with HF_HUB_OFFLINE=1; it must never fetch model artifacts"
        );
        let profile_threads = std::env::var("AMAI_CODE_EMBED_PROFILE_THREADS")
            .ok()
            .map(|value| value.parse::<usize>())
            .transpose()
            .context("AMAI_CODE_EMBED_PROFILE_THREADS must be a positive integer")?
            .unwrap_or(2);
        anyhow::ensure!(
            (1..=8).contains(&profile_threads),
            "profile thread count must be within the supported 1..=8 range"
        );
        anyhow::ensure!(
            std::env::var("FASTEMBED_CACHE_DIR").ok().as_deref()
                == Some(cache_root.to_string_lossy().as_ref()),
            "FASTEMBED_CACHE_DIR must point to the already materialized repository-local cache"
        );
        anyhow::ensure!(
            fs::metadata(&model_path)?.len() == MODEL_FILE_BYTES,
            "the pinned local Jina ONNX artifact changed; re-identify and re-calibrate it before using this profile"
        );
        anyhow::ensure!(fs::metadata(&tokenizer_path)?.is_file());

        let baseline = process_memory_readings()
            .context("/proc/self/status RSS/VmHWM unavailable before model initialization")?;
        let init_started = std::time::Instant::now();
        let mut embedder = super::build_code_embedder("jina_base_code", profile_threads)?;
        let initialized = process_memory_readings()
            .context("/proc/self/status RSS/VmHWM unavailable after model initialization")?;
        println!(
            "CODE_EMBEDDER_PROFILE phase=model_initialized model=jina_base_code fastembed=5.13.0 threads={} onnx_file_bytes={} init_elapsed_ms={} rss_before={} rss_after={} hwm_before={} hwm_after={} observed_peak_delta={:?}",
            profile_threads,
            MODEL_FILE_BYTES,
            init_started.elapsed().as_millis(),
            baseline.0,
            initialized.0,
            baseline.1,
            initialized.1,
            process_memory_delta(Some(baseline), Some(initialized)),
        );

        let build_text =
            |tokenizer: &tokenizers::Tokenizer, target_tokens: usize| -> Result<(String, usize)> {
                let unit = "fn update_record_value_123456() { let value = 42; }\n";
                let mut text = String::new();
                let mut token_count = tokenizer
                    .encode(text.as_str(), true)
                    .map_err(|error| anyhow!("profile tokenizer failed: {error}"))?
                    .get_ids()
                    .len();
                while token_count < target_tokens {
                    text.push_str(unit);
                    token_count = tokenizer
                        .encode(text.as_str(), true)
                        .map_err(|error| anyhow!("profile tokenizer failed: {error}"))?
                        .get_ids()
                        .len();
                    anyhow::ensure!(
                        text.len() <= 256 * 1024,
                        "could not produce a bounded source chunk near {target_tokens} model tokens"
                    );
                }
                Ok((text, token_count))
            };

        for target_tokens in [64usize, 128, 256, 480] {
            let (text, actual_tokens) = build_text(&embedder.tokenizer, target_tokens)?;
            let before = process_memory_readings()
                .context("RSS/VmHWM unavailable before warm-up inference")?;
            let started = std::time::Instant::now();
            let vectors = embedder.embed(&[text], Some(1))?;
            let after = process_memory_readings()
                .context("RSS/VmHWM unavailable after warm-up inference")?;
            anyhow::ensure!(vectors.len() == 1 && vectors[0].len() == 768);
            println!(
                "CODE_EMBEDDER_PROFILE phase=single_batch model=jina_base_code target_tokens={} actual_tokens={} batch_size=1 elapsed_ms={} rss_before={} rss_after={} hwm_before={} hwm_after={} observed_peak_delta={:?} vector_dim={}",
                target_tokens,
                actual_tokens,
                started.elapsed().as_millis(),
                before.0,
                after.0,
                before.1,
                after.1,
                process_memory_delta(Some(before), Some(after)),
                vectors[0].len(),
            );
        }

        let batches = [
            ("two_long", vec![480usize, 480]),
            ("four_long", vec![480usize, 480, 480, 480]),
            ("mixed_padding", vec![64usize, 128, 256, 480]),
        ];
        for (label, token_targets) in batches {
            let mut texts = Vec::with_capacity(token_targets.len());
            let mut actual_tokens = Vec::with_capacity(token_targets.len());
            for target in token_targets {
                let (text, count) = build_text(&embedder.tokenizer, target)?;
                texts.push(text);
                actual_tokens.push(count);
            }
            let before = process_memory_readings()
                .context("RSS/VmHWM unavailable before batch inference")?;
            let started = std::time::Instant::now();
            let vectors = embedder.embed(&texts, Some(texts.len()))?;
            let after =
                process_memory_readings().context("RSS/VmHWM unavailable after batch inference")?;
            anyhow::ensure!(vectors.len() == texts.len());
            anyhow::ensure!(vectors.iter().all(|vector| vector.len() == 768));
            println!(
                "CODE_EMBEDDER_PROFILE phase=batch model=jina_base_code label={} batch_size={} actual_token_lengths={:?} padded_work_units={} elapsed_ms={} rss_before={} rss_after={} hwm_before={} hwm_after={} observed_peak_delta={:?} vector_dim=768",
                label,
                texts.len(),
                actual_tokens,
                (texts.len() as u128)
                    .saturating_mul(actual_tokens.iter().copied().max().unwrap_or_default() as u128)
                    .saturating_mul(actual_tokens.iter().copied().max().unwrap_or_default() as u128),
                started.elapsed().as_millis(),
                before.0,
                after.0,
                before.1,
                after.1,
                process_memory_delta(Some(before), Some(after)),
            );
        }

        let (long_text, long_tokens) = build_text(&embedder.tokenizer, 480)?;
        let repeated_batch = vec![long_text; 4];
        for iteration in 1..=3 {
            let before = process_memory_readings()
                .context("RSS/VmHWM unavailable before repeated steady-state inference")?;
            let started = std::time::Instant::now();
            let vectors = embedder.embed(&repeated_batch, Some(repeated_batch.len()))?;
            let after = process_memory_readings()
                .context("RSS/VmHWM unavailable after repeated steady-state inference")?;
            anyhow::ensure!(vectors.len() == 4 && vectors.iter().all(|vector| vector.len() == 768));
            println!(
                "CODE_EMBEDDER_PROFILE phase=repeated_batch model=jina_base_code iteration={} batch_size=4 actual_token_lengths=[{}, {}, {}, {}] padded_work_units={} elapsed_ms={} rss_before={} rss_after={} hwm_before={} hwm_after={} observed_peak_delta={:?}",
                iteration,
                long_tokens,
                long_tokens,
                long_tokens,
                long_tokens,
                4u128
                    .saturating_mul(long_tokens as u128)
                    .saturating_mul(long_tokens as u128),
                started.elapsed().as_millis(),
                before.0,
                after.0,
                before.1,
                after.1,
                process_memory_delta(Some(before), Some(after)),
            );
        }

        let before_drop = process_memory_readings()
            .context("RSS/VmHWM unavailable before dropping ONNX session")?;
        drop(embedder);
        let after_drop = process_memory_readings()
            .context("RSS/VmHWM unavailable after dropping ONNX session")?;
        println!(
            "CODE_EMBEDDER_PROFILE phase=model_dropped model=jina_base_code rss_before={} rss_after={} hwm_before={} hwm_after={} observed_peak_delta={:?}",
            before_drop.0,
            after_drop.0,
            before_drop.1,
            after_drop.1,
            process_memory_delta(Some(before_drop), Some(after_drop)),
        );

        // Session replacement is part of the adaptive thread-budget path. Measure whether
        // the runtime/allocator retains memory after dropping a session and how much a
        // subsequent serial rebuild adds; never construct two sessions concurrently.
        let before_rebuild = process_memory_readings()
            .context("RSS/VmHWM unavailable before serial session rebuild")?;
        let rebuild_started = std::time::Instant::now();
        let rebuilt = super::build_code_embedder("jina_base_code", profile_threads)?;
        let after_rebuild = process_memory_readings()
            .context("RSS/VmHWM unavailable after serial session rebuild")?;
        println!(
            "CODE_EMBEDDER_PROFILE phase=model_rebuilt_serially model=jina_base_code threads={} elapsed_ms={} rss_before={} rss_after={} hwm_before={} hwm_after={} observed_peak_delta={:?}",
            profile_threads,
            rebuild_started.elapsed().as_millis(),
            before_rebuild.0,
            after_rebuild.0,
            before_rebuild.1,
            after_rebuild.1,
            process_memory_delta(Some(before_rebuild), Some(after_rebuild)),
        );
        drop(rebuilt);
        let after_second_drop = process_memory_readings()
            .context("RSS/VmHWM unavailable after dropping rebuilt session")?;
        println!(
            "CODE_EMBEDDER_PROFILE phase=model_dropped_after_rebuild model=jina_base_code rss={} hwm={}",
            after_second_drop.0, after_second_drop.1,
        );
        Ok(())
    }

    fn write_source_shape_profile_fixture(path: &Path, profile_case: &str) -> Result<()> {
        use std::io::{BufWriter, Write};

        let file = fs::File::create(path)?;
        let mut output = BufWriter::new(file);
        match profile_case {
            "rust_ast_symbols" => {
                writeln!(output, "#![allow(dead_code)]\npub mod generated {{")?;
                for index in 0..1_700usize {
                    writeln!(
                        output,
                        "/// generated record {index} with metadata-heavy documentation\npub struct Record{index} {{ pub id: u64, pub label: &'static str }}\nimpl Record{index} {{ #[inline] pub fn calculate_{index}(&self, factor: u64) -> u64 {{ self.id.wrapping_add(factor) }} }}"
                    )?;
                }
                writeln!(output, "}}")?;
            }
            "javascript_ast_symbols" => {
                for index in 0..1_400usize {
                    writeln!(
                        output,
                        "export class Record{index} {{ constructor(id) {{ this.id = id; this.active = true; }} get label() {{ return `record-${{this.id}}`; }} }}\nexport function transform_{index}(record, factor = 2) {{ const next = {{ ...record, score: record.id * factor }}; return next.score > 0 ? next : null; }}"
                    )?;
                }
            }
            "typescript_ast_symbols" => {
                for index in 0..1_200usize {
                    writeln!(
                        output,
                        "export interface Record{index} {{ id: number; label: string; active: boolean }}\nexport type RecordKey{index} = keyof Record{index};\nexport class RecordStore{index} {{ private values: Record{index}[] = []; add(value: Record{index}): void {{ this.values.push(value); }} find(key: RecordKey{index}): Record{index} | undefined {{ return this.values.find(value => key in value); }} }}"
                    )?;
                }
            }
            "tsx_component_symbols" => {
                for index in 0..1_000usize {
                    writeln!(
                        output,
                        "type Props{index} = {{ id: string; label: string; active: boolean; values: number[] }};\nexport function RecordView{index}({{ id, label, active, values }}: Props{index}) {{ return <section data-id={{id}} className={{active ? 'active' : 'idle'}}><h2>{{label}}</h2>{{values.map((value, position) => <span key={{position}} data-value={{value}}>{{value}}</span>)}}</section>; }}"
                    )?;
                }
            }
            "toml_metadata_heavy" => {
                for index in 0..1_800usize {
                    writeln!(
                        output,
                        "[records.record_{index:05}]\nid = {index}\nlabel = \"generated-record-{index:05}\"\nactive = true\ntags = [\"alpha\", \"beta\", \"gamma\"]\n[records.record_{index:05}.metadata]\ncategory = \"metadata-heavy\"\nweight = {}",
                        index % 97
                    )?;
                }
            }
            "rust_lexical_over_limit" => {
                let padding = "x".repeat(1_900);
                for index in 0..500usize {
                    writeln!(
                        output,
                        "// large generated comment line {index}: {padding}\npub fn generated_{index}() -> usize {{ {index} }}"
                    )?;
                }
            }
            "rust_giant_identifier" => {
                writeln!(output, "{}", "x".repeat(363_643))?;
            }
            "rust_giant_comment" => {
                writeln!(output, "//{}", "x".repeat(363_641))?;
            }
            "rust_giant_string" => {
                writeln!(output, "let giant = \"{}\";", "x".repeat(363_600))?;
            }
            "rust_unicode_identifier" => {
                writeln!(output, "struct {} ;", "é".repeat(181_817))?;
            }
            "rust_whitespace_line" => {
                writeln!(output, "{}", " ".repeat(363_643))?;
                writeln!(output, "pub struct End;")?;
            }
            "json_metadata_heavy" => {
                write!(output, "{{\"records\":[")?;
                for index in 0..2_500usize {
                    if index > 0 {
                        write!(output, ",")?;
                    }
                    write!(
                        output,
                        "{{\"id\":{index},\"label\":\"generated-record-{index:05}\",\"attributes\":{{\"category\":\"metadata-heavy\",\"active\":true,\"weight\":{},\"tags\":[\"alpha\",\"beta\",\"gamma\"]}}}}",
                        index % 97
                    )?;
                }
                writeln!(output, "]}}")?;
            }
            "text_long_lines" => {
                let long_line = "0123456789abcdef".repeat(4_096);
                for index in 0..12usize {
                    writeln!(output, "record-{index}:{long_line}")?;
                }
            }
            other => bail!(
                "unsupported AMAI_INDEXER_MEMORY_PROFILE_CASE {other:?}; expected rust_ast_symbols, rust_lexical_over_limit, json_metadata_heavy or text_long_lines"
            ),
        }
        output.flush()?;
        Ok(())
    }

    fn memory_profile_test_config(edge_cache_path: PathBuf) -> crate::config::AppConfig {
        crate::config::AppConfig {
            stack_name: "amai-memory-profile".into(),
            pg_db: "unused".into(),
            app_db_user: "unused".into(),
            app_db_password: "unused".into(),
            postgres_dsn: "postgres://127.0.0.1/unused".into(),
            app_postgres_dsn: "postgres://127.0.0.1/unused".into(),
            qdrant_url: "http://127.0.0.1:1".into(),
            qdrant_http_url: "http://127.0.0.1:1".into(),
            qdrant_collection_code: "unused".into(),
            benchmark_qdrant_http_url: None,
            benchmark_qdrant_collection_code: None,
            qdrant_alias_code: "unused".into(),
            qdrant_collection_memory: "unused".into(),
            qdrant_alias_memory: "unused".into(),
            qdrant_code_dim: 768,
            qdrant_memory_dim: 768,
            qdrant_distance: "cosine".into(),
            s3_endpoint: "http://127.0.0.1:1".into(),
            s3_region: "local".into(),
            s3_access_key: "unused".into(),
            s3_secret_key: "unused".into(),
            s3_bucket_artifacts: "unused".into(),
            s3_bucket_transcripts: "unused".into(),
            s3_bucket_context: "unused".into(),
            nats_url: "nats://127.0.0.1:1".into(),
            nats_http_url: "http://127.0.0.1:1".into(),
            code_embed_model: "multilingual_e5_small".into(),
            memory_embed_model: "multilingual_e5_small".into(),
            chunk_max_bytes: 8 * 1024,
            fallback_chunk_lines: 24,
            fallback_chunk_overlap_lines: 3,
            edge_cache_path,
            default_retrieval_mode: "lexical".into(),
            local_fast_cache_ttl_ms: 0,
        }
    }

    fn serialized_json_value_bytes(value: &serde_json::Value) -> Result<usize> {
        struct Counter(usize);
        impl std::io::Write for Counter {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0 = self.0.saturating_add(bytes.len());
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut counter = Counter(0);
        serde_json::to_writer(&mut counter, value)?;
        Ok(counter.0)
    }

    #[tokio::test]
    #[ignore = "manual isolated process-memory profile; set AMAI_INDEXER_MEMORY_PROFILE_CASE and run one case per test process"]
    async fn profile_indexer_analysis_memory_by_source_shape() -> Result<()> {
        let profile_case = std::env::var("AMAI_INDEXER_MEMORY_PROFILE_CASE")
            .context("AMAI_INDEXER_MEMORY_PROFILE_CASE is required for the manual memory corpus")?;
        let extension = match profile_case.as_str() {
            "rust_ast_symbols"
            | "rust_lexical_over_limit"
            | "rust_giant_identifier"
            | "rust_giant_comment"
            | "rust_giant_string"
            | "rust_unicode_identifier"
            | "rust_whitespace_line" => "rs",
            "json_metadata_heavy" => "json",
            "javascript_ast_symbols" => "js",
            "typescript_ast_symbols" => "ts",
            "tsx_component_symbols" => "tsx",
            "toml_metadata_heavy" => "toml",
            "text_long_lines" => "txt",
            other => bail!("unsupported memory profile case {other:?}"),
        };
        let root = std::env::temp_dir().join(format!(
            "amai-indexer-memory-profile-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let relative_path = format!("profile.{extension}");
        let source_path = root.join(&relative_path);
        let result = async {
            write_source_shape_profile_fixture(&source_path, &profile_case)?;
            let source_bytes = fs::metadata(&source_path)?.len();
            ensure_supported_source_size(&source_path, source_bytes)?;
            let cfg = memory_profile_test_config(root.join("edge-cache.sqlite"));
            let process_before = process_memory_readings();
            let cgroup_before = crate::resource_governor::collect_resource_snapshot()
                .cgroup_v2
                .and_then(|snapshot| snapshot.memory_current_bytes);
            let analysis_started = Instant::now();
            let analyzed = analyze_file(&cfg, &root, &source_path, None, None, None).await?;
            let analysis_elapsed_ms = analysis_started.elapsed().as_millis();
            let process_after = process_memory_readings();
            let cgroup_after = crate::resource_governor::collect_resource_snapshot()
                .cgroup_v2
                .and_then(|snapshot| snapshot.memory_current_bytes);
            let analysis_delta = process_memory_delta(process_before, process_after);
            let cgroup_delta = cgroup_before
                .zip(cgroup_after)
                .and_then(|(before, after)| after.checked_sub(before));
            let structural_floor = code_index_memory_estimate_bytes(source_bytes);
            let exact_vector_bytes = code_index_embedding_vector_bytes(
                analyzed.chunk_blueprints.len(),
                cfg.qdrant_code_dim,
                &analyzed.relative_path,
            )? as u64;
            let base_json_bytes = [
                &analyzed.metrics,
                &analyzed.structure,
                &analyzed.imports,
                &analyzed.exports,
                &analyzed.diagnostics,
                &analyzed.metadata,
            ]
            .into_iter()
            .try_fold(0usize, |total, value| {
                Ok::<usize, anyhow::Error>(
                    total.saturating_add(serialized_json_value_bytes(value)?),
                )
            })?;
            let symbol_owned_bytes = analyzed.symbols.iter().try_fold(
                0usize,
                |total, symbol| {
                    Ok::<usize, anyhow::Error>(total
                        .saturating_add(symbol.name.len())
                        .saturating_add(symbol.kind.len())
                        .saturating_add(serialized_json_value_bytes(&symbol.metadata)?))
                },
            )?;
            let chunk_metadata_bytes = analyzed.chunk_blueprints.iter().try_fold(
                0usize,
                |total, chunk| {
                    Ok::<usize, anyhow::Error>(
                        total.saturating_add(serialized_json_value_bytes(&chunk.metadata)?),
                    )
                },
            )?;
            let retained_payload_bytes = analyzed
                .content
                .len()
                .saturating_add(base_json_bytes)
                .saturating_add(symbol_owned_bytes)
                .saturating_add(chunk_metadata_bytes);
            let preflight_shape = crate::syntax::preflight_shape(&analyzed.content);
            println!(
                "MEMORY_PROFILE case={} source_bytes={} parser_language={:?} analysis_mode={} analysis_elapsed_ms={} ast_nodes={} symbols={} chunks={} preflight_lexical_units={} preflight_identifier_runs={} preflight_punctuation_bytes={} preflight_lines={} preflight_max_line_bytes={} preflight_max_delimiter_depth={} preflight_unmatched_closers={} process_rss_before={} process_hwm_before={} process_rss_after={} process_hwm_after={} process_peak_delta={:?} cgroup_current_before={:?} cgroup_current_after={:?} cgroup_current_delta={:?} structural_floor_bytes={} exact_vector_bytes={} floor_plus_vectors_bytes={} base_json_bytes={} symbol_owned_bytes={} chunk_metadata_bytes={} retained_payload_bytes={}",
                profile_case,
                source_bytes,
                analyzed.language,
                analyzed.analysis_mode,
                analysis_elapsed_ms,
                analyzed.metrics["node_count"].as_u64().unwrap_or_default(),
                analyzed.symbols.len(),
                analyzed.chunk_blueprints.len(),
                preflight_shape.lexical_units,
                preflight_shape.identifier_runs,
                preflight_shape.punctuation_bytes,
                preflight_shape.line_count,
                preflight_shape.max_line_bytes,
                preflight_shape.max_delimiter_depth,
                preflight_shape.unmatched_closing_delimiters,
                process_before.map(|sample| sample.0).unwrap_or_default(),
                process_before.map(|sample| sample.1).unwrap_or_default(),
                process_after.map(|sample| sample.0).unwrap_or_default(),
                process_after.map(|sample| sample.1).unwrap_or_default(),
                analysis_delta,
                cgroup_before,
                cgroup_after,
                cgroup_delta,
                structural_floor,
                exact_vector_bytes,
                structural_floor.saturating_add(exact_vector_bytes),
                base_json_bytes,
                symbol_owned_bytes,
                chunk_metadata_bytes,
                retained_payload_bytes,
            );
            anyhow::ensure!(
                analyzed.byte_count as u64 == source_bytes,
                "analyzed byte count must match the fixture file size"
            );
            anyhow::ensure!(
                !analyzed.chunk_blueprints.is_empty(),
                "every profile fixture must produce at least one chunk"
            );
            anyhow::ensure!(
                analyzed.chunk_blueprints.len() <= MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT,
                "profile fixture must stay within the semantic per-document chunk ceiling"
            );
            drop(analyzed);

            // Repeat the same file in this process. The second pass distinguishes one-time
            // parser/grammar initialization cost from the recurring per-file analysis peak.
            let warm_process_before = process_memory_readings();
            let warm_cgroup_before = crate::resource_governor::collect_resource_snapshot()
                .cgroup_v2
                .and_then(|snapshot| snapshot.memory_current_bytes);
            let warm_analysis_started = Instant::now();
            let warm_analyzed = analyze_file(&cfg, &root, &source_path, None, None, None).await?;
            let warm_analysis_elapsed_ms = warm_analysis_started.elapsed().as_millis();
            let warm_process_after = process_memory_readings();
            let warm_cgroup_after = crate::resource_governor::collect_resource_snapshot()
                .cgroup_v2
                .and_then(|snapshot| snapshot.memory_current_bytes);
            println!(
                "MEMORY_PROFILE_WARM case={} analysis_elapsed_ms={} process_rss_before={} process_hwm_before={} process_rss_after={} process_hwm_after={} process_peak_delta={:?} cgroup_current_before={:?} cgroup_current_after={:?} cgroup_current_delta={:?} symbols={} chunks={}",
                profile_case,
                warm_analysis_elapsed_ms,
                warm_process_before.map(|sample| sample.0).unwrap_or_default(),
                warm_process_before.map(|sample| sample.1).unwrap_or_default(),
                warm_process_after.map(|sample| sample.0).unwrap_or_default(),
                warm_process_after.map(|sample| sample.1).unwrap_or_default(),
                process_memory_delta(warm_process_before, warm_process_after),
                warm_cgroup_before,
                warm_cgroup_after,
                warm_cgroup_before
                    .zip(warm_cgroup_after)
                    .and_then(|(before, after)| after.checked_sub(before)),
                warm_analyzed.symbols.len(),
                warm_analyzed.chunk_blueprints.len(),
            );
            Ok::<(), anyhow::Error>(())
        }
        .await;
        let cleanup = fs::remove_dir_all(&root);
        result?;
        cleanup?;
        Ok(())
    }

    #[test]
    #[ignore = "manual fresh-process Tree-sitter language-switch memory profile"]
    fn profile_tree_sitter_language_switch_memory() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "amai-tree-sitter-language-switch-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let cfg = memory_profile_test_config(root.join("edge-cache.sqlite"));
        let cases = [
            ("rust_giant_identifier", "rust", "rs"),
            ("rust_giant_comment", "rust", "rs"),
            ("rust_giant_string", "rust", "rs"),
            ("rust_unicode_identifier", "rust", "rs"),
            ("rust_whitespace_line", "rust", "rs"),
            ("rust_ast_symbols", "rust", "rs"),
            ("json_metadata_heavy", "json", "json"),
            ("javascript_ast_symbols", "javascript", "js"),
            ("typescript_ast_symbols", "typescript", "ts"),
            ("tsx_component_symbols", "tsx", "tsx"),
            ("toml_metadata_heavy", "toml", "toml"),
            ("rust_ast_symbols", "rust", "rs"),
        ];

        let result = (|| -> Result<()> {
            let mut previous_language: Option<String> = None;
            for (profile_case, language, extension) in cases {
                let source_path = root.join(format!("switch.{extension}"));
                write_source_shape_profile_fixture(&source_path, profile_case)?;
                let content = fs::read_to_string(&source_path)?;
                let shape = syntax::preflight_shape(&content);
                let parser_warm = previous_language.as_deref() == Some(language);
                let estimated_working_set_bytes =
                    syntax::estimate_tree_sitter_working_set_bytes(language, shape, parser_warm)
                        .context(
                            "language-switch fixture must remain inside the calibrated envelope",
                        )?;
                let process_before = process_memory_readings();
                let started = Instant::now();
                let analysis = syntax::analyze(&cfg, language, &content)?;
                let elapsed_ms = started.elapsed().as_millis();
                let process_after = process_memory_readings();
                let observed_peak_delta = process_memory_delta(process_before, process_after);
                println!(
                    "TREE_SITTER_LANGUAGE_SWITCH case={} language={} parser_warm={} source_bytes={} lexical_units={} ast_nodes={} elapsed_ms={} estimated_working_set_bytes={} process_rss_before={} process_rss_after={} process_hwm_before={} process_hwm_after={} observed_peak_delta={:?}",
                    profile_case,
                    language,
                    parser_warm,
                    content.len(),
                    shape.lexical_units,
                    analysis.metrics["node_count"].as_u64().unwrap_or_default(),
                    elapsed_ms,
                    estimated_working_set_bytes,
                    process_before.map(|sample| sample.0).unwrap_or_default(),
                    process_after.map(|sample| sample.0).unwrap_or_default(),
                    process_before.map(|sample| sample.1).unwrap_or_default(),
                    process_after.map(|sample| sample.1).unwrap_or_default(),
                    observed_peak_delta,
                );
                if let Some(observed_peak_delta) = observed_peak_delta {
                    anyhow::ensure!(
                        estimated_working_set_bytes >= observed_peak_delta,
                        "Tree-sitter admission estimate underpredicted {language} switch peak: estimate={estimated_working_set_bytes} observed={observed_peak_delta}"
                    );
                }
                drop(analysis);
                previous_language = Some(language.to_string());

                let warm_process_before = process_memory_readings();
                let warm_started = Instant::now();
                let warm_analysis = syntax::analyze(&cfg, language, &content)?;
                let warm_elapsed_ms = warm_started.elapsed().as_millis();
                let warm_process_after = process_memory_readings();
                let warm_estimate = syntax::estimate_tree_sitter_working_set_bytes(
                    language, shape, true,
                )
                .context("warm language fixture must remain inside the calibrated envelope")?;
                let warm_observed_peak_delta =
                    process_memory_delta(warm_process_before, warm_process_after);
                println!(
                    "TREE_SITTER_LANGUAGE_WARM language={} elapsed_ms={} estimated_working_set_bytes={} process_rss_before={} process_rss_after={} process_hwm_before={} process_hwm_after={} observed_peak_delta={:?} nodes={}",
                    language,
                    warm_elapsed_ms,
                    warm_estimate,
                    warm_process_before
                        .map(|sample| sample.0)
                        .unwrap_or_default(),
                    warm_process_after
                        .map(|sample| sample.0)
                        .unwrap_or_default(),
                    warm_process_before
                        .map(|sample| sample.1)
                        .unwrap_or_default(),
                    warm_process_after
                        .map(|sample| sample.1)
                        .unwrap_or_default(),
                    warm_observed_peak_delta,
                    warm_analysis.metrics["node_count"]
                        .as_u64()
                        .unwrap_or_default(),
                );
                if let Some(observed_peak_delta) = warm_observed_peak_delta {
                    anyhow::ensure!(
                        warm_estimate >= observed_peak_delta,
                        "Tree-sitter warm admission estimate underpredicted {language}: estimate={warm_estimate} observed={observed_peak_delta}"
                    );
                }
            }
            Ok(())
        })();
        let cleanup = fs::remove_dir_all(&root);
        result?;
        cleanup?;
        Ok(())
    }

    #[test]
    #[ignore = "manual repeated Tree-sitter grammar-switch retention profile"]
    fn profile_tree_sitter_repeated_language_switch_retention() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "amai-tree-sitter-switch-retention-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let cfg = memory_profile_test_config(root.join("edge-cache.sqlite"));
        let cases = [
            ("rust_ast_symbols", "rust", "rs"),
            ("json_metadata_heavy", "json", "json"),
            ("javascript_ast_symbols", "javascript", "js"),
            ("typescript_ast_symbols", "typescript", "ts"),
            ("tsx_component_symbols", "tsx", "tsx"),
            ("toml_metadata_heavy", "toml", "toml"),
        ];

        let result = (|| -> Result<()> {
            for cycle in 0..3usize {
                let cycle_before = process_memory_readings();
                for (profile_case, language, extension) in cases {
                    let source_path = root.join(format!("cycle-{cycle}.{extension}"));
                    write_source_shape_profile_fixture(&source_path, profile_case)?;
                    let content = fs::read_to_string(&source_path)?;
                    let shape = syntax::preflight_shape(&content);
                    let estimated_working_set_bytes =
                        syntax::estimate_tree_sitter_working_set_bytes(language, shape, false)
                            .context(
                                "grammar-switch fixture must remain in the calibrated envelope",
                            )?;
                    let process_before = process_memory_readings();
                    let started = Instant::now();
                    let analysis = syntax::analyze(&cfg, language, &content)?;
                    let elapsed_ms = started.elapsed().as_millis();
                    let process_after = process_memory_readings();
                    let observed_peak_delta = process_memory_delta(process_before, process_after);
                    println!(
                        "TREE_SITTER_SWITCH_RETENTION cycle={} case={} language={} source_bytes={} lexical_units={} elapsed_ms={} estimated_working_set_bytes={} rss_before={} rss_after={} hwm_before={} hwm_after={} observed_peak_delta={:?} ast_nodes={}",
                        cycle,
                        profile_case,
                        language,
                        content.len(),
                        shape.lexical_units,
                        elapsed_ms,
                        estimated_working_set_bytes,
                        process_before.map(|sample| sample.0).unwrap_or_default(),
                        process_after.map(|sample| sample.0).unwrap_or_default(),
                        process_before.map(|sample| sample.1).unwrap_or_default(),
                        process_after.map(|sample| sample.1).unwrap_or_default(),
                        observed_peak_delta,
                        analysis.metrics["node_count"].as_u64().unwrap_or_default(),
                    );
                    drop(analysis);
                }
                let cycle_after = process_memory_readings();
                println!(
                    "TREE_SITTER_SWITCH_CYCLE cycle={} rss_before={} rss_after={} hwm_before={} hwm_after={} retained_rss_delta={:?}",
                    cycle,
                    cycle_before.map(|sample| sample.0).unwrap_or_default(),
                    cycle_after.map(|sample| sample.0).unwrap_or_default(),
                    cycle_before.map(|sample| sample.1).unwrap_or_default(),
                    cycle_after.map(|sample| sample.1).unwrap_or_default(),
                    process_memory_resident_delta(cycle_before, cycle_after),
                );
            }
            Ok(())
        })();
        let cleanup = fs::remove_dir_all(&root);
        result?;
        cleanup?;
        Ok(())
    }

    #[tokio::test]
    async fn indexer_does_not_publish_lexical_fallback_when_ast_admission_guard_closes()
    -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "amai-indexer-ast-admission-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let source_path = root.join("guarded.rs");
        let source = (0..20_000usize)
            .map(|index| format!("pub struct Guarded{index};\n"))
            .collect::<String>();
        fs::write(&source_path, source)?;
        let cfg = memory_profile_test_config(root.join("edge-cache.sqlite"));
        let mut guard_calls = 0usize;
        let mut should_cancel = |phase, _preflight| {
            if phase == syntax::SyntaxProgressPhase::Parsing {
                guard_calls = guard_calls.saturating_add(1);
                guard_calls >= 3
            } else {
                false
            }
        };
        let result = analyze_file(
            &cfg,
            &root,
            &source_path,
            None,
            None,
            Some(&mut should_cancel),
        )
        .await;
        drop(should_cancel);
        let cleanup = fs::remove_dir_all(&root);
        let error = result.expect_err(
            "a transient AST memory denial must defer the file instead of publishing lexical-only output",
        );
        cleanup?;
        assert!(
            guard_calls >= 3,
            "the guard must be called by parser progress"
        );
        assert!(
            error
                .downcast_ref::<super::ResourceGovernorAdmissionClosed>()
                .is_some(),
            "AST memory cancellation must reach maintenance as retryable admission closure"
        );
        assert!(
            error
                .to_string()
                .contains("refusing to publish a lexical-only downgrade")
        );
        Ok(())
    }

    #[tokio::test]
    async fn indexer_defers_file_when_preflight_estimate_cannot_fit() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "amai-indexer-preflight-admission-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let source_path = root.join("preflight.rs");
        fs::write(&source_path, "pub struct PreflightGuarded;")?;
        let source_size = fs::metadata(&source_path)?.len();
        let cfg = memory_profile_test_config(root.join("edge-cache.sqlite"));

        let budget = Arc::new(DynamicMemoryBudget::default());
        budget.update(true, Some(1024 * 1024), u64::MAX);
        let mut memory_permit = budget.acquire(source_size).await?;
        let mut ast_admission_cancelled = false;
        let mut memory_guard =
            |phase: syntax::SyntaxProgressPhase,
             preflight: Option<syntax::SyntaxPreflightContext>| {
                if phase != syntax::SyntaxProgressPhase::Preflight {
                    return false;
                }
                if reserve_tree_sitter_preflight(&mut memory_permit, source_size, preflight, true) {
                    ast_admission_cancelled = true;
                    true
                } else {
                    false
                }
            };
        let result = analyze_file(
            &cfg,
            &root,
            &source_path,
            None,
            None,
            Some(&mut memory_guard),
        )
        .await;
        drop(memory_guard);
        assert!(ast_admission_cancelled);
        let error = result.expect_err(
            "a preflight memory denial must defer the file instead of publishing lexical-only output",
        );
        assert!(
            error
                .downcast_ref::<super::ResourceGovernorAdmissionClosed>()
                .is_some(),
            "preflight cancellation must reach maintenance as retryable admission closure"
        );
        assert!(
            error
                .to_string()
                .contains("refusing to publish a lexical-only downgrade")
        );
        assert!(budget.available_bytes().unwrap() < 1024 * 1024);
        drop(memory_permit);
        assert_eq!(budget.available_bytes(), Some(1024 * 1024));

        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[tokio::test]
    async fn detected_language_without_active_tree_sitter_grammar_uses_lexical_fallback()
    -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "amai-indexer-unsupported-grammar-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let source_path = root.join("detected-but-unparsed.py");
        fs::write(
            &source_path,
            "def greet(name):\n    return f\"hello {name}\"\n",
        )?;
        let cfg = memory_profile_test_config(root.join("edge-cache.sqlite"));
        let analyzed = analyze_file(&cfg, &root, &source_path, None, None, None).await?;
        assert_eq!(analyzed.language.as_deref(), Some("python"));
        assert!(
            !analyzed.ast_eligible,
            "language detection must not imply a grammar is actually registered"
        );
        assert_eq!(analyzed.analysis_mode, "lexical_fallback");
        assert_eq!(analyzed.metadata["parser_language"], "python");
        assert_eq!(analyzed.metadata["ast_eligible"], false);
        assert_eq!(analyzed.metadata["analysis_mode"], "lexical_fallback");
        assert!(analyzed.symbols.is_empty());
        assert!(
            !analyzed.chunk_blueprints.is_empty(),
            "the deliberate unsupported-grammar path must retain bounded lexical chunks"
        );
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[tokio::test]
    async fn observe_only_indexer_ledger_tracks_the_preflight_working_set() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "amai-indexer-preflight-observe-only-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let source_path = root.join("observe-only.rs");
        fs::write(&source_path, "pub struct ObserveOnlyPreflight;")?;
        let source_size = fs::metadata(&source_path)?.len();
        let cfg = memory_profile_test_config(root.join("edge-cache.sqlite"));

        let budget = Arc::new(DynamicMemoryBudget::default());
        let mut memory_permit = budget.acquire(source_size).await?;
        let mut preflight_estimate = None;
        let mut memory_guard =
            |phase: syntax::SyntaxProgressPhase,
             preflight: Option<syntax::SyntaxPreflightContext>| {
                if phase != syntax::SyntaxProgressPhase::Preflight {
                    return false;
                }
                preflight_estimate =
                    preflight.and_then(|context| context.estimated_working_set_bytes);
                reserve_tree_sitter_preflight(&mut memory_permit, source_size, preflight, false)
            };
        let analyzed = analyze_file(
            &cfg,
            &root,
            &source_path,
            None,
            None,
            Some(&mut memory_guard),
        )
        .await?;
        drop(memory_guard);

        let estimated = preflight_estimate.expect("supported Rust source must be profiled");
        assert_eq!(analyzed.analysis_mode, "ast");
        assert!(estimated > code_index_memory_estimate_bytes(source_size));
        assert!(
            budget.available_bytes().is_none(),
            "observe-only remains unbounded"
        );
        assert!(
            budget
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .used_bytes
                >= estimated,
            "observe-only mode must still track the preflight reservation for a later enforcement transition"
        );
        drop(memory_permit);
        assert_eq!(
            budget
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .used_bytes,
            0
        );

        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[tokio::test]
    async fn preflight_reservation_survives_observe_only_to_enforced_transition() -> Result<()> {
        let budget = Arc::new(DynamicMemoryBudget::default());
        let mut permit = budget.acquire(64).await?;
        let shape = syntax::SyntaxPreflightShape {
            lexical_units: 128,
            identifier_runs: 64,
            punctuation_bytes: 64,
            line_count: 8,
            max_line_bytes: 32,
            max_delimiter_depth: 2,
            unmatched_closing_delimiters: 0,
        };
        let estimate = syntax::estimate_tree_sitter_working_set_bytes("rust", shape, false)
            .expect("profiled Rust shape must have an admission estimate");
        let preflight = syntax::SyntaxPreflightContext {
            shape,
            parser_warm: false,
            estimated_working_set_bytes: Some(estimate),
        };

        assert!(!reserve_tree_sitter_preflight(
            &mut permit,
            64,
            Some(preflight),
            false,
        ));
        let reserved_before_transition = permit.reserved_bytes;
        assert!(reserved_before_transition >= estimate);
        assert!(budget.available_bytes().is_none());

        budget.update(
            true,
            Some(reserved_before_transition.saturating_sub(1)),
            u64::MAX,
        );
        assert_eq!(budget.available_bytes(), Some(0));
        assert!(
            reserve_observed_tree_sitter_growth(&mut permit, 64, process_memory_readings(),),
            "an in-flight AST must not shed its preflight reservation when enforcement starts below that reservation"
        );
        assert_eq!(permit.reserved_bytes, reserved_before_transition);
        assert!(
            permit
                .resize_to(reserved_before_transition.saturating_add(1))
                .is_err(),
            "the preflight reservation made in observe-only mode must count immediately when enforcement turns on"
        );
        drop(permit);
        assert_eq!(
            budget.available_bytes(),
            Some(reserved_before_transition.saturating_sub(1))
        );
        Ok(())
    }

    #[tokio::test]
    async fn completed_ast_releases_unused_preflight_reservation_after_peak_reconciliation()
    -> Result<()> {
        let budget = Arc::new(DynamicMemoryBudget::default());
        budget.update(true, Some(200 * 1024 * 1024), u64::MAX);
        let mut permit = budget.acquire(64).await?;
        let shape = syntax::SyntaxPreflightShape {
            lexical_units: 128,
            identifier_runs: 64,
            punctuation_bytes: 64,
            line_count: 8,
            max_line_bytes: 32,
            max_delimiter_depth: 2,
            unmatched_closing_delimiters: 0,
        };
        let estimate = syntax::estimate_tree_sitter_working_set_bytes("rust", shape, false)
            .expect("profiled Rust shape must have an admission estimate");
        let preflight = syntax::SyntaxPreflightContext {
            shape,
            parser_warm: false,
            estimated_working_set_bytes: Some(estimate),
        };

        assert!(!reserve_tree_sitter_preflight(
            &mut permit,
            64,
            Some(preflight),
            true,
        ));
        assert_eq!(permit.reserved_bytes, estimate);
        assert_eq!(budget.available_bytes(), Some(200 * 1024 * 1024 - estimate));

        // This resize is the post-analyze_file reconciliation point. AST construction and
        // projection have completed, so the unused preflight headroom can now be released.
        let post_analysis_reservation =
            code_index_file_memory_reservation_bytes(64, Some(12 * 1024 * 1024), 3 * 1024 * 1024);
        assert!(post_analysis_reservation < estimate);
        permit.resize_to(post_analysis_reservation)?;
        assert_eq!(permit.reserved_bytes, post_analysis_reservation);
        assert_eq!(
            budget.available_bytes(),
            Some(200 * 1024 * 1024 - post_analysis_reservation)
        );
        drop(permit);
        assert_eq!(budget.available_bytes(), Some(200 * 1024 * 1024));
        Ok(())
    }

    #[tokio::test]
    async fn parser_progress_cancels_ast_when_governor_enforcement_starts_mid_parse() -> Result<()>
    {
        let root = std::env::temp_dir().join(format!(
            "amai-indexer-mid-parse-enforcement-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let source_path = root.join("mid-parse.rs");
        let source = (0..2_000usize)
            .map(|index| format!("pub struct MidParse{index};\n"))
            .collect::<String>();
        fs::write(&source_path, source)?;
        let source_size = fs::metadata(&source_path)?.len();
        let cfg = memory_profile_test_config(root.join("edge-cache.sqlite"));

        let budget = Arc::new(DynamicMemoryBudget::default());
        let mut memory_permit = budget.acquire(source_size).await?;
        let memory_before_analysis = process_memory_readings();
        let mut parsing_check_count = 0usize;
        let mut enforcement_started = false;
        let mut ast_admission_cancelled = false;
        let mut memory_guard =
            |phase: syntax::SyntaxProgressPhase,
             preflight: Option<syntax::SyntaxPreflightContext>| {
                if phase == syntax::SyntaxProgressPhase::Preflight {
                    return reserve_tree_sitter_preflight(
                        &mut memory_permit,
                        source_size,
                        preflight,
                        false,
                    );
                }
                if phase != syntax::SyntaxProgressPhase::Parsing {
                    return false;
                }
                parsing_check_count = parsing_check_count.saturating_add(1);
                if parsing_check_count < 3 {
                    return false;
                }
                if !enforcement_started {
                    budget.update(true, Some(1), u64::MAX);
                    enforcement_started = true;
                }
                if reserve_observed_tree_sitter_growth(
                    &mut memory_permit,
                    source_size,
                    memory_before_analysis,
                ) {
                    ast_admission_cancelled = true;
                    true
                } else {
                    false
                }
            };
        let result = analyze_file(
            &cfg,
            &root,
            &source_path,
            None,
            None,
            Some(&mut memory_guard),
        )
        .await;
        drop(memory_guard);

        assert!(
            parsing_check_count >= 3,
            "Tree-sitter must reach an in-parse progress callback after the two setup checkpoints"
        );
        assert!(enforcement_started);
        assert!(
            ast_admission_cancelled,
            "the newly enforced budget must close AST work"
        );
        let error = result.expect_err("mid-parse denial must defer the file");
        assert!(
            error
                .downcast_ref::<super::ResourceGovernorAdmissionClosed>()
                .is_some()
        );
        drop(memory_permit);
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[tokio::test]
    async fn unprofiled_ast_shape_cancels_if_enforcement_starts_after_preflight() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "amai-indexer-unprofiled-transition-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let source_path = root.join("unprofiled.rs");
        let source = format!("const DEEP: i32 = {}1{};", "(".repeat(6), ")".repeat(6));
        fs::write(&source_path, source)?;
        let source_size = fs::metadata(&source_path)?.len();
        let cfg = memory_profile_test_config(root.join("edge-cache.sqlite"));

        let budget = Arc::new(DynamicMemoryBudget::default());
        let mut memory_permit = budget.acquire(source_size).await?;
        let mut preflight_has_estimate = false;
        let mut enforcement_started = false;
        let mut ast_admission_cancelled = false;
        let mut parsing_check_count = 0usize;
        let mut memory_guard =
            |phase: syntax::SyntaxProgressPhase,
             preflight: Option<syntax::SyntaxPreflightContext>| {
                if phase == syntax::SyntaxProgressPhase::Preflight {
                    preflight_has_estimate = preflight
                        .and_then(|context| context.estimated_working_set_bytes)
                        .is_some();
                    return reserve_tree_sitter_preflight(
                        &mut memory_permit,
                        source_size,
                        preflight,
                        false,
                    );
                }
                if phase != syntax::SyntaxProgressPhase::Parsing {
                    return false;
                }
                parsing_check_count = parsing_check_count.saturating_add(1);
                if !enforcement_started {
                    budget.update(true, Some(4 * 1024 * 1024), u64::MAX);
                    enforcement_started = true;
                }
                if reject_unprofiled_ast_if_enforced(&memory_permit, preflight_has_estimate) {
                    ast_admission_cancelled = true;
                    true
                } else {
                    false
                }
            };
        let result = analyze_file(
            &cfg,
            &root,
            &source_path,
            None,
            None,
            Some(&mut memory_guard),
        )
        .await;
        drop(memory_guard);

        assert!(!preflight_has_estimate);
        assert_eq!(
            parsing_check_count, 1,
            "unknown shapes must be rejected at the first setup checkpoint after the governor transition"
        );
        assert!(enforcement_started);
        assert!(ast_admission_cancelled);
        let error = result.expect_err("unprofiled-shape denial must defer the file");
        assert!(
            error
                .downcast_ref::<super::ResourceGovernorAdmissionClosed>()
                .is_some()
        );
        drop(memory_permit);
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[tokio::test]
    async fn ast_projection_cancels_when_governor_capacity_falls_below_preflight_reservation()
    -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "amai-indexer-projection-admission-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let source_path = root.join("projection.rs");
        let source = (0..2_000usize)
            .map(|index| format!("pub struct ProjectionGuard{index};\n"))
            .collect::<String>();
        fs::write(&source_path, source)?;
        let source_size = fs::metadata(&source_path)?.len();
        let cfg = memory_profile_test_config(root.join("edge-cache.sqlite"));

        let budget = Arc::new(DynamicMemoryBudget::default());
        let mut memory_permit = budget.acquire(source_size).await?;
        let memory_before_analysis = process_memory_readings();
        let mut preflight_has_estimate = false;
        let mut enforcement_started = false;
        let mut projection_check_count = 0usize;
        let mut ast_admission_cancelled = false;
        let mut memory_guard =
            |phase: syntax::SyntaxProgressPhase,
             preflight: Option<syntax::SyntaxPreflightContext>| {
                if phase == syntax::SyntaxProgressPhase::Preflight {
                    preflight_has_estimate = preflight
                        .and_then(|context| context.estimated_working_set_bytes)
                        .is_some();
                    return reserve_tree_sitter_preflight(
                        &mut memory_permit,
                        source_size,
                        preflight,
                        false,
                    );
                }
                if phase != syntax::SyntaxProgressPhase::AstProjection {
                    return false;
                }
                projection_check_count = projection_check_count.saturating_add(1);
                if !enforcement_started {
                    budget.update(true, Some(1), u64::MAX);
                    enforcement_started = true;
                }
                if reject_unprofiled_ast_if_enforced(&memory_permit, preflight_has_estimate)
                    || reserve_observed_tree_sitter_growth(
                        &mut memory_permit,
                        source_size,
                        memory_before_analysis,
                    )
                {
                    ast_admission_cancelled = true;
                    true
                } else {
                    false
                }
            };
        let result = analyze_file(
            &cfg,
            &root,
            &source_path,
            None,
            None,
            Some(&mut memory_guard),
        )
        .await;
        drop(memory_guard);

        assert!(preflight_has_estimate);
        assert_eq!(projection_check_count, 1);
        assert!(enforcement_started);
        assert!(ast_admission_cancelled);
        let error = result.expect_err("AST projection denial must defer the file");
        assert!(
            error
                .downcast_ref::<super::ResourceGovernorAdmissionClosed>()
                .is_some()
        );
        drop(memory_permit);
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[test]
    fn process_memory_status_parser_reads_rss_and_high_water_mark() {
        let status = "Name:\tamai\nVmHWM:\t2048 kB\nVmRSS:\t1024 kB\nThreads:\t3\n";
        assert_eq!(
            parse_process_memory_status(status),
            Some((1024 * 1024, 2048 * 1024))
        );
        assert_eq!(parse_process_memory_status("Name:\tamai\n"), None);
        assert_eq!(
            process_memory_delta(Some((100, 200)), Some((140, 250))),
            Some(50)
        );
        assert_eq!(
            process_memory_delta(Some((100, 200)), Some((100, 200))),
            None
        );
    }

    #[test]
    fn file_memory_reservation_uses_measured_analysis_peak_and_exact_vectors() {
        assert_eq!(
            code_index_file_memory_reservation_bytes(100, Some(600), 50),
            650
        );
        assert_eq!(
            code_index_file_memory_reservation_bytes(100, Some(200), 50),
            450
        );
        assert_eq!(code_index_file_memory_reservation_bytes(100, None, 50), 450);
    }

    #[test]
    fn file_memory_reservation_uses_the_larger_analysis_peak_and_exact_vector_bytes() {
        assert_eq!(
            code_index_file_memory_reservation_bytes(1_024, None, 2_048),
            6_144
        );
        assert_eq!(
            code_index_file_memory_reservation_bytes(1_024, Some(2_048), 2_048),
            6_144,
            "a measured peak below the structural floor must not reduce the reservation"
        );
        assert_eq!(
            code_index_file_memory_reservation_bytes(1_024, Some(8_192), 2_048),
            10_240,
            "a measured analysis peak above the structural floor must increase the reservation"
        );
    }

    #[test]
    fn per_document_embedding_budget_caps_chunk_count_and_vector_bytes() {
        assert_eq!(
            code_index_embedding_vector_bytes(2, 768, "two.rs").unwrap(),
            2 * 768 * 4
        );
        assert!(ensure_code_index_embedding_budget(16_384, 768, "within.rs").is_ok());
        assert!(ensure_code_index_embedding_budget(16_385, 1, "too-many.rs").is_err());
        assert!(ensure_code_index_embedding_budget(16_384, 2_048, "too-many-vectors.rs").is_err());
        assert!(ensure_code_index_embedding_budget(0, 768, "empty.rs").is_ok());
    }

    #[test]
    fn expired_or_closed_resource_budget_blocks_the_next_indexer_boundary() {
        let shared = std::sync::Arc::new(std::sync::RwLock::new(
            super::IndexResourceBudget::from_governor(
                true,
                super::current_epoch_ms().saturating_add(5_000),
                true,
                Some(1.0),
                Some(1024 * 1024),
                Some(1.0),
                Vec::new(),
            ),
        ));
        let mut slot = super::CodeEmbedderSlot::default();
        slot.set_shared_resource_budget(shared.clone());
        assert!(slot.ensure_resource_admission_open().is_ok());

        *shared.write().unwrap() = super::IndexResourceBudget::from_governor(
            true,
            0,
            true,
            Some(1.0),
            Some(1024 * 1024),
            Some(1.0),
            Vec::new(),
        );
        let error = slot
            .ensure_resource_admission_open()
            .expect_err("expired snapshots must fail closed");
        assert!(
            error
                .downcast_ref::<super::ResourceGovernorAdmissionClosed>()
                .is_some()
        );
    }

    #[test]
    fn direct_indexer_resource_governor_guard_allows_observe_only() {
        assert!(super::ensure_direct_indexer_policy_allows_run(false).is_ok());
    }

    #[test]
    fn direct_indexer_resource_governor_guard_rejects_enforcement() {
        let error = super::ensure_direct_indexer_policy_allows_run(true)
            .expect_err("an unmanaged direct caller must not bypass enforced admission");
        assert!(
            error
                .to_string()
                .contains("not governed by the maintenance Resource Governor")
        );
    }

    #[test]
    fn direct_indexer_reloads_policy_at_each_work_boundary() {
        let nonce = super::current_epoch_ms();
        let repo_root = std::env::temp_dir().join(format!(
            "amai-direct-indexer-policy-boundary-{}-{nonce}",
            std::process::id()
        ));
        let config_dir = repo_root.join("config");
        std::fs::create_dir_all(&config_dir).expect("create isolated config directory");
        let canonical = include_str!("../config/resource_governor.toml");
        std::fs::write(config_dir.join("resource_governor.toml"), canonical)
            .expect("write observe-only policy");

        let mut slot = super::CodeEmbedderSlot::default();
        slot.set_direct_policy_guard(repo_root.clone());
        assert!(slot.ensure_resource_admission_open().is_ok());

        let enforced = canonical.replacen(
            "enforcement_enabled = false",
            "enforcement_enabled = true",
            1,
        );
        std::fs::write(config_dir.join("resource_governor.toml"), enforced)
            .expect("enable enforcement in isolated policy");
        let error = slot
            .ensure_resource_admission_open()
            .expect_err("the next direct-indexer boundary must observe enforcement");
        assert!(
            error
                .to_string()
                .contains("not governed by the maintenance Resource Governor")
        );
        std::fs::remove_dir_all(repo_root).expect("remove isolated policy directory");
    }

    #[test]
    fn memory_working_set_estimate_is_source_relative_not_host_sized() {
        assert_eq!(code_index_memory_estimate_bytes(0), 4);
        assert_eq!(code_index_memory_estimate_bytes(1), 4);
        assert_eq!(
            code_index_memory_estimate_bytes(64 * 1024),
            64 * 1024 * CODE_INDEX_MEMORY_MULTIPLIER
        );
        assert_eq!(
            code_index_memory_estimate_bytes(MAX_INDEXED_SOURCE_BYTES),
            MAX_INDEXED_SOURCE_BYTES * CODE_INDEX_MEMORY_MULTIPLIER
        );
    }

    #[tokio::test]
    async fn adaptive_memory_admission_tracks_capacity_and_releases_weighted_permits() {
        let budget = Arc::new(DynamicMemoryBudget::default());
        budget.update(
            true,
            Some(code_index_memory_estimate_bytes(MAX_INDEXED_SOURCE_BYTES)),
            u64::MAX,
        );
        let full_budget = budget
            .acquire(MAX_INDEXED_SOURCE_BYTES)
            .await
            .expect("maximum supported file should fit when its derived working set is budgeted");
        let blocked =
            tokio::time::timeout(std::time::Duration::from_millis(25), budget.acquire(1)).await;
        assert!(
            blocked.is_err(),
            "a second document must wait while the current working set consumes the budget"
        );
        drop(full_budget);
        let next = tokio::time::timeout(std::time::Duration::from_secs(1), budget.acquire(1))
            .await
            .expect("admission should resume after the first document releases its permit")
            .expect("released bytes should remain usable");
        drop(next);

        budget.update(true, Some(3), u64::MAX);
        assert!(
            budget.acquire(1).await.is_err(),
            "a file whose measured working-set estimate exceeds current capacity must be deferred"
        );
    }

    #[tokio::test]
    async fn adaptive_memory_admission_fails_closed_when_the_budget_snapshot_expires() {
        let budget = Arc::new(DynamicMemoryBudget::default());
        let mut file = budget.acquire(1).await.expect("observe-only file permit");
        budget.update(true, Some(1024), current_epoch_ms().saturating_sub(1));

        assert_eq!(budget.available_bytes(), Some(0));
        assert!(
            file.resize_to(128).is_err(),
            "an expired snapshot must not authorize parser or publication memory growth"
        );
        assert!(
            budget.try_acquire_bytes(1).is_err(),
            "an expired snapshot must reject a new batch reservation"
        );
        assert!(
            budget.acquire(1).await.is_err(),
            "an expired snapshot must reject a new file reservation"
        );
    }

    #[tokio::test]
    async fn adaptive_memory_admission_reserves_source_growth_before_read_buffer_expands()
    -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "amai-indexer-source-growth-reservation-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let source_path = root.join("growing.rs");
        fs::write(&source_path, b"")?;
        let payload = vec![b'a'; 128 * 1024];

        let budget = std::sync::Arc::new(super::DynamicMemoryBudget::default());
        budget.update(true, Some(1024 * 1024), u64::MAX);
        let mut permit = budget.acquire(1).await?;
        let mut injected_growth = false;
        let mut guard = |observed_size_bytes| {
            permit.resize_to(super::code_index_source_read_reservation_bytes(
                observed_size_bytes,
            ))?;
            if !injected_growth {
                let mut source = fs::OpenOptions::new().append(true).open(&source_path)?;
                source.write_all(&payload)?;
                injected_growth = true;
            }
            Ok(())
        };
        let bytes =
            read_source_file_with_memory_guard(&root, &source_path, Some(&mut guard)).await?;
        drop(guard);

        assert_eq!(bytes.len(), payload.len());
        assert!(injected_growth);
        assert_eq!(
            permit.reserved_bytes,
            super::code_index_source_read_reservation_bytes(payload.len() as u64),
            "growth observed after the initial metadata sample must be reserved before extending the read buffer"
        );
        drop(permit);
        assert_eq!(budget.available_bytes(), Some(1024 * 1024));
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[tokio::test]
    async fn adaptive_memory_admission_rejects_source_growth_before_read_buffer_expands()
    -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "amai-indexer-source-growth-rejected-{}-{}",
            std::process::id(),
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root)?;
        let source_path = root.join("oversized-for-budget.rs");
        fs::write(&source_path, vec![b'a'; 128 * 1024])?;

        let budget = std::sync::Arc::new(super::DynamicMemoryBudget::default());
        budget.update(true, Some(256 * 1024), u64::MAX);
        let mut permit = budget.acquire(1).await?;
        let mut guard = |observed_size_bytes| {
            permit.resize_to(super::code_index_memory_estimate_bytes(observed_size_bytes))
        };
        let result =
            read_source_file_with_memory_guard(&root, &source_path, Some(&mut guard)).await;
        drop(guard);

        assert!(
            result.is_err(),
            "oversized source reservation must fail closed"
        );
        assert_eq!(
            permit.reserved_bytes,
            super::code_index_memory_estimate_bytes(1)
        );
        assert_eq!(
            budget.available_bytes(),
            Some(256 * 1024 - permit.reserved_bytes)
        );
        drop(permit);
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[tokio::test]
    async fn adaptive_memory_admission_tracks_file_growth_across_enforcement_transition() {
        let budget = Arc::new(DynamicMemoryBudget::default());
        let mut file = budget.acquire(10).await.expect("observe-only file permit");
        let batch_workspace = budget
            .try_acquire_bytes(5)
            .expect("observe-only batch permit should be tracked")
            .expect("observe-only batch permit is unbounded");
        budget.update(true, Some(100), u64::MAX);
        assert_eq!(budget.available_bytes(), Some(55));

        file.resize_to(70)
            .expect("exact vector payload growth should fit current headroom");
        assert_eq!(budget.available_bytes(), Some(25));
        assert!(
            budget.try_acquire_bytes(26).unwrap().is_none(),
            "other work must account for the enlarged in-flight file and batch permits"
        );
        file.resize_to(50)
            .expect("releasing a no-longer-needed reservation must return headroom");
        assert_eq!(budget.available_bytes(), Some(45));
        drop(batch_workspace);
        assert_eq!(budget.available_bytes(), Some(50));
        drop(file);
        assert_eq!(budget.available_bytes(), Some(100));
    }

    #[tokio::test]
    async fn adaptive_memory_admission_reserves_embedding_workspace_from_remaining_capacity() {
        let budget = Arc::new(DynamicMemoryBudget::default());
        budget.update(true, Some(100), u64::MAX);
        let file = budget.acquire(10).await.expect("file working-set permit");
        assert_eq!(budget.available_bytes(), Some(60));

        let batch = budget
            .try_acquire_bytes(50)
            .expect("batch reservation should be valid")
            .expect("batch workspace should fit in remaining capacity");
        assert_eq!(budget.available_bytes(), Some(10));
        assert!(
            budget.try_acquire_bytes(11).unwrap().is_none(),
            "a concurrent batch must not overcommit the remaining memory budget"
        );

        budget.update(true, Some(30), u64::MAX);
        assert_eq!(budget.available_bytes(), Some(0));
        assert!(
            budget.try_acquire_bytes(1).unwrap().is_none(),
            "a capacity reduction must block further inference workspace reservations"
        );
        drop(batch);
        drop(file);
        assert_eq!(budget.available_bytes(), Some(30));
    }

    #[tokio::test]
    async fn adaptive_memory_admission_wakes_waiters_when_the_governor_increases_capacity() {
        let budget = Arc::new(DynamicMemoryBudget::default());
        budget.update(true, Some(4), u64::MAX);
        let first = budget.acquire(1).await.expect("first reservation");
        let waiting_budget = Arc::clone(&budget);
        let waiting = tokio::spawn(async move { waiting_budget.acquire(1).await });
        tokio::task::yield_now().await;
        budget.update(true, Some(8), u64::MAX);
        let second = tokio::time::timeout(std::time::Duration::from_secs(1), waiting)
            .await
            .expect("capacity increase should wake the waiter")
            .expect("waiter task should complete")
            .expect("new capacity should admit the waiting file");
        drop(first);
        drop(second);
    }

    #[test]
    fn snapshot_inventory_has_a_hard_metadata_budget() {
        assert_eq!(super::code_index_snapshot_path_metadata_estimate(100), 912);
        assert!(
            ensure_code_index_snapshot_budget(
                MAX_CODE_INDEX_SNAPSHOT_FILES,
                MAX_CODE_INDEX_SNAPSHOT_METADATA_BYTES,
                "within-budget.rs",
            )
            .is_ok()
        );
        assert!(
            ensure_code_index_snapshot_budget(
                MAX_CODE_INDEX_SNAPSHOT_FILES + 1,
                1,
                "too-many-files.rs",
            )
            .is_err()
        );
        assert!(
            ensure_code_index_snapshot_budget(
                1,
                MAX_CODE_INDEX_SNAPSHOT_METADATA_BYTES + 1,
                "too-much-metadata.rs",
            )
            .is_err()
        );
    }

    #[test]
    fn source_size_guard_enforces_the_per_file_memory_budget() {
        assert!(
            ensure_supported_source_size(Path::new("within-budget"), MAX_INDEXED_SOURCE_BYTES)
                .is_ok()
        );
        let error =
            ensure_supported_source_size(Path::new("over-budget"), MAX_INDEXED_SOURCE_BYTES + 1)
                .expect_err("source files above the in-memory analysis budget must fail closed");
        assert!(format!("{error:#}").contains("per-file limit"));
    }

    #[test]
    fn persisted_snapshot_validation_rejects_corrupt_paths_and_revisions() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-snapshot-validation-{unique}"));
        fs::create_dir_all(&root)?;
        let canonical_root = canonicalize_existing_dir(&root)?;
        let mut source_revisions = BTreeMap::new();
        source_revisions.insert(
            "src/lib.rs".to_string(),
            CodeIndexSourceRevision {
                size_bytes: 16,
                sha256: "a".repeat(64),
            },
        );
        let valid = CodeIndexSnapshot {
            root: canonical_root.display().to_string(),
            project_code: "project".to_string(),
            namespace_code: "namespace".to_string(),
            path_policy_sha256: load_code_index_path_policy(&canonical_root)?.sha256,
            changed_paths: vec!["src/lib.rs".to_string()],
            source_revisions,
        };
        validate_code_index_snapshot(&valid, &canonical_root)?;

        let mut legacy_policy_snapshot = valid.clone();
        legacy_policy_snapshot.path_policy_sha256.clear();
        let legacy_policy_error =
            validate_code_index_snapshot(&legacy_policy_snapshot, &canonical_root)
                .expect_err("legacy snapshots without a policy digest must be invalidated");
        assert!(
            legacy_policy_error
                .downcast_ref::<super::SourcePathPolicyChanged>()
                .is_some(),
            "legacy policy drift must use the recoverable path-policy classification"
        );

        fs::write(canonical_root.join(CODE_INDEX_PATH_POLICY_FILE), "src/\n")?;
        let mut policy_excluded_source = valid.clone();
        policy_excluded_source.path_policy_sha256 =
            load_code_index_path_policy(&canonical_root)?.sha256;
        let excluded_error = validate_code_index_snapshot(&policy_excluded_source, &canonical_root)
            .expect_err("persisted inventory must not contain policy-excluded paths");
        assert!(
            excluded_error
                .to_string()
                .contains("excluded by the current policy")
        );
        fs::remove_file(canonical_root.join(CODE_INDEX_PATH_POLICY_FILE))?;

        let mut duplicate = valid.clone();
        duplicate.changed_paths.push("src/lib.rs".to_string());
        assert!(validate_code_index_snapshot(&duplicate, &canonical_root).is_err());

        let mut missing_revision = valid.clone();
        missing_revision
            .changed_paths
            .push("src/missing.rs".to_string());
        assert!(validate_code_index_snapshot(&missing_revision, &canonical_root).is_err());

        for invalid_path in [
            "/etc/passwd",
            "../outside.rs",
            "src/../outside.rs",
            "./src/lib.rs",
            "src//lib.rs",
            "src/lib.rs/",
        ] {
            let mut invalid = valid.clone();
            invalid.source_revisions.clear();
            invalid.source_revisions.insert(
                invalid_path.to_string(),
                CodeIndexSourceRevision {
                    size_bytes: 16,
                    sha256: "a".repeat(64),
                },
            );
            invalid.changed_paths.clear();
            assert!(
                validate_code_index_snapshot(&invalid, &canonical_root).is_err(),
                "invalid source path must be rejected: {invalid_path}"
            );
        }

        let mut malformed_hash = valid.clone();
        malformed_hash
            .source_revisions
            .get_mut("src/lib.rs")
            .expect("source revision")
            .sha256 = "not-a-sha".to_string();
        assert!(validate_code_index_snapshot(&malformed_hash, &canonical_root).is_err());

        let mut oversized = valid.clone();
        oversized
            .source_revisions
            .get_mut("src/lib.rs")
            .expect("source revision")
            .size_bytes = MAX_INDEXED_SOURCE_BYTES + 1;
        assert!(validate_code_index_snapshot(&oversized, &canonical_root).is_err());

        let mut unsorted = valid.clone();
        unsorted.source_revisions.insert(
            "src/other.rs".to_string(),
            CodeIndexSourceRevision {
                size_bytes: 8,
                sha256: "b".repeat(64),
            },
        );
        unsorted.changed_paths.push("src/other.rs".to_string());
        assert!(validate_code_index_snapshot(&unsorted, &canonical_root).is_err());

        let mut wrong_root = valid;
        wrong_root.root.push_str("/other");
        assert!(validate_code_index_snapshot(&wrong_root, &canonical_root).is_err());
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn source_inventory_rejects_non_utf8_paths_instead_of_lossy_identity() -> Result<()> {
        use std::os::unix::ffi::OsStringExt;

        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-non-utf8-source-{unique}"));
        fs::create_dir_all(&root)?;
        let invalid_name = std::ffi::OsString::from_vec(b"invalid-\xff.rs".to_vec());
        fs::write(root.join(invalid_name), "pub fn source() {}\n")?;
        let error = collect_files(&root, None, None)
            .expect_err("non-UTF-8 paths must not be converted to lossy PostgreSQL identities");
        assert!(format!("{error:#}").contains("not valid UTF-8"));
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[tokio::test]
    async fn analyzed_source_revision_is_rechecked_before_publication() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-analyzed-revision-{unique}"));
        fs::create_dir_all(root.join(".git"))?;
        let source_dir = root.join("src");
        fs::create_dir_all(&source_dir)?;
        let source = source_dir.join("main.rs");
        let original = b"pub fn revision() -> u8 { 1 }\n";
        fs::write(&source, original)?;
        let analyzed = AnalyzedFile {
            absolute_path: source.clone(),
            relative_path: "src/main.rs".to_string(),
            language: Some("rust".to_string()),
            source_kind: "source".to_string(),
            ast_eligible: true,
            file_sha256: hex_sha256(original),
            line_count: 1,
            byte_count: original.len() as i64,
            content: String::from_utf8(original.to_vec())?,
            analysis_mode: "test".to_string(),
            metrics: json!({}),
            structure: json!({}),
            imports: json!([]),
            exports: json!([]),
            diagnostics: json!([]),
            metadata: json!({}),
            symbols: Vec::new(),
            chunk_blueprints: Vec::new(),
        };

        super::ensure_analyzed_source_revision_is_current(&root, &analyzed).await?;
        let expected_policy_sha256 = super::load_code_index_path_policy(&root)?.sha256;
        super::ensure_analyzed_source_selection_is_current(
            &root,
            &analyzed,
            &expected_policy_sha256,
        )?;
        let gitignore = source_dir.join(".gitignore");
        fs::write(&gitignore, "main.rs\n")?;
        let ignored_error = super::ensure_analyzed_source_selection_is_current(
            &root,
            &analyzed,
            &expected_policy_sha256,
        )
        .expect_err("a newly ignored source must block publication before Qdrant staging");
        let ignored = ignored_error
            .downcast_ref::<super::SourceInventoryChanged>()
            .expect("a newly ignored source must be classified as recoverable inventory drift");
        assert_eq!(ignored.relative_path, "src/main.rs");
        fs::remove_file(gitignore)?;

        fs::write(&source, b"pub fn revision() -> u8 { 2 }\n")?;
        let error = super::ensure_analyzed_source_revision_is_current(&root, &analyzed)
            .await
            .expect_err("a source edit after analysis must block stale publication");
        let changed = error
            .downcast_ref::<SourceRevisionChanged>()
            .expect("source drift must be classified as recoverable revision change");
        assert_eq!(changed.relative_path, "src/main.rs");
        assert_ne!(changed.expected_sha256, changed.observed_sha256);

        fs::remove_file(&source)?;
        let missing_error = super::ensure_analyzed_source_revision_is_current(&root, &analyzed)
            .await
            .expect_err("a deleted source must block stale publication");
        let missing = missing_error
            .downcast_ref::<SourceRevisionChanged>()
            .expect("missing source must use the recoverable source-drift classification");
        assert_eq!(missing.observed_sha256, "missing_or_unsafe");
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[tokio::test]
    async fn source_inventory_oracle_tracks_file_lifecycle_and_root_scope() -> Result<()> {
        async fn inventory(root: &Path) -> Result<BTreeMap<String, (String, u64)>> {
            let root = canonicalize_existing_dir(root)?;
            let files = collect_files(&root, None, None)?;
            let mut expected = BTreeMap::new();
            for file in files {
                let relative = file
                    .strip_prefix(&root)
                    .expect("collected source must remain under root")
                    .to_string_lossy()
                    .into_owned();
                let (sha256, size) = hash_file_sha256(&root, &file).await?;
                assert!(expected.insert(relative, (sha256, size)).is_none());
            }
            Ok(expected)
        }

        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-source-oracle-{unique}"));
        let other_root = std::env::temp_dir().join(format!("amai-source-oracle-other-{unique}"));
        let source_dir = root.join("src");
        fs::create_dir_all(&source_dir)?;
        fs::create_dir_all(&other_root)?;
        let main = source_dir.join("main.rs");
        let copy = source_dir.join("copy.rs");
        fs::write(&main, "pub fn main_revision() -> u8 { 1 }\n")?;
        fs::write(&copy, "pub fn copied_source() -> u8 { 7 }\n")?;

        let created = inventory(&root).await?;
        assert_eq!(created.len(), 2);
        assert_eq!(
            inventory(&root).await?,
            created,
            "unchanged scans must be idempotent"
        );

        fs::write(&main, "pub fn main_revision() -> u8 { 2 }\n")?;
        let updated = inventory(&root).await?;
        assert_ne!(updated["src/main.rs"].0, created["src/main.rs"].0);

        let renamed = source_dir.join("renamed.rs");
        fs::rename(&main, &renamed)?;
        let after_rename = inventory(&root).await?;
        assert!(!after_rename.contains_key("src/main.rs"));
        assert_eq!(after_rename["src/renamed.rs"], updated["src/main.rs"]);

        let nested_dir = source_dir.join("nested");
        fs::create_dir_all(&nested_dir)?;
        let moved = nested_dir.join("renamed.rs");
        fs::rename(&renamed, &moved)?;
        let after_move = inventory(&root).await?;
        assert!(!after_move.contains_key("src/renamed.rs"));
        assert_eq!(after_move["src/nested/renamed.rs"], updated["src/main.rs"]);

        let duplicate = source_dir.join("duplicate.rs");
        fs::copy(&moved, &duplicate)?;
        let after_copy = inventory(&root).await?;
        assert_eq!(
            after_copy["src/nested/renamed.rs"],
            after_copy["src/duplicate.rs"]
        );
        fs::remove_file(&duplicate)?;
        assert!(!inventory(&root).await?.contains_key("src/duplicate.rs"));

        let restore_bytes = fs::read(&moved)?;
        fs::remove_file(&moved)?;
        assert!(
            !inventory(&root)
                .await?
                .contains_key("src/nested/renamed.rs")
        );
        let restored = source_dir.join("restored.rs");
        fs::write(&restored, restore_bytes)?;
        assert!(inventory(&root).await?.contains_key("src/restored.rs"));

        // Linux permits a case-only path identity change; it must be observed
        // as removal of the old identity plus creation of the new identity.
        let case_renamed = source_dir.join("RESTORED.rs");
        fs::rename(&restored, &case_renamed)?;
        let after_case_rename = inventory(&root).await?;
        assert!(!after_case_rename.contains_key("src/restored.rs"));
        assert!(after_case_rename.contains_key("src/RESTORED.rs"));

        let outside_file = other_root.join("outside.rs");
        fs::write(&outside_file, "pub fn outside() {}\n")?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside_file, source_dir.join("outside-link.rs"))?;
        let case_upper = source_dir.join("Case.rs");
        let case_lower = source_dir.join("case.rs");
        fs::write(&case_upper, "pub fn upper_case() {}\n")?;
        fs::write(&case_lower, "pub fn lower_case() {}\n")?;
        let final_inventory = inventory(&root).await?;
        assert!(final_inventory.contains_key("src/RESTORED.rs"));
        assert!(!final_inventory.contains_key("src/restored.rs"));
        assert!(!final_inventory.contains_key("src/outside-link.rs"));
        assert!(final_inventory.contains_key("src/Case.rs"));
        assert!(final_inventory.contains_key("src/case.rs"));

        fs::write(
            other_root.join("only-other-root.rs"),
            "pub fn other_root() {}\n",
        )?;
        let switched_root_inventory = inventory(&other_root).await?;
        assert_eq!(switched_root_inventory.len(), 2);
        assert!(switched_root_inventory.contains_key("only-other-root.rs"));
        assert!(switched_root_inventory.contains_key("outside.rs"));
        assert!(!switched_root_inventory.contains_key("src/restored.rs"));

        fs::remove_dir_all(&root)?;
        fs::remove_dir_all(&other_root)?;
        Ok(())
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn final_snapshot_revision_check_detects_same_size_change_and_missing_source()
    -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-final-snapshot-revision-{unique}"));
        let outside = root.with_extension("outside.rs");
        fs::create_dir_all(root.join("src"))?;
        fs::write(root.join("src/lib.rs"), "aaaa\n")?;
        fs::write(&outside, "zzzz\n")?;
        let canonical_root = canonicalize_existing_dir(&root)?;
        let source = canonical_root.join("src/lib.rs");
        let (expected_sha256, expected_size_bytes) =
            hash_file_sha256(&canonical_root, &source).await?;
        let expected = CodeIndexSourceRevision {
            size_bytes: expected_size_bytes,
            sha256: expected_sha256,
        };
        assert!(
            snapshot_source_revision_is_current(
                &canonical_root,
                Path::new("src/lib.rs"),
                &expected
            )
            .await?
        );

        fs::write(&source, "bbbb\n")?;
        let changed = snapshot_source_revision_is_current(
            &canonical_root,
            Path::new("src/lib.rs"),
            &expected,
        )
        .await
        .expect_err("same-size content change after snapshot must abort final reconciliation");
        assert!(changed.downcast_ref::<SourceRevisionChanged>().is_some());

        fs::remove_file(&source)?;
        assert!(
            !snapshot_source_revision_is_current(
                &canonical_root,
                Path::new("src/lib.rs"),
                &expected
            )
            .await?
        );
        std::os::unix::fs::symlink(&outside, &source)?;
        assert!(
            !snapshot_source_revision_is_current(
                &canonical_root,
                Path::new("src/lib.rs"),
                &expected
            )
            .await?
        );

        fs::remove_dir_all(&root)?;
        fs::remove_file(outside)?;
        Ok(())
    }

    #[tokio::test]
    async fn final_inventory_revalidation_detects_new_paths_and_respects_ignore_rules() -> Result<()>
    {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-final-inventory-oracle-{unique}"));
        fs::create_dir_all(root.join("src"))?;
        fs::create_dir_all(root.join(".git"))?;
        let tracked = root.join("src/tracked.rs");
        let newly_ignored = root.join("src/ignored.rs");
        fs::write(&tracked, "pub fn tracked() -> u8 { 1 }\n")?;
        fs::write(&newly_ignored, "pub fn ignored() -> u8 { 2 }\n")?;
        let canonical_root = canonicalize_existing_dir(&root)?;
        let mut source_revisions = BTreeMap::new();
        for (relative, absolute) in [
            ("src/tracked.rs", &tracked),
            ("src/ignored.rs", &newly_ignored),
        ] {
            let (sha256, size_bytes) = hash_file_sha256(&canonical_root, absolute).await?;
            source_revisions.insert(
                relative.to_string(),
                CodeIndexSourceRevision { size_bytes, sha256 },
            );
        }
        let snapshot = CodeIndexSnapshot {
            root: canonical_root.display().to_string(),
            project_code: "inventory-project".to_string(),
            namespace_code: "inventory-namespace".to_string(),
            path_policy_sha256: load_code_index_path_policy(&canonical_root)?.sha256,
            changed_paths: Vec::new(),
            source_revisions,
        };
        let initial = revalidate_snapshot_live_inventory(&canonical_root, &snapshot).await?;
        assert_eq!(initial, vec!["src/ignored.rs", "src/tracked.rs"]);

        fs::write(root.join(CODE_INDEX_PATH_POLICY_FILE), "src/ignored.rs\n")?;
        let policy_changed = revalidate_snapshot_live_inventory(&canonical_root, &snapshot)
            .await
            .expect_err("policy changes must invalidate the persisted source inventory");
        assert!(
            policy_changed
                .to_string()
                .contains("path-selection policy changed")
        );
        fs::remove_file(root.join(CODE_INDEX_PATH_POLICY_FILE))?;

        fs::write(root.join("src/.gitignore"), "ignored.rs\n")?;
        let after_ignore = revalidate_snapshot_live_inventory(&canonical_root, &snapshot).await?;
        assert_eq!(after_ignore, vec!["src/tracked.rs"]);

        let new_file = root.join("src/new.rs");
        fs::write(&new_file, "pub fn new_source() {}\n")?;
        let new_path_error = revalidate_snapshot_live_inventory(&canonical_root, &snapshot)
            .await
            .expect_err(
                "a new indexable path absent from the snapshot must invalidate the generation",
            );
        assert!(
            new_path_error
                .downcast_ref::<SourceInventoryChanged>()
                .is_some()
        );
        fs::remove_file(&new_file)?;

        fs::write(&tracked, "pub fn tracked() -> u8 { 9 }\n")?;
        let changed_error = revalidate_snapshot_live_inventory(&canonical_root, &snapshot)
            .await
            .expect_err("a changed existing source must invalidate the generation");
        assert!(
            changed_error
                .downcast_ref::<SourceRevisionChanged>()
                .is_some()
        );

        fs::remove_file(&tracked)?;
        let after_delete = revalidate_snapshot_live_inventory(&canonical_root, &snapshot).await?;
        assert!(after_delete.is_empty());
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[tokio::test]
    async fn file_hashing_streams_and_matches_in_memory_sha256() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-stream-hash-{unique}"));
        fs::create_dir_all(&root)?;
        let path = root.join("evidence.json");
        let content = vec![b'x'; 192 * 1024 + 17];
        fs::write(&path, &content)?;
        let (hash, byte_count) = hash_file_sha256(&root, &path).await?;
        assert_eq!(hash, hex_sha256(&content));
        assert_eq!(byte_count, content.len() as u64);
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[tokio::test]
    async fn source_hash_rejects_files_larger_than_analysis_budget() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-large-source-{unique}"));
        fs::create_dir_all(&root)?;
        let path = root.join("large.json");
        let file = fs::File::create(&path)?;
        file.set_len(MAX_INDEXED_SOURCE_BYTES + 1)?;
        drop(file);
        let error = hash_file_sha256(&root, &path)
            .await
            .expect_err("oversized file must be rejected");
        assert!(format!("{error:#}").contains("per-file limit"));
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn ordinary_incremental_batches_isolate_large_files_and_keep_small_prefixes() {
        let large = LARGE_FILE_BATCH_THRESHOLD_BYTES;
        assert_eq!(
            bounded_file_size_batch_end(&[10, 20, large, large + 1], 5),
            (2, false)
        );
        assert_eq!(bounded_file_size_batch_end(&[large, 10, 20], 5), (1, true));
        assert_eq!(bounded_file_size_batch_end(&[10, 20, 30], 2), (2, false));
        assert_eq!(bounded_file_size_batch_end(&[large], 0), (0, false));
    }

    #[tokio::test]
    async fn fallback_chunks_use_linear_byte_offsets_for_lf_and_crlf() {
        let lf_source = "a\nb\nc\n";
        let lf = fallback_chunks_with_limits(lf_source, 2, 0, 512).await;
        assert_eq!(lf.len(), 2);
        assert_eq!((lf[0].start_byte, lf[0].end_byte), (0, 4));
        assert_eq!((lf[1].start_byte, lf[1].end_byte), (4, 6));
        assert_eq!(
            &lf_source[lf[0].start_byte as usize..lf[0].end_byte as usize],
            "a\nb\n"
        );
        assert_eq!(
            &lf_source[lf[1].start_byte as usize..lf[1].end_byte as usize],
            "c\n"
        );

        let crlf_source = "a\r\nb\r\nc";
        let crlf = fallback_chunks_with_limits(crlf_source, 2, 0, 512).await;
        assert_eq!(crlf.len(), 2);
        assert_eq!((crlf[0].start_byte, crlf[0].end_byte), (0, 6));
        assert_eq!((crlf[1].start_byte, crlf[1].end_byte), (6, 7));
        assert_eq!(
            &crlf_source[crlf[0].start_byte as usize..crlf[0].end_byte as usize],
            "a\r\nb\r\n"
        );
        assert_eq!(
            &crlf_source[crlf[1].start_byte as usize..crlf[1].end_byte as usize],
            "c"
        );
    }

    #[tokio::test]
    async fn fallback_chunks_bound_oversized_lines_without_breaking_utf8() {
        let content = "я".repeat(900);
        let chunks = fallback_chunks_with_limits(&content, 40, 0, 512).await;
        assert!(chunks.len() > 1);
        assert!(
            chunks
                .iter()
                .all(|chunk| (chunk.end_byte - chunk.start_byte) <= 512)
        );
        assert_eq!(
            chunks
                .iter()
                .map(|chunk| &content[chunk.start_byte as usize..chunk.end_byte as usize])
                .collect::<String>(),
            content
        );
        assert!(
            chunks
                .iter()
                .all(|chunk| chunk.start_line == 1 && chunk.end_line == 1)
        );
    }

    #[tokio::test]
    async fn fallback_chunks_preserve_overlap_for_normal_lines() {
        let content = "a\nb\nc\nd\ne\nf";
        let chunks = fallback_chunks_with_limits(content, 3, 1, 512).await;
        assert_eq!(chunks.len(), 3);
        let chunk_text =
            |chunk: &ChunkBlueprint| &content[chunk.start_byte as usize..chunk.end_byte as usize];
        assert_eq!(chunk_text(&chunks[0]), "a\nb\nc\n");
        assert_eq!(chunk_text(&chunks[1]), "c\nd\ne\n");
        assert_eq!(chunk_text(&chunks[2]), "e\nf");
    }

    #[tokio::test]
    async fn fallback_chunks_skip_whitespace_only_segments() {
        let content = " \n\t\r\n\n".repeat(1_024);
        assert!(
            fallback_chunks_with_limits(&content, 64, 8, 1024)
                .await
                .is_empty()
        );
    }

    #[tokio::test]
    async fn fallback_chunks_coalesce_short_lines_to_the_byte_budget() {
        let content = "x\n".repeat(1_024);
        let chunks = fallback_chunks_for_indexing(&content, 128, 0, 4096).await;
        assert_eq!(chunks.len(), 1);
        assert_eq!(
            &content[chunks[0].start_byte as usize..chunks[0].end_byte as usize],
            content
        );
    }

    #[tokio::test]
    async fn fallback_chunks_bound_metadata_for_millions_of_short_lines() {
        let content = "x\n".repeat(32 * 1024 * 1024);
        let chunks = fallback_chunks_for_indexing(&content, 128, 16, 4096).await;
        assert!(chunks.len() > 15_000);
        assert!(chunks.len() < 20_000);
        assert_eq!(chunks.first().map(|chunk| chunk.start_byte), Some(0));
        assert_eq!(
            chunks.last().map(|chunk| chunk.end_byte),
            Some(content.len() as i32)
        );
        for (index, chunk) in chunks.iter().enumerate() {
            let chunk_text = &content[chunk.start_byte as usize..chunk.end_byte as usize];
            assert_eq!(chunk.chunk_index, index as i32);
            assert_eq!(chunk.total_chunks, chunks.len() as i32);
            assert!(!chunk_text.trim().is_empty());
            assert!(chunk_text.len() <= 4096);
            assert_eq!(
                chunk_text.len(),
                (chunk.end_byte - chunk.start_byte) as usize
            );
        }
    }

    #[tokio::test]
    async fn fallback_chunk_spans_cover_source_without_gaps_across_line_shapes() {
        let mut cases = vec![
            String::new(),
            "\n".to_string(),
            "\r\n".to_string(),
            "a\nb\nc".to_string(),
            "a\r\nb\r\nc\r\n".to_string(),
            "я🙂\n\n漢字\r\n終".to_string(),
            "x".repeat(257),
            "\n".repeat(1_003),
            "short\n".repeat(257),
            format!(
                "{}\n{}\r\n{}",
                "a".repeat(129),
                "я".repeat(131),
                "z".repeat(257)
            ),
        ];
        for content in cases.drain(..) {
            for chunk_lines in [1, 2, 3, 7] {
                for overlap_lines in [0, 1, 3] {
                    for max_chunk_bytes in [4, 8, 17, 64] {
                        let chunks = fallback_chunks_with_limits(
                            &content,
                            chunk_lines,
                            overlap_lines,
                            max_chunk_bytes,
                        )
                        .await;
                        if content.trim().is_empty() {
                            assert!(chunks.is_empty());
                            continue;
                        }
                        assert!(!chunks.is_empty());
                        assert!(content[..chunks[0].start_byte as usize].trim().is_empty());
                        let last_end = chunks.last().expect("nonempty chunks").end_byte as usize;
                        assert!(content[last_end..].trim().is_empty());
                        let mut previous_start = 0i32;
                        let mut previous_end = 0i32;
                        for (index, chunk) in chunks.iter().enumerate() {
                            assert_eq!(chunk.chunk_index, index as i32);
                            assert_eq!(chunk.total_chunks, chunks.len() as i32);
                            assert!(chunk.start_byte < chunk.end_byte);
                            assert!(chunk.start_byte > previous_start || index == 0);
                            if chunk.start_byte > previous_end {
                                assert!(
                                    content[previous_end as usize..chunk.start_byte as usize]
                                        .trim()
                                        .is_empty()
                                );
                            }
                            assert!(chunk.end_byte >= previous_end);
                            assert!(chunk.start_line <= chunk.end_line);
                            let start = chunk.start_byte as usize;
                            let end = chunk.end_byte as usize;
                            let chunk_text = content.get(start..end).expect("valid source span");
                            assert!(!chunk_text.trim().is_empty());
                            assert!(chunk_text.len() <= max_chunk_bytes.max(4) * 2 + 2);
                            previous_start = chunk.start_byte;
                            previous_end = chunk.end_byte;
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn embedding_token_budget_splits_chunks_on_utf8_boundaries_and_keeps_source_spans() -> Result<()>
    {
        let content = format!("  {}  ", "word ".repeat(1_400));
        let analyzed = AnalyzedFile {
            absolute_path: PathBuf::from("/repo/Bug-Bounty/evidence/large.json"),
            relative_path: "Bug-Bounty/evidence/large.json".to_string(),
            language: None,
            source_kind: "document".to_string(),
            ast_eligible: false,
            file_sha256: String::new(),
            line_count: 1,
            byte_count: content.len() as i64,
            content: content.clone(),
            analysis_mode: "lexical_fallback".to_string(),
            metrics: json!({}),
            structure: json!({}),
            imports: json!([]),
            exports: json!([]),
            diagnostics: json!([]),
            metadata: json!({}),
            symbols: Vec::new(),
            chunk_blueprints: vec![ChunkBlueprint {
                chunk_index: 0,
                total_chunks: 1,
                start_line: 1,
                end_line: 1,
                start_byte: 0,
                end_byte: content.len() as i32,
                token_count: 0,
                metadata: json!({}),
            }],
        };
        let mut analyzed = analyzed;
        let tokenizer = special_token_test_tokenizer(512)?;
        let truncated_source_count = tokenizer
            .encode(content.as_str(), false)
            .map_err(|error| anyhow!("source tokenizer fixture: {error}"))?
            .get_offsets()
            .len();
        assert!(truncated_source_count < 1_400);
        let source_tokenizer = tokenizer_for_source_chunking(&tokenizer)?;
        enforce_embedding_token_budget(&mut analyzed, |text| {
            let source_encoding = source_tokenizer
                .encode(text, false)
                .map_err(|error| anyhow!("source tokenizer fixture: {error}"))?;
            let model_encoding = source_tokenizer
                .encode(text, true)
                .map_err(|error| anyhow!("model tokenizer fixture: {error}"))?;
            Ok(TokenizedChunk {
                source_offsets: source_encoding.get_offsets().to_vec(),
                model_token_count: model_encoding.get_ids().len(),
            })
        })?;
        assert_eq!(analyzed.chunk_blueprints.len(), 4);
        for chunk in &analyzed.chunk_blueprints {
            let start = chunk.start_byte as usize;
            let end = chunk.end_byte as usize;
            let chunk_text = analyzed.content.get(start..end).expect("valid chunk span");
            let source_encoding = source_tokenizer
                .encode(chunk_text, false)
                .map_err(|error| anyhow!("source tokenizer fixture: {error}"))?;
            let model_encoding = source_tokenizer
                .encode(chunk_text, true)
                .map_err(|error| anyhow!("model tokenizer fixture: {error}"))?;
            assert!(source_encoding.get_offsets().len() <= MAX_EMBEDDING_TOKENS_PER_CHUNK);
            assert_eq!(chunk.token_count, model_encoding.get_ids().len());
            assert_eq!(chunk.token_count, source_encoding.get_offsets().len() + 2);
        }
        assert_eq!(analyzed.chunk_blueprints[0].start_byte, 0);
        assert_eq!(
            analyzed.chunk_blueprints[1].start_byte,
            (2 + (MAX_EMBEDDING_TOKENS_PER_CHUNK - EMBEDDING_CHUNK_TOKEN_OVERLAP) * 5) as i32
        );
        assert!(
            analyzed.content[..analyzed.chunk_blueprints[0].end_byte as usize].starts_with("  ")
        );
        assert!(
            analyzed.content[analyzed.chunk_blueprints[1].start_byte as usize..].ends_with("  ")
        );
        assert_eq!(
            analyzed
                .chunk_blueprints
                .last()
                .expect("final token chunk")
                .end_byte,
            content.len() as i32
        );
        Ok(())
    }

    #[test]
    fn embedding_byte_budget_splits_large_ast_chunks_before_tokenization() -> Result<()> {
        let content = "a\n".repeat(80_000);
        let mut analyzed = AnalyzedFile {
            absolute_path: PathBuf::from("/repo/src/large.rs"),
            relative_path: "src/large.rs".to_string(),
            language: Some("rust".to_string()),
            source_kind: "source_code".to_string(),
            ast_eligible: true,
            file_sha256: String::new(),
            line_count: 80_000,
            byte_count: content.len() as i64,
            content: content.clone(),
            analysis_mode: "ast".to_string(),
            metrics: json!({}),
            structure: json!({}),
            imports: json!([]),
            exports: json!([]),
            diagnostics: json!([]),
            metadata: json!({}),
            symbols: Vec::new(),
            chunk_blueprints: vec![ChunkBlueprint {
                chunk_index: 0,
                total_chunks: 1,
                start_line: 1,
                end_line: 80_000,
                start_byte: 0,
                end_byte: content.len() as i32,
                token_count: 0,
                metadata: json!({"node_types": ["source_file"]}),
            }],
        };
        enforce_embedding_token_budget(&mut analyzed, |text| {
            let source_offsets = if text.is_empty() {
                Vec::new()
            } else {
                vec![(0, text.len())]
            };
            Ok(TokenizedChunk {
                model_token_count: source_offsets.len().saturating_add(2),
                source_offsets,
            })
        })?;
        assert!(analyzed.chunk_blueprints.len() >= 3);
        let mut reconstructed = String::new();
        for chunk in &analyzed.chunk_blueprints {
            assert_eq!(chunk.metadata, json!({"node_types": ["source_file"]}));
            let start = chunk.start_byte as usize;
            let end = chunk.end_byte as usize;
            let chunk_text = analyzed.content.get(start..end).expect("valid chunk span");
            assert!(chunk_text.len() <= MAX_FALLBACK_CHUNK_BYTES);
            reconstructed.push_str(chunk_text);
        }
        assert_eq!(reconstructed, content);
        assert_eq!(analyzed.chunk_blueprints.first().unwrap().start_line, 1);
        assert_eq!(analyzed.chunk_blueprints.first().unwrap().end_line, 32_768);
        assert_eq!(analyzed.chunk_blueprints[1].start_line, 32_769);
        assert_eq!(analyzed.chunk_blueprints.last().unwrap().end_line, 80_000);
        assert!(analyzed.chunk_blueprints.windows(2).all(|pair| {
            pair[0].start_byte < pair[1].start_byte
                && pair[0].start_line <= pair[1].start_line
                && pair[0].end_line <= pair[1].end_line
        }));
        Ok(())
    }

    #[test]
    fn large_files_receive_a_single_file_batch_before_cursor_persist() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-batch-test-{unique}"));
        fs::create_dir_all(&root)?;
        fs::write(root.join("small-a.rs"), "fn a() {}\n")?;
        fs::write(root.join("small-b.rs"), "fn b() {}\n")?;
        fs::write(
            root.join("large.json"),
            vec![b'x'; LARGE_FILE_BATCH_THRESHOLD_BYTES as usize],
        )?;
        let size_ordered_paths = vec![
            "small-a.rs".to_string(),
            "small-b.rs".to_string(),
            "large.json".to_string(),
        ];
        assert_eq!(
            bounded_snapshot_batch_end(&root, &size_ordered_paths, 0, 5)?,
            (2, false),
            "all small files before the large file should retain the regular batch budget"
        );
        assert_eq!(
            bounded_snapshot_batch_end(&root, &size_ordered_paths, 2, 5)?,
            (3, true),
            "the large file itself must receive an isolated single-file pass"
        );

        let interleaved_paths = vec![
            "small-a.rs".to_string(),
            "large.json".to_string(),
            "small-b.rs".to_string(),
        ];
        assert_eq!(
            bounded_snapshot_batch_end(&root, &interleaved_paths, 0, 5)?,
            (1, false),
            "a large path later in the candidate window must not misclassify the small prefix as a large-file pass"
        );
        assert_eq!(
            bounded_snapshot_batch_end(&root, &interleaved_paths, 1, 5)?,
            (2, true)
        );
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn snapshot_batch_sizing_rejects_symlinked_parent() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-batch-symlink-{unique}"));
        let outside = root.with_extension("outside");
        fs::create_dir_all(&root)?;
        fs::create_dir_all(&outside)?;
        fs::write(
            outside.join("large.rs"),
            vec![b'x'; LARGE_FILE_BATCH_THRESHOLD_BYTES as usize],
        )?;
        std::os::unix::fs::symlink(&outside, root.join("src"))?;

        let paths = vec!["src/large.rs".to_string()];
        assert_eq!(
            bounded_snapshot_batch_end(&root, &paths, 0, 5)?,
            (1, false),
            "a large file reachable only through a parent symlink must not be treated as an indexable source"
        );

        fs::remove_dir_all(&root)?;
        fs::remove_dir_all(&outside)?;
        Ok(())
    }

    // Service-backed integration cases share the guarded fixtures and Qdrant oracles
    // declared in this parent test module.
    mod automatic_incremental_index_tests {
        use super::*;
        use crate::config::AppConfig;
        use crate::indexer::tests::{
            AtomicOrdering, ScopedEnvVar, assert_document_qdrant_matches_postgres,
            assert_document_qdrant_points_absent, assert_namespace_qdrant_matches_postgres,
            assert_source_inventory_matches_postgres_and_qdrant,
            configure_disposable_postgres_test_env, validate_disposable_point_id_test_targets,
        };
        use crate::postgres::get_document_id_for_namespace_relative_path;
        use anyhow::Result;
        use std::ffi::OsString;
        use std::fs;
        use uuid::Uuid;

        struct ScopedCleanupQueueEnv {
            previous: Option<OsString>,
        }

        impl ScopedCleanupQueueEnv {
            fn set(path: &Path) -> Self {
                let previous = std::env::var_os("AMAI_QDRANT_ORPHAN_CLEANUP_DIR");
                unsafe {
                    std::env::set_var("AMAI_QDRANT_ORPHAN_CLEANUP_DIR", path);
                }
                Self { previous }
            }
        }

        impl Drop for ScopedCleanupQueueEnv {
            fn drop(&mut self) {
                if let Some(previous) = &self.previous {
                    unsafe {
                        std::env::set_var("AMAI_QDRANT_ORPHAN_CLEANUP_DIR", previous);
                    }
                } else {
                    unsafe {
                        std::env::remove_var("AMAI_QDRANT_ORPHAN_CLEANUP_DIR");
                    }
                }
            }
        }

        #[tokio::test]
        #[ignore = "requires disposable AMAI_TEST_POSTGRES_DSN on loopback port 55433"]
        async fn automatic_incremental_index_skips_unchanged_files_and_cleans_complete_empty_scan()
        -> Result<()> {
            let _cleanup_env_lock = INDEXER_CLEANUP_QUEUE_ENV_LOCK
                .get_or_init(|| tokio::sync::Mutex::new(()))
                .lock()
                .await;
            let _test_env = configure_disposable_postgres_test_env()?;
            let cfg = AppConfig::from_env()?;
            let mut db = postgres::connect_admin(&cfg).await?;
            postgres::bootstrap_schema(&db, &cfg).await?;

            let suffix = Uuid::new_v4();
            let root = std::env::temp_dir().join(format!("amai-auto-index-{suffix}"));
            let _cleanup_queue_env = ScopedCleanupQueueEnv::set(&root.join("cleanup-queue"));
            let source_dir = root.join("src");
            fs::create_dir_all(&source_dir)?;
            let source_path = source_dir.join("main.rs");
            fs::write(
                &source_path,
                "fn main() { println!(\"automatic index fixture\"); }\n",
            )?;
            let project_code = format!("auto-index-{suffix}");
            let project = postgres::upsert_project(
                &db,
                &project_code,
                &project_code,
                &root.display().to_string(),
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

            let args = crate::cli::IndexProjectArgs {
                code: project.code.clone(),
                path: root.clone(),
                namespace: namespace.code.clone(),
                limit_files: None,
                paths_file: None,
                skip_embeddings: true,
                preserve_namespace_documents: true,
                incremental: true,
            };

            let first = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(
                first.files_indexed, 1,
                "the first pass indexes the new source"
            );
            let unchanged = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(
                unchanged.files_indexed, 0,
                "an unchanged source must not be reparsed or re-embedded"
            );

            fs::remove_file(&source_path)?;
            let empty_scan = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(empty_scan.files_indexed, 0);
            let retained_documents: i64 = db
                .query_one(
                    "SELECT count(*) FROM ami.code_documents WHERE namespace_id = $1",
                    &[&namespace.namespace_id],
                )
                .await?
                .get(0);
            assert_eq!(
                retained_documents, 0,
                "a complete empty source inventory must automatically remove stale index rows"
            );

            fs::remove_dir_all(&root)?;
            Ok(())
        }

        #[tokio::test]
        #[ignore = "requires disposable AMAI_TEST_POSTGRES_DSN on loopback port 55433"]
        async fn batched_incremental_index_keeps_stale_documents_until_final_batch() -> Result<()> {
            let _cleanup_env_lock = INDEXER_CLEANUP_QUEUE_ENV_LOCK
                .get_or_init(|| tokio::sync::Mutex::new(()))
                .lock()
                .await;
            let _test_env = configure_disposable_postgres_test_env()?;
            let cfg = AppConfig::from_env()?;
            let mut db = postgres::connect_admin(&cfg).await?;
            postgres::bootstrap_schema(&db, &cfg).await?;

            let suffix = Uuid::new_v4();
            let root = std::env::temp_dir().join(format!("amai-auto-index-batch-{suffix}"));
            let _cleanup_queue_env = ScopedCleanupQueueEnv::set(&root.join("cleanup-queue"));
            let source_dir = root.join("src");
            fs::create_dir_all(&source_dir)?;
            let original_path = source_dir.join("main.rs");
            fs::write(&original_path, "pub fn original() -> usize { 1 }\n")?;
            let project_code = format!("auto-index-batch-{suffix}");
            let project = postgres::upsert_project(
                &db,
                &project_code,
                &project_code,
                &root.display().to_string(),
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
            let args = crate::cli::IndexProjectArgs {
                code: project.code.clone(),
                path: root.clone(),
                namespace: namespace.code.clone(),
                limit_files: None,
                paths_file: None,
                skip_embeddings: true,
                preserve_namespace_documents: true,
                incremental: true,
            };

            let seeded = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(seeded.files_indexed, 1);
            fs::remove_file(&original_path)?;
            fs::write(
                source_dir.join("a.rs"),
                format!(
                    "pub fn alpha() -> usize {{ 2 }}\n{}",
                    "// large file padding\n".repeat(80)
                ),
            )?;
            fs::write(source_dir.join("b.rs"), "pub fn beta() -> usize { 3 }\n")?;

            let snapshot = build_code_index_snapshot(&cfg, &mut db, &args).await?;
            assert_eq!(snapshot.changed_paths.len(), 2);
            // Round-trip the immutable inventory to model a worker restart between batches.
            let snapshot: CodeIndexSnapshot =
                serde_json::from_slice(&serde_json::to_vec(&snapshot)?)?;
            let (partial, pending, consumed, isolated_large_file) =
                index_project_snapshot_batch(&cfg, &mut db, &args, 1, &snapshot, 0).await?;
            assert_eq!(partial.files_indexed, 1);
            assert_eq!(pending, 1);
            assert_eq!(consumed, 1);
            assert!(!isolated_large_file);
            let small_file_indexed: i64 = db
            .query_one(
                "SELECT count(*) FROM ami.code_documents WHERE namespace_id = $1 AND relative_path = $2",
                &[&namespace.namespace_id, &"src/b.rs"],
            )
            .await?
            .get(0);
            let large_file_indexed: i64 = db
            .query_one(
                "SELECT count(*) FROM ami.code_documents WHERE namespace_id = $1 AND relative_path = $2",
                &[&namespace.namespace_id, &"src/a.rs"],
            )
            .await?
            .get(0);
            assert_eq!(
                small_file_indexed, 1,
                "small changed files get the first automatic batch slot"
            );
            assert_eq!(
                large_file_indexed, 0,
                "large changed files are deferred to a later pass"
            );
            let stale_after_partial: i64 = db
            .query_one(
                "SELECT count(*) FROM ami.code_documents WHERE namespace_id = $1 AND relative_path = $2",
                &[&namespace.namespace_id, &"src/main.rs"],
            )
            .await?
            .get(0);
            assert_eq!(
                stale_after_partial, 1,
                "partial batches must not delete stale documents before all changed files are indexed"
            );

            let (final_batch, pending, consumed, isolated_large_file) =
                index_project_snapshot_batch(&cfg, &mut db, &args, 1, &snapshot, 1).await?;
            assert_eq!(final_batch.files_indexed, 1);
            assert_eq!(pending, 0);
            assert_eq!(consumed, 1);
            assert!(!isolated_large_file);
            let stale_after_final: i64 = db
            .query_one(
                "SELECT count(*) FROM ami.code_documents WHERE namespace_id = $1 AND relative_path = $2",
                &[&namespace.namespace_id, &"src/main.rs"],
            )
            .await?
            .get(0);
            assert_eq!(
                stale_after_final, 0,
                "the final batch must reconcile stale documents once the source inventory is complete"
            );

            fs::remove_dir_all(&root)?;
            Ok(())
        }

        #[tokio::test]
        #[ignore = "requires disposable PostgreSQL amai_test, local disposable Qdrant and cached jina_base_code model"]
        async fn manual_full_incremental_index_batches_and_publishes_real_vectors() -> Result<()> {
            let _cleanup_env_lock = INDEXER_CLEANUP_QUEUE_ENV_LOCK
                .get_or_init(|| tokio::sync::Mutex::new(()))
                .lock()
                .await;
            let _test_env = configure_disposable_postgres_test_env()?;
            crate::indexer::INDEXER_SOURCE_DRIFT_AFTER_QDRANT_STAGING_ARMED
                .store(false, AtomicOrdering::SeqCst);
            let test_dsn = std::env::var("AMAI_TEST_POSTGRES_DSN")?;
            let test_qdrant_url = std::env::var("AMAI_TEST_QDRANT_URL")
                .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
            validate_disposable_point_id_test_targets(&test_dsn, &test_qdrant_url)?;
            let test_qdrant_key = std::env::var("AMAI_TEST_QDRANT_API_KEY").ok();
            let _test_qdrant_url = ScopedEnvVar::set("AMI_QDRANT_URL", &test_qdrant_url);
            let _test_qdrant_key = test_qdrant_key
                .as_deref()
                .map(|key| ScopedEnvVar::set("AMI_QDRANT_API_KEY", key))
                .unwrap_or_else(|| ScopedEnvVar::remove("AMI_QDRANT_API_KEY"));
            let _test_qdrant_auth_required = ScopedEnvVar::set("AMI_REQUIRE_QDRANT_API_KEY", "0");
            let cfg = AppConfig::from_env()?;
            let mut db = postgres::connect_admin(&cfg).await?;
            postgres::bootstrap_schema(&db, &cfg).await?;
            let qdrant_client = qdrant::connect(&cfg)?;
            // This ignored end-to-end lifecycle proof must be independently
            // runnable against a fresh disposable Qdrant, not rely on another
            // test having bootstrapped its collection/alias first.
            qdrant::bootstrap_collections(&qdrant_client, &cfg, &mut db).await?;
            let suffix = Uuid::new_v4();
            let root = std::env::temp_dir().join(format!("amai-manual-vector-index-{suffix}"));
            let _cleanup_queue_env = ScopedCleanupQueueEnv::set(&root.join("cleanup-queue"));
            let source_dir = root.join("src");
            fs::create_dir_all(&source_dir)?;
            for index in 0..7 {
                fs::write(
                    source_dir.join(format!("vector_{index:02}.rs")),
                    format!("pub fn vector_fixture_{index}() -> usize {{ {index} }}\n"),
                )?;
            }
            #[cfg(unix)]
            let outside_source = root.with_extension("outside.rs");
            #[cfg(unix)]
            {
                fs::write(
                    &outside_source,
                    "pub fn outside_fixture() -> usize { 99 }\n",
                )?;
                std::os::unix::fs::symlink(&outside_source, source_dir.join("symlinked.rs"))?;
            }
            let project_code = format!("auto-index-vector-{suffix}");
            let project = postgres::upsert_project(
                &db,
                &project_code,
                &project_code,
                &root.display().to_string(),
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
            let args = crate::cli::IndexProjectArgs {
                code: project.code.clone(),
                path: root.clone(),
                namespace: namespace.code.clone(),
                limit_files: None,
                paths_file: None,
                skip_embeddings: false,
                preserve_namespace_documents: true,
                incremental: true,
            };
            let stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(
                stats.files_indexed, 7,
                "all seven files must cross the two manual batches"
            );
            assert!(stats.vector_points_written > 0);
            assert_eq!(stats.vector_points_written, stats.chunks_written);
            let persisted_points: i64 = db
            .query_one(
                "SELECT count(*) FROM ami.code_chunks WHERE namespace_id = $1 AND qdrant_point_id IS NOT NULL",
                &[&namespace.namespace_id],
            )
            .await?
            .get(0);
            assert_eq!(persisted_points as usize, stats.vector_points_written);

            let mut document_ids = Vec::new();
            for index in 0..7 {
                document_ids.push(
                    assert_document_qdrant_matches_postgres(
                        &db,
                        &qdrant_client,
                        &cfg,
                        &project,
                        &namespace,
                        &format!("src/vector_{index:02}.rs"),
                    )
                    .await?,
                );
            }
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            // Measure the manual single-file source-to-searchable contour with one
            // retained CodeEmbedderSlot. This deliberately excludes observer queue
            // delay and cold model startup; the finish boundary is a semantic Qdrant
            // query that returns a point still owned by the committed PostgreSQL row.
            const TIME_TO_VISIBLE_SAMPLES: usize = 100;
            // Keep the explicit-path manifest outside the source tree so later full-inventory
            // oracles do not treat this benchmark control file as an eighth indexed source.
            let time_to_visible_paths = root.with_extension("source-to-visible-paths.txt");
            fs::write(&time_to_visible_paths, "src/vector_00.rs\n")?;
            let time_to_visible_args = crate::cli::IndexProjectArgs {
                code: project.code.clone(),
                path: root.clone(),
                namespace: namespace.code.clone(),
                limit_files: None,
                paths_file: Some(time_to_visible_paths.clone()),
                skip_embeddings: false,
                preserve_namespace_documents: true,
                incremental: true,
            };
            let mut time_to_visible_embedder = crate::indexer::CodeEmbedderSlot::default();

            // The warmup pass initializes the actual production Jina execution path;
            // it is not counted among the measured revisions.
            let warmup_revision = 10_000_000u64;
            let warmup_content =
                format!("pub fn vector_fixture_0() -> usize {{ {warmup_revision:08} }}\n");
            fs::write(source_dir.join("vector_00.rs"), &warmup_content)?;
            fs::File::open(source_dir.join("vector_00.rs"))?.sync_all()?;
            let (warmup_stats, _, _) = crate::indexer::index_project_batched_with_embedder_slot(
                &cfg,
                &mut db,
                &time_to_visible_args,
                1,
                &mut time_to_visible_embedder,
            )
            .await?;
            anyhow::ensure!(
                warmup_stats.files_indexed == 1
                    && warmup_stats.chunks_written > 0
                    && warmup_stats.vector_points_written > 0,
                "time-to-visible warmup must publish one real embedded file: {warmup_stats:?}"
            );

            let time_to_visible_source_bytes = warmup_content.len();
            let mut time_to_visible_samples_us = Vec::with_capacity(TIME_TO_VISIBLE_SAMPLES);
            let mut time_to_visible_csv = String::from(
                "sample,revision,source_sha256,source_bytes,chunks,vectors,indexer_elapsed_ms,visible_elapsed_us,search_hits,live_pg_points\n",
            );
            for sample_index in 0..TIME_TO_VISIBLE_SAMPLES {
                let revision = warmup_revision + sample_index as u64 + 1;
                let revision_content =
                    format!("pub fn vector_fixture_0() -> usize {{ {revision:08} }}\n");
                fs::write(source_dir.join("vector_00.rs"), &revision_content)?;
                fs::File::open(source_dir.join("vector_00.rs"))?.sync_all()?;
                let expected_sha256 = hex_sha256(revision_content.as_bytes());
                let visible_started = Instant::now();
                let (sample_stats, _, _) =
                    crate::indexer::index_project_batched_with_embedder_slot(
                        &cfg,
                        &mut db,
                        &time_to_visible_args,
                        1,
                        &mut time_to_visible_embedder,
                    )
                    .await?;
                anyhow::ensure!(
                    sample_stats.files_indexed == 1
                        && sample_stats.chunks_written > 0
                        && sample_stats.vector_points_written > 0,
                    "time-to-visible sample {sample_index} did not publish exactly one changed source with real vectors: {sample_stats:?}"
                );

                let measured_document_id = get_document_id_for_namespace_relative_path(
                    &db,
                    namespace.namespace_id,
                    "src/vector_00.rs",
                )
                .await?
                .context("time-to-visible sample lost its canonical PostgreSQL document")?;
                let document_row = db
                    .query_one(
                        "SELECT file_sha256, byte_count FROM ami.code_documents WHERE document_id = $1",
                        &[&measured_document_id],
                    )
                    .await?;
                let persisted_sha256: String = document_row.get(0);
                let persisted_source_bytes: i64 = document_row.get(1);
                anyhow::ensure!(
                    persisted_sha256 == expected_sha256
                        && persisted_source_bytes == revision_content.len() as i64,
                    "time-to-visible sample {sample_index} reached a different PostgreSQL source revision"
                );

                let live_point_ids = postgres::list_document_qdrant_point_ids(
                    &db,
                    project.project_id,
                    namespace.namespace_id,
                    measured_document_id,
                    &cfg.qdrant_alias_code,
                )
                .await?;
                anyhow::ensure!(
                    !live_point_ids.is_empty(),
                    "time-to-visible sample {sample_index} has no PostgreSQL-owned Qdrant point IDs"
                );
                let live_point_id_set = live_point_ids.iter().copied().collect::<BTreeSet<_>>();
                let visible_document_points = qdrant::snapshot_document_points_for_tests(
                    &qdrant_client,
                    &cfg.qdrant_alias_code,
                    project.project_id,
                    &project.code,
                    namespace.namespace_id,
                    &namespace.code,
                    measured_document_id,
                )
                .await?;
                let snapshot_point_id_set = visible_document_points
                    .iter()
                    .map(|point| point.point_id)
                    .collect::<BTreeSet<_>>();
                anyhow::ensure!(
                    snapshot_point_id_set == live_point_id_set,
                    "time-to-visible sample {sample_index} Qdrant point IDs disagree with canonical PostgreSQL ownership"
                );
                let query_vector = visible_document_points
                    .first()
                    .context("time-to-visible sample has no Qdrant vector for its semantic canary")?
                    .vector
                    .clone();
                let search_results = qdrant::search_namespace_points(
                    &qdrant_client,
                    &cfg.qdrant_alias_code,
                    query_vector,
                    project.project_id,
                    &project.code,
                    namespace.namespace_id,
                    &namespace.code,
                    64,
                )
                .await?;
                let search_point_ids = search_results
                    .into_iter()
                    .filter_map(|point| point.id.and_then(|id| id.point_id_options))
                    .map(|point_id| match point_id {
                        qdrant_client::qdrant::point_id::PointIdOptions::Uuid(value) => {
                            Uuid::parse_str(&value).map_err(Into::into)
                        }
                        qdrant_client::qdrant::point_id::PointIdOptions::Num(value) => {
                            Err(anyhow!(
                                "unexpected numeric Qdrant point ID {value} in semantic canary"
                            ))
                        }
                    })
                    .collect::<Result<BTreeSet<_>>>()?;
                anyhow::ensure!(
                    search_point_ids
                        .iter()
                        .any(|point_id| live_point_id_set.contains(point_id)),
                    "time-to-visible sample {sample_index} semantic search did not return any point owned by the current PostgreSQL generation"
                );
                let visible_elapsed_us = visible_started.elapsed().as_micros();
                time_to_visible_samples_us.push(visible_elapsed_us);
                time_to_visible_csv.push_str(&format!(
                    "{sample_index},{revision},{persisted_sha256},{persisted_source_bytes},{},{},{},{visible_elapsed_us},{},{}\n",
                    sample_stats.chunks_written,
                    sample_stats.vector_points_written,
                    sample_stats.elapsed_ms,
                    search_point_ids.len(),
                    live_point_ids.len()
                ));
            }
            time_to_visible_samples_us.sort_unstable();
            let percentile_us = |percentile: f64| -> u128 {
                let rank = ((time_to_visible_samples_us.len() as f64 * percentile).ceil() as usize)
                    .saturating_sub(1)
                    .min(time_to_visible_samples_us.len().saturating_sub(1));
                time_to_visible_samples_us
                    .get(rank)
                    .copied()
                    .unwrap_or_default()
            };
            let time_to_visible_artifact_dir =
                PathBuf::from(std::env::var("AMAI_TEST_POINT_ID_ARTIFACT_DIR").context(
                    "AMAI_TEST_POINT_ID_ARTIFACT_DIR is required for source-to-visible evidence",
                )?)
                .join("source-to-searchable-visible");
            fs::create_dir_all(&time_to_visible_artifact_dir)?;
            fs::write(
                time_to_visible_artifact_dir.join("raw-samples.csv"),
                time_to_visible_csv,
            )?;
            let time_to_visible_summary = json!({
                "artifact_version": "amai_manual_incremental_source_to_searchable_visible_v1",
                "profile": "manual_single_file_incremental_warm_jina",
                "sample_count": TIME_TO_VISIBLE_SAMPLES,
                "warmup_samples_excluded": 1,
                "project_code": project.code,
                "namespace_code": namespace.code,
                "relative_path": "src/vector_00.rs",
                "model": cfg.code_embed_model,
                "embedding_dimension": cfg.qdrant_code_dim,
                "concurrency": 1,
                "max_files_per_pass": 1,
                "source_bytes_per_sample": time_to_visible_source_bytes,
                "start_event": "source revision written and fsynced immediately before index_project_batched_with_embedder_slot",
                "end_event": "Qdrant semantic search using one stored current-generation vector as a self-query returns at least one point ID in the current PostgreSQL-owned document generation",
                "query_kind": "stored_current_generation_vector_self_query_canary",
                "measurement_includes": [
                    "explicit-path source selection",
                    "source read and SHA-256",
                    "parse and chunk",
                    "warm Jina embedding",
                    "Qdrant staged insert and readback",
                    "PostgreSQL pointer publication and commit",
                    "ordered stale-point pruning",
                    "semantic Qdrant search visibility verification"
                ],
                "measurement_excludes": [
                    "automatic filesystem observer and maintenance queue delay",
                    "cross-project scheduling/fairness wait",
                    "cold model/session initialization",
                    "concurrent writers or competing query load",
                    "production hardware and production service capacity"
                ],
                "queue_age_measured": false,
                "latency_unit": "milliseconds",
                "percentile_method": "nearest_rank",
                "p50_ms": percentile_us(0.50) as f64 / 1000.0,
                "p95_ms": percentile_us(0.95) as f64 / 1000.0,
                "p99_ms": percentile_us(0.99) as f64 / 1000.0,
                "max_ms": time_to_visible_samples_us.last().copied().unwrap_or_default() as f64 / 1000.0,
                "latency_maturity": false,
                "maturity_boundary": "manual warmed single-file API profile with a stored-vector self-query canary only; not a natural-language query relevance benchmark, automatic observer-to-searchable SLA or queue-age baseline"
            });
            fs::write(
                time_to_visible_artifact_dir.join("summary.json"),
                serde_json::to_vec_pretty(&time_to_visible_summary)?,
            )?;
            fs::remove_file(&time_to_visible_paths)?;

            // Mutate a same-size source revision after Qdrant staging but before PostgreSQL
            // publication. The old canonical PG generation and its Qdrant points must survive;
            // staged points must be compensated, then the next pass must publish the latest bytes.
            let original_file_sha256: String = db
                .query_one(
                    "SELECT file_sha256 FROM ami.code_documents WHERE document_id = $1",
                    &[&document_ids[0]],
                )
                .await?
                .get(0);
            let drift_source_path = fs::canonicalize(source_dir.join("vector_00.rs"))?;
            fs::write(
                &drift_source_path,
                "pub fn vector_fixture_0() -> usize { 1 }\n",
            )?;
            let _drift_target = ScopedEnvVar::set(
                "AMAI_TEST_SOURCE_DRIFT_AFTER_QDRANT_STAGING_PATH",
                &drift_source_path.display().to_string(),
            );
            crate::indexer::INDEXER_SOURCE_DRIFT_AFTER_QDRANT_STAGING_ARMED
                .store(true, AtomicOrdering::SeqCst);
            let drift_error = index_project(&cfg, &mut db, &args).await.expect_err(
                "same-size source drift after Qdrant staging must block PostgreSQL publication",
            );
            anyhow::ensure!(
                drift_error
                    .downcast_ref::<super::SourceRevisionChanged>()
                    .is_some(),
                "post-staging source drift must be classified as SourceRevisionChanged: {drift_error:#}"
            );
            anyhow::ensure!(
                !crate::indexer::INDEXER_SOURCE_DRIFT_AFTER_QDRANT_STAGING_ARMED
                    .load(AtomicOrdering::SeqCst),
                "the one-shot post-staging mutation hook must be consumed by the target file"
            );
            let hash_after_rejected_publication: String = db
                .query_one(
                    "SELECT file_sha256 FROM ami.code_documents WHERE document_id = $1",
                    &[&document_ids[0]],
                )
                .await?
                .get(0);
            assert_eq!(
                hash_after_rejected_publication, original_file_sha256,
                "PostgreSQL must retain the prior canonical file revision"
            );
            assert_eq!(
                assert_document_qdrant_matches_postgres(
                    &db,
                    &qdrant_client,
                    &cfg,
                    &project,
                    &namespace,
                    "src/vector_00.rs",
                )
                .await?,
                document_ids[0],
                "the prior document identity and point generation must remain canonical"
            );
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            let cleanup_marker_count = fs::read_dir(qdrant_orphan_cleanup_queue_dir(&root))?
                .filter_map(std::result::Result::ok)
                .filter(|entry| {
                    entry.path().extension().and_then(|value| value.to_str()) == Some("json")
                })
                .count();
            assert_eq!(
                cleanup_marker_count, 0,
                "successful compensation must remove the durable marker for staged points"
            );
            drop(_drift_target);

            let recovered_drift_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(recovered_drift_stats.files_indexed, 1);
            assert!(recovered_drift_stats.vector_points_written > 0);
            let recovered_document_id = assert_document_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                "src/vector_00.rs",
            )
            .await?;
            assert_eq!(recovered_document_id, document_ids[0]);
            let recovered_file_sha256: String = db
                .query_one(
                    "SELECT file_sha256 FROM ami.code_documents WHERE document_id = $1",
                    &[&document_ids[0]],
                )
                .await?
                .get(0);
            assert_ne!(
                recovered_file_sha256, original_file_sha256,
                "the retry must publish the latest source bytes"
            );
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            // A point with no owner payload must be invisible to the namespace-filtered
            // scroll but still fail the collection-wide oracle. Always remove the injected
            // point before propagating the expected oracle error.
            let sample_point = qdrant::snapshot_document_points_for_tests(
                &qdrant_client,
                &cfg.qdrant_alias_code,
                project.project_id,
                &project.code,
                namespace.namespace_id,
                &namespace.code,
                document_ids[0],
            )
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| anyhow!("the first fixture document must have a Qdrant point"))?;
            let orphan_point_id = Uuid::new_v4();
            let orphan_payload: qdrant_client::Payload = json!({}).try_into()?;
            qdrant_client
                .upsert_points(
                    qdrant_client::qdrant::UpsertPointsBuilder::new(
                        &cfg.qdrant_alias_code,
                        vec![qdrant_client::qdrant::PointStruct::new(
                            orphan_point_id.to_string(),
                            sample_point.vector,
                            orphan_payload,
                        )],
                    )
                    .wait(true),
                )
                .await?;
            let orphan_oracle_result = assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await;
            qdrant_client
                .delete_points(
                    qdrant_client::qdrant::DeletePointsBuilder::new(&cfg.qdrant_alias_code)
                        .points(vec![qdrant_client::qdrant::PointId::from(
                            qdrant_client::qdrant::point_id::PointIdOptions::Uuid(
                                orphan_point_id.to_string(),
                            ),
                        )])
                        .wait(true),
                )
                .await?;
            let orphan_error = orphan_oracle_result.expect_err(
                "the collection-wide oracle must reject a Qdrant point without owner payload",
            );
            anyhow::ensure!(
                format!("{orphan_error:#}").contains("collection-wide"),
                "the unowned Qdrant point must be rejected by the collection-wide comparison: {orphan_error:#}"
            );
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            #[cfg(unix)]
            anyhow::ensure!(
                get_document_id_for_namespace_relative_path(
                    &db,
                    namespace.namespace_id,
                    "src/symlinked.rs",
                )
                .await?
                .is_none(),
                "a symlinked source must not enter PostgreSQL or Qdrant inventory"
            );

            // A registered-root relocation is an explicit project metadata change.
            // The old root must fail closed until callers use the newly registered root;
            // no cross-root source or vector mutation is permitted. Capture the canonical
            // content hash so the relocation assertions prove root identity alone triggers work.
            let original_root_file_sha256: String = db
            .query_one(
                "SELECT file_sha256 FROM ami.code_documents WHERE namespace_id = $1 AND relative_path = $2",
                &[&namespace.namespace_id, &"src/vector_00.rs"],
            )
            .await?
            .get(0);
            let alternate_root = root.with_extension("relocated");
            fs::create_dir_all(&alternate_root)?;
            let root_update_db = postgres::connect_admin(&cfg).await?;
            root_update_db
                .batch_execute("SET lock_timeout = '100ms'")
                .await?;

            // The publication transaction holds FOR SHARE on the project row.
            // A concurrent registered-root update must wait rather than move the
            // project binding underneath a document commit.
            let publication_guard = db.transaction().await?;
            postgres::lock_project_repo_root_for_index_mutation(
                &publication_guard,
                project.project_id,
                &project.repo_root,
            )
            .await?;
            let blocked_root_update = postgres::upsert_project(
                &root_update_db,
                &project_code,
                &project_code,
                &alternate_root.display().to_string(),
                None,
                "default",
                "project_shared",
                &cfg.default_retrieval_mode,
            )
            .await
            .expect_err("a project-root update must wait for an in-flight publication lock");
            anyhow::ensure!(
                format!("{blocked_root_update:#}").contains("lock timeout"),
                "the root update should be blocked specifically by the publication row lock: {blocked_root_update:#}"
            );
            publication_guard.commit().await?;
            let project_after_blocked_update =
                postgres::get_project_by_code(&db, &project_code).await?;
            assert_eq!(
                project_after_blocked_update.repo_root, project.repo_root,
                "a timed-out concurrent root update must leave the registered root unchanged"
            );

            let relocated_project = postgres::upsert_project(
                &root_update_db,
                &project_code,
                &project_code,
                &alternate_root.display().to_string(),
                None,
                "default",
                "project_shared",
                &cfg.default_retrieval_mode,
            )
            .await?;
            assert_eq!(relocated_project.project_id, project.project_id);
            let stale_publication_guard = db.transaction().await?;
            let stale_publication_error = postgres::lock_project_repo_root_for_index_mutation(
                &stale_publication_guard,
                project.project_id,
                &project.repo_root,
            )
            .await
            .expect_err("a stale document root must be rejected after project relocation");
            anyhow::ensure!(
                format!("{stale_publication_error:#}").contains("registered project root changed"),
                "stale publication should report the registered-root mismatch: {stale_publication_error:#}"
            );
            stale_publication_guard.rollback().await?;
            let root_mismatch = index_project(&cfg, &mut db, &args).await.expect_err(
                "the old root must be rejected after the registered project root moves",
            );
            anyhow::ensure!(
                format!("{root_mismatch:#}").contains("does not match registered project root"),
                "root relocation should fail with an explicit registered-root mismatch: {root_mismatch:#}"
            );
            let unchanged_after_rejected_root: String = db
                .query_one(
                    "SELECT repo_root FROM ami.code_documents WHERE document_id = $1",
                    &[&document_ids[0]],
                )
                .await?
                .get(0);
            assert_eq!(
                unchanged_after_rejected_root,
                root.display().to_string(),
                "the rejected old-root invocation must not rewrite PostgreSQL document identity"
            );
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;
            let relocated_source_dir = alternate_root.join("src");
            fs::create_dir_all(&relocated_source_dir)?;
            // Deliberately omit the final source file: root relocation must also
            // retire documents that do not exist under the newly registered root.
            for index in 0..6 {
                let file_name = format!("vector_{index:02}.rs");
                fs::copy(
                    source_dir.join(&file_name),
                    relocated_source_dir.join(file_name),
                )?;
            }
            let relocated_args = crate::cli::IndexProjectArgs {
                code: args.code.clone(),
                path: alternate_root.clone(),
                namespace: args.namespace.clone(),
                limit_files: None,
                paths_file: None,
                skip_embeddings: args.skip_embeddings,
                preserve_namespace_documents: args.preserve_namespace_documents,
                incremental: args.incremental,
            };
            let relocated_stats = index_project(&cfg, &mut db, &relocated_args).await?;
            assert_eq!(
                relocated_stats.files_indexed, 6,
                "same relative paths and hashes at a new registered root must refresh stored root metadata and Qdrant payloads"
            );
            assert!(
                get_document_id_for_namespace_relative_path(
                    &db,
                    namespace.namespace_id,
                    "src/vector_06.rs",
                )
                .await?
                .is_none(),
                "a source absent from the relocated root must be retired"
            );
            assert_document_qdrant_points_absent(
                &qdrant_client,
                &cfg,
                &relocated_project,
                &namespace,
                document_ids[6],
            )
            .await?;
            assert_eq!(
                assert_document_qdrant_matches_postgres(
                    &db,
                    &qdrant_client,
                    &cfg,
                    &relocated_project,
                    &namespace,
                    "src/vector_00.rs",
                )
                .await?,
                document_ids[0],
                "root relocation must preserve the document identity for an unchanged relative path"
            );
            let relocated_root_text = alternate_root.display().to_string();
            let relocated_absolute_path = alternate_root
                .join("src/vector_00.rs")
                .display()
                .to_string();
            let relocated_metadata = db
            .query_one(
                "SELECT repo_root, absolute_path, file_sha256 FROM ami.code_documents WHERE namespace_id = $1 AND relative_path = $2",
                &[&namespace.namespace_id, &"src/vector_00.rs"],
            )
            .await?;
            let stored_relocated_root: String = relocated_metadata.get(0);
            let stored_relocated_absolute_path: String = relocated_metadata.get(1);
            let relocated_file_sha256: String = relocated_metadata.get(2);
            assert_eq!(stored_relocated_root, relocated_root_text);
            assert_eq!(stored_relocated_absolute_path, relocated_absolute_path);
            assert_eq!(
                relocated_file_sha256, original_root_file_sha256,
                "root relocation must trigger reindexing even when the source SHA is unchanged"
            );
            for index in 0..6 {
                let document_id = document_ids[index];
                let relative_path = format!("src/vector_{index:02}.rs");
                let absolute_path = alternate_root.join(&relative_path).display().to_string();
                let stored_sha256: String = db
                    .query_one(
                        "SELECT file_sha256 FROM ami.code_documents WHERE document_id = $1",
                        &[&document_id],
                    )
                    .await?
                    .get(0);
                let points = qdrant::snapshot_document_points_for_tests(
                    &qdrant_client,
                    &cfg.qdrant_alias_code,
                    relocated_project.project_id,
                    &relocated_project.code,
                    namespace.namespace_id,
                    &namespace.code,
                    document_id,
                )
                .await?;
                anyhow::ensure!(!points.is_empty());
                for point in points {
                    assert_eq!(
                        point
                            .payload
                            .get("repo_root")
                            .and_then(|value| value.as_str()),
                        Some(relocated_root_text.as_str()),
                        "every Qdrant payload must follow the registered root"
                    );
                    assert_eq!(
                        point
                            .payload
                            .get("relative_path")
                            .and_then(|value| value.as_str()),
                        Some(relative_path.as_str()),
                        "every Qdrant payload must preserve the relative source identity"
                    );
                    assert_eq!(
                        point
                            .payload
                            .get("absolute_path")
                            .and_then(|value| value.as_str()),
                        Some(absolute_path.as_str()),
                        "every Qdrant payload must use the relocated absolute source path"
                    );
                    assert_eq!(
                        point
                            .payload
                            .get("file_sha256")
                            .and_then(|value| value.as_str()),
                        Some(stored_sha256.as_str()),
                        "every Qdrant payload must retain the PostgreSQL source revision"
                    );
                }
            }
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &relocated_project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &relocated_project,
                &namespace,
                &alternate_root,
            )
            .await?;

            // A stale cleanup pass captured under the old root must not delete a
            // same-relative-path document that has already been refreshed for the
            // newly registered root.
            let old_root_index = fs::canonicalize(&root)?;
            let old_root_policy_sha256 = load_code_index_path_policy(&old_root_index)?.sha256;
            let old_root_source_path = old_root_index.join("src/vector_00.rs");
            let old_root_source_bytes = fs::read(&old_root_source_path)?;
            let edge_cache_path = edge_cache::ensure(&cfg.edge_cache_path)?;
            let relocated_file_size = fs::metadata(alternate_root.join("src/vector_00.rs"))?.len();

            // A cache-repair candidate captured from the old root must not write
            // after the project registration has moved to the relocated root.
            edge_cache::delete_document(
                &edge_cache_path,
                &relocated_project.code,
                &namespace.code,
                "src/vector_00.rs",
            )?;
            let stale_cache_repair_error =
                repair_edge_cache_document_if_revision_mismatch_under_registered_root(
                    &mut db,
                    relocated_project.project_id,
                    &root.display().to_string(),
                    &edge_cache_path,
                    &old_root_index,
                    &old_root_source_path,
                    &relocated_project.code,
                    &namespace.code,
                    "src/vector_00.rs",
                    &original_root_file_sha256,
                    fs::metadata(&old_root_source_path)?.len(),
                    &old_root_policy_sha256,
                )
                .await
                .expect_err("old-root Edge Cache repair must fail after project relocation");
            anyhow::ensure!(
                format!("{stale_cache_repair_error:#}").contains("registered project root changed"),
                "old-root cache repair should fail on the registered-root guard: {stale_cache_repair_error:#}"
            );
            assert!(
                !edge_cache::document_revision_matches(
                    &edge_cache_path,
                    &relocated_project.code,
                    &namespace.code,
                    "src/vector_00.rs",
                    &relocated_file_sha256,
                )?,
                "rejected old-root cache repair must not recreate an Edge Cache row"
            );

            let relocated_policy_sha256 = load_code_index_path_policy(&alternate_root)?.sha256;
            assert!(
                repair_edge_cache_document_if_revision_mismatch_under_registered_root(
                    &mut db,
                    relocated_project.project_id,
                    &relocated_root_text,
                    &edge_cache_path,
                    &alternate_root,
                    &alternate_root.join("src/vector_00.rs"),
                    &relocated_project.code,
                    &namespace.code,
                    "src/vector_00.rs",
                    &relocated_file_sha256,
                    relocated_file_size,
                    &relocated_policy_sha256,
                )
                .await?,
                "cache repair under the currently registered root must succeed"
            );
            assert!(edge_cache::document_revision_matches(
                &edge_cache_path,
                &relocated_project.code,
                &namespace.code,
                "src/vector_00.rs",
                &relocated_file_sha256,
            )?);

            // A policy revision change after selection must also fail closed before
            // an unchanged-source cache repair can publish an excluded path.
            edge_cache::delete_document(
                &edge_cache_path,
                &relocated_project.code,
                &namespace.code,
                "src/vector_00.rs",
            )?;
            let relocated_policy_path = alternate_root.join(CODE_INDEX_PATH_POLICY_FILE);
            fs::write(&relocated_policy_path, "src/vector_00.rs\n")?;
            let stale_policy_cache_repair_error =
                repair_edge_cache_document_if_revision_mismatch_under_registered_root(
                    &mut db,
                    relocated_project.project_id,
                    &relocated_root_text,
                    &edge_cache_path,
                    &alternate_root,
                    &alternate_root.join("src/vector_00.rs"),
                    &relocated_project.code,
                    &namespace.code,
                    "src/vector_00.rs",
                    &relocated_file_sha256,
                    relocated_file_size,
                    &relocated_policy_sha256,
                )
                .await
                .expect_err("cache repair must reject a changed path-selection policy");
            assert!(
                stale_policy_cache_repair_error
                    .downcast_ref::<SourcePathPolicyChanged>()
                    .is_some(),
                "policy drift should be classified as recoverable source-policy change: {stale_policy_cache_repair_error:#}"
            );
            assert!(
                !edge_cache::document_revision_matches(
                    &edge_cache_path,
                    &relocated_project.code,
                    &namespace.code,
                    "src/vector_00.rs",
                    &relocated_file_sha256,
                )?,
                "policy-rejected cache repair must not recreate an Edge Cache row"
            );
            fs::remove_file(&relocated_policy_path)?;
            let restored_policy_sha256 = load_code_index_path_policy(&alternate_root)?.sha256;
            assert!(
                repair_edge_cache_document_if_revision_mismatch_under_registered_root(
                    &mut db,
                    relocated_project.project_id,
                    &relocated_root_text,
                    &edge_cache_path,
                    &alternate_root,
                    &alternate_root.join("src/vector_00.rs"),
                    &relocated_project.code,
                    &namespace.code,
                    "src/vector_00.rs",
                    &relocated_file_sha256,
                    relocated_file_size,
                    &restored_policy_sha256,
                )
                .await?,
                "cache repair must recover after the policy returns to an indexable state"
            );
            assert!(edge_cache::document_revision_matches(
                &edge_cache_path,
                &relocated_project.code,
                &namespace.code,
                "src/vector_00.rs",
                &relocated_file_sha256,
            )?);

            fs::remove_file(&old_root_source_path)?;
            let relocated_document_id = get_document_id_for_namespace_relative_path(
                &db,
                namespace.namespace_id,
                "src/vector_00.rs",
            )
            .await?
            .expect("relocated source must retain its document identity");
            assert_eq!(relocated_document_id, document_ids[0]);
            let cleanup_marker_count_before = fs::read_dir(qdrant_orphan_cleanup_queue_dir(&root))?
                .filter_map(std::result::Result::ok)
                .filter(|entry| {
                    entry.path().extension().and_then(|value| value.to_str()) == Some("json")
                })
                .count();
            let stale_cleanup_ctx = StaleDocumentCleanupCtx {
                index_root: old_root_index.clone(),
                project_id: relocated_project.project_id,
                namespace_id: namespace.namespace_id,
                project_code: relocated_project.code.clone(),
                namespace_code: namespace.code.clone(),
                document_id: relocated_document_id,
                relative_path: "src/vector_00.rs".to_string(),
                qdrant_client: Some(qdrant_client.clone()),
                qdrant_alias_code: cfg.qdrant_alias_code.clone(),
                qdrant_collection_code: cfg.qdrant_collection_code.clone(),
                path_policy_sha256: old_root_policy_sha256,
                edge_cache_path: edge_cache_path.clone(),
            };
            let stale_cleanup_error = postgres::with_postgres_advisory_lock_mut(
                &mut db,
                document_index_advisory_lock_key(namespace.namespace_id, "src/vector_00.rs"),
                "failed to acquire stale-cleanup test document lock",
                "failed to release stale-cleanup test document lock",
                move |db| Box::pin(remove_stale_document_under_lock(db, stale_cleanup_ctx)),
            )
            .await
            .expect_err("old-root stale cleanup must fail closed after project relocation");
            anyhow::ensure!(
                format!("{stale_cleanup_error:#}").contains("registered project root changed"),
                "stale cleanup should report the registered-root mismatch: {stale_cleanup_error:#}"
            );
            let preserved_relocated_root: String = db
                .query_one(
                    "SELECT repo_root FROM ami.code_documents WHERE document_id = $1",
                    &[&relocated_document_id],
                )
                .await?
                .get(0);
            assert_eq!(
                preserved_relocated_root, relocated_root_text,
                "old-root stale cleanup must not delete or rewrite the new-root PostgreSQL document"
            );
            assert!(
                edge_cache::document_revision_matches(
                    &edge_cache_path,
                    &relocated_project.code,
                    &namespace.code,
                    "src/vector_00.rs",
                    &relocated_file_sha256,
                )?,
                "old-root stale cleanup must preserve the new-root Edge Cache revision"
            );
            assert_eq!(
                assert_document_qdrant_matches_postgres(
                    &db,
                    &qdrant_client,
                    &cfg,
                    &relocated_project,
                    &namespace,
                    "src/vector_00.rs",
                )
                .await?,
                relocated_document_id,
                "old-root stale cleanup must preserve the new-root Qdrant generation"
            );
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &relocated_project,
                &namespace,
            )
            .await?;
            let cleanup_marker_count_after = fs::read_dir(qdrant_orphan_cleanup_queue_dir(&root))?
                .filter_map(std::result::Result::ok)
                .filter(|entry| {
                    entry.path().extension().and_then(|value| value.to_str()) == Some("json")
                })
                .count();
            assert_eq!(
                cleanup_marker_count_after, cleanup_marker_count_before,
                "rejected old-root cleanup must not create a Qdrant cleanup marker"
            );
            fs::write(&old_root_source_path, old_root_source_bytes)?;

            let restored_project = postgres::upsert_project(
                &db,
                &project_code,
                &project_code,
                &root.display().to_string(),
                None,
                "default",
                "project_shared",
                &cfg.default_retrieval_mode,
            )
            .await?;
            assert_eq!(restored_project.project_id, project.project_id);
            let restored_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(
                restored_stats.files_indexed, 7,
                "returning to the prior registered root must refresh metadata back to that root"
            );
            assert_eq!(
                assert_document_qdrant_matches_postgres(
                    &db,
                    &qdrant_client,
                    &cfg,
                    &restored_project,
                    &namespace,
                    "src/vector_00.rs",
                )
                .await?,
                document_ids[0]
            );
            let root_restored_document_id = get_document_id_for_namespace_relative_path(
                &db,
                namespace.namespace_id,
                "src/vector_06.rs",
            )
            .await?
            .context("restoring the original root must republish vector_06.rs")?;
            assert_ne!(
                root_restored_document_id, document_ids[6],
                "a document retired by relocation must receive a fresh identity when restored"
            );
            assert_document_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &restored_project,
                &namespace,
                "src/vector_06.rs",
            )
            .await?;
            let restored_absolute_path = root.join("src/vector_00.rs").display().to_string();
            let restored_metadata = db
            .query_one(
                "SELECT repo_root, absolute_path FROM ami.code_documents WHERE namespace_id = $1 AND relative_path = $2",
                &[&namespace.namespace_id, &"src/vector_00.rs"],
            )
            .await?;
            let stored_restored_root: String = restored_metadata.get(0);
            let stored_restored_absolute_path: String = restored_metadata.get(1);
            assert_eq!(stored_restored_root, root.display().to_string());
            assert_eq!(stored_restored_absolute_path, restored_absolute_path);
            for index in 0..7 {
                let document_id = if index == 6 {
                    root_restored_document_id
                } else {
                    document_ids[index]
                };
                let relative_path = format!("src/vector_{index:02}.rs");
                let absolute_path = root.join(&relative_path).display().to_string();
                let stored_sha256: String = db
                    .query_one(
                        "SELECT file_sha256 FROM ami.code_documents WHERE document_id = $1",
                        &[&document_id],
                    )
                    .await?
                    .get(0);
                let points = qdrant::snapshot_document_points_for_tests(
                    &qdrant_client,
                    &cfg.qdrant_alias_code,
                    restored_project.project_id,
                    &restored_project.code,
                    namespace.namespace_id,
                    &namespace.code,
                    document_id,
                )
                .await?;
                anyhow::ensure!(!points.is_empty());
                for point in points {
                    assert_eq!(
                        point
                            .payload
                            .get("repo_root")
                            .and_then(|value| value.as_str()),
                        Some(root.display().to_string().as_str()),
                        "every Qdrant payload must follow the restored registered root"
                    );
                    assert_eq!(
                        point
                            .payload
                            .get("relative_path")
                            .and_then(|value| value.as_str()),
                        Some(relative_path.as_str()),
                        "every Qdrant payload must preserve the restored relative source identity"
                    );
                    assert_eq!(
                        point
                            .payload
                            .get("absolute_path")
                            .and_then(|value| value.as_str()),
                        Some(absolute_path.as_str()),
                        "every Qdrant payload must use the restored absolute source path"
                    );
                    assert_eq!(
                        point
                            .payload
                            .get("file_sha256")
                            .and_then(|value| value.as_str()),
                        Some(stored_sha256.as_str()),
                        "every Qdrant payload must retain the PostgreSQL source revision"
                    );
                }
            }
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &restored_project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &restored_project,
                &namespace,
                &root,
            )
            .await?;
            fs::remove_dir_all(&alternate_root)?;

            let original_deleted_content = fs::read(source_dir.join("vector_02.rs"))?;

            // Same-path content update: PostgreSQL pointers and Qdrant projection
            // must converge to the new generation without retaining old points.
            fs::write(
                source_dir.join("vector_00.rs"),
                "pub fn vector_fixture_0() -> usize { 1000 }\n",
            )?;
            let update_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(update_stats.files_indexed, 1);
            let updated_document_id = assert_document_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                "src/vector_00.rs",
            )
            .await?;
            assert_eq!(updated_document_id, document_ids[0]);
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            // Rename retires the old document identity and all of its Qdrant points.
            let old_renamed_document_id = document_ids[1];
            fs::rename(
                source_dir.join("vector_01.rs"),
                source_dir.join("renamed_01.rs"),
            )?;
            let rename_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(rename_stats.files_indexed, 1);
            assert!(
                get_document_id_for_namespace_relative_path(
                    &db,
                    namespace.namespace_id,
                    "src/vector_01.rs",
                )
                .await?
                .is_none()
            );
            assert_document_qdrant_points_absent(
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                old_renamed_document_id,
            )
            .await?;
            let renamed_document_id = assert_document_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                "src/renamed_01.rs",
            )
            .await?;
            assert_ne!(renamed_document_id, old_renamed_document_id);
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            // Delete removes the PostgreSQL document and its Qdrant projection.
            let deleted_document_id = document_ids[2];
            fs::remove_file(source_dir.join("vector_02.rs"))?;
            let delete_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(delete_stats.files_indexed, 0);
            assert!(
                get_document_id_for_namespace_relative_path(
                    &db,
                    namespace.namespace_id,
                    "src/vector_02.rs",
                )
                .await?
                .is_none()
            );
            assert_document_qdrant_points_absent(
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                deleted_document_id,
            )
            .await?;
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            // Copy creates a distinct document identity with independently owned points.
            fs::copy(
                source_dir.join("vector_03.rs"),
                source_dir.join("copied_03.rs"),
            )?;
            let copy_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(copy_stats.files_indexed, 1);
            let copied_document_id = assert_document_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                "src/copied_03.rs",
            )
            .await?;
            assert_ne!(copied_document_id, document_ids[3]);
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            // Restore after deletion must create a fresh document identity.
            fs::write(source_dir.join("vector_02.rs"), original_deleted_content)?;
            let restore_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(restore_stats.files_indexed, 1);
            let restored_document_id = assert_document_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                "src/vector_02.rs",
            )
            .await?;
            assert_ne!(restored_document_id, deleted_document_id);
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            // Case-only rename and directory move are both path identity changes.
            let old_case_document_id = document_ids[4];
            fs::rename(
                source_dir.join("vector_04.rs"),
                source_dir.join("VECTOR_04.rs"),
            )?;
            let case_rename_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(case_rename_stats.files_indexed, 1);
            assert_document_qdrant_points_absent(
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                old_case_document_id,
            )
            .await?;
            let case_document_id = assert_document_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                "src/VECTOR_04.rs",
            )
            .await?;
            assert_ne!(case_document_id, old_case_document_id);
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            let old_moved_document_id = document_ids[5];
            fs::create_dir_all(source_dir.join("nested"))?;
            fs::rename(
                source_dir.join("vector_05.rs"),
                source_dir.join("nested/moved_05.rs"),
            )?;
            let move_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(move_stats.files_indexed, 1);
            assert_document_qdrant_points_absent(
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                old_moved_document_id,
            )
            .await?;
            let moved_document_id = assert_document_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
                "src/nested/moved_05.rs",
            )
            .await?;
            assert_ne!(moved_document_id, old_moved_document_id);
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            let no_op_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(no_op_stats.files_indexed, 0);
            assert_eq!(no_op_stats.vector_points_written, 0);
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;

            // A complete empty inventory must retire every remaining PG document
            // and Qdrant point for this isolated project namespace.
            fs::remove_dir_all(&source_dir)?;
            let cleanup_stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(cleanup_stats.files_indexed, 0);
            let remaining_documents: i64 = db
            .query_one(
                "SELECT count(*) FROM ami.code_documents WHERE project_id = $1 AND namespace_id = $2",
                &[&project.project_id, &namespace.namespace_id],
            )
            .await?
            .get(0);
            assert_eq!(remaining_documents, 0);
            assert_namespace_qdrant_matches_postgres(
                &db,
                &qdrant_client,
                &cfg,
                &project,
                &namespace,
            )
            .await?;
            assert_source_inventory_matches_postgres_and_qdrant(
                &cfg,
                &db,
                &qdrant_client,
                &project,
                &namespace,
                &root,
            )
            .await?;
            document_ids.extend([
                renamed_document_id,
                copied_document_id,
                restored_document_id,
                case_document_id,
                moved_document_id,
                root_restored_document_id,
            ]);
            document_ids.sort_unstable();
            document_ids.dedup();
            for document_id in document_ids {
                assert_document_qdrant_points_absent(
                    &qdrant_client,
                    &cfg,
                    &project,
                    &namespace,
                    document_id,
                )
                .await?;
            }

            fs::remove_dir_all(&root)?;
            #[cfg(unix)]
            fs::remove_file(&outside_source)?;
            Ok(())
        }

        #[tokio::test]
        #[ignore = "requires disposable AMAI_TEST_POSTGRES_DSN on loopback port 55433"]
        async fn manual_full_incremental_index_uses_bounded_batches_and_aggregates_stats()
        -> Result<()> {
            let _cleanup_env_lock = INDEXER_CLEANUP_QUEUE_ENV_LOCK
                .get_or_init(|| tokio::sync::Mutex::new(()))
                .lock()
                .await;
            let _test_env = configure_disposable_postgres_test_env()?;
            let cfg = AppConfig::from_env()?;
            let mut db = postgres::connect_admin(&cfg).await?;
            postgres::bootstrap_schema(&db, &cfg).await?;
            let suffix = Uuid::new_v4();
            let root = std::env::temp_dir().join(format!("amai-manual-bounded-index-{suffix}"));
            let _cleanup_queue_env = ScopedCleanupQueueEnv::set(&root.join("cleanup-queue"));
            let source_dir = root.join("src");
            fs::create_dir_all(&source_dir)?;
            for index in 0..12 {
                fs::write(
                    source_dir.join(format!("file_{index:02}.rs")),
                    format!("pub fn fixture_{index}() -> usize {{ {index} }}\n"),
                )?;
            }
            let project_code = format!("auto-index-manual-{suffix}");
            let project = postgres::upsert_project(
                &db,
                &project_code,
                &project_code,
                &root.display().to_string(),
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
            let args = crate::cli::IndexProjectArgs {
                code: project.code.clone(),
                path: root.clone(),
                namespace: namespace.code.clone(),
                limit_files: None,
                paths_file: None,
                skip_embeddings: true,
                preserve_namespace_documents: true,
                incremental: true,
            };
            let stats = index_project(&cfg, &mut db, &args).await?;
            assert_eq!(
                stats.files_indexed, 12,
                "all files across multiple batches are indexed"
            );
            assert!(
                stats.chunks_written >= 12,
                "every indexed file must contribute at least one chunk"
            );
            assert_eq!(stats.language_breakdown["rust"], 12);
            let indexed_documents: i64 = db
                .query_one(
                    "SELECT count(*) FROM ami.code_documents WHERE namespace_id = $1",
                    &[&namespace.namespace_id],
                )
                .await?
                .get(0);
            assert_eq!(indexed_documents, 12);
            fs::remove_dir_all(&root)?;
            Ok(())
        }
    }
}

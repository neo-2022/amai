use crate::config::AppConfig;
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
use fastembed::{EmbeddingModel, InitOptions, TextEmbedding};
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::io::AsyncReadExt;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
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
// Reserve four times each source file's size to cover source text, chunk strings,
// embedding vectors and publication-side working copies. One permit represents 64 KiB.
const CODE_INDEX_MEMORY_PERMIT_BYTES: u64 = 64 * 1024;
const CODE_INDEX_MEMORY_BUDGET_BYTES: u64 = 256 * 1024 * 1024;
const CODE_INDEX_MEMORY_MULTIPLIER: u64 = 4;
const MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT: usize = 16_384;
const MAX_CODE_INDEX_EMBEDDING_VECTOR_BYTES: usize = 64 * 1024 * 1024;
const CODE_INDEX_MEMORY_BUDGET_PERMITS: u32 =
    (CODE_INDEX_MEMORY_BUDGET_BYTES / CODE_INDEX_MEMORY_PERMIT_BYTES) as u32;
static CODE_INDEX_MEMORY_BUDGET: OnceLock<Arc<Semaphore>> = OnceLock::new();
#[cfg(test)]
static INDEXER_CLEANUP_QUEUE_ENV_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
const MAX_QDRANT_ORPHAN_CLEANUP_MARKER_BYTES: u64 = 64 * 1024;
const CODE_INDEX_SNAPSHOT_HASH_BATCH_SIZE: usize = 128;
const MANUAL_INCREMENTAL_INDEX_BATCH_FILES: usize = 5;
pub(crate) const QDRANT_ORPHAN_CLEANUP_ARTIFACT_VERSION: &str = "qdrant_orphan_cleanup_marker_v1";
pub(crate) const QDRANT_ORPHAN_CLEANUP_BATCH_LIMIT: usize = 16;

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
    pub relative_path: String,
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

fn qdrant_orphan_cleanup_marker_path(
    queue_dir: &Path,
    marker: &QdrantOrphanCleanupMarker,
) -> PathBuf {
    let alias_hash = format!("{:x}", Sha256::digest(marker.collection_alias.as_bytes()));
    queue_dir.join(format!(
        "{}__{}__{}__{}.json",
        marker.project_id,
        marker.namespace_id,
        marker.document_id,
        &alias_hash[..16]
    ))
}

fn sync_directory(path: &Path) -> Result<()> {
    fs::File::open(path)
        .and_then(|directory| directory.sync_all())
        .with_context(|| format!("failed to sync directory {}", path.display()))
}

fn persist_qdrant_orphan_cleanup_marker(
    repo_root: &Path,
    project_id: Uuid,
    project_code: &str,
    namespace_id: Uuid,
    namespace_code: &str,
    document_id: Uuid,
    collection_alias: &str,
    relative_path: &str,
) -> Result<PathBuf> {
    let queue_dir = qdrant_orphan_cleanup_queue_dir(repo_root);
    fs::create_dir_all(&queue_dir).with_context(|| {
        format!(
            "failed to create Qdrant cleanup queue {}",
            queue_dir.display()
        )
    })?;
    fs::set_permissions(&queue_dir, fs::Permissions::from_mode(0o700)).with_context(|| {
        format!(
            "failed to restrict Qdrant cleanup queue permissions {}",
            queue_dir.display()
        )
    })?;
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
        relative_path: relative_path.to_string(),
    };
    if marker.collection_alias.trim().is_empty() || marker.relative_path.trim().is_empty() {
        bail!(
            "refusing to persist Qdrant cleanup marker with empty collection alias or relative path"
        );
    }
    let marker_path = qdrant_orphan_cleanup_marker_path(&queue_dir, &marker);
    let temp_path = queue_dir.join(format!(
        ".{}.tmp-{}",
        marker_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("qdrant-cleanup"),
        Uuid::new_v4()
    ));
    let payload = serde_json::to_vec_pretty(&marker)
        .context("failed to serialize Qdrant orphan cleanup marker")?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp_path)
        .with_context(|| {
            format!(
                "failed to create temporary cleanup marker {}",
                temp_path.display()
            )
        })?;
    file.write_all(&payload)
        .with_context(|| format!("failed to write cleanup marker {}", temp_path.display()))?;
    file.sync_all()
        .with_context(|| format!("failed to sync cleanup marker {}", temp_path.display()))?;
    drop(file);
    fs::rename(&temp_path, &marker_path).with_context(|| {
        format!(
            "failed to atomically publish cleanup marker {}",
            marker_path.display()
        )
    })?;
    sync_directory(&queue_dir)?;
    Ok(marker_path)
}

fn remove_qdrant_orphan_cleanup_marker(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(error).with_context(|| {
                format!(
                    "failed to remove completed Qdrant cleanup marker {}",
                    path.display()
                )
            });
        }
    }
    if let Some(parent) = path.parent() {
        sync_directory(parent)?;
    }
    Ok(())
}

pub(crate) async fn replay_pending_qdrant_orphan_cleanup(
    cfg: &AppConfig,
    db: &mut Client,
    repo_root: &Path,
    max_markers: usize,
) -> Result<usize> {
    let max_markers = max_markers.min(QDRANT_ORPHAN_CLEANUP_BATCH_LIMIT);
    if max_markers == 0 {
        return Ok(0);
    }
    let queue_dir = qdrant_orphan_cleanup_queue_dir(repo_root);
    let entries = match fs::read_dir(&queue_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => {
            return Err(error).with_context(|| {
                format!(
                    "failed to inspect Qdrant cleanup queue {}",
                    queue_dir.display()
                )
            });
        }
    };
    // Bound directory enumeration as well as Qdrant work. Do not materialize
    // an unbounded queue listing before applying max_markers.
    let mut marker_paths = Vec::with_capacity(max_markers.min(QDRANT_ORPHAN_CLEANUP_BATCH_LIMIT));
    for entry in entries {
        let entry = entry.with_context(|| {
            format!(
                "failed to enumerate Qdrant cleanup queue {}",
                queue_dir.display()
            )
        })?;
        let marker_path = entry.path();
        if marker_path
            .extension()
            .is_none_or(|extension| extension != "json")
        {
            continue;
        }
        let file_type = entry.file_type().with_context(|| {
            format!(
                "failed to inspect Qdrant cleanup queue entry {}",
                marker_path.display()
            )
        })?;
        if !file_type.is_file() {
            return Err(anyhow!(
                "Qdrant cleanup queue JSON entry is not a regular file: {}",
                marker_path.display()
            ));
        }
        marker_paths.push(marker_path);
        if marker_paths.len() >= max_markers {
            break;
        }
    }
    if marker_paths.is_empty() {
        return Ok(0);
    }

    let qdrant_client = qdrant::connect(cfg)?;
    let mut completed = 0usize;
    for marker_path in marker_paths {
        let marker_metadata = match fs::symlink_metadata(&marker_path) {
            Ok(metadata) if metadata.file_type().is_file() => metadata,
            Ok(_) => {
                tracing::error!(path = %marker_path.display(), "Qdrant cleanup marker is not a regular non-symlink file; retaining it");
                continue;
            }
            Err(error) => {
                tracing::warn!(path = %marker_path.display(), error = %error, "Qdrant cleanup marker metadata could not be read; it remains queued");
                continue;
            }
        };
        if marker_metadata.len() > MAX_QDRANT_ORPHAN_CLEANUP_MARKER_BYTES {
            tracing::error!(
                path = %marker_path.display(),
                bytes = marker_metadata.len(),
                max_bytes = MAX_QDRANT_ORPHAN_CLEANUP_MARKER_BYTES,
                "Qdrant cleanup marker exceeds the bounded size limit; retaining it"
            );
            continue;
        }
        let marker_file = match fs::File::open(&marker_path) {
            Ok(file) => file,
            Err(error) => {
                tracing::warn!(path = %marker_path.display(), error = %error, "Qdrant cleanup marker could not be opened; it remains queued");
                continue;
            }
        };
        let mut marker_bytes = Vec::with_capacity(marker_metadata.len() as usize);
        if let Err(error) = marker_file
            .take(MAX_QDRANT_ORPHAN_CLEANUP_MARKER_BYTES + 1)
            .read_to_end(&mut marker_bytes)
        {
            tracing::warn!(path = %marker_path.display(), error = %error, "Qdrant cleanup marker could not be read; it remains queued");
            continue;
        }
        if marker_bytes.len() as u64 > MAX_QDRANT_ORPHAN_CLEANUP_MARKER_BYTES {
            tracing::error!(path = %marker_path.display(), "Qdrant cleanup marker grew beyond the bounded size limit while being read; retaining it");
            continue;
        }
        let marker: QdrantOrphanCleanupMarker = match serde_json::from_slice(&marker_bytes) {
            Ok(marker) => marker,
            Err(error) => {
                tracing::error!(path = %marker_path.display(), error = %error, "Qdrant cleanup marker is malformed; refusing to mutate Qdrant and retaining the marker");
                continue;
            }
        };
        if marker.artifact_version != QDRANT_ORPHAN_CLEANUP_ARTIFACT_VERSION
            || marker.collection_alias.trim().is_empty()
            || marker.relative_path.trim().is_empty()
        {
            tracing::error!(path = %marker_path.display(), "Qdrant cleanup marker has an unsupported version or incomplete scope; refusing to mutate Qdrant");
            continue;
        }
        let lock_key = document_index_advisory_lock_key(marker.namespace_id, &marker.relative_path);
        let client = qdrant_client.clone();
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
                    let live_point_ids = postgres::list_document_qdrant_point_ids(
                        db,
                        marker_for_lock.project_id,
                        marker_for_lock.namespace_id,
                        marker_for_lock.document_id,
                        &marker_for_lock.collection_alias,
                    )
                    .await?;
                    let removed = qdrant::prune_document_points_to_ids(
                        &client,
                        &marker_for_lock.collection_alias,
                        marker_for_lock.project_id,
                        &marker_for_lock.project_code,
                        marker_for_lock.namespace_id,
                        &marker_for_lock.namespace_code,
                        marker_for_lock.document_id,
                        &live_point_ids,
                    )
                    .await?;
                    remove_qdrant_orphan_cleanup_marker(&marker_path_for_lock)?;
                    Ok(removed)
                })
            },
        )
        .await;
        match result {
            Ok(removed) => {
                completed += 1;
                postgres::observability_profile_log(
                    "maintenance.qdrant_orphan_cleanup_replay",
                    0,
                    &format!(
                        "project={} namespace={} document_id={} removed_orphans={} marker={}",
                        marker.project_code,
                        marker.namespace_code,
                        marker.document_id,
                        removed,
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
    Ok(completed)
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
    pub changed_paths: Vec<String>,
    /// Immutable expected identity for every path in this inventory generation.
    pub source_revisions: BTreeMap<String, CodeIndexSourceRevision>,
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
    content: String,
    metadata: Value,
}

enum CodeEmbedderWorkerResult {
    Initialized {
        model_name: String,
        result: Result<TextEmbedding>,
    },
    Embedded(TextEmbedding, Result<Vec<Vec<f32>>>),
}

/// Long-lived embedding model owner for one indexing worker. Keeps a single model
/// initialized across incremental catch-up passes instead of repeatedly constructing ONNX
/// sessions for each bounded queue batch.
#[derive(Default)]
pub(crate) struct CodeEmbedderSlot {
    model_name: Option<String>,
    embedder: Option<TextEmbedding>,
    // Model loading and native inference may outlive a timed-out maintenance future. Keep
    // either worker handle in the slot so the next pass joins it instead of starting a
    // second heavyweight ONNX operation concurrently.
    in_flight: Option<tokio::task::JoinHandle<CodeEmbedderWorkerResult>>,
}

impl CodeEmbedderSlot {
    async fn embed_chunks(
        &mut self,
        cfg: &AppConfig,
        analyzed: &mut AnalyzedFile,
    ) -> Result<Vec<Vec<f32>>> {
        self.recover_interrupted_batch().await?;
        if analyzed.chunk_blueprints.is_empty() {
            return Ok(Vec::new());
        }
        if self.embedder.is_none()
            || self.model_name.as_deref() != Some(cfg.code_embed_model.as_str())
        {
            // Drop the prior model first if the runtime config changed; never retain several
            // heavyweight ONNX models in the same maintenance worker. Loading is blocking and
            // must remain joinable if the maintenance future reaches its timeout.
            self.embedder = None;
            self.model_name = None;
            let model_name = cfg.code_embed_model.clone();
            self.in_flight = Some(tokio::task::spawn_blocking(move || {
                CodeEmbedderWorkerResult::Initialized {
                    result: build_code_embedder(&model_name),
                    model_name,
                }
            }));
            self.recover_interrupted_batch().await?;
        }
        let tokenizer = &self
            .embedder
            .as_ref()
            .ok_or_else(|| anyhow!("code embedding model initialization produced no model"))?
            .tokenizer;
        enforce_embedding_token_budget(analyzed, |text| {
            tokenizer
                .encode(text, false)
                .map(|encoding| encoding.get_offsets().to_vec())
                .map_err(|error| anyhow!("failed to tokenize code chunk: {error}"))
        })?;
        embed_chunk_vectors(cfg, analyzed, self).await
    }

    async fn recover_interrupted_batch(&mut self) -> Result<()> {
        let Some(handle) = self.in_flight.as_mut() else {
            return Ok(());
        };
        let joined = (&mut *handle).await;
        self.in_flight = None;
        match joined {
            Ok(CodeEmbedderWorkerResult::Initialized { model_name, result }) => {
                let embedder =
                    result.context("background code embedding model initialization failed")?;
                self.embedder = Some(embedder);
                self.model_name = Some(model_name);
                Ok(())
            }
            Ok(CodeEmbedderWorkerResult::Embedded(embedder, discarded_vectors)) => {
                self.embedder = Some(embedder);
                // If the previous maintenance pass timed out, successful partial vectors are
                // deliberately discarded. The file is re-analysed and re-embedded from its
                // beginning on this pass; a completed native inference error is not swallowed.
                discarded_vectors
                    .map(|_| ())
                    .context("previous code embedding batch failed after its maintenance future was cancelled")
            }
            Err(error) => {
                self.embedder = None;
                self.model_name = None;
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
    skip_edge_cache_writes: bool,
    _memory_permit: OwnedSemaphorePermit,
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
    edge_cache_path: PathBuf,
}

pub async fn index_project(
    cfg: &AppConfig,
    db: &mut Client,
    args: &crate::cli::IndexProjectArgs,
) -> Result<IndexingStats> {
    let mut embedder_slot = CodeEmbedderSlot::default();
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

fn ensure_code_index_embedding_budget(
    chunk_count: usize,
    embedding_dimension: u64,
    relative_path: &str,
) -> Result<()> {
    let dimension = usize::try_from(embedding_dimension)
        .context("code embedding dimension does not fit the platform usize")?;
    let vector_bytes = chunk_count
        .checked_mul(dimension)
        .and_then(|values| values.checked_mul(std::mem::size_of::<f32>()))
        .ok_or_else(|| {
            anyhow!("code embedding vector byte estimate overflow for {relative_path}")
        })?;
    if chunk_count > MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT
        || vector_bytes > MAX_CODE_INDEX_EMBEDDING_VECTOR_BYTES
    {
        bail!(
            "code document {relative_path} exceeds the per-document embedding budget: chunks={chunk_count} (max={MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT}), estimated_vector_bytes={vector_bytes} (max={MAX_CODE_INDEX_EMBEDDING_VECTOR_BYTES})"
        );
    }
    Ok(())
}

fn code_index_memory_permit_count(source_size_bytes: u64) -> u32 {
    let weighted_bytes = source_size_bytes
        .max(1)
        .saturating_mul(CODE_INDEX_MEMORY_MULTIPLIER);
    let permits = weighted_bytes.saturating_add(CODE_INDEX_MEMORY_PERMIT_BYTES - 1)
        / CODE_INDEX_MEMORY_PERMIT_BYTES;
    permits.max(1).min(CODE_INDEX_MEMORY_BUDGET_PERMITS as u64) as u32
}

async fn acquire_code_index_memory_permit(source_size_bytes: u64) -> Result<OwnedSemaphorePermit> {
    let budget = Arc::clone(
        CODE_INDEX_MEMORY_BUDGET
            .get_or_init(|| Arc::new(Semaphore::new(CODE_INDEX_MEMORY_BUDGET_PERMITS as usize))),
    );
    budget
        .acquire_many_owned(code_index_memory_permit_count(source_size_bytes))
        .await
        .context("code-index process-wide memory admission semaphore was closed")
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

async fn append_code_index_snapshot_hash_batch(
    db: &mut Client,
    namespace_id: Uuid,
    edge_cache_path: &Path,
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
    let existing_hashes =
        postgres::list_namespace_document_hashes_for_paths(db, namespace_id, &paths)
            .await?
            .into_iter()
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
    .collect::<BTreeSet<_>>();
    for (relative_path, size_bytes, sha256) in batch.drain(..) {
        source_revisions.insert(
            relative_path.clone(),
            CodeIndexSourceRevision {
                size_bytes,
                sha256: sha256.clone(),
            },
        );
        if existing_hashes.get(&relative_path) != Some(&sha256)
            || cache_mismatches.contains(&relative_path)
        {
            changed_paths.push((relative_path, size_bytes));
        }
    }
    Ok(())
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
    let filter_root = index_root.clone();
    let mut walker = WalkBuilder::new(&index_root);
    walker
        .standard_filters(true)
        .hidden(false)
        .git_ignore(true)
        .git_exclude(true)
        .git_global(true)
        .filter_entry(move |entry| {
            !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false)
                || should_index_directory_path(&filter_root, entry.path())
        })
        .sort_by_file_path(|left, right| left.cmp(right));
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
        if !should_index_file_path(&index_root, &file) || detect(&file).is_none() {
            continue;
        }
        // Reject unsupported source sizes before hashing. The later analysis path
        // materializes the complete source and has a strict 64 MiB ceiling; hashing
        // an arbitrarily large file here would waste I/O and leave a persisted full
        // reconciliation generation permanently stuck on a file it cannot index.
        let source_metadata = fs::symlink_metadata(&file).with_context(|| {
            format!(
                "failed to inspect source file before snapshot hashing {}",
                file.display()
            )
        })?;
        if !source_metadata.file_type().is_file() {
            continue;
        }
        ensure_supported_source_size(&file, source_metadata.len())?;
        let relative_path = file
            .strip_prefix(&index_root)
            .unwrap_or(&file)
            .display()
            .to_string();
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
        let (current_hash, byte_count) = hash_file_sha256(&file)
            .await
            .with_context(|| format!("failed to hash source file {}", file.display()))?;
        batch.push((relative_path, byte_count, current_hash));
        if batch.len() >= CODE_INDEX_SNAPSHOT_HASH_BATCH_SIZE {
            append_code_index_snapshot_hash_batch(
                db,
                namespace.namespace_id,
                &edge_cache_path,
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
    let started = Instant::now();
    let index_root = canonicalize_existing_dir(&args.path)?;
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
    let existing_hashes = if args.incremental {
        let hashes = if let Some((_, batch_paths, _)) = precomputed_batch {
            postgres::list_namespace_document_hashes_for_paths(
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
                .map(|file| {
                    file.strip_prefix(&index_root)
                        .unwrap_or(file)
                        .display()
                        .to_string()
                })
                .collect::<Vec<_>>();
            postgres::list_namespace_document_hashes_for_paths(db, namespace.namespace_id, &paths)
                .await?
        };
        hashes.into_iter().collect::<BTreeMap<_, _>>()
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
            match fs::symlink_metadata(&file) {
                Ok(metadata) if metadata.file_type().is_file() => {}
                Ok(_) => continue,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(error).with_context(|| {
                        format!(
                            "failed to inspect snapshotted source file {}",
                            file.display()
                        )
                    });
                }
            };
            if !should_index_file_path(&index_root, &file) || detect(&file).is_none() {
                continue;
            }
            let (current_hash, current_size) = match hash_file_sha256(&file).await {
                Ok(result) => result,
                Err(error)
                    if error
                        .downcast_ref::<std::io::Error>()
                        .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound) =>
                {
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
            if existing_hashes.get(relative_path) == Some(&current_hash) {
                cache_repair_files.push((file, relative_path.clone(), current_hash, current_size));
                continue;
            }
            files_to_index.push(file);
        }
        (
            snapshot.source_revisions.keys().cloned().collect(),
            files_to_index,
            pending,
            cache_repair_files,
        )
    } else {
        let files = match manual_files.take() {
            Some(files) => files,
            None => collect_files(&index_root, args.limit_files, args.paths_file.as_deref())?,
        };
        let mut keep_paths = Vec::with_capacity(files.len());
        let mut files_to_index = Vec::with_capacity(files.len());
        let mut cache_repair_files = Vec::new();
        for file in files {
            let relative_path = file
                .strip_prefix(&index_root)
                .unwrap_or(&file)
                .display()
                .to_string();
            keep_paths.push(relative_path.clone());
            let file_size = if args.incremental {
                let (current_hash, byte_count) = hash_file_sha256(&file)
                    .await
                    .with_context(|| format!("failed to hash source file {}", file.display()))?;
                if existing_hashes.get(&relative_path) == Some(&current_hash) {
                    cache_repair_files.push((file, relative_path, current_hash, byte_count));
                    continue;
                }
                byte_count
            } else if max_files_per_pass.is_some() {
                fs::metadata(&file)
                    .with_context(|| format!("failed to inspect source file {}", file.display()))?
                    .len()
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
    let keep_paths_for_cleanup = if precomputed_batch.is_some() && pending_files == 0 {
        let mut currently_indexable = Vec::with_capacity(keep_paths.len());
        for relative_path in &keep_paths {
            let relative = Path::new(relative_path);
            if relative.is_absolute()
                || relative
                    .components()
                    .any(|component| matches!(component, std::path::Component::ParentDir))
            {
                return Err(anyhow!(
                    "refusing stale-document reconciliation with invalid snapshot path {}",
                    relative_path
                ));
            }
            let candidate = index_root.join(relative);
            match fs::symlink_metadata(&candidate) {
                Ok(metadata)
                    if metadata.file_type().is_file()
                        && should_index_file_path(&index_root, &candidate)
                        && detect(&candidate).is_some() =>
                {
                    currently_indexable.push(relative_path.clone());
                }
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(error).with_context(|| {
                        format!(
                            "failed to validate snapshotted path before stale cleanup {}",
                            candidate.display()
                        )
                    });
                }
            }
        }
        currently_indexable
    } else {
        keep_paths.clone()
    };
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
            repair_edge_cache_document_if_revision_mismatch(
                &edge_cache_path,
                &file,
                &project.code,
                &namespace.code,
                &relative_path,
                &expected_hash,
                expected_size,
            )
            .await?;
        }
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
        let _relative_path = file
            .strip_prefix(&project.repo_root)
            .unwrap_or(&file)
            .display()
            .to_string();
        // Acquire process-wide weighted admission before reading/analysing the source.
        // The permit remains owned by the locked-file context through Qdrant/PG publication.
        let source_metadata = match fs::symlink_metadata(&file) {
            Ok(metadata) if metadata.file_type().is_file() => metadata,
            Ok(_) => continue,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(error).with_context(|| {
                    format!(
                        "failed to inspect source file before memory admission {}",
                        file.display()
                    )
                });
            }
        };
        let source_size = source_metadata.len();
        ensure_supported_source_size(&file, source_size)?;
        let memory_permit = acquire_code_index_memory_permit(source_size).await?;
        let analyze_started = Instant::now();
        let expected_revision = precomputed_batch
            .and_then(|(snapshot, _, _)| snapshot.source_revisions.get(&_relative_path));
        let mut analyzed = analyze_file(
            cfg,
            &project,
            &file,
            git_commit_sha.as_deref(),
            expected_revision,
        )
        .await?;
        if !args.skip_embeddings {
            ensure_code_index_embedding_budget(
                analyzed.chunk_blueprints.len(),
                cfg.qdrant_code_dim,
                &analyzed.relative_path,
            )?;
        }
        postgres::observability_profile_log(
            "index_project.analyze_file",
            analyze_started.elapsed().as_millis(),
            &format!(
                "relative_path={} source_kind={} analysis_mode={} byte_count={} symbols={} chunks={}",
                analyzed.relative_path,
                analyzed.source_kind,
                analyzed.analysis_mode,
                analyzed.byte_count,
                analyzed.symbols.len(),
                analyzed.chunk_blueprints.len()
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
            skip_edge_cache_writes,
            _memory_permit: memory_permit,
        };
        let lock_log_relative_path = progress_relative_path.clone();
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
        // Never materialize the complete stale-document set. Fetch and delete in stable
        // keyset pages so a namespace with a very large deleted-file backlog has a fixed
        // database/client working set. relative_path is unique within a namespace.
        const STALE_DOCUMENT_CLEANUP_PAGE_SIZE: i64 = 128;
        let mut after_relative_path = None::<String>;
        loop {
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

async fn remove_stale_document_under_lock(
    db: &mut Client,
    ctx: StaleDocumentCleanupCtx,
) -> Result<()> {
    let relative_path = Path::new(&ctx.relative_path);
    if relative_path.is_absolute()
        || relative_path
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(anyhow!(
            "refusing automatic cleanup of invalid stored relative path {}",
            ctx.relative_path
        ));
    }
    if ctx.index_root.join(relative_path).is_file() {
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

    let amai_repo_root = crate::config::discover_repo_root(None)?;
    let cleanup_marker_path = persist_qdrant_orphan_cleanup_marker(
        &amai_repo_root,
        ctx.project_id,
        &ctx.project_code,
        ctx.namespace_id,
        &ctx.namespace_code,
        ctx.document_id,
        &ctx.qdrant_alias_code,
        &ctx.relative_path,
    )?;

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

    postgres::delete_namespace_document(db, ctx.namespace_id, ctx.document_id)
        .await
        .with_context(|| {
            format!(
                "failed to delete stale document {} from PostgreSQL; its edge-cache entry was already removed",
                ctx.relative_path
            )
        })?;

    if let Some(client) = ctx.qdrant_client.as_ref() {
        let cleanup_started = Instant::now();
        match qdrant::clear_document_points(
            client,
            &ctx.qdrant_alias_code,
            ctx.project_id,
            &ctx.project_code,
            ctx.namespace_id,
            &ctx.namespace_code,
            ctx.document_id,
        )
        .await
        {
            Ok(()) => {
                remove_qdrant_orphan_cleanup_marker(&cleanup_marker_path)?;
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

async fn index_project_file_under_lock(
    db: &mut Client,
    mut ctx: IndexProjectLockedFileCtx,
) -> Result<IndexProjectFileOutcome> {
    let existing_document_id = postgres::get_document_id_for_namespace_relative_path(
        db,
        ctx.namespace.namespace_id,
        &ctx.analyzed.relative_path,
    )
    .await?;
    let document_id = existing_document_id.unwrap_or_else(Uuid::new_v4);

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
        let amai_repo_root = crate::config::discover_repo_root(None)?;
        qdrant_cleanup_marker_path = Some(persist_qdrant_orphan_cleanup_marker(
            &amai_repo_root,
            ctx.project.project_id,
            &ctx.project.code,
            ctx.namespace.namespace_id,
            &ctx.namespace.code,
            document_id,
            &ctx.qdrant_alias_code,
            &ctx.analyzed.relative_path,
        )?);
        qdrant_update_attempted = true;
        let qdrant_stage_started = Instant::now();
        let point_ids = match qdrant::upsert_document_points_staged(
            qdrant_client,
            &ctx.qdrant_alias_code,
            points,
        )
        .await
        {
            Ok(point_ids) => {
                postgres::observability_profile_log(
                    "index_project.qdrant_staged_upsert",
                    qdrant_stage_started.elapsed().as_millis(),
                    &format!(
                        "relative_path={} points={} vector_bytes={staged_vector_bytes}",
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
                        &ctx.qdrant_alias_code,
                        ctx.project.project_id,
                        &ctx.project.code,
                        ctx.namespace.namespace_id,
                        &ctx.namespace.code,
                        document_id,
                        &live_point_ids,
                    )
                    .await
                    {
                        Ok(removed) => {
                            let marker_detail = qdrant_cleanup_marker_path
                                .as_deref()
                                .map(remove_qdrant_orphan_cleanup_marker)
                                .transpose()
                                .map(|_| "marker_removed".to_string())
                                .unwrap_or_else(|error| format!("marker_remove_failed={error:#}"));
                            format!("removed_unreferenced_points={removed} {marker_detail}")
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
        metrics: ctx.analyzed.metrics.clone(),
        structure: ctx.analyzed.structure.clone(),
        imports: ctx.analyzed.imports.clone(),
        exports: ctx.analyzed.exports.clone(),
        diagnostics: ctx.analyzed.diagnostics.clone(),
        metadata: ctx.analyzed.metadata.clone(),
    };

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
        if qdrant_update_attempted && let Some(qdrant_client) = ctx.qdrant_client.as_ref() {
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
                        &ctx.qdrant_alias_code,
                        ctx.project.project_id,
                        &ctx.project.code,
                        ctx.namespace.namespace_id,
                        &ctx.namespace.code,
                        document_id,
                        &live_point_ids,
                    )
                    .await
                    {
                        Ok(removed) => {
                            let marker_detail = qdrant_cleanup_marker_path
                                .as_deref()
                                .map(remove_qdrant_orphan_cleanup_marker)
                                .transpose()
                                .map(|_| "durable_marker_removed".to_string())
                                .unwrap_or_else(|error| {
                                    format!("durable_marker_remove_failed={error:#}")
                                });
                            recovery_detail = format!(
                                "Qdrant reconciled to the currently committed PostgreSQL point IDs; removed_unreferenced_points={removed}; {marker_detail}"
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
                &ctx.qdrant_alias_code,
                ctx.project.project_id,
                &ctx.project.code,
                ctx.namespace.namespace_id,
                &ctx.namespace.code,
                document_id,
                &live_point_ids,
            )
            .await
            {
                Ok(removed) => {
                    let marker_detail = qdrant_cleanup_marker_path
                        .as_deref()
                        .map(remove_qdrant_orphan_cleanup_marker)
                        .transpose();
                    postgres::observability_profile_log(
                        "index_project.qdrant_generation_cleanup",
                        cleanup_started.elapsed().as_millis(),
                        &format!(
                            "relative_path={} live_points={} removed_orphans={} durable_marker_removed={}",
                            ctx.analyzed.relative_path,
                            live_point_ids.len(),
                            removed,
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

fn build_code_embedder(model_name: &str) -> Result<TextEmbedding> {
    let model = match model_name {
        "jina_base_code" => EmbeddingModel::JinaEmbeddingsV2BaseCode,
        "multilingual_e5_small" => EmbeddingModel::MultilingualE5Small,
        "multilingual_e5_base" => EmbeddingModel::MultilingualE5Base,
        other => return Err(anyhow!("unsupported code embedding model: {other}")),
    };
    TextEmbedding::try_new(
        InitOptions::new(model)
            .with_show_download_progress(false)
            .with_intra_threads(crate::config::embedding_intra_threads()?),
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
    let mut builder = WalkBuilder::new(root);
    let filter_root = root.to_path_buf();
    builder
        .standard_filters(true)
        .hidden(false)
        .git_ignore(true)
        .git_exclude(true)
        .git_global(true)
        // Prune excluded trees before descending into them. Filtering files after traversal
        // still walks multi-gigabyte build/state/vendor trees and makes every index pass slow.
        .filter_entry(move |entry| {
            !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false)
                || should_index_directory_path(&filter_root, entry.path())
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
        if !should_index_file_path(root, &path) || detect(&path).is_none() {
            continue;
        }
        estimated_metadata_bytes = estimated_metadata_bytes
            .saturating_add(path.as_os_str().len())
            .saturating_add(512);
        ensure_code_index_snapshot_budget(
            files.len().saturating_add(1),
            estimated_metadata_bytes,
            &path.display().to_string(),
        )?;
        files.push(path);
        if limit.is_some_and(|maximum| files.len() >= maximum) {
            break;
        }
    }
    Ok(files)
}

fn collect_explicit_files(
    root: &Path,
    limit: Option<usize>,
    paths_file: &Path,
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

    let mut files = Vec::with_capacity(unique_paths.len());
    for relative_path in unique_paths {
        let candidate = root.join(&relative_path);
        if !candidate.is_file() {
            return Err(anyhow!(
                "paths file {} references missing file {}",
                paths_file.display(),
                candidate.display()
            ));
        }
        if !should_index_file_path(root, &candidate) {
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

    if let Some(limit) = limit {
        files.truncate(limit);
    }
    Ok(files)
}

fn is_backup_directory_segment(segment: &str) -> bool {
    let normalized = segment.to_ascii_lowercase();
    normalized == "backup"
        || normalized == "backups"
        || normalized.starts_with("backup-")
        || normalized.ends_with("-backup")
        || normalized.contains("-backup-")
}

#[cfg(test)]
fn should_index_path(root: &Path, path: &Path) -> bool {
    should_index_path_with_backup_policy(root, path, true)
}

fn should_index_directory_path(root: &Path, path: &Path) -> bool {
    should_index_path_with_backup_policy(root, path, true)
}

fn should_index_file_path(root: &Path, path: &Path) -> bool {
    should_index_path_with_backup_policy(root, path, false)
}

fn should_index_path_with_backup_policy(
    root: &Path,
    path: &Path,
    check_leaf_for_backup: bool,
) -> bool {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let mut components = relative.components().peekable();
    while let Some(component) = components.next() {
        let segment = component.as_os_str().to_string_lossy();
        let is_leaf = components.peek().is_none();
        if ((!is_leaf || check_leaf_for_backup) && is_backup_directory_segment(&segment))
            || matches!(
                segment.as_ref(),
                ".git"
                    | ".amai"
                    | "target"
                    | "state"
                    | "tmp"
                    | ".fastembed_cache"
                    | ".venv"
                    | "node_modules"
                    | ".next"
                    | "dist"
                    | "build"
                    | "coverage"
                    | "venv"
                    | "site-packages"
                    | "__pycache__"
                    | "vendor"
                    | ".kilo"
                    | ".opencode"
                    | ".claude"
                    | ".cursor"
                    | ".cache"
                    | "third_party"
                    | "target-worker-adapter"
                    | "target-worker2"
            )
        {
            return false;
        }
    }
    true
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
        let candidate = index_root.join(relative);
        match fs::symlink_metadata(&candidate) {
            Ok(metadata)
                if metadata.file_type().is_file()
                    && metadata.len() >= LARGE_FILE_BATCH_THRESHOLD_BYTES =>
            {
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
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(error).with_context(|| {
                    format!(
                        "failed to inspect snapshot file before batching {}",
                        candidate.display()
                    )
                });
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

async fn read_source_file(path: &Path) -> Result<Vec<u8>> {
    let mut file = tokio::fs::File::open(path)
        .await
        .with_context(|| format!("failed to open source file {}", path.display()))?;
    let metadata = file.metadata().await?;
    ensure_supported_source_size(path, metadata.len())?;
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        let next_size = bytes.len().saturating_add(read) as u64;
        ensure_supported_source_size(path, next_size)?;
        bytes.extend_from_slice(&buffer[..read]);
        tokio::task::yield_now().await;
    }
    Ok(bytes)
}

async fn repair_edge_cache_document_if_revision_mismatch(
    edge_cache_path: &Path,
    file: &Path,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
    expected_sha256: &str,
    expected_size_bytes: u64,
) -> Result<bool> {
    let _memory_permit = acquire_code_index_memory_permit(expected_size_bytes).await?;
    let bytes = match read_source_file(file).await {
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
        return Ok(false);
    }
    let content = match String::from_utf8(bytes) {
        Ok(content) => content,
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    };
    edge_cache::upsert_document(
        edge_cache_path,
        &format!("{project_code}::{namespace_code}::{relative_path}"),
        project_code,
        namespace_code,
        relative_path,
        expected_sha256,
        &content,
    )?;
    tracing::info!(
        path = %relative_path,
        file_sha256 = %expected_sha256,
        "repaired unchanged PostgreSQL-backed document in Edge Cache"
    );
    Ok(true)
}

async fn analyze_file(
    cfg: &AppConfig,
    project: &ProjectRecord,
    absolute_path: &Path,
    git_commit_sha: Option<&str>,
    expected_revision: Option<&CodeIndexSourceRevision>,
) -> Result<AnalyzedFile> {
    let relative_path = absolute_path
        .strip_prefix(&project.repo_root)
        .unwrap_or(absolute_path)
        .display()
        .to_string();
    let descriptor = detect(absolute_path).ok_or_else(|| anyhow!("unsupported file"))?;
    let bytes = read_source_file(absolute_path).await?;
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
            match parse_with_tree_sitter(cfg, language, &content).await {
                Ok(parsed) => parsed,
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
) -> Result<TreeSitterAnalysis> {
    let analysis = syntax::analyze(cfg, language, content)?;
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
                content: chunk.content,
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
    fallback_chunks_with_limits(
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

async fn fallback_chunks_with_limits(
    content: &str,
    chunk_lines: usize,
    overlap_lines: usize,
    max_chunk_bytes: usize,
) -> Vec<ChunkBlueprint> {
    let max_chunk_bytes = max_chunk_bytes.max(4);
    let mut segments = Vec::new();
    let mut byte_offset = 0usize;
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
            segments.push(FallbackLineSegment {
                start_byte: line_start,
                end_byte: line_end,
                line: line_index,
            });
            if segments.len() % 256 == 0 {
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
                segments.push(FallbackLineSegment {
                    start_byte: segment_start,
                    end_byte: segment_end,
                    line: line_index,
                });
                if segments.len() % 256 == 0 {
                    tokio::task::yield_now().await;
                }
                segment_start = segment_end;
            }
            if let Some(last_segment) = segments.last_mut() {
                last_segment.end_byte = line_end;
            }
        }
        byte_offset += raw_line.len();
        if line_index % 256 == 255 {
            tokio::task::yield_now().await;
        }
    }
    if segments.is_empty() {
        return Vec::new();
    }

    let max_lines = chunk_lines.max(1);
    let mut start = 0usize;
    let mut chunks = Vec::new();
    while start < segments.len() {
        let mut end = start;
        let mut chunk_bytes = 0usize;
        let mut lines_in_chunk = 0usize;
        let mut last_line = None;
        while end < segments.len() {
            let segment = segments[end];
            let segment_bytes = segment.end_byte.saturating_sub(segment.start_byte);
            let is_new_line = last_line != Some(segment.line);
            let separator_bytes = 0usize;
            if end > start
                && (chunk_bytes
                    .saturating_add(separator_bytes)
                    .saturating_add(segment_bytes)
                    > max_chunk_bytes
                    || (is_new_line && lines_in_chunk >= max_lines))
            {
                break;
            }
            if is_new_line {
                lines_in_chunk += 1;
                last_line = Some(segment.line);
            }
            chunk_bytes = chunk_bytes
                .saturating_add(separator_bytes)
                .saturating_add(segment_bytes);
            end += 1;
            if chunk_bytes >= max_chunk_bytes || lines_in_chunk >= max_lines {
                break;
            }
        }

        let first = segments[start];
        let last = segments[end - 1];
        let chunk_content = content[first.start_byte..last.end_byte].to_owned();
        chunks.push(ChunkBlueprint {
            chunk_index: chunks.len() as i32,
            total_chunks: 0,
            start_line: first.line.saturating_add(1) as i32,
            end_line: last.line.saturating_add(1) as i32,
            start_byte: first.start_byte as i32,
            end_byte: last.end_byte as i32,
            content: chunk_content,
            metadata: json!({
                "language": Value::Null,
                "node_types": [],
                "context_path": [],
                "symbols_defined": [],
                "has_error_nodes": false
            }),
        });
        if end == segments.len() {
            break;
        }

        let mut next_start = end;
        let overlap_target = overlap_lines.min(lines_in_chunk.saturating_sub(1));
        if overlap_target > 0 {
            let mut cursor = end;
            let mut distinct_lines = 0usize;
            let mut previous = None;
            while cursor > start {
                cursor -= 1;
                let line = segments[cursor].line;
                if previous != Some(line) {
                    distinct_lines += 1;
                    previous = Some(line);
                    if distinct_lines > overlap_target {
                        cursor += 1;
                        break;
                    }
                }
            }
            while cursor > start && segments[cursor - 1].line == segments[cursor].line {
                cursor -= 1;
            }
            if cursor > start {
                next_start = cursor;
            }
        }
        start = if next_start > start { next_start } else { end };
        if chunks.len() % 64 == 0 {
            tokio::task::yield_now().await;
        }
    }
    let total_chunks = chunks.len() as i32;
    chunks
        .into_iter()
        .enumerate()
        .map(|(index, mut chunk)| {
            chunk.chunk_index = index as i32;
            chunk.total_chunks = total_chunks;
            chunk
        })
        .collect()
}

const MAX_EMBEDDING_TOKENS_PER_CHUNK: usize = 480;
const EMBEDDING_CHUNK_TOKEN_OVERLAP: usize = 32;
const EMBEDDING_BATCH_MAX_CHUNKS: usize = 4;
const EMBEDDING_BATCH_MAX_BYTES: usize = 16 * 1024;

fn bounded_embedding_batch_end(chunks: &[ChunkBlueprint], start: usize) -> (usize, usize) {
    let mut end = start.min(chunks.len());
    let mut bytes = 0usize;
    while end < chunks.len() && end - start < EMBEDDING_BATCH_MAX_CHUNKS {
        let next_bytes = chunks[end].content.len();
        if end > start && bytes.saturating_add(next_bytes) > EMBEDDING_BATCH_MAX_BYTES {
            break;
        }
        bytes = bytes.saturating_add(next_bytes);
        end += 1;
        if bytes >= EMBEDDING_BATCH_MAX_BYTES {
            break;
        }
    }
    (end, bytes)
}

fn chunk_blueprint_part(
    source: &ChunkBlueprint,
    start_byte: i32,
    end_byte: i32,
    content: &str,
) -> ChunkBlueprint {
    ChunkBlueprint {
        chunk_index: source.chunk_index,
        total_chunks: source.total_chunks,
        start_line: source.start_line,
        end_line: source.end_line,
        start_byte,
        end_byte,
        content: content.to_owned(),
        metadata: source.metadata.clone(),
    }
}

fn enforce_embedding_token_budget<F>(
    analyzed: &mut AnalyzedFile,
    mut token_offsets: F,
) -> Result<()>
where
    F: FnMut(&str) -> Result<Vec<(usize, usize)>>,
{
    let mut byte_bounded_chunks = Vec::with_capacity(analyzed.chunk_blueprints.len());
    for chunk in analyzed.chunk_blueprints.drain(..) {
        let source_start = usize::try_from(chunk.start_byte)
            .context("negative source start byte in code chunk")?;
        let source_end =
            usize::try_from(chunk.end_byte).context("negative source end byte in code chunk")?;
        if analyzed.content.get(source_start..source_end) != Some(chunk.content.as_str()) {
            return Err(anyhow!(
                "code chunk source span does not match its exact source bytes: {} [{}..{}]",
                analyzed.relative_path,
                source_start,
                source_end
            ));
        }
        if chunk.content.len() <= MAX_FALLBACK_CHUNK_BYTES {
            byte_bounded_chunks.push(chunk);
            continue;
        }
        let mut byte_start = 0usize;
        while byte_start < chunk.content.len() {
            let mut byte_end = byte_start
                .saturating_add(MAX_FALLBACK_CHUNK_BYTES)
                .min(chunk.content.len());
            while byte_end > byte_start && !chunk.content.is_char_boundary(byte_end) {
                byte_end -= 1;
            }
            if byte_end == byte_start {
                byte_end = (byte_start + 1..=chunk.content.len())
                    .find(|candidate| chunk.content.is_char_boundary(*candidate))
                    .ok_or_else(|| anyhow!("unable to find UTF-8 boundary in oversized chunk"))?;
            }
            let absolute_start = source_start.saturating_add(byte_start);
            let absolute_end = source_start.saturating_add(byte_end);
            let part = &chunk.content[byte_start..byte_end];
            let bounded = chunk_blueprint_part(
                &chunk,
                i32::try_from(absolute_start)
                    .context("byte-bounded chunk start exceeds supported byte range")?,
                i32::try_from(absolute_end)
                    .context("byte-bounded chunk end exceeds supported byte range")?,
                part,
            );
            // Line numbers are recomputed in one ordered source scan after all
            // byte/token splits. Avoid allocating one usize per source newline.
            byte_bounded_chunks.push(bounded);
            byte_start = byte_end;
        }
    }

    let mut bounded_chunks = Vec::with_capacity(byte_bounded_chunks.len());
    for chunk in byte_bounded_chunks {
        let source_start = usize::try_from(chunk.start_byte)
            .context("negative source start byte in code chunk")?;
        let source_end =
            usize::try_from(chunk.end_byte).context("negative source end byte in code chunk")?;
        if analyzed.content.get(source_start..source_end) != Some(chunk.content.as_str()) {
            return Err(anyhow!(
                "code chunk source span does not match its exact source bytes: {} [{}..{}]",
                analyzed.relative_path,
                source_start,
                source_end
            ));
        }
        let offsets = token_offsets(&chunk.content)?;
        if offsets.len() <= MAX_EMBEDDING_TOKENS_PER_CHUNK {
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
                chunk.content.len()
            } else {
                offsets[token_end - 1].1.max(offsets[token_end].0)
            };
            if byte_start >= byte_end
                || byte_end > chunk.content.len()
                || !chunk.content.is_char_boundary(byte_start)
                || !chunk.content.is_char_boundary(byte_end)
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
            let part = &chunk.content[byte_start..byte_end];
            let bounded = chunk_blueprint_part(
                &chunk,
                i32::try_from(absolute_start)
                    .context("bounded code chunk start exceeds supported byte range")?,
                i32::try_from(absolute_end)
                    .context("bounded code chunk end exceeds supported byte range")?,
                part,
            );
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
        let part_newlines = chunk.content.bytes().filter(|byte| *byte == b'\n').count();
        let ends_with_newline = chunk.content.ends_with('\n');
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
        let (batch_end, batch_bytes) =
            bounded_embedding_batch_end(&analyzed.chunk_blueprints, batch_start);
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
            .map(|chunk| chunk.content.clone())
            .collect::<Vec<_>>();
        let batch_started = Instant::now();
        let mut embedder = slot
            .embedder
            .take()
            .ok_or_else(|| anyhow!("code embedding model disappeared before inference"))?;
        slot.in_flight = Some(tokio::task::spawn_blocking(move || {
            let result = embedder.embed(&texts, Some(EMBEDDING_BATCH_MAX_CHUNKS));
            CodeEmbedderWorkerResult::Embedded(embedder, result)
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
                return Err(error).context("background code embedding batch failed");
            }
        };
        slot.in_flight = None;
        let mut batch_vectors = match joined {
            CodeEmbedderWorkerResult::Embedded(embedder, result) => {
                slot.embedder = Some(embedder);
                result?
            }
            CodeEmbedderWorkerResult::Initialized { .. } => {
                slot.embedder = None;
                slot.model_name = None;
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
        eprintln!(
            "Amai code embedding progress: file={} chunks={}/{} batch_bytes={} elapsed_ms={}",
            analyzed.relative_path,
            batch_end,
            analyzed.chunk_blueprints.len(),
            batch_bytes,
            batch_started.elapsed().as_millis()
        );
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
            content: chunk.content.clone(),
            metadata: chunk.metadata.clone(),
        })
        .collect()
}

fn into_chunk_records(
    collection_alias: &str,
    point_ids: Vec<Uuid>,
    blueprints: Vec<ChunkBlueprint>,
) -> Result<Vec<ChunkRecord>> {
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
            content: chunk.content,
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
            content: chunk.content,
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

async fn hash_file_sha256(path: &Path) -> Result<(String, u64)> {
    let mut file = tokio::fs::File::open(path)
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
mod tests {
    use super::{
        AnalyzedFile, ChunkBlueprint, IndexProjectLockedFileCtx, QdrantCompensationPolicy,
        QdrantPostgresConsistencyState, QdrantPostgresFailureMode, QdrantPostgresRequiredAction,
        SourceRevisionChanged, acquire_code_index_memory_permit,
        append_code_index_snapshot_hash_batch, build_qdrant_postgres_inconsistent_state_error,
        canonicalize_existing_dir, collect_explicit_files, collect_files,
        compute_parser_coverage_ratio, document_index_advisory_lock_key,
        emit_qdrant_postgres_failure_verdict_log,
        finalize_existing_document_commit_outcome_unknown_after_qdrant_update,
        finalize_existing_document_postgres_failure_after_qdrant_update,
        finalize_new_document_commit_outcome_unknown_after_qdrant_update,
        finalize_new_document_postgres_failure_after_qdrant_update,
        finalize_postgres_failure_without_qdrant_update,
        handle_replace_document_index_failure_after_qdrant_update, hex_sha256,
        index_project_file_under_lock, persist_qdrant_orphan_cleanup_marker,
        qdrant_compensation_policy_for_replace_document_index_phase,
        qdrant_orphan_cleanup_queue_dir, remove_qdrant_orphan_cleanup_marker,
        render_qdrant_postgres_failure_verdict_log,
        repair_edge_cache_document_if_revision_mismatch, replay_pending_qdrant_orphan_cleanup,
        should_index_file_path, should_index_path, should_skip_edge_cache_documents,
        to_chunk_records, vector_points_from_embeddings,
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
    use anyhow::anyhow;
    use serde_json::json;
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::Path;
    use std::path::PathBuf;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::runtime::Runtime;
    use uuid::Uuid;

    static INDEXER_RUNTIME_FAULT_TEST_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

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
                    unsafe {
                        if std::env::var_os(key.trim()).is_none() {
                            std::env::set_var(key.trim(), value.trim_matches('\"'));
                        }
                    }
                }
            }
        }
    }

    struct ScopedEnvVar {
        key: &'static str,
        previous: Option<String>,
    }

    impl ScopedEnvVar {
        fn set(key: &'static str, value: &str) -> Self {
            let previous = std::env::var(key).ok();
            unsafe {
                std::env::set_var(key, value);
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
            content: content.to_string(),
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
    fn skips_runtime_generated_and_vendored_directories() {
        let root = Path::new("/repo");
        assert!(!should_index_path(
            root,
            Path::new("/repo/state/external-benchmarks/upstream/file.py")
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/target/debug/app")
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/.amai/continuity/project-chat-startup-state.json")
        ));
        assert!(!should_index_path(root, Path::new("/repo/tmp/cache.txt")));
        assert!(!should_index_path(
            root,
            Path::new("/repo/.venv/lib/python3.12/site-packages/pydantic/__init__.py")
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/venv/lib/python3.12/site-packages/pydantic/__init__.py")
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/src/__pycache__/module.cpython-312.pyc")
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/vendor/lock_api-0.4.14/src/rwlock.rs")
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/.kilo/agents/cache/session.md")
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/.opencode/node_modules/package/index.js")
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/third_party/onnxruntime/libonnxruntime.a")
        ));
        assert!(!should_index_path(
            root,
            Path::new(
                "/repo/chimera-pq-v0243-1785459689-backup-20260731T111921Z/tests/fixture.json"
            )
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/backups/src/old.rs")
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/chimera-pq-pre-v0245-backup-20260731T110619Z/tests/fixture.rs")
        ));
        assert!(!should_index_path(
            root,
            Path::new("/repo/BACKUP-2026/src/old.rs")
        ));
        assert!(should_index_path(
            root,
            Path::new("/repo/src/backup_policy.rs")
        ));
        assert!(should_index_file_path(
            root,
            Path::new("/repo/src/backup-helper.rs")
        ));
        assert!(should_index_file_path(
            root,
            Path::new("/repo/src/my-backup-service.rs")
        ));
    }

    #[test]
    fn collect_files_prunes_excluded_runtime_trees_before_descending() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("amai-index-prune-test-{unique}"));
        fs::create_dir_all(root.join("src")).expect("create src");
        fs::create_dir_all(root.join("vendor/lib/src")).expect("create vendor");
        fs::create_dir_all(root.join(".opencode/cache")).expect("create opencode cache");
        fs::create_dir_all(root.join("chimera-pq-v0243-backup-20260731/tests"))
            .expect("create backup tree");
        fs::create_dir_all(root.join("backups/old/src")).expect("create backups tree");
        fs::create_dir_all(root.join("Bug-Bounty/evidence/avito-web"))
            .expect("create evidence tree");
        fs::write(root.join("src/lib.rs"), "pub fn kept() {}\n").expect("write source");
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
        assert_eq!(relative.len(), 3);
        assert!(relative.contains(&PathBuf::from("src/lib.rs")));
        assert!(relative.contains(&PathBuf::from("src/backup-helper.rs")));
        assert!(relative.contains(&PathBuf::from("Bug-Bounty/evidence/avito-web/probe.json")));
        fs::remove_dir_all(root).expect("cleanup fixture");
    }

    #[test]
    fn keeps_canonical_repo_sources() {
        let root = Path::new("/repo");
        assert!(should_index_path(root, Path::new("/repo/src/postgres.rs")));
        assert!(should_index_path(root, Path::new("/repo/README.md")));
        assert!(should_index_path(
            root,
            Path::new("/repo/fixtures/project_alpha/src/lib.rs")
        ));
        assert!(should_index_file_path(
            root,
            Path::new("/repo/Bug-Bounty/evidence/avito-web/probe.json")
        ));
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
        load_runtime_test_env();
        let cfg = AppConfig::from_env()?;
        if !cfg.postgres_dsn.contains("/amai_test") {
            anyhow::bail!(
                "refusing path-page integration test outside disposable amai_test database"
            );
        }
        let client = connect_admin(&cfg).await?;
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
                &file,
                "project",
                "namespace",
                "src/lib.rs",
                &file_hash,
                file_size,
            )
            .await?,
            "a matching cache revision must not trigger another source read or upsert"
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
    async fn scoped_qdrant_candidate_hydration_enforces_pointer_hash_and_duplicate_rules()
    -> anyhow::Result<()> {
        let _test_lock = INDEXER_RUNTIME_FAULT_TEST_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .lock()
            .await;
        load_runtime_test_env();
        let cfg = AppConfig::from_env()?;
        if !cfg.postgres_dsn.contains("/amai_test") {
            anyhow::bail!(
                "refusing scoped hydration integration test outside disposable amai_test database"
            );
        }
        let mut client = connect_admin(&cfg).await?;
        let suffix = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let project_alpha = get_project_by_code(&client, "project_alpha").await?;
        let project_beta = get_project_by_code(&client, "project_beta").await?;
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
        let temp_root = std::env::temp_dir().join(format!("amai-scoped-hydration-{suffix}"));
        fs::create_dir_all(&temp_root)?;
        let source = temp_root.join("lib.rs");
        let content = "pub fn scoped_hydration_probe() -> usize { 7 }\\n";
        fs::write(&source, content)?;
        let shared_point_id = Uuid::new_v4();

        let seed_scope = async |client: &mut tokio_postgres::Client,
                                project: &ProjectRecord,
                                namespace: &NamespaceRecord,
                                path: &str|
               -> anyhow::Result<(Uuid, String, Uuid)> {
            let analyzed = build_runtime_test_analyzed_file(path, &source, content);
            let document_id = Uuid::new_v4();
            let mut points = vector_points_from_embeddings(
                document_id,
                project,
                namespace,
                &analyzed,
                runtime_test_vectors(analyzed.chunk_blueprints.len(), cfg.qdrant_code_dim, 0.25),
            );
            points[0].point_id = shared_point_id;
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
            Ok((document_id, analyzed.file_sha256, chunks[0].chunk_id))
        };

        let (document_alpha, hash_alpha, chunk_alpha) = seed_scope(
            &mut client,
            &project_alpha,
            &namespace_alpha,
            "src/alpha.rs",
        )
        .await?;
        let (document_beta, hash_beta, _chunk_beta) =
            seed_scope(&mut client, &project_beta, &namespace_beta, "src/beta.rs").await?;
        let candidate_alpha = postgres::ScopedQdrantPointCandidate {
            point_id: shared_point_id,
            project_id: project_alpha.project_id,
            namespace_id: namespace_alpha.namespace_id,
            document_id: document_alpha,
            collection_alias: cfg.qdrant_alias_code.clone(),
            file_sha256: Some(hash_alpha.clone()),
        };
        let candidate_beta = postgres::ScopedQdrantPointCandidate {
            point_id: shared_point_id,
            project_id: project_beta.project_id,
            namespace_id: namespace_beta.namespace_id,
            document_id: document_beta,
            collection_alias: cfg.qdrant_alias_code.clone(),
            file_sha256: Some(hash_beta),
        };
        let hydrated = postgres::list_chunks_by_scoped_qdrant_candidates(
            &client,
            &[candidate_alpha.clone(), candidate_beta.clone()],
        )
        .await?;
        assert_eq!(
            hydrated.len(),
            2,
            "same point ID in distinct scopes must hydrate independently"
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
        client.execute(
            "INSERT INTO ami.code_chunks (chunk_id, document_id, project_id, namespace_id, qdrant_point_id, qdrant_collection_alias, chunk_index, total_chunks, start_line, end_line, start_byte, end_byte, content, metadata) SELECT $1, document_id, project_id, namespace_id, qdrant_point_id, qdrant_collection_alias, chunk_index, total_chunks, start_line, end_line, start_byte, end_byte, content, metadata FROM ami.code_chunks WHERE chunk_id = $2",
            &[&duplicate_chunk_id, &chunk_alpha],
        ).await?;
        let ambiguous =
            postgres::list_chunks_by_scoped_qdrant_candidates(&client, &[candidate_alpha]).await;
        assert!(
            ambiguous.is_err(),
            "duplicate pointer rows must fail closed"
        );
        fs::remove_dir_all(&temp_root)?;
        Ok(())
    }

    #[tokio::test]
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
        let qdrant_client = qdrant::connect(&cfg).expect("qdrant");
        qdrant::bootstrap_collections(&qdrant_client, &cfg)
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
                skip_edge_cache_writes: false,
                _memory_permit: acquire_code_index_memory_permit(1)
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
        assert!(rendered.contains("PostgreSQL code-index publication failed"));
        assert!(rendered.contains("forced replace_document_index failure for tests"));
        assert!(rendered.contains("sqlstate=23514"));
        assert!(rendered.contains("removed_unreferenced_points=1"));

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
        assert!(logs.contains("removed_unreferenced_points=1"));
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
        .expect("cleanup qdrant points");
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
        let remediation_dir =
            std::env::temp_dir().join(format!("amai-indexer-remediation-unknown-{unique}"));
        let remediation_dir_value = remediation_dir.display().to_string();
        let _remediation_dir = ScopedEnvVar::set(
            "AMAI_QDRANT_POSTGRES_REMEDIATION_DIR",
            &remediation_dir_value,
        );
        let compensation_called = AtomicBool::new(false);
        let error = ReplaceDocumentIndexError {
            phase: ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown,
            sqlstate_code: Some("40003".to_string()),
            error: anyhow!("postgres commit outcome unknown"),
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
        let bundle_paths = fs::read_dir(&remediation_dir)
            .expect("read remediation dir")
            .map(|entry| entry.expect("dir entry").path())
            .collect::<Vec<_>>();
        assert_eq!(bundle_paths.len(), 1);
        fs::remove_dir_all(&remediation_dir).expect("cleanup remediation dir");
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
        let compensation_called = AtomicBool::new(false);
        let error = ReplaceDocumentIndexError {
            phase: ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown,
            sqlstate_code: Some("40003".to_string()),
            error: anyhow!("postgres commit outcome unknown"),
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
        assert!(!compensation_called.load(AtomicOrdering::SeqCst));
        let rendered = format!("{:#}", returned);
        assert!(rendered.contains(
            "ambiguous postgres commit outcome after qdrant update for existing document"
        ));
        let joined = take_observability_profile_test_logs().join("\n");
        assert!(joined.contains("stage=index_project.qdrant_postgres_failure_verdict"));
        assert!(joined.contains("failure_mode=existing_document_commit_outcome_unknown"));
        assert!(!joined.contains("stage=index_project.qdrant_compensation_after_postgres_failure"));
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
        let blocking_file = temp_root.join("not-a-directory");
        fs::write(&blocking_file, "x").expect("create blocking file");
        let remediation_dir_value = blocking_file.display().to_string();
        let _remediation_dir = ScopedEnvVar::set(
            "AMAI_QDRANT_POSTGRES_REMEDIATION_DIR",
            &remediation_dir_value,
        );
        let error = ReplaceDocumentIndexError {
            phase: ReplaceDocumentIndexErrorPhase::CommitOutcomeUnknown,
            sqlstate_code: Some("40003".to_string()),
            error: anyhow!("postgres commit outcome unknown"),
        };
        let returned = Runtime::new().expect("runtime").block_on(
            handle_replace_document_index_failure_after_qdrant_update(
                Path::new("."),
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
            "evidence/avito-web/probe.json",
        )
        .expect("persist durable marker");
        let marker: super::QdrantOrphanCleanupMarker =
            serde_json::from_slice(&fs::read(&marker_path).expect("read durable marker"))
                .expect("parse durable marker");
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
        assert_eq!(marker.relative_path, "evidence/avito-web/probe.json");
        assert!(
            qdrant_orphan_cleanup_queue_dir(&root)
                .join(marker_path.file_name().unwrap())
                .exists()
        );
        remove_qdrant_orphan_cleanup_marker(&marker_path).expect("remove completed marker");
        remove_qdrant_orphan_cleanup_marker(&marker_path).expect("repeat removal is idempotent");
        assert!(!marker_path.exists());
        fs::remove_dir_all(&root).expect("remove temporary marker root");
    }

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL database named amai_test"]
    async fn snapshot_hash_batch_compares_only_the_current_path_page() -> anyhow::Result<()> {
        let cfg = AppConfig::from_env()?;
        anyhow::ensure!(
            cfg.postgres_dsn
                .split('?')
                .next()
                .unwrap_or(&cfg.postgres_dsn)
                .ends_with("/amai_test"),
            "refusing snapshot hash test outside disposable amai_test database"
        );
        let mut db = connect_admin(&cfg).await?;
        db.batch_execute(
            "CREATE SCHEMA IF NOT EXISTS ami; DROP TABLE IF EXISTS ami.code_documents; CREATE TABLE ami.code_documents (namespace_id uuid NOT NULL, relative_path text NOT NULL, file_sha256 text NOT NULL)",
        )
        .await?;
        let namespace_id = Uuid::from_u128(606);
        let unchanged_hash = "a".repeat(64);
        db.execute(
            "INSERT INTO ami.code_documents (namespace_id, relative_path, file_sha256) VALUES ($1, $2, $3)",
            &[&namespace_id, &"unchanged.rs", &unchanged_hash],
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
        let mut batch = vec![
            ("unchanged.rs".to_string(), 10, unchanged_hash.clone()),
            ("changed.rs".to_string(), 20, "b".repeat(64)),
            ("new.rs".to_string(), 30, "c".repeat(64)),
        ];
        let mut source_revisions = BTreeMap::new();
        let mut changed_paths = Vec::new();
        append_code_index_snapshot_hash_batch(
            &mut db,
            namespace_id,
            &cache_path,
            "project",
            "continuity",
            &mut batch,
            &mut source_revisions,
            &mut changed_paths,
        )
        .await?;
        anyhow::ensure!(batch.is_empty());
        anyhow::ensure!(source_revisions.len() == 3);
        anyhow::ensure!(
            changed_paths == vec![("changed.rs".to_string(), 20), ("new.rs".to_string(), 30)],
            "unchanged paths must not be added to the changed-file queue"
        );
        db.batch_execute("DROP TABLE IF EXISTS ami.code_documents")
            .await?;
        fs::remove_dir_all(cache_root)?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL amai_test and Qdrant 1.17.0 endpoints"]
    async fn durable_cleanup_replay_survives_qdrant_failure_and_serializes_retries()
    -> anyhow::Result<()> {
        let cfg = AppConfig::from_env()?;
        anyhow::ensure!(
            cfg.postgres_dsn
                .split('?')
                .next()
                .unwrap_or(&cfg.postgres_dsn)
                .ends_with("/amai_test"),
            "refusing cleanup replay integration test outside disposable amai_test database"
        );
        anyhow::ensure!(
            cfg.qdrant_url.starts_with("http://127.0.0.1:"),
            "refusing cleanup replay integration test against a non-local Qdrant endpoint"
        );
        let root = PathBuf::from(std::env::var("AMAI_TEST_TEMP_ROOT")?);
        fs::create_dir_all(&root)?;
        let queue_dir = qdrant_orphan_cleanup_queue_dir(&root);
        fs::create_dir_all(&queue_dir)?;
        let mut db = connect_admin(&cfg).await?;
        let mut second_db = connect_admin(&cfg).await?;
        db.batch_execute(
            "CREATE SCHEMA IF NOT EXISTS ami; DROP TABLE IF EXISTS ami.code_chunks; CREATE TABLE ami.code_chunks (qdrant_point_id uuid, project_id uuid NOT NULL, namespace_id uuid NOT NULL, document_id uuid NOT NULL, qdrant_collection_alias text NOT NULL)",
        )
        .await?;

        let client = qdrant_client::Qdrant::from_url(&cfg.qdrant_url).build()?;
        let collection = format!("amai_cleanup_replay_{}", Uuid::new_v4().simple());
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

            for point_id in &live_point_ids {
                db.execute(
                    "INSERT INTO ami.code_chunks (qdrant_point_id, project_id, namespace_id, document_id, qdrant_collection_alias) VALUES ($1, $2, $3, $4, $5)",
                    &[point_id, &project_id, &namespace_id, &first_document_id, &collection],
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
                &collection,
                "src/removed.rs",
            )?;
            let malformed_marker = queue_dir.join("malformed.json");
            fs::write(&malformed_marker, b"{not-json")?;

            // Simulate an outage after durable intent is recorded: replay must leave both
            // valid markers in place, and a later process must be able to retry them.
            let mut unavailable_cfg = cfg.clone();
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

            // Two concurrent maintenance replays must serialize on the same document locks.
            let (left, right) = tokio::join!(
                replay_pending_qdrant_orphan_cleanup(&cfg, &mut db, &root, 16),
                replay_pending_qdrant_orphan_cleanup(&cfg, &mut second_db, &root, 16),
            );
            let completed = left?.saturating_add(right?);
            anyhow::ensure!(completed >= 2, "expected both cleanup markers replayed, got {completed}");
            anyhow::ensure!(!first_marker.exists() && !second_marker.exists());
            anyhow::ensure!(malformed_marker.exists(), "malformed marker must fail closed and remain queued");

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
            .batch_execute("DROP TABLE IF EXISTS ami.code_chunks")
            .await;
        let _ = fs::remove_dir_all(&root);
        result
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
    fn embedding_batches_are_bounded_by_chunk_count_and_bytes() {
        let make_chunk = |size: usize| ChunkBlueprint {
            chunk_index: 0,
            total_chunks: 1,
            start_line: 1,
            end_line: 1,
            start_byte: 0,
            end_byte: size as i32,
            content: "x".repeat(size),
            metadata: json!({}),
        };

        let many_small_chunks = (0..10).map(|_| make_chunk(1024)).collect::<Vec<_>>();
        assert_eq!(
            bounded_embedding_batch_end(&many_small_chunks, 0),
            (
                EMBEDDING_BATCH_MAX_CHUNKS,
                EMBEDDING_BATCH_MAX_CHUNKS * 1024
            )
        );

        let byte_limited_chunks = vec![make_chunk(10 * 1024), make_chunk(10 * 1024)];
        assert_eq!(
            bounded_embedding_batch_end(&byte_limited_chunks, 0),
            (1, 10 * 1024)
        );

        let maximum_chunk = vec![make_chunk(EMBEDDING_BATCH_MAX_BYTES)];
        assert_eq!(
            bounded_embedding_batch_end(&maximum_chunk, 0),
            (1, EMBEDDING_BATCH_MAX_BYTES)
        );
    }

    #[test]
    fn per_document_embedding_budget_caps_chunk_count_and_vector_bytes() {
        assert!(ensure_code_index_embedding_budget(16_384, 768, "within.rs").is_ok());
        assert!(ensure_code_index_embedding_budget(16_385, 1, "too-many.rs").is_err());
        assert!(ensure_code_index_embedding_budget(16_384, 2_048, "too-many-vectors.rs").is_err());
        assert!(ensure_code_index_embedding_budget(0, 768, "empty.rs").is_ok());
    }

    #[test]
    fn weighted_memory_admission_scales_and_caps_at_the_file_limit() {
        assert_eq!(code_index_memory_permit_count(0), 1);
        assert_eq!(code_index_memory_permit_count(1), 1);
        assert_eq!(
            code_index_memory_permit_count(CODE_INDEX_MEMORY_PERMIT_BYTES),
            CODE_INDEX_MEMORY_MULTIPLIER as u32
        );
        assert_eq!(
            code_index_memory_permit_count(MAX_INDEXED_SOURCE_BYTES),
            CODE_INDEX_MEMORY_BUDGET_PERMITS
        );
        assert_eq!(
            code_index_memory_permit_count(MAX_INDEXED_SOURCE_BYTES + 1),
            CODE_INDEX_MEMORY_BUDGET_PERMITS
        );
    }

    #[tokio::test]
    async fn weighted_memory_admission_serializes_concurrent_large_documents() {
        let full_budget = acquire_code_index_memory_permit(MAX_INDEXED_SOURCE_BYTES)
            .await
            .expect("maximum supported file should acquire the complete weighted budget");
        let blocked = tokio::time::timeout(
            std::time::Duration::from_millis(25),
            acquire_code_index_memory_permit(1),
        )
        .await;
        assert!(
            blocked.is_err(),
            "second document must wait while budget is exhausted"
        );
        drop(full_budget);
        let next = tokio::time::timeout(
            std::time::Duration::from_secs(1),
            acquire_code_index_memory_permit(1),
        )
        .await
        .expect("admission should resume after the first document releases its permit")
        .expect("released permits should remain usable");
        drop(next);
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

    #[tokio::test]
    async fn file_hashing_streams_and_matches_in_memory_sha256() -> Result<()> {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().join(format!("amai-stream-hash-{unique}"));
        fs::create_dir_all(&root)?;
        let path = root.join("evidence.json");
        let content = vec![b'x'; 192 * 1024 + 17];
        fs::write(&path, &content)?;
        let (hash, byte_count) = hash_file_sha256(&path).await?;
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
        let error = hash_file_sha256(&path)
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
        let lf = fallback_chunks_with_limits("a\nb\nc\n", 2, 0, 512).await;
        assert_eq!(lf.len(), 2);
        assert_eq!((lf[0].start_byte, lf[0].end_byte), (0, 4));
        assert_eq!((lf[1].start_byte, lf[1].end_byte), (4, 6));
        assert_eq!(lf[0].content, "a\nb\n");
        assert_eq!(lf[1].content, "c\n");

        let crlf = fallback_chunks_with_limits("a\r\nb\r\nc", 2, 0, 512).await;
        assert_eq!(crlf.len(), 2);
        assert_eq!((crlf[0].start_byte, crlf[0].end_byte), (0, 6));
        assert_eq!((crlf[1].start_byte, crlf[1].end_byte), (6, 7));
        assert_eq!(crlf[0].content, "a\r\nb\r\n");
        assert_eq!(crlf[1].content, "c");
    }

    #[tokio::test]
    async fn fallback_chunks_bound_oversized_lines_without_breaking_utf8() {
        let content = "я".repeat(900);
        let chunks = fallback_chunks_with_limits(&content, 40, 0, 512).await;
        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|chunk| chunk.content.len() <= 512));
        assert_eq!(
            chunks
                .iter()
                .map(|chunk| chunk.content.as_str())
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
        assert_eq!(chunks[0].content, "a\nb\nc\n");
        assert_eq!(chunks[1].content, "c\nd\ne\n");
        assert_eq!(chunks[2].content, "e\nf");
    }

    #[test]
    fn embedding_token_budget_splits_chunks_on_utf8_boundaries_and_keeps_source_spans() -> Result<()>
    {
        let content = format!("  {}  ", "я".repeat(700));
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
                content: content.clone(),
                metadata: json!({}),
            }],
        };
        let mut analyzed = analyzed;
        enforce_embedding_token_budget(&mut analyzed, |text| {
            Ok(text
                .char_indices()
                .filter(|(_, character)| !character.is_whitespace())
                .map(|(start, character)| (start, start + character.len_utf8()))
                .collect())
        })?;
        assert_eq!(analyzed.chunk_blueprints.len(), 2);
        for chunk in &analyzed.chunk_blueprints {
            let start = chunk.start_byte as usize;
            let end = chunk.end_byte as usize;
            assert_eq!(
                analyzed.content.get(start..end),
                Some(chunk.content.as_str())
            );
            assert!(
                chunk
                    .content
                    .chars()
                    .filter(|character| !character.is_whitespace())
                    .count()
                    <= MAX_EMBEDDING_TOKENS_PER_CHUNK
            );
        }
        assert_eq!(analyzed.chunk_blueprints[0].start_byte, 0);
        assert_eq!(
            analyzed.chunk_blueprints[1].start_byte,
            (2 + (MAX_EMBEDDING_TOKENS_PER_CHUNK - EMBEDDING_CHUNK_TOKEN_OVERLAP) * 2) as i32
        );
        assert!(analyzed.chunk_blueprints[0].content.starts_with("  "));
        assert!(analyzed.chunk_blueprints[1].content.ends_with("  "));
        assert_eq!(analyzed.chunk_blueprints[1].end_byte, content.len() as i32);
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
                content: content.clone(),
                metadata: json!({"node_types": ["source_file"]}),
            }],
        };
        enforce_embedding_token_budget(&mut analyzed, |text| {
            Ok(if text.is_empty() {
                Vec::new()
            } else {
                vec![(0, text.len())]
            })
        })?;
        assert!(analyzed.chunk_blueprints.len() >= 3);
        let mut reconstructed = String::new();
        for chunk in &analyzed.chunk_blueprints {
            assert!(chunk.content.len() <= MAX_FALLBACK_CHUNK_BYTES);
            assert_eq!(chunk.metadata, json!({"node_types": ["source_file"]}));
            let start = chunk.start_byte as usize;
            let end = chunk.end_byte as usize;
            assert_eq!(
                analyzed.content.get(start..end),
                Some(chunk.content.as_str())
            );
            reconstructed.push_str(&chunk.content);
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
}

#[cfg(test)]
mod automatic_incremental_index_tests {
    use super::*;
    use crate::config::AppConfig;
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
    async fn automatic_incremental_index_skips_unchanged_files_and_cleans_complete_empty_scan()
    -> Result<()> {
        let _cleanup_env_lock = INDEXER_CLEANUP_QUEUE_ENV_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .lock()
            .await;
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
    async fn batched_incremental_index_keeps_stale_documents_until_final_batch() -> Result<()> {
        let _cleanup_env_lock = INDEXER_CLEANUP_QUEUE_ENV_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .lock()
            .await;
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
        let snapshot: CodeIndexSnapshot = serde_json::from_slice(&serde_json::to_vec(&snapshot)?)?;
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
    #[ignore = "requires disposable PostgreSQL amai_test, Qdrant 1.17.0 and cached jina_base_code model"]
    async fn manual_full_incremental_index_batches_and_publishes_real_vectors() -> Result<()> {
        let _cleanup_env_lock = INDEXER_CLEANUP_QUEUE_ENV_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .lock()
            .await;
        let cfg = AppConfig::from_env()?;
        if !cfg.postgres_dsn.contains("/amai_test") {
            anyhow::bail!(
                "refusing real-vector manual index test outside disposable amai_test database"
            );
        }
        let mut db = postgres::connect_admin(&cfg).await?;
        postgres::bootstrap_schema(&db, &cfg).await?;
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
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[tokio::test]
    async fn manual_full_incremental_index_uses_bounded_batches_and_aggregates_stats() -> Result<()>
    {
        let _cleanup_env_lock = INDEXER_CLEANUP_QUEUE_ENV_LOCK
            .get_or_init(|| tokio::sync::Mutex::new(()))
            .lock()
            .await;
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

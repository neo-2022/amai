use anyhow::{Context, Result, anyhow, bail};
use qdrant_client::qdrant::Distance;
use sha2::{Digest, Sha256};
use std::env;
use std::path::{Path, PathBuf};

const DEFAULT_EMBEDDING_INTRA_THREADS: usize = 2;
const MAX_EMBEDDING_INTRA_THREADS: usize = 8;
// Shared hard ceiling for a single document's canonical Qdrant point generation.
// Cleanup uses this to keep its must_not has_id filter within a bounded request.
pub(crate) const MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT: usize = 16_384;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub stack_name: String,
    pub pg_db: String,
    pub app_db_user: String,
    pub app_db_password: String,
    pub postgres_dsn: String,
    pub app_postgres_dsn: String,
    pub qdrant_url: String,
    pub qdrant_http_url: String,
    pub qdrant_collection_code: String,
    pub benchmark_qdrant_http_url: Option<String>,
    pub benchmark_qdrant_collection_code: Option<String>,
    pub qdrant_alias_code: String,
    pub qdrant_collection_memory: String,
    pub qdrant_alias_memory: String,
    pub qdrant_code_dim: u64,
    pub qdrant_memory_dim: u64,
    pub qdrant_distance: String,
    pub s3_endpoint: String,
    pub s3_region: String,
    pub s3_access_key: String,
    pub s3_secret_key: String,
    pub s3_bucket_artifacts: String,
    pub s3_bucket_transcripts: String,
    pub s3_bucket_context: String,
    pub nats_url: String,
    pub nats_http_url: String,
    pub code_embed_model: String,
    pub memory_embed_model: String,
    pub chunk_max_bytes: usize,
    pub fallback_chunk_lines: usize,
    pub fallback_chunk_overlap_lines: usize,
    pub edge_cache_path: PathBuf,
    pub default_retrieval_mode: String,
    pub local_fast_cache_ttl_ms: u128,
}

pub fn qdrant_api_key() -> Result<Option<String>> {
    let configured = env::var("AMI_QDRANT_API_KEY").ok();
    let required =
        parse_qdrant_auth_required(env::var("AMI_REQUIRE_QDRANT_API_KEY").ok().as_deref())?;
    parse_qdrant_api_key(configured, required)
}

fn parse_qdrant_auth_required(configured: Option<&str>) -> Result<bool> {
    match configured {
        None | Some("0") => Ok(false),
        Some("1") => Ok(true),
        Some(value) => bail!("AMI_REQUIRE_QDRANT_API_KEY must be exactly 0 or 1, got {value:?}"),
    }
}

pub fn qdrant_api_key_fingerprint() -> Result<String> {
    Ok(qdrant_api_key()?
        .as_deref()
        .map(|key| format!("{:x}", Sha256::digest(key.as_bytes())))
        .unwrap_or_else(|| "no-api-key".to_string()))
}

pub fn qdrant_http_get(
    http: &reqwest::Client,
    url: impl Into<String>,
) -> Result<reqwest::RequestBuilder> {
    let request = http.get(url.into());
    match qdrant_api_key()? {
        Some(key) => Ok(request.header("api-key", key)),
        None => Ok(request),
    }
}

fn parse_qdrant_api_key(configured: Option<String>, required: bool) -> Result<Option<String>> {
    match (configured, required) {
        (Some(value), _) if value.trim().is_empty() => {
            bail!("AMI_QDRANT_API_KEY is set but empty; provide a non-empty Qdrant API key")
        }
        (Some(value), _) if value.bytes().any(|byte| !(0x21..=0x7e).contains(&byte)) => {
            bail!("AMI_QDRANT_API_KEY must contain printable non-whitespace ASCII characters only")
        }
        (Some(value), true) if value.len() < 32 => {
            bail!(
                "strict Qdrant authentication requires AMI_QDRANT_API_KEY to contain at least 32 bytes"
            )
        }
        (Some(value), _) => Ok(Some(value)),
        (None, true) => {
            bail!("AMI_REQUIRE_QDRANT_API_KEY=1 but AMI_QDRANT_API_KEY is not configured")
        }
        (None, false) => Ok(None),
    }
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        let _ = qdrant_api_key()?;
        Ok(Self {
            stack_name: required("AMI_STACK_NAME")?,
            pg_db: required("AMI_PG_DB")?,
            app_db_user: required("AMI_APP_DB_USER")?,
            app_db_password: required("AMI_APP_DB_PASSWORD")?,
            postgres_dsn: required("AMI_POSTGRES_DSN")?,
            app_postgres_dsn: required("AMI_APP_POSTGRES_DSN")?,
            qdrant_url: required("AMI_QDRANT_URL")?,
            qdrant_http_url: required("AMI_QDRANT_HTTP_URL")?,
            qdrant_collection_code: required("AMI_QDRANT_COLLECTION_CODE")?,
            benchmark_qdrant_http_url: env::var("AMI_BENCHMARK_QDRANT_HTTP_URL").ok(),
            benchmark_qdrant_collection_code: env::var("AMI_BENCHMARK_QDRANT_COLLECTION_CODE").ok(),
            qdrant_alias_code: required("AMI_QDRANT_ALIAS_CODE")?,
            qdrant_collection_memory: required("AMI_QDRANT_COLLECTION_MEMORY")?,
            qdrant_alias_memory: required("AMI_QDRANT_ALIAS_MEMORY")?,
            qdrant_code_dim: required("AMI_QDRANT_CODE_DIM")?
                .parse()
                .context("AMI_QDRANT_CODE_DIM must be u64")?,
            qdrant_memory_dim: required("AMI_QDRANT_MEMORY_DIM")?
                .parse()
                .context("AMI_QDRANT_MEMORY_DIM must be u64")?,
            qdrant_distance: required("AMI_QDRANT_DISTANCE")?,
            s3_endpoint: required("AMI_S3_ENDPOINT")?,
            s3_region: required("AMI_S3_REGION")?,
            s3_access_key: required("AMI_S3_ACCESS_KEY")?,
            s3_secret_key: required("AMI_S3_SECRET_KEY")?,
            s3_bucket_artifacts: required("AMI_S3_BUCKET_ARTIFACTS")?,
            s3_bucket_transcripts: required("AMI_S3_BUCKET_TRANSCRIPTS")?,
            s3_bucket_context: required("AMI_S3_BUCKET_CONTEXT")?,
            nats_url: required("AMI_NATS_URL")?,
            nats_http_url: required("AMI_NATS_HTTP_URL")?,
            code_embed_model: required("AMI_CODE_EMBED_MODEL")?,
            memory_embed_model: required("AMI_MEMORY_EMBED_MODEL")?,
            chunk_max_bytes: required("AMI_CHUNK_MAX_BYTES")?
                .parse()
                .context("AMI_CHUNK_MAX_BYTES must be usize")?,
            fallback_chunk_lines: required("AMI_FALLBACK_CHUNK_LINES")?
                .parse()
                .context("AMI_FALLBACK_CHUNK_LINES must be usize")?,
            fallback_chunk_overlap_lines: required("AMI_FALLBACK_CHUNK_OVERLAP_LINES")?
                .parse()
                .context("AMI_FALLBACK_CHUNK_OVERLAP_LINES must be usize")?,
            edge_cache_path: PathBuf::from(required("AMI_EDGE_CACHE_PATH")?),
            default_retrieval_mode: required("AMI_DEFAULT_RETRIEVAL_MODE")?,
            local_fast_cache_ttl_ms: required("AMI_LOCAL_FAST_CACHE_TTL_MS")?
                .parse()
                .context("AMI_LOCAL_FAST_CACHE_TTL_MS must be u128")?,
        })
    }

    pub fn qdrant_distance(&self) -> Result<Distance> {
        match self.qdrant_distance.as_str() {
            "cosine" | "Cosine" => Ok(Distance::Cosine),
            "dot" | "Dot" => Ok(Distance::Dot),
            "euclid" | "Euclid" => Ok(Distance::Euclid),
            "manhattan" | "Manhattan" => Ok(Distance::Manhattan),
            other => Err(anyhow!("unsupported Qdrant distance: {other}")),
        }
    }
}

pub fn discover_repo_root(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        return normalize_repo_root(path);
    }

    if let Ok(value) = env::var("AMAI_REPO_ROOT") {
        let candidate = PathBuf::from(value);
        if is_repo_root(&candidate) {
            return normalize_repo_root(&candidate);
        }
    }

    if let Some(repo_root) = env::current_dir()
        .ok()
        .and_then(|cwd| search_repo_root_from(&cwd))
    {
        return Ok(repo_root);
    }

    if let Some(repo_root) = env::current_exe()
        .ok()
        .and_then(|exe| search_repo_root_from(&exe))
    {
        return Ok(repo_root);
    }

    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    if is_repo_root(manifest_dir) {
        return normalize_repo_root(manifest_dir);
    }

    bail!(
        "failed to discover Amai repo root; run from the repo, set AMAI_REPO_ROOT, or pass an explicit path"
    )
}

/// Resolve a conservative ONNX intra-op thread budget for all Amai text embedders.
/// FastEmbed otherwise uses the host's full CPU affinity, which can greatly exceed
/// the CPU quota of a systemd service/container and multiply native inference memory.
/// Derive code-index ONNX threads from the live Resource Governor CPU budget.
/// The environment value is an operator-defined upper bound, not a hardware default.
pub fn embedding_intra_threads_for_budget(cpu_budget_cores: Option<f64>) -> Result<usize> {
    let configured_cap = match env::var("AMI_EMBEDDING_INTRA_THREADS") {
        Ok(value) => Some(value),
        Err(env::VarError::NotPresent) => None,
        Err(error) => return Err(error.into()),
    };
    resolve_embedding_intra_threads_for_budget(cpu_budget_cores, configured_cap.as_deref())
}

fn resolve_embedding_intra_threads_for_budget(
    cpu_budget_cores: Option<f64>,
    configured_cap: Option<&str>,
) -> Result<usize> {
    let cap = configured_cap
        .map(str::parse::<usize>)
        .transpose()
        .context("AMI_EMBEDDING_INTRA_THREADS must be a positive integer operator cap")?;
    if cap == Some(0) {
        bail!("AMI_EMBEDDING_INTRA_THREADS must be greater than zero");
    }
    let detected = cpu_budget_cores
        .filter(|budget| budget.is_finite() && *budget > 0.0)
        .map(|budget| budget.floor().min(usize::MAX as f64) as usize)
        .unwrap_or(1)
        .max(1);
    Ok(cap.map_or(detected, |cap| detected.min(cap)))
}

pub fn embedding_intra_threads() -> Result<usize> {
    let configured = match env::var("AMI_EMBEDDING_INTRA_THREADS") {
        Ok(value) => Some(value),
        Err(env::VarError::NotPresent) => None,
        Err(error) => return Err(error.into()),
    };
    parse_embedding_intra_threads(configured.as_deref())
}

fn parse_embedding_intra_threads(configured: Option<&str>) -> Result<usize> {
    let threads = configured
        .map(str::parse::<usize>)
        .transpose()
        .context("AMI_EMBEDDING_INTRA_THREADS must be an integer")?
        .unwrap_or(DEFAULT_EMBEDDING_INTRA_THREADS);
    if !(1..=MAX_EMBEDDING_INTRA_THREADS).contains(&threads) {
        bail!(
            "AMI_EMBEDDING_INTRA_THREADS must be between 1 and {MAX_EMBEDDING_INTRA_THREADS}, got {threads}"
        );
    }
    Ok(threads)
}

#[cfg(test)]
mod embedding_thread_budget_tests {
    use super::{
        parse_embedding_intra_threads, parse_qdrant_api_key, parse_qdrant_auth_required,
        resolve_embedding_intra_threads_for_budget,
    };

    #[test]
    fn qdrant_auth_strict_mode_accepts_only_explicit_boolean_values() {
        assert!(!parse_qdrant_auth_required(None).unwrap());
        assert!(!parse_qdrant_auth_required(Some("0")).unwrap());
        assert!(parse_qdrant_auth_required(Some("1")).unwrap());
        for invalid in ["", "true", "yes", "2", " 1"] {
            assert!(parse_qdrant_auth_required(Some(invalid)).is_err());
        }
    }

    #[test]
    fn qdrant_api_key_is_optional_until_strict_mode_is_enabled() {
        assert_eq!(parse_qdrant_api_key(None, false).unwrap(), None);
        assert!(parse_qdrant_api_key(None, true).is_err());
        assert!(parse_qdrant_api_key(Some("  ".to_string()), false).is_err());
        assert!(parse_qdrant_api_key(Some("short".to_string()), true).is_err());
        assert!(
            parse_qdrant_api_key(Some("key-with\nnewline-0123456789abcdef".to_string()), true)
                .is_err()
        );
        assert_eq!(
            parse_qdrant_api_key(Some("test-key-not-a-secret-0123456789ab".to_string()), true)
                .unwrap(),
            Some("test-key-not-a-secret-0123456789ab".to_string())
        );
    }

    #[test]
    fn code_index_thread_budget_tracks_cpu_capacity_and_operator_upper_bound() {
        assert_eq!(
            resolve_embedding_intra_threads_for_budget(None, None).unwrap(),
            1
        );
        assert_eq!(
            resolve_embedding_intra_threads_for_budget(Some(0.5), None).unwrap(),
            1
        );
        assert_eq!(
            resolve_embedding_intra_threads_for_budget(Some(1.9), None).unwrap(),
            1
        );
        assert_eq!(
            resolve_embedding_intra_threads_for_budget(Some(3.9), None).unwrap(),
            3
        );
        assert_eq!(
            resolve_embedding_intra_threads_for_budget(Some(16.0), None).unwrap(),
            16
        );
    }

    #[test]
    fn code_index_thread_budget_respects_operator_cap_without_fixed_maximum() {
        assert_eq!(
            resolve_embedding_intra_threads_for_budget(Some(8.0), Some("2")).unwrap(),
            2
        );
        assert_eq!(
            resolve_embedding_intra_threads_for_budget(Some(1.0), Some("2")).unwrap(),
            1
        );
        assert_eq!(
            resolve_embedding_intra_threads_for_budget(Some(16.0), Some("12")).unwrap(),
            12
        );
        assert!(resolve_embedding_intra_threads_for_budget(Some(8.0), Some("0")).is_err());
    }

    #[test]
    fn embedding_thread_budget_defaults_to_two() {
        assert_eq!(parse_embedding_intra_threads(None).unwrap(), 2);
    }

    #[test]
    fn embedding_thread_budget_accepts_supported_values() {
        for value in ["1", "2", "4", "8"] {
            assert_eq!(
                parse_embedding_intra_threads(Some(value)).unwrap(),
                value.parse::<usize>().unwrap()
            );
        }
    }

    #[test]
    fn embedding_thread_budget_rejects_invalid_values() {
        for value in ["", "zero", "0", "9"] {
            assert!(parse_embedding_intra_threads(Some(value)).is_err());
        }
    }
}

pub fn normalize_repo_root(path: &Path) -> Result<PathBuf> {
    let canonical = path
        .canonicalize()
        .with_context(|| format!("failed to resolve {}", path.display()))?;
    if !is_repo_root(&canonical) {
        bail!(
            "{} is not an Amai repo root (expected Cargo.toml, compose.yaml, scripts/run_mcp_stdio.sh)",
            canonical.display()
        );
    }
    Ok(canonical)
}

pub fn is_repo_root(path: &Path) -> bool {
    path.join("Cargo.toml").is_file()
        && path.join("compose.yaml").is_file()
        && path.join("scripts/run_mcp_stdio.sh").is_file()
}

fn search_repo_root_from(path: &Path) -> Option<PathBuf> {
    for ancestor in path.ancestors() {
        if is_repo_root(ancestor) {
            return normalize_repo_root(ancestor).ok();
        }
    }
    None
}

fn required(key: &str) -> Result<String> {
    env::var(key).with_context(|| format!("missing environment variable {key}"))
}

// ponytail: tiny standalone embedder surface so skill ranking doesn't pull in the whole retrieval module
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use fastembed::{EmbeddingModel, InitOptions, TextEmbedding};
use tokio::sync::Semaphore;

use crate::config::AppConfig;

struct CachedEmbedder {
    model: String,
    intra_threads: usize,
    embedder: TextEmbedding,
    query_cache: HashMap<String, Vec<f32>>,
}

static EMBEDDER_CACHE: OnceLock<Mutex<Option<CachedEmbedder>>> = OnceLock::new();
// FastEmbed/ONNX calls are synchronous and CPU-bound. Keep them off Tokio worker threads and
// bound the blocking pool to one model operation, matching the single shared session/cache.
static EMBEDDING_WORK_GATE: OnceLock<Arc<Semaphore>> = OnceLock::new();

fn embedding_work_gate() -> Arc<Semaphore> {
    Arc::clone(EMBEDDING_WORK_GATE.get_or_init(|| Arc::new(Semaphore::new(1))))
}

async fn acquire_embedding_work_permit() -> Result<tokio::sync::OwnedSemaphorePermit> {
    embedding_work_gate()
        .acquire_owned()
        .await
        .context("embedding work gate was closed")
}

async fn run_embedding_work<T, F>(
    started: Instant,
    permit: tokio::sync::OwnedSemaphorePermit,
    work: F,
) -> Result<(T, u128)>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T> + Send + 'static,
{
    // The caller acquires before copying the batch or entering the blocking pool, so queued
    // requests do not multiply their owned input buffers. The permit moves into the worker and
    // survives cancellation/drop of the async caller while ONNX runs.
    let output = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        work()
    })
    .await
    .context("FastEmbed blocking worker failed to join")??;
    Ok((output, started.elapsed().as_millis()))
}

pub(crate) fn code_embedding_model(model_name: &str) -> Result<EmbeddingModel> {
    match model_name {
        "jina_base_code" => Ok(EmbeddingModel::JinaEmbeddingsV2BaseCode),
        "multilingual_e5_small" => Ok(EmbeddingModel::MultilingualE5Small),
        "multilingual_e5_base" => Ok(EmbeddingModel::MultilingualE5Base),
        other => Err(anyhow!("unsupported code embedding model: {other}")),
    }
}

pub(crate) fn memory_embedding_model(model_name: &str) -> Result<EmbeddingModel> {
    match model_name {
        "multilingual_e5_small" => Ok(EmbeddingModel::MultilingualE5Small),
        "multilingual_e5_base" => Ok(EmbeddingModel::MultilingualE5Base),
        other => Err(anyhow!("unsupported memory embedding model: {other}")),
    }
}

fn build_embedder(model_name: &str, intra_threads: usize) -> Result<TextEmbedding> {
    TextEmbedding::try_new(
        InitOptions::new(code_embedding_model(model_name)?)
            .with_show_download_progress(false)
            .with_intra_threads(intra_threads),
    )
}

pub(crate) async fn embed_text(cfg: &AppConfig, text: &str) -> Result<(Vec<f32>, u128)> {
    let (vectors, duration) = embed_text_batch(cfg, &[text.to_string()]).await?;
    let vector = vectors
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("semantic embedder returned no vector"))?;
    Ok((vector, duration))
}

pub(crate) async fn embed_text_batch(
    cfg: &AppConfig,
    texts: &[String],
) -> Result<(Vec<Vec<f32>>, u128)> {
    let model_name = cfg.code_embed_model.clone();
    let intra_threads = crate::config::embedding_intra_threads()?;
    let started = Instant::now();
    let permit = acquire_embedding_work_permit().await?;
    let texts = texts.to_vec();
    run_embedding_work(started, permit, move || {
        embed_text_batch_blocking(&model_name, intra_threads, &texts)
    })
    .await
}

fn embedding_session_matches(
    cached_model: &str,
    cached_threads: usize,
    requested_model: &str,
    requested_threads: usize,
) -> bool {
    cached_model == requested_model && cached_threads == requested_threads
}

fn ensure_embedding_batch_cardinality(expected: usize, actual: usize) -> Result<()> {
    anyhow::ensure!(
        expected == actual,
        "FastEmbed returned {actual} vectors for {expected} input texts"
    );
    Ok(())
}

fn embed_text_batch_blocking(
    model_name: &str,
    intra_threads: usize,
    texts: &[String],
) -> Result<Vec<Vec<f32>>> {
    let cache = EMBEDDER_CACHE.get_or_init(|| Mutex::new(None));
    let mut guard = cache
        .lock()
        .map_err(|_| anyhow!("embedder cache lock poisoned"))?;
    let needs_rebuild = guard
        .as_ref()
        .map(|cached| {
            !embedding_session_matches(
                &cached.model,
                cached.intra_threads,
                model_name,
                intra_threads,
            )
        })
        .unwrap_or(true);
    if needs_rebuild {
        *guard = Some(CachedEmbedder {
            model: model_name.to_string(),
            intra_threads,
            embedder: build_embedder(model_name, intra_threads)?,
            query_cache: HashMap::new(),
        });
    }
    let cached = guard
        .as_mut()
        .ok_or_else(|| anyhow!("embedder cache unexpectedly empty"))?;

    let mut result: Vec<Option<Vec<f32>>> = vec![None; texts.len()];
    let mut batch_inputs: Vec<String> = Vec::new();
    let mut batch_index: Vec<usize> = Vec::new();
    for (index, text) in texts.iter().enumerate() {
        if let Some(vector) = cached.query_cache.get(text).cloned() {
            result[index] = Some(vector);
        } else {
            batch_inputs.push(text.clone());
            batch_index.push(index);
        }
    }

    if !batch_inputs.is_empty() {
        let embeddings = cached.embedder.embed(&batch_inputs, None)?;
        ensure_embedding_batch_cardinality(batch_inputs.len(), embeddings.len())?;
        for (offset, vector) in embeddings.into_iter().enumerate() {
            let index = batch_index[offset];
            let text = &batch_inputs[offset];
            result[index] = Some(vector.clone());
            if cached.query_cache.len() >= 384
                && let Some(oldest_key) = cached.query_cache.keys().next().cloned()
            {
                cached.query_cache.remove(&oldest_key);
            }
            cached.query_cache.insert(text.clone(), vector);
        }
    }

    let vectors = result
        .into_iter()
        .enumerate()
        .map(|(index, maybe)| {
            maybe.ok_or_else(|| anyhow!("FastEmbed did not produce a vector for input {index}"))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(vectors)
}

pub(crate) fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.is_empty() || b.is_empty() || a.len() != b.len() {
        return 0.0;
    }
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }
    dot / (norm_a * norm_b)
}

// --- Эмбеддинги смысловой памяти (memory_cards): отдельная модель cfg.memory_embed_model. ---

struct MemoryEmbedder {
    model: String,
    intra_threads: usize,
    embedder: TextEmbedding,
}

static MEMORY_EMBEDDER_CACHE: OnceLock<Mutex<Option<MemoryEmbedder>>> = OnceLock::new();

fn memory_embedder_can_reuse_code_session(code_model: &str, memory_model: &str) -> bool {
    code_model == memory_model
        && code_embedding_model(code_model).is_ok()
        && memory_embedding_model(memory_model).is_ok()
}

/// Эмбеддинг текстов памяти. Для семейства e5 добавляется обязательный префикс
/// `passage: ` (хранимый текст) или `query: ` (поисковый запрос).
pub(crate) async fn embed_memory_texts(
    cfg: &AppConfig,
    texts: &[String],
    as_query: bool,
) -> Result<Vec<Vec<f32>>> {
    let code_model = cfg.code_embed_model.clone();
    let memory_model = cfg.memory_embed_model.clone();
    let intra_threads = crate::config::embedding_intra_threads()?;
    let started = Instant::now();
    let permit = acquire_embedding_work_permit().await?;
    let texts = texts.to_vec();
    let (vectors, _) = run_embedding_work(started, permit, move || {
        embed_memory_texts_blocking(&code_model, &memory_model, intra_threads, &texts, as_query)
    })
    .await?;
    Ok(vectors)
}

fn embed_memory_texts_blocking(
    code_model: &str,
    memory_model: &str,
    intra_threads: usize,
    texts: &[String],
    as_query: bool,
) -> Result<Vec<Vec<f32>>> {
    let model = memory_embedding_model(memory_model)?;
    let prefix = if as_query { "query: " } else { "passage: " };
    let inputs: Vec<String> = texts.iter().map(|text| format!("{prefix}{text}")).collect();
    if memory_embedder_can_reuse_code_session(code_model, memory_model) {
        // Both roles use the same E5 model and differ only by the mandatory input prefix.
        // Reuse the process-wide code/query session instead of loading a second ONNX session.
        if let Some(cache) = MEMORY_EMBEDDER_CACHE.get() {
            let mut guard = cache
                .lock()
                .map_err(|_| anyhow!("memory embedder cache lock poisoned"))?;
            *guard = None;
        }
        return embed_text_batch_blocking(code_model, intra_threads, &inputs);
    }
    let cache = MEMORY_EMBEDDER_CACHE.get_or_init(|| Mutex::new(None));
    let mut guard = cache
        .lock()
        .map_err(|_| anyhow!("memory embedder cache lock poisoned"))?;
    let needs_rebuild = guard
        .as_ref()
        .map(|cached| {
            !embedding_session_matches(
                &cached.model,
                cached.intra_threads,
                memory_model,
                intra_threads,
            )
        })
        .unwrap_or(true);
    if needs_rebuild {
        *guard = Some(MemoryEmbedder {
            model: memory_model.to_string(),
            intra_threads,
            embedder: TextEmbedding::try_new(
                InitOptions::new(model)
                    .with_show_download_progress(false)
                    .with_intra_threads(intra_threads),
            )?,
        });
    }
    let cached = guard
        .as_mut()
        .ok_or_else(|| anyhow!("memory embedder cache unexpectedly empty"))?;
    let embeddings = cached.embedder.embed(&inputs, None)?;
    ensure_embedding_batch_cardinality(inputs.len(), embeddings.len())?;
    Ok(embeddings)
}

#[cfg(test)]
mod embedding_session_sharing_tests {
    use super::memory_embedder_can_reuse_code_session;

    #[test]
    fn same_e5_model_shares_one_code_and_memory_session() {
        assert!(memory_embedder_can_reuse_code_session(
            "multilingual_e5_small",
            "multilingual_e5_small"
        ));
        assert!(memory_embedder_can_reuse_code_session(
            "multilingual_e5_base",
            "multilingual_e5_base"
        ));
        assert!(!memory_embedder_can_reuse_code_session(
            "jina_base_code",
            "multilingual_e5_small"
        ));
        assert!(!memory_embedder_can_reuse_code_session(
            "multilingual_e5_small",
            "multilingual_e5_base"
        ));
    }

    #[test]
    fn embedding_model_registry_has_one_canonical_supported_name_mapping() {
        use super::{code_embedding_model, memory_embedding_model};

        assert!(code_embedding_model("jina_base_code").is_ok());
        assert!(code_embedding_model("multilingual_e5_small").is_ok());
        assert!(code_embedding_model("multilingual_e5_base").is_ok());
        assert!(code_embedding_model("unknown").is_err());
        assert!(memory_embedding_model("multilingual_e5_small").is_ok());
        assert!(memory_embedding_model("multilingual_e5_base").is_ok());
        assert!(memory_embedding_model("jina_base_code").is_err());
    }

    #[test]
    fn embedding_session_cache_identity_includes_thread_count() {
        use super::embedding_session_matches;

        assert!(embedding_session_matches(
            "jina_base_code",
            2,
            "jina_base_code",
            2
        ));
        assert!(!embedding_session_matches(
            "jina_base_code",
            2,
            "jina_base_code",
            4
        ));
        assert!(!embedding_session_matches(
            "jina_base_code",
            2,
            "multilingual_e5_small",
            2
        ));
    }

    #[test]
    fn fastembed_batch_cardinality_mismatch_returns_an_error() {
        use super::ensure_embedding_batch_cardinality;

        assert!(ensure_embedding_batch_cardinality(3, 3).is_ok());
        assert!(ensure_embedding_batch_cardinality(3, 2).is_err());
        assert!(ensure_embedding_batch_cardinality(0, 0).is_ok());
    }
}

#[cfg(test)]
mod embedding_async_execution_tests {
    use std::time::Duration;

    use super::{acquire_embedding_work_permit, run_embedding_work};

    #[tokio::test(flavor = "current_thread")]
    async fn dropped_caller_keeps_embedding_gate_until_worker_finishes() {
        let (first_started_tx, first_started_rx) = tokio::sync::oneshot::channel();
        let (first_release_tx, first_release_rx) = std::sync::mpsc::channel();
        let first = tokio::spawn(async move {
            let permit = acquire_embedding_work_permit().await?;
            run_embedding_work(std::time::Instant::now(), permit, move || {
                let _ = first_started_tx.send(());
                first_release_rx.recv().map_err(|error| {
                    anyhow::anyhow!("first blocking worker release failed: {error}")
                })?;
                Ok(())
            })
            .await
        });
        first_started_rx
            .await
            .expect("first blocking worker did not start");

        // Dropping the async caller cannot free the permit while spawn_blocking continues.
        first.abort();
        let (second_started_tx, mut second_started_rx) = tokio::sync::oneshot::channel();
        let second = tokio::spawn(async move {
            let permit = acquire_embedding_work_permit().await?;
            run_embedding_work(std::time::Instant::now(), permit, move || {
                let _ = second_started_tx.send(());
                Ok(())
            })
            .await
        });
        let second_started_before_release =
            tokio::time::timeout(Duration::from_millis(25), &mut second_started_rx)
                .await
                .is_ok();
        // Always release the first native worker before asserting, so a regression cannot leave
        // a detached spawn_blocking closure hanging during test-runtime shutdown.
        first_release_tx
            .send(())
            .expect("first blocking worker could not be released");
        assert!(
            !second_started_before_release,
            "second ONNX operation started while the cancelled caller's worker was still alive"
        );
        tokio::time::timeout(Duration::from_millis(500), &mut second_started_rx)
            .await
            .expect("second blocking worker stayed queued after the first worker completed")
            .expect("second blocking worker did not start");
        second
            .await
            .expect("second async embedding task panicked")
            .expect("second blocking embedding operation failed");
    }
}

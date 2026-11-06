//! Векторный (ассоциативный) слой смысловой памяти: карточки memory_cards индексируются
//! в Qdrant (`memory_cards_active`) моделью `memory_embed_model` (multilingual e5, понимает русский).
//! Postgres остаётся истиной; Qdrant — ускоритель. Любая ошибка вектора не ломает FTS-recall.

use anyhow::{Context, Result, bail};
use qdrant_client::Payload;
use qdrant_client::qdrant::{
    Condition, DeletePointsBuilder, Filter, PointStruct, PointsIdsList, SearchPointsBuilder,
    UpsertPointsBuilder,
};
use serde::Deserialize;
use serde_json::json;
use tokio_postgres::{Client, Row};
use uuid::Uuid;

use crate::config::AppConfig;
use crate::{embed, qdrant};

#[derive(Debug, Clone, Deserialize)]
pub struct MemoryRetrievalPolicy {
    pub policy_version: String,
    pub minimum_semantic_similarity: f32,
    pub semantic_preferred_fraction: f64,
}

/// Load the runtime policy from the canonical repository config; invalid policy disables only
/// the semantic lane at the caller, preserving the authoritative PostgreSQL lexical fallback.
pub fn memory_retrieval_policy() -> Result<MemoryRetrievalPolicy> {
    let repo_root = crate::config::discover_repo_root(None)
        .context("failed to locate repository for memory retrieval policy")?;
    let policy_path = repo_root.join("config/memory_retrieval.toml");
    let policy_text = std::fs::read_to_string(&policy_path)
        .with_context(|| format!("failed to read {}", policy_path.display()))?;
    let policy: MemoryRetrievalPolicy = toml::from_str(&policy_text)
        .with_context(|| format!("invalid {}", policy_path.display()))?;
    if policy.policy_version.trim().is_empty()
        || !policy.minimum_semantic_similarity.is_finite()
        || !(0.0..=1.0).contains(&policy.minimum_semantic_similarity)
        || !policy.semantic_preferred_fraction.is_finite()
        || !(0.0..=1.0).contains(&policy.semantic_preferred_fraction)
    {
        bail!(
            "memory retrieval policy has an invalid version, similarity threshold, or fusion fraction"
        );
    }
    Ok(policy)
}

fn card_text(title: &str, summary: &str, body: &str) -> String {
    let mut text = format!("{title}. {body}");
    if !summary.is_empty() && !body.contains(summary) {
        text.push_str(". ");
        text.push_str(summary);
    }
    text.chars().take(2000).collect()
}

/// Индексирует до `limit` активных текущих карточек без вектора. Возвращает число проиндексированных.
pub async fn index_pending_cards(cfg: &AppConfig, db: &Client, limit: i64) -> Result<usize> {
    let rows = db
        .query(
            r#"
            SELECT mc.memory_card_id, mc.title, mc.summary, mc.body, mc.project_id, mc.namespace_id,
                   p.code, n.code
            FROM ami.memory_cards mc
            JOIN ami.projects p ON p.project_id = mc.project_id
            JOIN ami.namespaces n ON n.namespace_id = mc.namespace_id
            WHERE mc.status = 'active' AND mc.truth_state = 'current'
              AND mc.qdrant_point_id IS NULL
            ORDER BY mc.created_at, mc.memory_card_id
            LIMIT $1
            "#,
            &[&limit],
        )
        .await
        .context("memory vectors: pending scan failed")?;
    index_card_rows(cfg, db, rows).await
}

/// Index a just-created card directly so a backlog of older cards cannot starve its vector.
pub async fn index_memory_card_by_id(
    cfg: &AppConfig,
    db: &Client,
    memory_card_id: Uuid,
) -> Result<bool> {
    let rows = db
        .query(
            r#"
            SELECT mc.memory_card_id, mc.title, mc.summary, mc.body, mc.project_id, mc.namespace_id,
                   p.code, n.code
            FROM ami.memory_cards mc
            JOIN ami.projects p ON p.project_id = mc.project_id
            JOIN ami.namespaces n ON n.namespace_id = mc.namespace_id
            WHERE mc.memory_card_id = $1
              AND mc.status = 'active' AND mc.truth_state = 'current'
              AND mc.qdrant_point_id IS NULL
            "#,
            &[&memory_card_id],
        )
        .await
        .context("memory vectors: card lookup failed")?;
    if rows.is_empty() {
        return Ok(false);
    }
    Ok(index_card_rows(cfg, db, rows).await? > 0)
}

async fn index_card_rows(cfg: &AppConfig, db: &Client, rows: Vec<Row>) -> Result<usize> {
    if rows.is_empty() {
        return Ok(0);
    }
    let texts: Vec<String> = rows
        .iter()
        .map(|row| card_text(row.get(1), row.get(2), row.get(3)))
        .collect();
    let vectors = embed::embed_memory_texts(cfg, &texts, false)?;
    let qdrant_client = qdrant::connect(cfg)?;
    let mut points = Vec::with_capacity(rows.len());
    for (row, vector) in rows.iter().zip(vectors) {
        let card_id: Uuid = row.get(0);
        let project_id: Uuid = row.get(4);
        let namespace_id: Uuid = row.get(5);
        let project_code: String = row.get(6);
        let namespace_code: String = row.get(7);
        let payload: Payload = json!({
            "memory_card_id": card_id.to_string(),
            "project_id": project_id.to_string(),
            "namespace_id": namespace_id.to_string(),
            "project_code": project_code,
            "namespace_code": namespace_code,
        })
        .try_into()?;
        points.push(PointStruct::new(card_id.to_string(), vector, payload));
    }
    qdrant_client
        .upsert_points(UpsertPointsBuilder::new(&cfg.qdrant_alias_memory, points).wait(true))
        .await
        .context("memory vectors: upsert failed")?;

    let ids: Vec<Uuid> = rows.iter().map(|row| row.get(0)).collect();
    let updated = match db
        .query(
            "UPDATE ami.memory_cards SET qdrant_point_id = memory_card_id, qdrant_collection_alias = $2 WHERE memory_card_id = ANY($1) AND status = 'active' AND truth_state = 'current' RETURNING memory_card_id",
            &[&ids, &cfg.qdrant_alias_memory],
        )
        .await
    {
        Ok(updated) => updated,
        Err(error) => {
            // The write outcome may be ambiguous. Do not delete points here: a concurrent
            // indexer may already have committed the same pointer in PostgreSQL.
            return Err(error).context("memory vectors: pointer update failed");
        }
    };
    let indexed_ids: std::collections::HashSet<Uuid> =
        updated.iter().map(|row| row.get(0)).collect();
    let stale_ids: Vec<_> = ids.iter().filter(|id| !indexed_ids.contains(id)).collect();
    if !stale_ids.is_empty() {
        qdrant_client
            .delete_points(
                DeletePointsBuilder::new(&cfg.qdrant_alias_memory)
                    .wait(true)
                    .points(PointsIdsList {
                        ids: stale_ids.iter().map(|id| id.to_string().into()).collect(),
                    }),
            )
            .await
            .context("memory vectors: stale upsert cleanup failed")?;
    }
    Ok(indexed_ids.len())
}

/// Ближайшие по смыслу карточки в проекте/namespace: (memory_card_id, косинусная близость).
pub async fn search_cards(
    cfg: &AppConfig,
    project_code: &str,
    namespace_code: &str,
    query: &str,
    limit: u64,
) -> Result<Vec<(Uuid, f32)>> {
    let vector = embed::embed_memory_texts(cfg, &[query.to_string()], true)?
        .into_iter()
        .next()
        .context("memory vectors: empty query embedding")?;
    let client = qdrant::connect(cfg)?;
    let response = client
        .search_points(
            SearchPointsBuilder::new(&cfg.qdrant_alias_memory, vector, limit)
                .filter(Filter::must([
                    Condition::matches("project_code", project_code.to_string()),
                    Condition::matches("namespace_code", namespace_code.to_string()),
                ]))
                .with_payload(true),
        )
        .await
        .context("memory vectors: search failed")?;
    Ok(response
        .result
        .into_iter()
        .filter_map(|point| {
            let id = point.payload.get("memory_card_id")?.as_str()?.to_string();
            Some((Uuid::parse_str(&id).ok()?, point.score))
        })
        .collect())
}

/// Убирает векторы карточек, которые больше не активны/текущие (забыты, заменены, архивированы).
pub async fn drop_inactive_card_points(cfg: &AppConfig, db: &Client) -> Result<usize> {
    let rows = db
        .query(
            r#"
            SELECT memory_card_id FROM ami.memory_cards
            WHERE qdrant_point_id IS NOT NULL
              AND (status <> 'active' OR truth_state <> 'current')
            LIMIT 500
            "#,
            &[],
        )
        .await
        .context("memory vectors: inactive scan failed")?;
    if rows.is_empty() {
        return Ok(0);
    }
    let ids: Vec<Uuid> = rows.iter().map(|row| row.get(0)).collect();
    let client = qdrant::connect(cfg)?;
    client
        .delete_points(
            DeletePointsBuilder::new(&cfg.qdrant_alias_memory)
                .wait(true)
                .points(PointsIdsList {
                    ids: ids.iter().map(|id| id.to_string().into()).collect(),
                }),
        )
        .await
        .context("memory vectors: delete failed")?;
    db.execute(
        "UPDATE ami.memory_cards SET qdrant_point_id = NULL, qdrant_collection_alias = NULL WHERE memory_card_id = ANY($1)",
        &[&ids],
    )
    .await
    .context("memory vectors: pointer clear failed")?;
    Ok(ids.len())
}

#[cfg(test)]
mod tests {
    #[test]
    fn semantic_retrieval_policy_is_versioned_and_in_range() {
        let policy = super::memory_retrieval_policy().expect("valid memory retrieval policy");
        assert!(!policy.policy_version.is_empty());
        assert!(policy.minimum_semantic_similarity.is_finite());
        assert!((0.0..=1.0).contains(&policy.minimum_semantic_similarity));
        assert!(policy.semantic_preferred_fraction.is_finite());
        assert!((0.0..=1.0).contains(&policy.semantic_preferred_fraction));
    }
}

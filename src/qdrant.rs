use crate::{
    config::{AppConfig, MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT},
    postgres,
};
use anyhow::{Context, Result, bail};
use qdrant_client::qdrant::{
    Condition, CreateAliasBuilder, CreateCollectionBuilder, CreateFieldIndexCollectionBuilder,
    DeletePointsBuilder, Distance, FieldType, Filter, GetPointsBuilder, PayloadSchemaType, PointId,
    PointStruct, ReadConsistencyType, ScoredPoint, SearchPointsBuilder, UpdateMode, UpdateStatus,
    UpsertPointsBuilder, VectorParamsBuilder, WriteOrdering, WriteOrderingType,
    point_id::PointIdOptions, read_consistency,
};
#[cfg(test)]
use qdrant_client::qdrant::{
    RetrievedPoint, ScrollPointsBuilder, vector_output::Vector as VectorOutputKind,
};
use qdrant_client::{Payload, Qdrant};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use tokio_postgres::Client;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct VectorPoint {
    pub point_id: Uuid,
    pub vector: Vec<f32>,
    pub payload: Value,
}

#[derive(Clone)]
struct CachedQdrantClient {
    qdrant_url: String,
    credential_fingerprint: String,
    client: Qdrant,
}

static QDRANT_CLIENT_CACHE: OnceLock<Mutex<Option<CachedQdrantClient>>> = OnceLock::new();
const QDRANT_INSERT_ONLY_MIN_VERSION: &str = "1.17.0";
// qdrant-client 1.17.0 clones the complete UpsertPoints request in
// `Qdrant::upsert_points` so its channel closure can retry. Bound that deep
// clone and the matching quorum-read response to the same small point batch.
const QDRANT_STAGED_POINT_BATCH_SIZE: usize = 256;

#[cfg(test)]
fn strong_write_ordering() -> WriteOrdering {
    WriteOrdering {
        r#type: WriteOrderingType::Strong as i32,
    }
}

fn insert_only_write_ordering() -> WriteOrdering {
    // InsertOnly plus the collection's majority WCF and the exact quorum-read
    // fingerprint check already prevent replacement or PG pointer publication
    // without a majority. Medium ordering permits a new leader after a peer loss;
    // permanent Strong ordering can make otherwise-quorate writes unavailable
    // when the particular shard leader is the failed replica.
    WriteOrdering {
        r#type: WriteOrderingType::Medium as i32,
    }
}

fn ensure_qdrant_scroll_cursor_advances(
    current_offset: Option<Uuid>,
    next_offset: Option<Uuid>,
) -> Result<()> {
    if let (Some(current), Some(next)) = (current_offset, next_offset)
        && next <= current
    {
        return Err(anyhow::anyhow!(
            "Qdrant scroll returned a non-monotonic cursor"
        ));
    }
    Ok(())
}

fn ensure_qdrant_scroll_point_advances(
    requested_offset: Option<Uuid>,
    previous_point_id: Option<Uuid>,
    point_id: Uuid,
) -> Result<()> {
    if requested_offset.is_some_and(|offset| point_id < offset) {
        return Err(anyhow::anyhow!(
            "Qdrant scroll returned a point below the requested offset"
        ));
    }
    if previous_point_id.is_some_and(|previous| point_id <= previous) {
        return Err(anyhow::anyhow!(
            "Qdrant scroll returned duplicate or non-monotonic point IDs"
        ));
    }
    Ok(())
}

fn ensure_qdrant_scroll_page_continues_after_last_point(
    last_point_id: Option<Uuid>,
    next_offset: Option<Uuid>,
) -> Result<()> {
    match (last_point_id, next_offset) {
        (None, Some(_)) => Err(anyhow::anyhow!(
            "Qdrant scroll returned an empty page with a continuation cursor"
        )),
        (Some(last), Some(next)) if next <= last => Err(anyhow::anyhow!(
            "Qdrant scroll continuation cursor does not follow the last page point"
        )),
        _ => Ok(()),
    }
}

pub fn connect(cfg: &AppConfig) -> Result<Qdrant> {
    let api_key = crate::config::qdrant_api_key()?;
    let credential_fingerprint = api_key
        .as_deref()
        .map(|key| format!("{:x}", Sha256::digest(key.as_bytes())))
        .unwrap_or_else(|| "no-api-key".to_string());
    let cache = QDRANT_CLIENT_CACHE.get_or_init(|| Mutex::new(None));
    if let Some(cached) = cache
        .lock()
        .map_err(|_| anyhow::anyhow!("qdrant client cache lock poisoned"))?
        .as_ref()
        .filter(|cached| {
            cached.qdrant_url == cfg.qdrant_url
                && cached.credential_fingerprint == credential_fingerprint
        })
    {
        return Ok(cached.client.clone());
    }

    let client = Qdrant::from_url(&cfg.qdrant_url)
        .api_key(api_key)
        .build()
        .with_context(|| format!("failed to connect to Qdrant at {}", cfg.qdrant_url))?;
    let mut guard = cache
        .lock()
        .map_err(|_| anyhow::anyhow!("qdrant client cache lock poisoned"))?;
    *guard = Some(CachedQdrantClient {
        qdrant_url: cfg.qdrant_url.clone(),
        credential_fingerprint,
        client: client.clone(),
    });
    Ok(client)
}

fn validate_existing_alias_target(
    alias: &str,
    expected_collection: &str,
    existing_collection: Option<&str>,
) -> Result<bool> {
    match existing_collection {
        None => Ok(false),
        Some(actual) if actual == expected_collection => Ok(true),
        Some(actual) => {
            bail!(
                "Qdrant alias {alias} already points to {actual}, expected {expected_collection}; refusing implicit alias reassignment because it can redirect live identity domains"
            )
        }
    }
}

pub(crate) async fn resolve_alias_binding(
    client: &Qdrant,
    alias: &str,
    expected_collection: &str,
) -> Result<String> {
    let aliases = client
        .list_aliases()
        .await
        .with_context(|| format!("failed to read Qdrant alias binding for {alias}"))?;
    let existing_collection = aliases
        .aliases
        .iter()
        .find(|entry| entry.alias_name == alias)
        .map(|entry| entry.collection_name.as_str());
    let is_bound = validate_existing_alias_target(alias, expected_collection, existing_collection)?;
    if !is_bound {
        bail!(
            "Qdrant alias {alias} is not bound to expected physical collection {expected_collection}; refusing runtime write/delete"
        );
    }
    Ok(expected_collection.to_string())
}

fn validate_alias_binding_set(
    expected_bindings: &[(&str, &str)],
    existing_bindings: &[(&str, &str)],
) -> Result<()> {
    for (alias, expected_collection) in expected_bindings {
        let existing_collection = existing_bindings
            .iter()
            .find(|(existing_alias, _)| existing_alias == alias)
            .map(|(_, collection)| *collection);
        validate_existing_alias_target(alias, expected_collection, existing_collection)?;
    }
    Ok(())
}

fn validate_code_memory_collection_roles(
    code_collection: &str,
    code_alias: &str,
    memory_collection: &str,
    memory_alias: &str,
) -> Result<()> {
    let roles = [
        ("code collection", code_collection),
        ("code alias", code_alias),
        ("memory collection", memory_collection),
        ("memory alias", memory_alias),
    ];
    for (name, value) in roles {
        if value.trim().is_empty() {
            bail!("Qdrant {name} must not be empty");
        }
    }
    for left_index in 0..roles.len() {
        for right_index in (left_index + 1)..roles.len() {
            let (left_name, left_value) = roles[left_index];
            let (right_name, right_value) = roles[right_index];
            if left_value == right_value {
                bail!(
                    "Qdrant {left_name} and {right_name} must be distinct; shared value {left_value:?} could merge independent identity domains"
                );
            }
        }
    }
    Ok(())
}

pub async fn bootstrap_collections(
    client: &Qdrant,
    cfg: &AppConfig,
    db: &mut Client,
) -> Result<()> {
    let alias_lock_keys = postgres::qdrant_alias_binding_advisory_lock_keys(&[
        &cfg.qdrant_alias_code,
        &cfg.qdrant_alias_memory,
    ]);
    // Transaction-scoped exclusive locks always release on commit, rollback,
    // cancellation, or connection loss; this avoids leaked session locks if a
    // bootstrap request fails partway through acquiring the ordered lock set.
    let alias_transaction = db
        .transaction()
        .await
        .context("failed to begin Qdrant alias-binding bootstrap transaction")?;
    let lock_rows = alias_transaction
        .query(
            "SELECT pg_advisory_xact_lock(lock_key) FROM unnest($1::bigint[]) AS requested(lock_key) ORDER BY lock_key",
            &[&alias_lock_keys],
        )
        .await
        .context("failed to acquire exclusive Qdrant alias-binding transaction locks")?;
    if lock_rows.len() != alias_lock_keys.len() {
        anyhow::bail!(
            "PostgreSQL acquired {} of {} Qdrant alias-binding locks",
            lock_rows.len(),
            alias_lock_keys.len()
        );
    }
    let bootstrap_result: Result<()> = async {
        validate_code_memory_collection_roles(
            &cfg.qdrant_collection_code,
            &cfg.qdrant_alias_code,
            &cfg.qdrant_collection_memory,
            &cfg.qdrant_alias_memory,
        )?;
        let aliases = client.list_aliases().await?;
        let existing_bindings = aliases
            .aliases
            .iter()
            .map(|entry| (entry.alias_name.as_str(), entry.collection_name.as_str()))
            .collect::<Vec<_>>();
        validate_alias_binding_set(
            &[
                (&cfg.qdrant_alias_code, &cfg.qdrant_collection_code),
                (&cfg.qdrant_alias_memory, &cfg.qdrant_collection_memory),
            ],
            &existing_bindings,
        )?;
        ensure_collection_and_alias(
            client,
            &cfg.qdrant_collection_code,
            &cfg.qdrant_alias_code,
            cfg.qdrant_code_dim,
            cfg.qdrant_distance()?,
        )
        .await?;
        ensure_code_collection_payload_indexes(client, &cfg.qdrant_collection_code).await?;
        ensure_collection_and_alias(
            client,
            &cfg.qdrant_collection_memory,
            &cfg.qdrant_alias_memory,
            cfg.qdrant_memory_dim,
            cfg.qdrant_distance()?,
        )
        .await?;
        Ok(())
    }
    .await;
    match bootstrap_result {
        Ok(()) => alias_transaction
            .commit()
            .await
            .context("failed to commit Qdrant alias-binding bootstrap transaction"),
        Err(error) => match alias_transaction.rollback().await {
            Ok(()) => Err(error),
            Err(rollback_error) => Err(error).context(format!(
                "additionally failed to roll back Qdrant alias-binding bootstrap transaction: {rollback_error:#}"
            )),
        },
    }
}

async fn ensure_collection_and_alias(
    client: &Qdrant,
    collection: &str,
    alias: &str,
    size: u64,
    distance: Distance,
) -> Result<()> {
    let aliases = client.list_aliases().await?;
    let existing_collection = aliases
        .aliases
        .iter()
        .find(|entry| entry.alias_name == alias)
        .map(|entry| entry.collection_name.as_str());
    let alias_is_bound = validate_existing_alias_target(alias, collection, existing_collection)?;

    if !client.collection_exists(collection).await? {
        client
            .create_collection(
                CreateCollectionBuilder::new(collection)
                    .vectors_config(VectorParamsBuilder::new(size, distance)),
            )
            .await
            .with_context(|| format!("failed to create collection {collection}"))?;
    }

    if !alias_is_bound {
        client
            .create_alias(CreateAliasBuilder::new(collection, alias))
            .await
            .with_context(|| format!("failed to create alias {alias} -> {collection}"))?;
    }
    Ok(())
}

async fn ensure_code_collection_payload_indexes(client: &Qdrant, collection: &str) -> Result<()> {
    ensure_keyword_field_index(client, collection, "project_id").await?;
    ensure_keyword_field_index(client, collection, "project_code").await?;
    ensure_keyword_field_index(client, collection, "namespace_id").await?;
    ensure_keyword_field_index(client, collection, "namespace_code").await?;
    ensure_keyword_field_index(client, collection, "document_id").await?;
    Ok(())
}

async fn ensure_keyword_field_index(
    client: &Qdrant,
    collection: &str,
    field_name: &str,
) -> Result<()> {
    match client
        .create_field_index(CreateFieldIndexCollectionBuilder::new(
            collection,
            field_name,
            FieldType::Keyword,
        ))
        .await
    {
        Ok(_) => {}
        Err(error) => {
            if collection_has_keyword_payload_index(client, collection, field_name).await? {
                tracing::warn!(
                    collection,
                    field_name,
                    error = %error,
                    "qdrant returned an index creation error after the keyword payload index was already observable; accepting verified state"
                );
                return Ok(());
            }
            return Err(error).with_context(|| {
                format!("failed to ensure payload index {field_name} in {collection}")
            });
        }
    }
    Ok(())
}

async fn collection_has_keyword_payload_index(
    client: &Qdrant,
    collection: &str,
    field_name: &str,
) -> Result<bool> {
    let info = client.collection_info(collection).await.with_context(|| {
        format!("failed to inspect collection {collection} after payload index create error")
    })?;
    Ok(info
        .result
        .as_ref()
        .and_then(|result| result.payload_schema.get(field_name))
        .map(|schema| schema.data_type == PayloadSchemaType::Keyword as i32)
        .unwrap_or(false))
}

#[cfg(test)]
pub async fn replace_document_points(
    client: &Qdrant,
    collection_alias: &str,
    project_id: Uuid,
    project_code: &str,
    namespace_id: Uuid,
    namespace_code: &str,
    document_id: Uuid,
    points: &[VectorPoint],
) -> Result<()> {
    replace_document_points_with_prior_snapshot(
        client,
        collection_alias,
        project_id,
        project_code,
        namespace_id,
        namespace_code,
        document_id,
        points,
    )
    .await
    .map(|_| ())
}

const STAGED_VECTOR_FINGERPRINT_FIELD: &str = "_amai_staged_vector_sha256";

fn staged_vector_fingerprint(vector: &[f32]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"amai:qdrant-staged-vector:v1:");
    hasher.update((vector.len() as u64).to_be_bytes());
    for component in vector {
        hasher.update(component.to_bits().to_be_bytes());
    }
    format!("{:x}", hasher.finalize())
}

fn staged_payload_bytes(payload: &Value) -> Result<Box<[u8]>> {
    serde_json::to_vec(payload)
        .map(Vec::into_boxed_slice)
        .context("failed to encode canonical staged Qdrant payload")
}

fn ensure_unique_staged_point_ids(points: &[VectorPoint]) -> Result<()> {
    let mut seen = HashSet::with_capacity(points.len());
    for point in points {
        if !seen.insert(point.point_id) {
            anyhow::bail!(
                "duplicate Qdrant point ID {} within one staged document batch",
                point.point_id
            );
        }
    }
    Ok(())
}

fn qdrant_staged_point_batch_sizes(point_count: usize) -> Vec<usize> {
    let mut remaining = point_count;
    let mut batches = Vec::with_capacity(point_count.div_ceil(QDRANT_STAGED_POINT_BATCH_SIZE));
    while remaining > 0 {
        let batch_size = remaining.min(QDRANT_STAGED_POINT_BATCH_SIZE);
        batches.push(batch_size);
        remaining -= batch_size;
    }
    batches
}

fn staged_json_value_clone_heap_bytes(value: &Value) -> Result<u64> {
    match value {
        Value::String(text) => u64::try_from(text.len())
            .context("Qdrant staged payload string length does not fit u64"),
        Value::Array(values) => {
            let inline_values = u64::try_from(values.len())?
                .checked_mul(std::mem::size_of::<qdrant_client::qdrant::Value>() as u64)
                .context("Qdrant staged payload list reservation overflow")?;
            values.iter().try_fold(inline_values, |total, child| {
                total
                    .checked_add(staged_json_value_clone_heap_bytes(child)?)
                    .context("Qdrant staged payload list reservation overflow")
            })
        }
        Value::Object(fields) => {
            let bucket_bytes = staged_hash_map_clone_heap_bytes(
                fields.len(),
                std::mem::size_of::<(String, qdrant_client::qdrant::Value)>(),
            )?;
            fields.iter().try_fold(bucket_bytes, |total, (key, child)| {
                let key_bytes = u64::try_from(key.len())?;
                let child_bytes = staged_json_value_clone_heap_bytes(child)?;
                total
                    .checked_add(key_bytes)
                    .and_then(|total| total.checked_add(child_bytes))
                    .context("Qdrant staged payload map reservation overflow")
            })
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => Ok(0),
    }
}

fn staged_hash_map_clone_heap_bytes(entry_count: usize, entry_size: usize) -> Result<u64> {
    if entry_count == 0 {
        return Ok(0);
    }
    // Four slots per live entry covers HashMap's sub-1 load factor and
    // power-of-two bucket rounding, plus one control byte per bucket.
    let bucket_count = entry_count
        .checked_mul(4)
        .and_then(usize::checked_next_power_of_two)
        .context("Qdrant staged payload map reservation overflow")?;
    u64::try_from(bucket_count)?
        .checked_mul(u64::try_from(entry_size)?.saturating_add(1))
        .context("Qdrant staged payload map reservation overflow")
}

fn staged_payload_clone_heap_bytes(payload: &Value) -> Result<u64> {
    let fields = payload
        .as_object()
        .context("staged Qdrant point payload must be a JSON object")?;
    anyhow::ensure!(
        !fields.contains_key(STAGED_VECTOR_FINGERPRINT_FIELD),
        "staged Qdrant payload uses reserved field {STAGED_VECTOR_FINGERPRINT_FIELD}"
    );
    let cloned_field_count = fields
        .len()
        .checked_add(1)
        .context("Qdrant staged payload field count overflow")?;
    let mut total = staged_hash_map_clone_heap_bytes(
        cloned_field_count,
        std::mem::size_of::<(String, qdrant_client::qdrant::Value)>(),
    )?;
    for (key, value) in fields {
        let key_bytes = u64::try_from(key.len())?;
        let value_bytes = staged_json_value_clone_heap_bytes(value)?;
        total = total
            .checked_add(key_bytes)
            .and_then(|total| total.checked_add(value_bytes))
            .context("Qdrant staged payload clone reservation overflow")?;
    }
    // `insert_points_only_verified` adds one 64-character vector fingerprint.
    total
        .checked_add(u64::try_from(STAGED_VECTOR_FINGERPRINT_FIELD.len())?)
        .and_then(|total| total.checked_add(64))
        .context("Qdrant staged fingerprint clone reservation overflow")
}

pub(crate) fn staged_request_clone_bytes(
    collection_alias: &str,
    points: &[VectorPoint],
) -> Result<u64> {
    let mut max_batch_bytes = 0u64;
    for batch in points.chunks(QDRANT_STAGED_POINT_BATCH_SIZE) {
        let upsert_point_struct_bytes = u64::try_from(batch.len())?
            .checked_mul(std::mem::size_of::<qdrant_client::qdrant::PointStruct>() as u64)
            .context("Qdrant staged point-struct clone reservation overflow")?;
        let readback_point_struct_bytes = u64::try_from(batch.len())?
            .checked_mul(std::mem::size_of::<qdrant_client::qdrant::ScoredPoint>() as u64)
            .context("Qdrant staged read-back clone reservation overflow")?;
        let collection_name_bytes = u64::try_from(collection_alias.len())?
            .checked_mul(2)
            .context("Qdrant collection name clone reservation overflow")?;
        let expected_payload_map_bytes = staged_hash_map_clone_heap_bytes(
            batch.len(),
            std::mem::size_of::<(Uuid, Box<[u8]>)>(),
        )?;
        let batch_bytes = batch.iter().try_fold(
            upsert_point_struct_bytes
                .checked_add(readback_point_struct_bytes)
                .and_then(|total| total.checked_add(collection_name_bytes))
                .and_then(|total| total.checked_add(expected_payload_map_bytes))
                .context("Qdrant staged batch reservation overflow")?,
            |total, point| {
                let vector_bytes = u64::try_from(point.vector.len())?
                    .checked_mul(std::mem::size_of::<f32>() as u64)
                    .context("Qdrant staged vector clone reservation overflow")?;
                let point_id_bytes = u64::try_from(point.point_id.to_string().len())?;
                let payload_clone_bytes = staged_payload_clone_heap_bytes(&point.payload)?;
                let encoded_payload_bytes =
                    u64::try_from(staged_payload_bytes(&point.payload)?.len())?
                        .checked_add(u64::try_from(STAGED_VECTOR_FINGERPRINT_FIELD.len())?)
                        .and_then(|total| total.checked_add(70))
                        .context("Qdrant expected payload serialization reservation overflow")?;
                total
                    .checked_add(vector_bytes)
                    .and_then(|total| total.checked_add(point_id_bytes.saturating_mul(2)))
                    .and_then(|total| total.checked_add(payload_clone_bytes.saturating_mul(2)))
                    .and_then(|total| total.checked_add(encoded_payload_bytes))
                    .context("Qdrant staged request clone reservation overflow")
            },
        )?;
        max_batch_bytes = max_batch_bytes.max(batch_bytes);
    }
    Ok(max_batch_bytes)
}

#[cfg(test)]
async fn ensure_staged_point_ids_are_unclaimed(
    client: &Qdrant,
    collection_alias: &str,
    points: &[VectorPoint],
) -> Result<()> {
    const ID_PREFLIGHT_BATCH_SIZE: usize = 256;
    for point_batch in points.chunks(ID_PREFLIGHT_BATCH_SIZE) {
        let ids = point_batch
            .iter()
            .map(|point| PointId::from(PointIdOptions::Uuid(point.point_id.to_string())))
            .collect::<Vec<_>>();
        let response = client
            .get_points(
                GetPointsBuilder::new(collection_alias, ids)
                    .with_payload(false)
                    .with_vectors(false),
            )
            .await
            .with_context(|| {
                format!("failed to verify staged Qdrant point IDs are unused in {collection_alias}")
            })?;
        if let Some(existing) = response.result.first() {
            let existing_id = existing
                .id
                .as_ref()
                .and_then(|id| id.point_id_options.as_ref())
                .map(|id| match id {
                    PointIdOptions::Uuid(value) => value.clone(),
                    PointIdOptions::Num(value) => value.to_string(),
                })
                .unwrap_or_else(|| "<missing>".to_string());
            anyhow::bail!(
                "refusing Qdrant upsert: staged point ID {existing_id} is already owned in collection {collection_alias}"
            );
        }
    }
    Ok(())
}

pub(crate) async fn upsert_document_points_staged(
    client: &Qdrant,
    collection_alias: &str,
    points: Vec<VectorPoint>,
) -> Result<Vec<Uuid>> {
    if points.is_empty() {
        return Ok(Vec::new());
    }
    ensure_unique_staged_point_ids(&points)?;
    // The pre-read of every candidate ID added an unnecessary Qdrant round
    // trip and could race with a concurrent writer anyway. Qdrant 1.17's
    // atomic InsertOnly mutation is the authoritative collision guard; the
    // quorum read-back below verifies owner payload and vector fingerprint
    // before PostgreSQL may commit the pointer.
    insert_points_only_verified(client, collection_alias, points).await
}

fn validate_qdrant_insert_only_version(server_version: &str) -> Result<()> {
    let actual = semver::Version::parse(server_version)
        .with_context(|| format!("Qdrant server returned an invalid version {server_version:?}; refusing unsafe point upsert"))?;
    let minimum = semver::Version::parse(QDRANT_INSERT_ONLY_MIN_VERSION)
        .expect("the minimum Qdrant feature version is a valid semver literal");
    if actual < minimum {
        bail!(
            "Qdrant {server_version} does not support atomic insert_only writes (requires >= {QDRANT_INSERT_ONLY_MIN_VERSION}); refusing code-index point mutation"
        );
    }
    Ok(())
}

fn qdrant_required_majority_write_factor(
    replication_factor: Option<u32>,
    write_consistency_factor: Option<u32>,
) -> Result<(u32, u32)> {
    let replicas = replication_factor.unwrap_or(1);
    let configured_write_factor = write_consistency_factor.unwrap_or(1);
    anyhow::ensure!(
        replicas > 0,
        "Qdrant collection replication_factor must be at least 1"
    );
    anyhow::ensure!(
        configured_write_factor > 0 && configured_write_factor <= replicas,
        "Qdrant collection write_consistency_factor must be within 1..=replication_factor"
    );
    let required_majority = replicas / 2 + 1;
    anyhow::ensure!(
        configured_write_factor >= required_majority,
        "Qdrant collection write_consistency_factor={configured_write_factor} is below replica majority {required_majority} for replication_factor={replicas}; refusing point insertion because majority read verification would not be backed by a majority write acknowledgement"
    );
    Ok((replicas, configured_write_factor))
}

async fn ensure_qdrant_collection_majority_write_consistency(
    client: &Qdrant,
    collection: &str,
) -> Result<()> {
    let response = client.collection_info(collection).await.with_context(|| {
        format!("failed to inspect Qdrant replication/write-consistency settings for {collection}")
    })?;
    let info = response
        .result
        .context("Qdrant collection info response omitted collection metadata")?;
    let params = info
        .config
        .as_ref()
        .and_then(|config| config.params.as_ref())
        .context(
            "Qdrant collection info omitted collection params; refusing unsafe point insertion",
        )?;
    let (replicas, write_factor) = qdrant_required_majority_write_factor(
        params.replication_factor,
        params.write_consistency_factor,
    )?;
    tracing::info!(
        collection,
        replication_factor = replicas,
        write_consistency_factor = write_factor,
        read_consistency = "majority",
        "Qdrant collection meets the point-ID reservation majority-write contract"
    );
    Ok(())
}

async fn ensure_qdrant_insert_only_supported(client: &Qdrant, collection: &str) -> Result<()> {
    let server_url = client.config.uri.clone();
    // Do not cache feature support by URL: Qdrant may be restarted or replaced
    // behind the same endpoint while this process remains alive. A stale
    // positive cache could let an older server ignore UpdateMode::InsertOnly
    // and turn a collision guard into an overwrite. Revalidate the live server
    // version for every staged batch; the collection WCF is checked as well.
    // The server-version probe and collection write-quorum probe are
    // independent read-only requests. Run them concurrently so the mandatory
    // per-batch fail-closed checks cost roughly one network round trip rather
    // than serializing two round trips on the staged-write critical path.
    let health_check = async {
        client
            .health_check()
            .await
            .with_context(|| format!("failed to verify Qdrant insert_only support at {server_url}"))
    };
    let collection_check = ensure_qdrant_collection_majority_write_consistency(client, collection);
    let (health, ()) = tokio::try_join!(health_check, collection_check)?;
    validate_qdrant_insert_only_version(&health.version)?;
    Ok(())
}

pub(crate) async fn insert_points_only_verified(
    client: &Qdrant,
    collection_alias: &str,
    points: Vec<VectorPoint>,
) -> Result<Vec<Uuid>> {
    if points.is_empty() {
        return Ok(Vec::new());
    }
    ensure_unique_staged_point_ids(&points)?;
    ensure_qdrant_insert_only_supported(client, collection_alias).await?;
    // Qdrant 1.17 insert_only is the atomic last line of defense: unlike a
    // read-before-upsert check, it cannot overwrite a point inserted by a
    // non-cooperating writer between our preflight and this mutation.
    let total_points = points.len();
    let mut pending_points = points.into_iter();
    let mut point_ids = Vec::with_capacity(total_points);
    for batch_size in qdrant_staged_point_batch_sizes(total_points) {
        // Move (do not clone) at most one bounded batch out of the full point
        // vector. qdrant-client clones the UpsertPoints request internally, so
        // keeping this batch small bounds the otherwise document-sized duplicate.
        let batch = pending_points.by_ref().take(batch_size).collect::<Vec<_>>();
        let mut batch_point_ids = Vec::with_capacity(batch_size);
        // Retain compact canonical JSON bytes only for this batch. Keeping a
        // second serde_json::Value tree for every document point would duplicate
        // payload strings/maps while the request and read-back are in flight.
        let mut expected_payloads = HashMap::<Uuid, Box<[u8]>>::with_capacity(batch_size);
        let payload_points = batch
            .into_iter()
            .map(|point| -> Result<PointStruct> {
                batch_point_ids.push(point.point_id);
                let mut expected_payload = point.payload;
                let payload_object = expected_payload.as_object_mut().ok_or_else(|| {
                    anyhow::anyhow!(
                        "staged Qdrant point {} payload must be a JSON object",
                        point.point_id
                    )
                })?;
                if payload_object.contains_key(STAGED_VECTOR_FINGERPRINT_FIELD) {
                    bail!(
                        "staged Qdrant point {} payload uses reserved field {STAGED_VECTOR_FINGERPRINT_FIELD}",
                        point.point_id
                    );
                }
                payload_object.insert(
                    STAGED_VECTOR_FINGERPRINT_FIELD.to_string(),
                    Value::String(staged_vector_fingerprint(&point.vector)),
                );
                let expected_payload_bytes = staged_payload_bytes(&expected_payload)
                    .context("failed to encode expected staged Qdrant payload for ownership verification")?;
                let payload: Payload = expected_payload.try_into()?;
                expected_payloads.insert(point.point_id, expected_payload_bytes);
                Ok(PointStruct::new(
                    point.point_id.to_string(),
                    point.vector,
                    payload,
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        let response = client
            .upsert_points(
                UpsertPointsBuilder::new(collection_alias, payload_points)
                    .wait(true)
                    .ordering(insert_only_write_ordering())
                    .update_mode(UpdateMode::InsertOnly),
            )
            .await
            .with_context(|| {
                format!(
                    "failed to insert staged Qdrant point batch into {collection_alias} without overwriting existing IDs"
                )
            })?;
        ensure_qdrant_update_completed(
            &response,
            &format!("staged insert batch into {collection_alias}"),
        )?;

        // InsertOnly may legitimately return a completed operation while skipping
        // IDs that already existed. Verify every point in this batch before moving
        // on; if a later batch fails, the caller's durable document marker cleans
        // all already-staged batches before PostgreSQL publishes any new pointers.
        let ids = batch_point_ids
            .iter()
            .map(|point_id| PointId::from(PointIdOptions::Uuid(point_id.to_string())))
            .collect::<Vec<_>>();
        let response = client
            .get_points(
                GetPointsBuilder::new(collection_alias, ids)
                    .with_payload(true)
                    .with_vectors(false)
                    .read_consistency(read_consistency::Value::Type(
                        ReadConsistencyType::Quorum as i32,
                    )),
            )
            .await
            .with_context(|| {
                format!("failed to verify inserted Qdrant point ownership in {collection_alias}")
            })?;
        let mut observed = HashMap::with_capacity(response.result.len());
        for point in response.result {
            let point_id = match point.id.and_then(|id| id.point_id_options) {
                Some(PointIdOptions::Uuid(value)) => Uuid::parse_str(&value)
                    .with_context(|| format!("Qdrant returned invalid point UUID {value}"))?,
                Some(PointIdOptions::Num(value)) => {
                    bail!(
                        "Qdrant returned unsupported numeric point ID {value} during staged ownership verification"
                    )
                }
                None => bail!(
                    "Qdrant returned a point without an ID during staged ownership verification"
                ),
            };
            let payload = Payload::from(point.payload)
                .deserialize::<serde_json::Value>()
                .context(
                    "failed to deserialize Qdrant payload during staged ownership verification",
                )?;
            observed.insert(point_id, payload);
        }
        for point_id in &batch_point_ids {
            let actual_payload = observed.get(point_id).ok_or_else(|| {
                anyhow::anyhow!(
                    "Qdrant point {point_id} is not visible with quorum read consistency after insert_only; refusing PostgreSQL ownership commit"
                )
            })?;
            let expected_payload = expected_payloads.get(point_id).ok_or_else(|| {
                anyhow::anyhow!("missing staged payload for Qdrant point {point_id}")
            })?;
            let actual_payload_bytes = staged_payload_bytes(actual_payload).context(
                "failed to encode observed staged Qdrant payload for ownership verification",
            )?;
            if actual_payload_bytes.as_ref() != expected_payload.as_ref() {
                bail!(
                    "refusing PostgreSQL ownership commit: Qdrant point {point_id} already exists with a different payload/vector fingerprint in collection {collection_alias}"
                );
            }
        }
        point_ids.extend(batch_point_ids);
    }
    Ok(point_ids)
}

fn ensure_qdrant_update_completed(
    response: &qdrant_client::qdrant::PointsOperationResponse,
    operation: &str,
) -> Result<()> {
    let result = response
        .result
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("Qdrant {operation} response omitted its update result"))?;
    let status = UpdateStatus::try_from(result.status).map_err(|_| {
        anyhow::anyhow!(
            "Qdrant {operation} returned an unknown update status {} (operation_id={:?})",
            result.status,
            result.operation_id
        )
    })?;
    if status != UpdateStatus::Completed {
        bail!(
            "Qdrant {operation} was not confirmed completed: status={} operation_id={:?}; durable recovery must remain queued",
            status.as_str_name(),
            result.operation_id
        );
    }
    Ok(())
}

/// Remove orphaned generations only after PostgreSQL has committed the current point IDs.
/// The filter delete is ordered behind staged code-index inserts using the same Qdrant
/// ordering mode. A wait timeout is not completion: callers must retain the durable marker.
pub(crate) async fn prune_document_points_to_ids(
    client: &Qdrant,
    collection_alias: &str,
    project_id: Uuid,
    project_code: &str,
    namespace_id: Uuid,
    namespace_code: &str,
    document_id: Uuid,
    live_point_ids: &[Uuid],
) -> Result<()> {
    ensure_qdrant_collection_majority_write_consistency(client, collection_alias).await?;
    let live = canonical_live_point_ids(document_id, live_point_ids)?;

    // Qdrant may have accepted an InsertOnly request before its caller lost the
    // acknowledgement, or may have partially applied a failed no-quorum write.
    // A scroll with quorum consistency can hide a point present on only one replica.
    // Delete by the canonical document scope on the same Medium ordering stream,
    // excluding the exact PostgreSQL-owned live IDs. The shared 16,384-point document
    // ceiling bounds this filter request; the delete is applied by Qdrant on replicas,
    // rather than relying on one coordinator's view of orphan IDs.
    let mut filter = Filter::must([
        Condition::matches("project_id", project_id.to_string()),
        Condition::matches("project_code", project_code.to_string()),
        Condition::matches("namespace_id", namespace_id.to_string()),
        Condition::matches("namespace_code", namespace_code.to_string()),
        Condition::matches("document_id", document_id.to_string()),
    ]);
    if !live.is_empty() {
        filter
            .must_not
            .push(Condition::has_id(live.iter().map(|point_id| {
                PointId::from(PointIdOptions::Uuid(point_id.to_string()))
            })));
    }

    let response = client
        .delete_points(
            DeletePointsBuilder::new(collection_alias)
                .points(filter)
                .wait(true)
                .ordering(insert_only_write_ordering()),
        )
        .await
        .with_context(|| {
            format!("failed to enqueue ordered orphan cleanup for document {document_id}")
        })?;
    ensure_qdrant_update_completed(
        &response,
        &format!("ordered orphan cleanup for document {document_id}"),
    )?;
    Ok(())
}

fn canonical_live_point_ids(document_id: Uuid, live_point_ids: &[Uuid]) -> Result<Vec<Uuid>> {
    let mut live = live_point_ids.to_vec();
    live.sort_unstable();
    anyhow::ensure!(
        live.windows(2).all(|pair| pair[0] != pair[1]),
        "PostgreSQL returned duplicate live Qdrant point IDs for document {document_id}; refusing cleanup"
    );
    anyhow::ensure!(
        live.len() <= MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT,
        "document {document_id} has {} live Qdrant point IDs, above the canonical per-document cap {}; refusing unbounded cleanup filter",
        live.len(),
        MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT
    );
    Ok(live)
}

#[cfg(test)]
pub async fn replace_document_points_with_prior_snapshot(
    client: &Qdrant,
    collection_alias: &str,
    project_id: Uuid,
    project_code: &str,
    namespace_id: Uuid,
    namespace_code: &str,
    document_id: Uuid,
    points: &[VectorPoint],
) -> Result<Vec<VectorPoint>> {
    let existing_points = snapshot_document_points(
        client,
        collection_alias,
        project_id,
        project_code,
        namespace_id,
        namespace_code,
        document_id,
    )
    .await?;
    if let Err(clear_error) = clear_document_points(
        client,
        collection_alias,
        project_id,
        project_code,
        namespace_id,
        namespace_code,
        document_id,
    )
    .await
    {
        restore_document_points(client, collection_alias, &existing_points)
            .await
            .with_context(|| {
                format!(
                    "failed to restore prior qdrant points for document {document_id} after clear-before-upsert failure"
                )
            })
            .map_err(|restore_error| {
                anyhow::anyhow!(
                    "{clear_error:#}\nsecondary qdrant restore failure after clear-before-upsert path: {restore_error:#}"
                )
            })?;
        return Err(clear_error);
    }

    if points.is_empty() {
        return Ok(existing_points);
    }

    let payload_points = points
        .iter()
        .map(|point| -> Result<PointStruct> {
            let payload: Payload = point.payload.clone().try_into()?;
            Ok(PointStruct::new(
                point.point_id.to_string(),
                point.vector.clone(),
                payload,
            ))
        })
        .collect::<Result<Vec<_>>>()?;

    match client
        .upsert_points(
            UpsertPointsBuilder::new(collection_alias, payload_points)
                .wait(true)
                .ordering(strong_write_ordering()),
        )
        .await
        .with_context(|| format!("failed to upsert points into {collection_alias}"))
    {
        Ok(_) => {}
        Err(upsert_error) => {
            clear_document_points(
                client,
                collection_alias,
                project_id,
                project_code,
                namespace_id,
                namespace_code,
                document_id,
            )
                .await
                .with_context(|| {
                    format!(
                        "failed to clear partially written replacement points for document {document_id} after upsert failure"
                    )
                })
                .map_err(|clear_error| {
                    anyhow::anyhow!(
                        "{upsert_error:#}\nsecondary qdrant clear failure before restore path: {clear_error:#}"
                    )
                })?;
            restore_document_points(client, collection_alias, &existing_points)
                .await
                .with_context(|| {
                    format!(
                        "failed to restore prior qdrant points for document {document_id} after upsert failure"
                    )
                })
                .map_err(|restore_error| {
                    anyhow::anyhow!(
                        "{upsert_error:#}\nsecondary qdrant restore failure after clear-before-upsert path: {restore_error:#}"
                    )
                })?;
            return Err(upsert_error);
        }
    }
    Ok(existing_points)
}

#[cfg(test)]
async fn snapshot_document_points(
    client: &Qdrant,
    collection_alias: &str,
    project_id: Uuid,
    project_code: &str,
    namespace_id: Uuid,
    namespace_code: &str,
    document_id: Uuid,
) -> Result<Vec<VectorPoint>> {
    let mut points = Vec::new();
    let mut offset = None;
    loop {
        let mut builder = ScrollPointsBuilder::new(collection_alias)
            .filter(Filter::all([
                Condition::matches("project_id", project_id.to_string()),
                Condition::matches("project_code", project_code.to_string()),
                Condition::matches("namespace_id", namespace_id.to_string()),
                Condition::matches("namespace_code", namespace_code.to_string()),
                Condition::matches("document_id", document_id.to_string()),
            ]))
            .limit(256)
            .with_payload(true)
            .with_vectors(true);
        if let Some(offset_value) = offset.clone() {
            builder = builder.offset(offset_value);
        }
        let response = client.scroll(builder).await.with_context(|| {
            format!("failed to snapshot existing points for document {document_id}")
        })?;
        for point in response.result {
            points.push(vector_point_from_retrieved_point(point)?);
        }
        if let Some(next_offset) = response.next_page_offset {
            offset = Some(next_offset);
        } else {
            break;
        }
    }
    Ok(points)
}

#[cfg(test)]
pub(crate) async fn snapshot_document_points_for_tests(
    client: &Qdrant,
    collection_alias: &str,
    project_id: Uuid,
    project_code: &str,
    namespace_id: Uuid,
    namespace_code: &str,
    document_id: Uuid,
) -> Result<Vec<VectorPoint>> {
    snapshot_document_points(
        client,
        collection_alias,
        project_id,
        project_code,
        namespace_id,
        namespace_code,
        document_id,
    )
    .await
}

#[cfg(test)]
pub(crate) async fn snapshot_namespace_point_ids_for_tests(
    client: &Qdrant,
    collection_alias: &str,
    project_id: Uuid,
    namespace_id: Uuid,
) -> Result<Vec<Uuid>> {
    // Canonical UUID ownership fields are the only filter keys: human-readable
    // codes can be damaged without hiding a stale point from this scoped oracle.
    let filter = Filter::all([
        Condition::matches("project_id", project_id.to_string()),
        Condition::matches("namespace_id", namespace_id.to_string()),
    ]);
    snapshot_point_ids_for_tests(client, collection_alias, Some(filter)).await
}

#[cfg(test)]
pub(crate) async fn snapshot_collection_point_ids_for_tests(
    client: &Qdrant,
    collection_alias: &str,
) -> Result<Vec<Uuid>> {
    // A collection-wide oracle also catches orphan points whose ownership payload
    // is missing/corrupt and therefore cannot match a namespace filter.
    snapshot_point_ids_for_tests(client, collection_alias, None).await
}

#[cfg(test)]
async fn snapshot_point_ids_for_tests(
    client: &Qdrant,
    collection_alias: &str,
    filter: Option<Filter>,
) -> Result<Vec<Uuid>> {
    let mut point_ids = Vec::new();
    let mut offset = None;
    let mut offset_uuid = None::<Uuid>;
    let mut last_returned_point_id = None::<Uuid>;
    loop {
        let mut builder = ScrollPointsBuilder::new(collection_alias)
            // A two-point page intentionally forces the seven-file fixture
            // through multiple pages and exercises cursor continuity.
            .limit(2)
            .with_payload(false)
            .with_vectors(false);
        if let Some(filter) = filter.clone() {
            builder = builder.filter(filter);
        }
        if let Some(offset_value) = offset.clone() {
            builder = builder.offset(offset_value);
        }
        let response = client
            .scroll(builder)
            .await
            .context("failed to snapshot Qdrant point IDs")?;
        let next_offset = response.next_page_offset.clone();
        let next_offset_uuid = match next_offset.as_ref() {
            Some(value) => match value.point_id_options.as_ref() {
                Some(PointIdOptions::Uuid(value)) => Some(
                    Uuid::parse_str(value)
                        .with_context(|| format!("invalid Qdrant scroll offset UUID {value}"))?,
                ),
                Some(PointIdOptions::Num(value)) => {
                    return Err(anyhow::anyhow!(
                        "numeric Qdrant scroll offset {value} is unsupported"
                    ));
                }
                None => {
                    return Err(anyhow::anyhow!(
                        "Qdrant returned a scroll offset without an ID"
                    ));
                }
            },
            None => None,
        };
        ensure_qdrant_scroll_cursor_advances(offset_uuid, next_offset_uuid)?;
        let mut page_last_point_id = last_returned_point_id;
        for point in response.result {
            let point_id = point_id_from_retrieved_point(point)?;
            ensure_qdrant_scroll_point_advances(offset_uuid, page_last_point_id, point_id)?;
            page_last_point_id = Some(point_id);
            point_ids.push(point_id);
        }
        ensure_qdrant_scroll_page_continues_after_last_point(page_last_point_id, next_offset_uuid)?;
        last_returned_point_id = page_last_point_id;
        match next_offset {
            Some(next) => {
                offset = Some(next);
                offset_uuid = next_offset_uuid;
            }
            None => break,
        }
    }
    Ok(point_ids)
}

#[cfg(test)]
fn point_id_from_retrieved_point(point: RetrievedPoint) -> Result<Uuid> {
    match point.id.and_then(|id| id.point_id_options) {
        Some(PointIdOptions::Uuid(value)) => {
            Uuid::parse_str(&value).with_context(|| format!("invalid qdrant point uuid {value}"))
        }
        Some(PointIdOptions::Num(value)) => Err(anyhow::anyhow!(
            "numeric qdrant point id {value} is unsupported for code index"
        )),
        None => Err(anyhow::anyhow!(
            "retrieved qdrant point missing id for code index"
        )),
    }
}

#[cfg(test)]
async fn restore_document_points(
    client: &Qdrant,
    collection_alias: &str,
    points: &[VectorPoint],
) -> Result<()> {
    if points.is_empty() {
        return Ok(());
    }
    let payload_points = points
        .iter()
        .map(|point| -> Result<PointStruct> {
            let payload: Payload = point.payload.clone().try_into()?;
            Ok(PointStruct::new(
                point.point_id.to_string(),
                point.vector.clone(),
                payload,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    client
        .upsert_points(
            UpsertPointsBuilder::new(collection_alias, payload_points)
                .wait(true)
                .ordering(strong_write_ordering()),
        )
        .await
        .with_context(|| format!("failed to restore points into {collection_alias}"))?;
    Ok(())
}

#[cfg(test)]
fn vector_point_from_retrieved_point(point: RetrievedPoint) -> Result<VectorPoint> {
    let point_id = match point.id.and_then(|id| id.point_id_options) {
        Some(PointIdOptions::Uuid(value)) => {
            Uuid::parse_str(&value).with_context(|| format!("invalid qdrant point uuid {value}"))?
        }
        Some(PointIdOptions::Num(value)) => {
            return Err(anyhow::anyhow!(
                "numeric qdrant point id {value} is unsupported for vector restore"
            ));
        }
        None => {
            return Err(anyhow::anyhow!(
                "retrieved qdrant point missing id for vector restore"
            ));
        }
    };
    let vectors = point
        .vectors
        .ok_or_else(|| anyhow::anyhow!("retrieved qdrant point {point_id} missing vectors"))?;
    let vector = match vectors.get_vector() {
        Some(VectorOutputKind::Dense(vector)) => vector.data,
        Some(_) => {
            return Err(anyhow::anyhow!(
                "retrieved qdrant point {point_id} uses unsupported non-dense vectors"
            ));
        }
        None => {
            return Err(anyhow::anyhow!(
                "retrieved qdrant point {point_id} missing default vector payload"
            ));
        }
    };
    let payload_json: serde_json::Value = Payload::from(point.payload).into();
    Ok(VectorPoint {
        point_id,
        vector,
        payload: payload_json,
    })
}

pub(crate) async fn clear_document_points(
    client: &Qdrant,
    collection_alias: &str,
    project_id: Uuid,
    project_code: &str,
    namespace_id: Uuid,
    namespace_code: &str,
    document_id: Uuid,
) -> Result<()> {
    ensure_qdrant_collection_majority_write_consistency(client, collection_alias).await?;
    let response = client
        .delete_points(
            DeletePointsBuilder::new(collection_alias)
                .wait(true)
                // Staged code-index writes use Medium ordering. Keep stale-document
                // cleanup on that same stream so it cannot overtake an acknowledged
                // insert whose caller lost the response before PostgreSQL publication.
                .ordering(insert_only_write_ordering())
                .points(Filter::must([
                    Condition::matches("project_id", project_id.to_string()),
                    Condition::matches("project_code", project_code.to_string()),
                    Condition::matches("namespace_id", namespace_id.to_string()),
                    Condition::matches("namespace_code", namespace_code.to_string()),
                    Condition::matches("document_id", document_id.to_string()),
                ])),
        )
        .await
        .with_context(|| {
            format!(
                "failed to clear Qdrant points for project {project_code} namespace {namespace_code} in {collection_alias}"
            )
        })?;
    ensure_qdrant_update_completed(
        &response,
        &format!("stale-document cleanup for document {document_id}"),
    )?;
    Ok(())
}

pub(crate) async fn search_namespace_points(
    client: &Qdrant,
    collection_alias: &str,
    vector: Vec<f32>,
    project_id: Uuid,
    project_code: &str,
    namespace_id: Uuid,
    namespace_code: &str,
    limit: usize,
) -> Result<Vec<ScoredPoint>> {
    let response = client
        .search_points(
            SearchPointsBuilder::new(collection_alias, vector, limit as u64)
                .filter(Filter::must([
                    Condition::matches("project_id", project_id.to_string()),
                    Condition::matches("project_code", project_code.to_string()),
                    Condition::matches("namespace_id", namespace_id.to_string()),
                    Condition::matches("namespace_code", namespace_code.to_string()),
                ]))
                .with_payload(true),
        )
        .await
        .with_context(|| {
            format!(
                "failed semantic search in {collection_alias} for project {project_code} ({project_id}) namespace {namespace_code} ({namespace_id})"
            )
        })?;
    Ok(response.result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use qdrant_client::qdrant::{
        DenseVector, PayloadSchemaInfo, PointId, PointsIdsList, RetrievedPoint,
        Value as QdrantValue, VectorsOutput, point_id::PointIdOptions, vectors_output,
    };
    use std::collections::HashMap;

    #[test]
    fn qdrant_write_response_requires_explicit_completed_status() {
        let completed = qdrant_client::qdrant::PointsOperationResponse {
            result: Some(qdrant_client::qdrant::UpdateResult {
                operation_id: Some(17),
                status: UpdateStatus::Completed as i32,
            }),
            time: 0.0,
            usage: None,
        };
        assert!(ensure_qdrant_update_completed(&completed, "unit test write").is_ok());

        for status in [
            UpdateStatus::UnknownUpdateStatus,
            UpdateStatus::Acknowledged,
            UpdateStatus::ClockRejected,
            UpdateStatus::WaitTimeout,
        ] {
            let response = qdrant_client::qdrant::PointsOperationResponse {
                result: Some(qdrant_client::qdrant::UpdateResult {
                    operation_id: Some(17),
                    status: status as i32,
                }),
                time: 0.0,
                usage: None,
            };
            let error = ensure_qdrant_update_completed(&response, "unit test write")
                .expect_err("only Completed may release the durable cleanup obligation");
            assert!(error.to_string().contains(status.as_str_name()));
            assert!(error.to_string().contains("operation_id=Some(17)"));
        }

        let unknown_status = qdrant_client::qdrant::PointsOperationResponse {
            result: Some(qdrant_client::qdrant::UpdateResult {
                operation_id: Some(18),
                status: 99,
            }),
            time: 0.0,
            usage: None,
        };
        let error = ensure_qdrant_update_completed(&unknown_status, "unit test write")
            .expect_err("unknown Qdrant update statuses must fail closed");
        assert!(error.to_string().contains("unknown update status 99"));

        let missing_result = qdrant_client::qdrant::PointsOperationResponse {
            result: None,
            time: 0.0,
            usage: None,
        };
        assert!(ensure_qdrant_update_completed(&missing_result, "unit test write").is_err());
    }

    #[test]
    fn qdrant_cleanup_live_point_ids_are_unique_and_request_bounded() {
        let document_id = Uuid::from_u128(0xc1ea_0001);
        assert!(
            canonical_live_point_ids(document_id, &[])
                .expect("empty live generation is valid")
                .is_empty()
        );

        let unsorted = [Uuid::from_u128(2), Uuid::from_u128(1)];
        assert_eq!(
            canonical_live_point_ids(document_id, &unsorted).expect("unique live IDs are valid"),
            vec![Uuid::from_u128(1), Uuid::from_u128(2)],
            "cleanup filter IDs must be canonical and deterministic"
        );

        let duplicate = [Uuid::from_u128(1), Uuid::from_u128(1)];
        assert!(canonical_live_point_ids(document_id, &duplicate).is_err());

        let at_limit = (1..=MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT as u128)
            .map(Uuid::from_u128)
            .collect::<Vec<_>>();
        assert_eq!(
            canonical_live_point_ids(document_id, &at_limit)
                .expect("the canonical document ceiling must remain admissible")
                .len(),
            MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT
        );

        let above_limit = (1..=MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT as u128 + 1)
            .map(Uuid::from_u128)
            .collect::<Vec<_>>();
        assert!(canonical_live_point_ids(document_id, &above_limit).is_err());
    }

    #[tokio::test]
    #[ignore = "requires disposable loopback Qdrant 1.17.0 with QDRANT__SERVICE__API_KEY enabled"]
    async fn qdrant_api_key_authentication_is_applied_to_cached_client() -> Result<()> {
        let cfg = AppConfig::from_env()?;
        let port = cfg
            .qdrant_url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|authority| authority.parse::<u16>().ok())
            .context("API-key proof requires a bare loopback Qdrant URL")?;
        anyhow::ensure!(
            port == 56339,
            "API-key proof is restricted to disposable Qdrant port 56339"
        );
        anyhow::ensure!(
            std::env::var("AMI_REQUIRE_QDRANT_API_KEY").as_deref() == Ok("1"),
            "API-key proof requires strict Qdrant authentication mode"
        );
        let authenticated = connect(&cfg)?;
        authenticated
            .list_collections()
            .await
            .context("configured Amai Qdrant client must authenticate with the API key")?;
        let http = reqwest::Client::new();
        let authenticated_http =
            crate::config::qdrant_http_get(&http, format!("{}/collections", cfg.qdrant_http_url))?
                .send()
                .await?;
        anyhow::ensure!(
            authenticated_http.status().is_success(),
            "configured Amai Qdrant HTTP client must authenticate with the API key, got {}",
            authenticated_http.status()
        );
        let api_key = crate::config::qdrant_api_key()?
            .context("strict Qdrant auth proof must have an API key")?;
        let bearer_authenticated_http = http
            .get(format!("{}/collections", cfg.qdrant_http_url))
            .bearer_auth(&api_key)
            .send()
            .await?;
        anyhow::ensure!(
            bearer_authenticated_http.status().is_success(),
            "Prometheus-compatible Bearer API-key authentication must be accepted by Qdrant, got {}",
            bearer_authenticated_http.status()
        );
        let unauthenticated_http = http
            .get(format!("{}/collections", cfg.qdrant_http_url))
            .send()
            .await?;
        anyhow::ensure!(
            unauthenticated_http.status() == reqwest::StatusCode::UNAUTHORIZED
                || unauthenticated_http.status() == reqwest::StatusCode::FORBIDDEN,
            "Qdrant REST API must reject unauthenticated collection listing, got {}",
            unauthenticated_http.status()
        );
        let authenticated_metrics = http
            .get(format!("{}/metrics", cfg.qdrant_http_url))
            .bearer_auth(&api_key)
            .send()
            .await?;
        anyhow::ensure!(
            authenticated_metrics.status().is_success(),
            "Prometheus-compatible Bearer authentication must allow Qdrant metrics scraping, got {}",
            authenticated_metrics.status()
        );
        let unauthenticated_metrics = http
            .get(format!("{}/metrics", cfg.qdrant_http_url))
            .send()
            .await?;
        anyhow::ensure!(
            unauthenticated_metrics.status() == reqwest::StatusCode::UNAUTHORIZED
                || unauthenticated_metrics.status() == reqwest::StatusCode::FORBIDDEN,
            "Qdrant metrics must reject unauthenticated scrapes when API-key authentication is enabled, got {}",
            unauthenticated_metrics.status()
        );

        let unauthenticated = Qdrant::from_url(&cfg.qdrant_url)
            .skip_compatibility_check()
            .build()?;
        anyhow::ensure!(
            unauthenticated.list_collections().await.is_err(),
            "Qdrant must reject an unauthenticated gRPC client when API-key authentication is enabled"
        );
        Ok(())
    }

    #[test]
    fn qdrant_alias_binding_must_match_expected_collection() {
        assert!(validate_existing_alias_target("code", "code_v2", Some("code_v2")).is_ok());
        assert!(!validate_existing_alias_target("code", "code_v2", None).unwrap());
        let error = validate_existing_alias_target("code", "code_v2", Some("memory_v1"))
            .expect_err("bootstrap must not silently redirect an existing alias");
        assert!(
            error
                .to_string()
                .contains("refusing implicit alias reassignment")
        );
        assert!(
            validate_alias_binding_set(
                &[("code", "code_v2"), ("memory", "memory_v2")],
                &[("code", "code_v2"), ("memory", "memory_v2")],
            )
            .is_ok()
        );
        assert!(
            validate_alias_binding_set(
                &[("code", "code_v2"), ("memory", "memory_v2")],
                &[("code", "code_v2"), ("memory", "code_v2")],
            )
            .is_err()
        );
    }

    #[test]
    fn code_and_memory_qdrant_identity_domains_must_be_disjoint() {
        assert!(
            validate_code_memory_collection_roles(
                "code_collection",
                "code_alias",
                "memory_collection",
                "memory_alias",
            )
            .is_ok()
        );
        assert!(
            validate_code_memory_collection_roles(
                "shared_collection",
                "code_alias",
                "shared_collection",
                "memory_alias",
            )
            .is_err()
        );
        assert!(
            validate_code_memory_collection_roles(
                "code_collection",
                "shared_alias",
                "memory_collection",
                "shared_alias",
            )
            .is_err()
        );
        assert!(
            validate_code_memory_collection_roles(
                "code_collection",
                "code_alias",
                "memory_collection",
                "code_collection",
            )
            .is_err()
        );
        assert!(
            validate_code_memory_collection_roles(
                "code_collection",
                " ",
                "memory_collection",
                "memory_alias",
            )
            .is_err()
        );
    }

    #[test]
    fn qdrant_insert_only_requires_majority_write_acknowledgement() {
        assert_eq!(
            qdrant_required_majority_write_factor(None, None).unwrap(),
            (1, 1)
        );
        assert_eq!(
            qdrant_required_majority_write_factor(Some(2), Some(2)).unwrap(),
            (2, 2)
        );
        assert_eq!(
            qdrant_required_majority_write_factor(Some(3), Some(2)).unwrap(),
            (3, 2)
        );
        assert_eq!(
            qdrant_required_majority_write_factor(Some(5), Some(3)).unwrap(),
            (5, 3)
        );
        assert!(qdrant_required_majority_write_factor(Some(2), Some(1)).is_err());
        assert!(qdrant_required_majority_write_factor(Some(3), Some(1)).is_err());
        assert!(qdrant_required_majority_write_factor(Some(4), Some(2)).is_err());
        assert!(qdrant_required_majority_write_factor(Some(0), Some(1)).is_err());
        assert!(qdrant_required_majority_write_factor(Some(3), Some(4)).is_err());
    }

    #[test]
    fn qdrant_insert_only_requires_server_version_1_17_or_newer() {
        assert!(validate_qdrant_insert_only_version("1.17.0").is_ok());
        assert!(validate_qdrant_insert_only_version("1.17.1").is_ok());
        assert!(validate_qdrant_insert_only_version("1.20.0").is_ok());
        assert!(validate_qdrant_insert_only_version("1.16.9").is_err());
        assert!(validate_qdrant_insert_only_version("1.17.0-rc.1").is_err());
        assert!(validate_qdrant_insert_only_version("unknown").is_err());
    }

    #[test]
    fn staged_payload_bytes_are_canonical_across_object_key_order() {
        let first = serde_json::json!({"project_id": "p1", "chunk_index": 3, "path": "src/lib.rs"});
        let second =
            serde_json::json!({"path": "src/lib.rs", "chunk_index": 3, "project_id": "p1"});
        assert_eq!(
            staged_payload_bytes(&first).unwrap(),
            staged_payload_bytes(&second).unwrap()
        );
        let changed =
            serde_json::json!({"path": "src/lib.rs", "chunk_index": 4, "project_id": "p1"});
        assert_ne!(
            staged_payload_bytes(&first).unwrap(),
            staged_payload_bytes(&changed).unwrap()
        );
    }

    #[test]
    fn staged_vector_fingerprint_is_repeatable_and_vector_sensitive() {
        let first = staged_vector_fingerprint(&[1.0, 0.0, -0.5]);
        assert_eq!(first, staged_vector_fingerprint(&[1.0, 0.0, -0.5]));
        assert_ne!(first, staged_vector_fingerprint(&[0.0, 1.0, -0.5]));
        assert_ne!(first, staged_vector_fingerprint(&[1.0, 0.0]));
        assert_ne!(first, staged_vector_fingerprint(&[1.0, 0.0, -0.0]));
    }

    #[test]
    fn staged_point_ids_reject_duplicates_before_any_qdrant_write() {
        let duplicate = Uuid::from_u128(0xfeed);
        let points = vec![
            VectorPoint {
                point_id: duplicate,
                vector: vec![1.0, 0.0],
                payload: serde_json::json!({"chunk_index": 0}),
            },
            VectorPoint {
                point_id: duplicate,
                vector: vec![0.0, 1.0],
                payload: serde_json::json!({"chunk_index": 1}),
            },
        ];
        let error = ensure_unique_staged_point_ids(&points)
            .expect_err("a duplicate ID would overwrite a different chunk in Qdrant");
        assert!(error.to_string().contains(&duplicate.to_string()));
    }

    #[test]
    fn staged_point_ids_accept_distinct_ids_and_empty_batches() {
        let points = [1_u128, 2, 3]
            .into_iter()
            .map(|id| VectorPoint {
                point_id: Uuid::from_u128(id),
                vector: vec![1.0, 0.0],
                payload: serde_json::json!({}),
            })
            .collect::<Vec<_>>();
        assert!(ensure_unique_staged_point_ids(&points).is_ok());
        assert!(ensure_unique_staged_point_ids(&[]).is_ok());
    }

    #[test]
    fn qdrant_staged_point_batches_are_bounded_and_cover_every_point() {
        assert!(qdrant_staged_point_batch_sizes(0).is_empty());
        assert_eq!(qdrant_staged_point_batch_sizes(1), vec![1]);
        assert_eq!(
            qdrant_staged_point_batch_sizes(QDRANT_STAGED_POINT_BATCH_SIZE),
            vec![QDRANT_STAGED_POINT_BATCH_SIZE]
        );
        assert_eq!(
            qdrant_staged_point_batch_sizes(QDRANT_STAGED_POINT_BATCH_SIZE + 1),
            vec![QDRANT_STAGED_POINT_BATCH_SIZE, 1]
        );
        let sizes = qdrant_staged_point_batch_sizes(MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT);
        assert!(
            sizes
                .iter()
                .all(|size| (1..=QDRANT_STAGED_POINT_BATCH_SIZE).contains(size))
        );
        assert_eq!(
            sizes.iter().sum::<usize>(),
            MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT
        );
        assert_eq!(
            sizes.len(),
            MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT.div_ceil(QDRANT_STAGED_POINT_BATCH_SIZE)
        );
    }

    #[test]
    fn qdrant_request_clone_reservation_is_capped_to_one_staged_batch() {
        let make_point = |id: u128| VectorPoint {
            point_id: Uuid::from_u128(id),
            vector: vec![0.0; 768],
            payload: serde_json::json!({
                "project_code": "project",
                "namespace_code": "namespace",
                "nested": {"tags": ["one", "two", "three"]}
            }),
        };
        assert_eq!(staged_request_clone_bytes("code", &[]).unwrap(), 0);
        let single_point = make_point(1);
        let one_point_bytes = staged_request_clone_bytes("code", &[single_point]).unwrap();
        let batch = (1..=QDRANT_STAGED_POINT_BATCH_SIZE as u128)
            .map(make_point)
            .collect::<Vec<_>>();
        let batch_bytes = staged_request_clone_bytes("code", &batch).unwrap();
        let many_points = (1..=(QDRANT_STAGED_POINT_BATCH_SIZE * 4) as u128)
            .map(make_point)
            .collect::<Vec<_>>();
        assert_eq!(
            staged_request_clone_bytes("code", &many_points).unwrap(),
            batch_bytes,
            "the in-flight upsert clone, read-back payload and expected payload buffers must never scale with the whole document"
        );
        assert!(batch_bytes > one_point_bytes);
        assert_eq!(
            staged_request_clone_bytes(
                "code",
                &[VectorPoint {
                    point_id: Uuid::from_u128(2),
                    vector: vec![0.0; 3],
                    payload: serde_json::json!({"text": "small"}),
                }]
            )
            .unwrap(),
            staged_request_clone_bytes(
                "code",
                &[VectorPoint {
                    point_id: Uuid::from_u128(3),
                    vector: vec![0.0; 768],
                    payload: serde_json::json!({"text": "small"}),
                }]
            )
            .unwrap()
                - (768 - 3) * std::mem::size_of::<f32>() as u64,
            "the reservation must use actual vector dimensions rather than a config guess"
        );
        let payload_heavy = VectorPoint {
            point_id: Uuid::from_u128(4),
            vector: vec![0.0; 3],
            payload: serde_json::json!({"text": "x".repeat(8192)}),
        };
        assert!(
            staged_request_clone_bytes("code", &[payload_heavy]).unwrap()
                > staged_request_clone_bytes(
                    "code",
                    &[VectorPoint {
                        point_id: Uuid::from_u128(5),
                        vector: vec![0.0; 3],
                        payload: serde_json::json!({"text": "x"}),
                    }]
                )
                .unwrap(),
            "nested payload strings must contribute to the request clone reservation"
        );
    }

    #[tokio::test]
    #[ignore = "requires AMAI_TEST_QDRANT_URL pointing to a disposable local Qdrant 1.17.0 container"]
    async fn qdrant_insert_only_preflight_parallelism_latency_comparison() -> Result<()> {
        use std::time::Instant;

        let url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to a disposable local Qdrant container")?;
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|authority| authority.parse::<u16>().ok())
            .context("Qdrant test endpoint must be an explicit bare 127.0.0.1 URL")?;
        anyhow::ensure!(
            (56335..=56399).contains(&port),
            "Qdrant latency proof is restricted to dedicated disposable ports 56335-56399; refusing {port}"
        );
        let client = Qdrant::from_url(&url).build()?;
        let collection = format!("amai_preflight_latency_{}", Uuid::new_v4().simple());
        client
            .create_collection(
                CreateCollectionBuilder::new(&collection)
                    .vectors_config(VectorParamsBuilder::new(2, Distance::Cosine)),
            )
            .await?;

        let test_result: Result<()> = async {
            // Keep the disposable proof bounded while retaining enough samples
            // for directional p50/p95/p99 comparisons. This is a regression
            // benchmark, not a production-scale throughput soak.
            const WARMUP: usize = 25;
            const SAMPLES: usize = 400;
            let mut sequential = Vec::with_capacity(SAMPLES);
            let mut parallel = Vec::with_capacity(SAMPLES);

            for _ in 0..WARMUP {
                let health = client.health_check().await?;
                validate_qdrant_insert_only_version(&health.version)?;
                ensure_qdrant_collection_majority_write_consistency(&client, &collection).await?;
                ensure_qdrant_insert_only_supported(&client, &collection).await?;
            }
            for sample in 0..SAMPLES {
                if sample % 2 == 0 {
                    let started = Instant::now();
                    let health = client.health_check().await?;
                    validate_qdrant_insert_only_version(&health.version)?;
                    ensure_qdrant_collection_majority_write_consistency(&client, &collection).await?;
                    sequential.push(started.elapsed().as_micros());

                    let started = Instant::now();
                    ensure_qdrant_insert_only_supported(&client, &collection).await?;
                    parallel.push(started.elapsed().as_micros());
                } else {
                    let started = Instant::now();
                    ensure_qdrant_insert_only_supported(&client, &collection).await?;
                    parallel.push(started.elapsed().as_micros());

                    let started = Instant::now();
                    let health = client.health_check().await?;
                    validate_qdrant_insert_only_version(&health.version)?;
                    ensure_qdrant_collection_majority_write_consistency(&client, &collection).await?;
                    sequential.push(started.elapsed().as_micros());
                }
            }

            const FULL_PATH_WARMUP: usize = 25;
            const FULL_PATH_SAMPLES: usize = 400;
            let mut legacy_full_path = Vec::with_capacity(FULL_PATH_SAMPLES);
            let mut current_full_path = Vec::with_capacity(FULL_PATH_SAMPLES);
            let make_point = |sample: usize| VectorPoint {
                point_id: Uuid::new_v4(),
                vector: vec![sample as f32 + 1.0, 1.0],
                payload: serde_json::json!({"benchmark_sample": sample}),
            };
            for sample in 0..FULL_PATH_WARMUP {
                let legacy_point = make_point(sample);
                ensure_staged_point_ids_are_unclaimed(
                    &client,
                    &collection,
                    std::slice::from_ref(&legacy_point),
                )
                .await?;
                insert_points_only_verified(&client, &collection, vec![legacy_point]).await?;
                upsert_document_points_staged(
                    &client,
                    &collection,
                    vec![make_point(FULL_PATH_WARMUP + sample)],
                )
                .await?;
            }
            for sample in 0..FULL_PATH_SAMPLES {
                let legacy_point = make_point(FULL_PATH_WARMUP + sample);
                let current_point =
                    make_point(FULL_PATH_WARMUP + FULL_PATH_SAMPLES + sample);
                if sample % 2 == 0 {
                    let started = Instant::now();
                    ensure_staged_point_ids_are_unclaimed(
                        &client,
                        &collection,
                        std::slice::from_ref(&legacy_point),
                    )
                    .await?;
                    insert_points_only_verified(
                        &client,
                        &collection,
                        vec![legacy_point],
                    )
                    .await?;
                    legacy_full_path.push(started.elapsed().as_micros());

                    let started = Instant::now();
                    upsert_document_points_staged(
                        &client,
                        &collection,
                        vec![current_point],
                    )
                    .await?;
                    current_full_path.push(started.elapsed().as_micros());
                } else {
                    let started = Instant::now();
                    upsert_document_points_staged(
                        &client,
                        &collection,
                        vec![current_point],
                    )
                    .await?;
                    current_full_path.push(started.elapsed().as_micros());

                    let started = Instant::now();
                    ensure_staged_point_ids_are_unclaimed(
                        &client,
                        &collection,
                        std::slice::from_ref(&legacy_point),
                    )
                    .await?;
                    insert_points_only_verified(
                        &client,
                        &collection,
                        vec![legacy_point],
                    )
                    .await?;
                    legacy_full_path.push(started.elapsed().as_micros());
                }
            }

            let summarize = |samples: &mut Vec<u128>| {
                samples.sort_unstable();
                let percentile = |p: usize| {
                    let index = (samples.len() * p).div_ceil(100).saturating_sub(1);
                    samples[index.min(samples.len() - 1)]
                };
                (
                    percentile(50),
                    percentile(95),
                    percentile(99),
                    *samples.last().unwrap_or(&0),
                )
            };
            let sequential_summary = summarize(&mut sequential);
            let parallel_summary = summarize(&mut parallel);
            let legacy_full_path_summary = summarize(&mut legacy_full_path);
            let current_full_path_summary = summarize(&mut current_full_path);
            eprintln!(
                "qdrant_insert_only_preflight_latency sample_count={} warmup={} sequential_us_p50={} p95={} p99={} max={} parallel_us_p50={} p95={} p99={} max={}",
                SAMPLES,
                WARMUP,
                sequential_summary.0,
                sequential_summary.1,
                sequential_summary.2,
                sequential_summary.3,
                parallel_summary.0,
                parallel_summary.1,
                parallel_summary.2,
                parallel_summary.3
            );
            eprintln!(
                "qdrant_staged_insert_latency sample_count={} warmup={} legacy_read_before_write_us_p50={} p95={} p99={} max={} insert_only_authoritative_us_p50={} p95={} p99={} max={}",
                FULL_PATH_SAMPLES,
                FULL_PATH_WARMUP,
                legacy_full_path_summary.0,
                legacy_full_path_summary.1,
                legacy_full_path_summary.2,
                legacy_full_path_summary.3,
                current_full_path_summary.0,
                current_full_path_summary.1,
                current_full_path_summary.2,
                current_full_path_summary.3
            );
            Ok(())
        }
        .await;

        let cleanup = client.delete_collection(&collection).await;
        test_result?;
        cleanup?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires AMAI_TEST_QDRANT_URL pointing to a disposable local Qdrant 1.17.0 container"]
    async fn staged_upsert_refuses_to_overwrite_an_existing_point_id() -> Result<()> {
        let url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to a disposable local Qdrant container")?;
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|authority| authority.parse::<u16>().ok())
            .context("Qdrant test endpoint must be an explicit bare 127.0.0.1 URL")?;
        anyhow::ensure!(
            (56335..=56399).contains(&port),
            "Qdrant integration tests are restricted to dedicated disposable ports 56335-56399; refusing {port}"
        );
        let client = Qdrant::from_url(&url).build()?;
        let collection = format!("amai_point_id_collision_{}", Uuid::new_v4().simple());
        client
            .create_collection(
                CreateCollectionBuilder::new(&collection)
                    .vectors_config(VectorParamsBuilder::new(2, Distance::Cosine)),
            )
            .await?;
        let point_id = Uuid::from_u128(0xdecaf);
        let seed_payload: Payload = serde_json::json!({"owner": "already-persisted"}).try_into()?;
        client
            .upsert_points(
                UpsertPointsBuilder::new(
                    &collection,
                    [PointStruct::new(
                        point_id.to_string(),
                        vec![1.0, 0.0],
                        seed_payload,
                    )],
                )
                .wait(true),
            )
            .await?;
        let result = upsert_document_points_staged(
            &client,
            &collection,
            vec![VectorPoint {
                point_id,
                vector: vec![0.0, 1.0],
                payload: serde_json::json!({"owner": "must-not-overwrite"}),
            }],
        )
        .await;
        let verification = client
            .get_points(
                GetPointsBuilder::new(
                    &collection,
                    [PointId::from(PointIdOptions::Uuid(point_id.to_string()))],
                )
                .with_payload(true)
                .with_vectors(false),
            )
            .await;
        let cleanup = client.delete_collection(&collection).await;
        let error = result.expect_err("an existing point ID must never be overwritten by staging");
        anyhow::ensure!(
            error
                .to_string()
                .contains("already exists with a different payload/vector fingerprint"),
            "atomic InsertOnly must reject a pre-existing point owned by a different payload/vector: {error:#}"
        );
        let verification = verification?;
        anyhow::ensure!(
            verification.result.len() == 1,
            "existing point disappeared after rejected staging"
        );
        anyhow::ensure!(
            verification.result[0]
                .payload
                .get("owner")
                .and_then(|value| value.as_str())
                .map(String::as_str)
                == Some("already-persisted"),
            "existing Qdrant payload was overwritten despite collision rejection"
        );
        cleanup?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires AMAI_TEST_QDRANT_URL pointing to a dedicated disposable local Qdrant 1.17.0 container"]
    async fn concurrent_insert_only_staged_writers_cannot_overwrite_after_both_preflights_pass()
    -> Result<()> {
        let url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|authority| authority.parse::<u16>().ok())
            .context("Qdrant test endpoint must be an explicit bare 127.0.0.1 URL")?;
        anyhow::ensure!(
            (56335..=56399).contains(&port),
            "refusing non-disposable Qdrant test port {port}"
        );
        let client = Qdrant::from_url(&url).build()?;
        let collection = format!("amai_insert_only_race_{}", Uuid::new_v4().simple());
        client
            .create_collection(
                CreateCollectionBuilder::new(&collection)
                    .vectors_config(VectorParamsBuilder::new(2, Distance::Cosine)),
            )
            .await?;
        let point_id = Uuid::from_u128(0x1a5e_7101);
        let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(3));
        let make_points = move |vector: Vec<f32>| {
            vec![VectorPoint {
                point_id,
                vector,
                payload: serde_json::json!({"owner": "identical-payload", "point_id": point_id.to_string()}),
            }]
        };
        let first_client = client.clone();
        let first_collection = collection.clone();
        let first_barrier = barrier.clone();
        let first = tokio::spawn(async move {
            let points = make_points(vec![1.0, 0.0]);
            ensure_unique_staged_point_ids(&points)?;
            ensure_staged_point_ids_are_unclaimed(&first_client, &first_collection, &points)
                .await?;
            first_barrier.wait().await;
            insert_points_only_verified(&first_client, &first_collection, points).await
        });
        let second_client = client.clone();
        let second_collection = collection.clone();
        let second_barrier = barrier.clone();
        let second = tokio::spawn(async move {
            let points = make_points(vec![0.0, 1.0]);
            ensure_unique_staged_point_ids(&points)?;
            ensure_staged_point_ids_are_unclaimed(&second_client, &second_collection, &points)
                .await?;
            second_barrier.wait().await;
            insert_points_only_verified(&second_client, &second_collection, points).await
        });
        barrier.wait().await;
        let first_result = first
            .await
            .context("first insert-only writer task panicked")?;
        let second_result = second
            .await
            .context("second insert-only writer task panicked")?;
        let first_won = first_result.is_ok();
        anyhow::ensure!(
            first_won ^ second_result.is_ok(),
            "exactly one Qdrant insert_only contender must own the point; first={first_result:?}; second={second_result:?}"
        );
        let losing_error = if first_result.is_err() {
            format!("{:#}", first_result.unwrap_err())
        } else {
            format!("{:#}", second_result.unwrap_err())
        };
        anyhow::ensure!(
            losing_error.contains(&point_id.to_string())
                && losing_error.contains("different payload/vector fingerprint"),
            "losing insert_only writer with identical payload but a different vector must fail closed: {losing_error}"
        );
        let stored = client
            .get_points(
                GetPointsBuilder::new(
                    &collection,
                    [PointId::from(PointIdOptions::Uuid(point_id.to_string()))],
                )
                .with_payload(true)
                .with_vectors(false),
            )
            .await?;
        anyhow::ensure!(
            stored.result.len() == 1,
            "Qdrant must retain exactly one winner point"
        );
        let expected_fingerprint = if first_won {
            staged_vector_fingerprint(&[1.0, 0.0])
        } else {
            staged_vector_fingerprint(&[0.0, 1.0])
        };
        let actual_fingerprint = stored.result[0]
            .payload
            .get(STAGED_VECTOR_FINGERPRINT_FIELD)
            .and_then(|value| match value.kind.as_ref() {
                Some(qdrant_client::qdrant::value::Kind::StringValue(value)) => {
                    Some(value.as_str())
                }
                _ => None,
            });
        anyhow::ensure!(
            actual_fingerprint == Some(expected_fingerprint.as_str()),
            "Qdrant vector fingerprint differs from the sole successful insert_only writer"
        );
        client.delete_collection(&collection).await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires AMAI_TEST_QDRANT_URL pointing to a dedicated disposable local Qdrant 1.17.0 container"]
    async fn concurrent_insert_only_identical_owner_writers_are_idempotent_after_both_preflights_pass()
    -> Result<()> {
        let url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|authority| authority.parse::<u16>().ok())
            .context("Qdrant test endpoint must be an explicit bare 127.0.0.1 URL")?;
        anyhow::ensure!(
            (56335..=56399).contains(&port),
            "refusing non-disposable Qdrant test port {port}"
        );
        let client = Qdrant::from_url(&url).build()?;
        let collection = format!("amai_insert_only_idempotent_{}", Uuid::new_v4().simple());
        client
            .create_collection(
                CreateCollectionBuilder::new(&collection)
                    .vectors_config(VectorParamsBuilder::new(2, Distance::Cosine)),
            )
            .await?;
        let point_id = Uuid::from_u128(0x1d3e_7102);
        let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(3));
        let first_client = client.clone();
        let first_collection = collection.clone();
        let first_barrier = barrier.clone();
        let first = tokio::spawn(async move {
            let points = vec![VectorPoint {
                point_id,
                vector: vec![0.25, 0.75],
                payload: serde_json::json!({
                    "owner": "same-logical-owner",
                    "memory_card_id": point_id.to_string(),
                }),
            }];
            ensure_unique_staged_point_ids(&points)?;
            ensure_staged_point_ids_are_unclaimed(&first_client, &first_collection, &points)
                .await?;
            first_barrier.wait().await;
            insert_points_only_verified(&first_client, &first_collection, points).await
        });
        let second_client = client.clone();
        let second_collection = collection.clone();
        let second_barrier = barrier.clone();
        let second = tokio::spawn(async move {
            let points = vec![VectorPoint {
                point_id,
                vector: vec![0.25, 0.75],
                payload: serde_json::json!({
                    "owner": "same-logical-owner",
                    "memory_card_id": point_id.to_string(),
                }),
            }];
            ensure_unique_staged_point_ids(&points)?;
            ensure_staged_point_ids_are_unclaimed(&second_client, &second_collection, &points)
                .await?;
            second_barrier.wait().await;
            insert_points_only_verified(&second_client, &second_collection, points).await
        });
        barrier.wait().await;
        let first_ids = first
            .await
            .context("first idempotent insert-only writer task panicked")??;
        let second_ids = second
            .await
            .context("second idempotent insert-only writer task panicked")??;
        anyhow::ensure!(
            first_ids == vec![point_id] && second_ids == vec![point_id],
            "identical logical owner retries must both resolve to the same exact point ID"
        );
        let stored = client
            .get_points(
                GetPointsBuilder::new(
                    &collection,
                    [PointId::from(PointIdOptions::Uuid(point_id.to_string()))],
                )
                .with_payload(true)
                .with_vectors(false),
            )
            .await?;
        anyhow::ensure!(
            stored.result.len() == 1,
            "identical insert-only retries must leave exactly one physical Qdrant point"
        );
        let expected_fingerprint = staged_vector_fingerprint(&[0.25, 0.75]);
        let actual_fingerprint = stored.result[0]
            .payload
            .get(STAGED_VECTOR_FINGERPRINT_FIELD)
            .and_then(|value| match value.kind.as_ref() {
                Some(qdrant_client::qdrant::value::Kind::StringValue(value)) => {
                    Some(value.as_str())
                }
                _ => None,
            });
        anyhow::ensure!(
            actual_fingerprint == Some(expected_fingerprint.as_str()),
            "idempotent owner retries must retain the exact submitted vector fingerprint"
        );
        client.delete_collection(&collection).await?;
        Ok(())
    }

    fn qdrant_cluster_test_context() -> Result<(Qdrant, String)> {
        let url = std::env::var("AMAI_TEST_QDRANT_CLUSTER_URL").context(
            "AMAI_TEST_QDRANT_CLUSTER_URL must point to a disposable local Qdrant cluster",
        )?;
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|authority| authority.parse::<u16>().ok())
            .context("cluster Qdrant endpoint must be an explicit bare 127.0.0.1 URL")?;
        anyhow::ensure!(
            (32768..=60999).contains(&port),
            "refusing cluster Qdrant test port {port}; only ephemeral loopback ports are accepted"
        );
        let collection = std::env::var("AMAI_TEST_QDRANT_CLUSTER_COLLECTION")
            .context("AMAI_TEST_QDRANT_CLUSTER_COLLECTION must name a disposable collection")?;
        anyhow::ensure!(
            collection.starts_with("amai_cluster_point_id_"),
            "refusing non-disposable cluster collection {collection}"
        );
        let client = Qdrant::from_url(&url)
            .timeout(std::time::Duration::from_secs(30))
            .build()?;
        Ok((client, collection))
    }

    async fn wait_for_cluster_active_replicas(
        client: &Qdrant,
        collection: &str,
        expected: usize,
    ) -> Result<()> {
        let mut last = String::from("no cluster information received");
        for _ in 0..120 {
            match client.collection_cluster_info(collection).await {
                Ok(info) => {
                    let active = info
                        .local_shards
                        .iter()
                        .filter(|shard| {
                            shard.state == qdrant_client::qdrant::ReplicaState::Active as i32
                        })
                        .count()
                        + info
                            .remote_shards
                            .iter()
                            .filter(|shard| {
                                shard.state == qdrant_client::qdrant::ReplicaState::Active as i32
                            })
                            .count();
                    last = format!(
                        "active={active}, local={}, remote={}, transfers={}",
                        info.local_shards.len(),
                        info.remote_shards.len(),
                        info.shard_transfers.len()
                    );
                    if active == expected {
                        return Ok(());
                    }
                }
                Err(error) => last = format!("cluster-info error: {error:#}"),
            }
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        }
        bail!("Qdrant cluster did not reach {expected} active replicas for {collection}: {last}")
    }

    fn cluster_test_point(point_id: Uuid, document_id: Uuid, label: &str) -> VectorPoint {
        VectorPoint {
            point_id,
            vector: vec![0.6, 0.8],
            payload: serde_json::json!({
                "project_id": Uuid::from_u128(0xc1a5_7001).to_string(),
                "project_code": "qdrant_cluster_proof",
                "namespace_id": Uuid::from_u128(0xc1a5_7002).to_string(),
                "namespace_code": "default",
                "document_id": document_id.to_string(),
                "relative_path": format!("{label}.rs"),
                "owner": label,
            }),
        }
    }

    async fn retry_cluster_insert_until_quorum(
        client: &Qdrant,
        collection: &str,
        point_id: Uuid,
        document_id: Uuid,
        label: &str,
    ) -> Result<()> {
        let started = std::time::Instant::now();
        let mut last_error = None;
        for attempt in 1..=90 {
            match insert_points_only_verified(
                client,
                collection,
                vec![cluster_test_point(point_id, document_id, label)],
            )
            .await
            {
                Ok(ids) => {
                    anyhow::ensure!(
                        ids == vec![point_id],
                        "cluster retry returned a different point-ID set"
                    );
                    eprintln!(
                        "qdrant_cluster_quorum_retry collection={collection} attempts={attempt} elapsed_ms={} result=success",
                        started.elapsed().as_millis()
                    );
                    return Ok(());
                }
                Err(error) => {
                    last_error = Some(error);
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                }
            }
        }
        let error =
            last_error.unwrap_or_else(|| anyhow::anyhow!("no quorum write attempt was executed"));
        Err(error.context(format!(
            "two-of-three Qdrant quorum write did not recover within 90 retries (elapsed_ms={})",
            started.elapsed().as_millis()
        )))
    }

    async fn cluster_point_is_quorum_visible(
        client: &Qdrant,
        collection: &str,
        point_id: Uuid,
    ) -> Result<bool> {
        let response = client
            .get_points(
                GetPointsBuilder::new(
                    collection,
                    [PointId::from(PointIdOptions::Uuid(point_id.to_string()))],
                )
                .with_payload(true)
                .with_vectors(false)
                .read_consistency(read_consistency::Value::Type(
                    ReadConsistencyType::Quorum as i32,
                )),
            )
            .await?;
        Ok(!response.result.is_empty())
    }

    #[tokio::test]
    #[ignore = "requires a disposable three-peer Qdrant 1.17.0 cluster"]
    async fn qdrant_cluster_phase_create_three_replica_collection_and_verify_insert_only()
    -> Result<()> {
        let (client, collection) = qdrant_cluster_test_context()?;
        client
            .create_collection(
                CreateCollectionBuilder::new(&collection)
                    .shard_number(1)
                    .replication_factor(3)
                    .write_consistency_factor(2)
                    .vectors_config(VectorParamsBuilder::new(2, Distance::Cosine)),
            )
            .await?;
        wait_for_cluster_active_replicas(&client, &collection, 3).await?;
        ensure_qdrant_insert_only_supported(&client, &collection).await?;
        let info = client.collection_info(&collection).await?;
        let params = info
            .result
            .as_ref()
            .and_then(|result| result.config.as_ref())
            .and_then(|config| config.params.as_ref())
            .context("replicated cluster collection omitted collection params")?;
        anyhow::ensure!(
            params.replication_factor == Some(3) && params.write_consistency_factor == Some(2),
            "cluster collection must use replication_factor=3 and write_consistency_factor=2"
        );
        insert_points_only_verified(
            &client,
            &collection,
            vec![cluster_test_point(
                Uuid::from_u128(0xc1a5_7101),
                Uuid::from_u128(0xc1a5_7201),
                "healthy-quorum",
            )],
        )
        .await?;
        anyhow::ensure!(
            cluster_point_is_quorum_visible(&client, &collection, Uuid::from_u128(0xc1a5_7101))
                .await?,
            "InsertOnly point must be visible through quorum read on all three replicas"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires a disposable three-peer Qdrant 1.17.0 cluster with one peer stopped"]
    async fn qdrant_cluster_phase_write_succeeds_with_two_of_three_replicas() -> Result<()> {
        let (client, collection) = qdrant_cluster_test_context()?;
        // The orchestration harness stops a follower (never the strong-ordering leader).
        // Qdrant may initially retain stale Active metadata and retry failed peer RPCs;
        // repeat this idempotent InsertOnly operation until the live two-replica quorum
        // is recognized. A successful attempt still requires WCF=2 and a quorum read.
        retry_cluster_insert_until_quorum(
            &client,
            &collection,
            Uuid::from_u128(0xc1a5_7102),
            Uuid::from_u128(0xc1a5_7202),
            "two-replica-quorum",
        )
        .await?;
        anyhow::ensure!(
            cluster_point_is_quorum_visible(&client, &collection, Uuid::from_u128(0xc1a5_7102))
                .await?,
            "InsertOnly point must be visible through quorum read with two active replicas"
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires a disposable three-peer Qdrant 1.17.0 cluster with two peers stopped"]
    async fn qdrant_cluster_phase_write_fails_closed_with_one_of_three_replicas() -> Result<()> {
        let (client, collection) = qdrant_cluster_test_context()?;
        // The orchestration harness independently proves both followers' gRPC
        // ports are unreachable. Qdrant may retain stale Active metadata, so exercise
        // the write directly and require the WCF=2 request to fail closed.
        client.health_check().await?;
        client.collection_info(&collection).await?;
        let result = insert_points_only_verified(
            &client,
            &collection,
            vec![cluster_test_point(
                Uuid::from_u128(0xc1a5_7103),
                Uuid::from_u128(0xc1a5_7203),
                "insufficient-quorum",
            )],
        )
        .await;
        let error =
            result.expect_err("InsertOnly write must fail closed with one of three replicas");
        let error_chain = format!("{error:#}");
        let normalized_error = error_chain.to_ascii_lowercase();
        anyhow::ensure!(
            normalized_error.contains("not enough active replicas")
                || normalized_error.contains("replica set for shard")
                || normalized_error.contains("write consistency factor")
                // During the asynchronous peer-failure detection window Qdrant 1.17
                // can fail the same WCF=2 write at its replica transport layer before
                // its shard metadata converges. The leader health + collection-info
                // checks above prove this is not a dead leader/client endpoint.
                || (normalized_error.contains("failed to connect")
                    && normalized_error.contains("transport error")
                    && (normalized_error.contains("q2:6335")
                        || normalized_error.contains("q3:6335")))
                // Docker's embedded DNS may evict a stopped peer before Qdrant
                // refreshes its replica metadata. The leader and collection-info
                // RPCs above are healthy; a DNS resolution failure on the write
                // path is still a fail-closed inability to satisfy WCF=2.
                || (normalized_error.contains("dns error")
                    && normalized_error.contains("failed to lookup address information")),
            "surviving Qdrant node was reachable but the write did not fail for a quorum/replica reason: {error_chain}"
        );
        eprintln!("qdrant_cluster_no_quorum_rejected collection={collection} error={error_chain}");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires a disposable three-peer Qdrant 1.17.0 cluster after replica recovery"]
    async fn qdrant_cluster_phase_recovery_prunes_any_partial_no_quorum_write() -> Result<()> {
        let (client, collection) = qdrant_cluster_test_context()?;
        wait_for_cluster_active_replicas(&client, &collection, 3).await?;
        let partial_id = Uuid::from_u128(0xc1a5_7103);
        let partial_document = Uuid::from_u128(0xc1a5_7203);
        prune_document_points_to_ids(
            &client,
            &collection,
            Uuid::from_u128(0xc1a5_7001),
            "qdrant_cluster_proof",
            Uuid::from_u128(0xc1a5_7002),
            "default",
            partial_document,
            &[],
        )
        .await?;
        // The no-quorum attempt may have reached only a subset of replicas and thus
        // be absent from a quorum read. Repeat an exact-ID delete after the scoped
        // document prune so any residual copy on a recovering replica is also cleared.
        client
            .delete_points(
                DeletePointsBuilder::new(&collection)
                    .points(PointsIdsList {
                        ids: vec![PointId::from(PointIdOptions::Uuid(partial_id.to_string()))],
                    })
                    .wait(true)
                    .ordering(insert_only_write_ordering()),
            )
            .await?;
        anyhow::ensure!(
            !cluster_point_is_quorum_visible(&client, &collection, partial_id).await?,
            "a failed no-quorum write must not remain visible through quorum read after orphan cleanup"
        );
        let recovered_id = Uuid::from_u128(0xc1a5_7104);
        insert_points_only_verified(
            &client,
            &collection,
            vec![cluster_test_point(
                recovered_id,
                Uuid::from_u128(0xc1a5_7204),
                "recovered-quorum",
            )],
        )
        .await?;
        anyhow::ensure!(
            cluster_point_is_quorum_visible(&client, &collection, recovered_id).await?,
            "InsertOnly write must resume after all replicas recover"
        );
        client.delete_collection(&collection).await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires AMAI_TEST_QDRANT_URL pointing to a dedicated disposable local Qdrant 1.17.0 container"]
    async fn memory_writer_alias_guard_and_owner_filtered_deletion_preserve_code_points()
    -> Result<()> {
        let url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to disposable local Qdrant")?;
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|authority| authority.parse::<u16>().ok())
            .context("Qdrant test endpoint must be an explicit bare 127.0.0.1 URL")?;
        anyhow::ensure!(
            (56335..=56399).contains(&port),
            "refusing non-disposable Qdrant test port {port}"
        );
        let client = Qdrant::from_url(&url).build()?;
        let code_collection = format!("amai_point_code_domain_{}", Uuid::new_v4().simple());
        let memory_collection = format!("amai_point_memory_domain_{}", Uuid::new_v4().simple());
        let rogue_collection = format!("amai_point_rogue_domain_{}", Uuid::new_v4().simple());
        let code_alias = format!("amai_point_code_alias_{}", Uuid::new_v4().simple());
        let memory_alias = format!("amai_point_memory_alias_{}", Uuid::new_v4().simple());
        for collection in [&code_collection, &memory_collection, &rogue_collection] {
            client
                .create_collection(
                    CreateCollectionBuilder::new(collection)
                        .vectors_config(VectorParamsBuilder::new(2, Distance::Cosine)),
                )
                .await?;
        }
        let test_result: Result<()> = async {
            client
                .create_alias(CreateAliasBuilder::new(&code_collection, &code_alias))
                .await?;
            client
                .create_alias(CreateAliasBuilder::new(&memory_collection, &memory_alias))
                .await?;
            anyhow::ensure!(
                resolve_alias_binding(&client, &code_alias, &code_collection).await?
                    == code_collection,
                "code alias did not resolve to its configured physical collection"
            );
            anyhow::ensure!(
                resolve_alias_binding(&client, &memory_alias, &memory_collection).await?
                    == memory_collection,
                "memory alias did not resolve to its configured physical collection"
            );
            anyhow::ensure!(
                resolve_alias_binding(&client, &memory_alias, &code_collection)
                    .await
                    .is_err(),
                "memory alias remap to the code collection must fail closed"
            );

            // Pin the configured physical collection before mutation. If an alias is
            // remapped after resolution, the in-flight writer must remain on the pinned
            // collection rather than being redirected to the new alias target.
            let pinned_code_collection =
                resolve_alias_binding(&client, &code_alias, &code_collection).await?;
            client.delete_alias(&code_alias).await?;
            client
                .create_alias(CreateAliasBuilder::new(&rogue_collection, &code_alias))
                .await?;
            anyhow::ensure!(
                resolve_alias_binding(&client, &code_alias, &code_collection)
                    .await
                    .is_err(),
                "a runtime code alias remap must be detected before a new operation starts"
            );
            let pinned_point_id = Uuid::from_u128(0x0fac_e001);
            insert_points_only_verified(
                &client,
                &pinned_code_collection,
                vec![VectorPoint {
                    point_id: pinned_point_id,
                    vector: vec![1.0, 0.0],
                    payload: serde_json::json!({"owner": "pinned-code-collection"}),
                }],
            )
            .await?;
            let pinned_point = client
                .get_points(
                    GetPointsBuilder::new(
                        &code_collection,
                        [PointId::from(PointIdOptions::Uuid(pinned_point_id.to_string()))],
                    )
                    .with_payload(true)
                    .with_vectors(false),
                )
                .await?;
            let redirected_point = client
                .get_points(
                    GetPointsBuilder::new(
                        &rogue_collection,
                        [PointId::from(PointIdOptions::Uuid(pinned_point_id.to_string()))],
                    )
                    .with_payload(true)
                    .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(
                pinned_point.result.len() == 1 && redirected_point.result.is_empty(),
                "a writer that already pinned the physical collection must not follow a later alias remap"
            );
            client.delete_alias(&code_alias).await?;
            client
                .create_alias(CreateAliasBuilder::new(&code_collection, &code_alias))
                .await?;

            let colliding_id = Uuid::from_u128(0xfeed_c0de);
            let code_payload: Payload = serde_json::json!({
                "project_id": Uuid::from_u128(101).to_string(),
                "document_id": Uuid::from_u128(202).to_string(),
            })
            .try_into()?;
            client
                .upsert_points(
                    UpsertPointsBuilder::new(
                        &code_collection,
                        [PointStruct::new(
                            colliding_id.to_string(),
                            vec![1.0, 0.0],
                            code_payload,
                        )],
                    )
                    .wait(true),
                )
                .await?;

            let memory_attempt = insert_points_only_verified(
                &client,
                &code_collection,
                vec![VectorPoint {
                    point_id: colliding_id,
                    vector: vec![0.0, 1.0],
                    payload: serde_json::json!({
                        "memory_card_id": colliding_id.to_string(),
                        "project_id": Uuid::from_u128(303).to_string(),
                        "namespace_id": Uuid::from_u128(404).to_string(),
                    }),
                }],
            )
            .await;
            anyhow::ensure!(
                memory_attempt.is_err(),
                "InsertOnly memory write through a wrongly mapped alias must not adopt a code point"
            );

            let delete_filter = Filter::must([
                Condition::has_id([PointId::from(PointIdOptions::Uuid(
                    colliding_id.to_string(),
                ))]),
                Condition::matches("memory_card_id", vec![colliding_id.to_string()]),
            ]);
            client
                .delete_points(
                    DeletePointsBuilder::new(&code_collection)
                        .wait(true)
                        .points(delete_filter),
                )
                .await?;
            let code_after_memory_delete = client
                .get_points(
                    GetPointsBuilder::new(
                        &code_collection,
                        [PointId::from(PointIdOptions::Uuid(
                            colliding_id.to_string(),
                        ))],
                    )
                    .with_payload(true)
                    .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(
                code_after_memory_delete.result.len() == 1,
                "memory cleanup filter must not delete a colliding code point"
            );

            let memory_ids = insert_points_only_verified(
                &client,
                &memory_collection,
                vec![VectorPoint {
                    point_id: colliding_id,
                    vector: vec![0.0, 1.0],
                    payload: serde_json::json!({
                        "memory_card_id": colliding_id.to_string(),
                        "project_id": Uuid::from_u128(303).to_string(),
                        "namespace_id": Uuid::from_u128(404).to_string(),
                    }),
                }],
            )
            .await?;
            anyhow::ensure!(memory_ids == vec![colliding_id]);
            let memory_delete_filter = Filter::must([
                Condition::has_id([PointId::from(PointIdOptions::Uuid(
                    colliding_id.to_string(),
                ))]),
                Condition::matches("memory_card_id", vec![colliding_id.to_string()]),
            ]);
            client
                .delete_points(
                    DeletePointsBuilder::new(&memory_collection)
                        .wait(true)
                        .points(memory_delete_filter),
                )
                .await?;
            let memory_after_delete = client
                .get_points(
                    GetPointsBuilder::new(
                        &memory_collection,
                        [PointId::from(PointIdOptions::Uuid(
                            colliding_id.to_string(),
                        ))],
                    )
                    .with_payload(true)
                    .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(
                memory_after_delete.result.is_empty(),
                "owner-filtered cleanup must remove its own memory point"
            );
            let code_after_domain_delete = client
                .get_points(
                    GetPointsBuilder::new(
                        &code_collection,
                        [PointId::from(PointIdOptions::Uuid(
                            colliding_id.to_string(),
                        ))],
                    )
                    .with_payload(true)
                    .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(
                code_after_domain_delete.result.len() == 1,
                "memory cleanup must preserve the separate code-domain point"
            );
            Ok(())
        }
        .await;
        let code_cleanup = client.delete_collection(&code_collection).await;
        let memory_cleanup = client.delete_collection(&memory_collection).await;
        let rogue_cleanup = client.delete_collection(&rogue_collection).await;
        test_result?;
        code_cleanup?;
        memory_cleanup?;
        rogue_cleanup?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires AMAI_TEST_QDRANT_URL pointing to a disposable local Qdrant 1.17.0 container"]
    async fn prune_filter_preserves_exact_live_points_in_a_large_document_generation() -> Result<()>
    {
        let url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to a disposable local Qdrant container")?;
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|authority| authority.parse::<u16>().ok())
            .context("Qdrant test endpoint must be an explicit bare 127.0.0.1 URL")?;
        anyhow::ensure!(
            (56335..=56399).contains(&port),
            "Qdrant integration tests are restricted to dedicated disposable ports 56335-56399; refusing {port}"
        );
        let client = Qdrant::from_url(&url).build()?;
        let collection = format!("amai_prune_test_{}", Uuid::new_v4().simple());
        client
            .create_collection(
                CreateCollectionBuilder::new(&collection)
                    .vectors_config(VectorParamsBuilder::new(2, Distance::Cosine)),
            )
            .await?;

        let project_id = Uuid::from_u128(101);
        let namespace_id = Uuid::from_u128(202);
        let document_id = Uuid::from_u128(303);
        let project_code = "prune-test-project";
        let namespace_code = "prune-test-namespace";
        let live_point_ids = (1..=600)
            .filter(|value| value % 30 == 0)
            .map(Uuid::from_u128)
            .collect::<Vec<_>>();
        let result = async {
            let points = (1..=600)
                .map(|value| -> Result<PointStruct> {
                    let point_id = Uuid::from_u128(value);
                    let payload: Payload = serde_json::json!({
                        "project_id": project_id.to_string(),
                        "project_code": project_code,
                        "namespace_id": namespace_id.to_string(),
                        "namespace_code": namespace_code,
                        "document_id": document_id.to_string(),
                    })
                    .try_into()?;
                    Ok(PointStruct::new(
                        point_id.to_string(),
                        vec![1.0, 0.0],
                        payload,
                    ))
                })
                .collect::<Result<Vec<_>>>()?;
            client
                .upsert_points(
                    UpsertPointsBuilder::new(&collection, points)
                        .wait(true)
                        .ordering(insert_only_write_ordering()),
                )
                .await?;

            prune_document_points_to_ids(
                &client,
                &collection,
                project_id,
                project_code,
                namespace_id,
                namespace_code,
                document_id,
                &live_point_ids,
            )
            .await?;

            let response = client
                .scroll(
                    ScrollPointsBuilder::new(&collection)
                        .filter(Filter::all([
                            Condition::matches("project_id", project_id.to_string()),
                            Condition::matches("project_code", project_code.to_string()),
                            Condition::matches("namespace_id", namespace_id.to_string()),
                            Condition::matches("namespace_code", namespace_code.to_string()),
                            Condition::matches("document_id", document_id.to_string()),
                        ]))
                        .limit(1000)
                        .with_payload(false)
                        .with_vectors(false),
                )
                .await?;
            let remaining = response
                .result
                .into_iter()
                .filter_map(|point| point.id.and_then(|id| id.point_id_options))
                .map(|id| match id {
                    PointIdOptions::Uuid(value) => Uuid::parse_str(&value).map_err(Into::into),
                    PointIdOptions::Num(value) => Err(anyhow::anyhow!(
                        "unexpected numeric point ID {value} in UUID cleanup test"
                    )),
                })
                .collect::<Result<std::collections::HashSet<_>>>()?;
            anyhow::ensure!(
                remaining == live_point_ids.into_iter().collect(),
                "Qdrant cleanup did not preserve exactly the live point IDs"
            );
            Ok(())
        }
        .await;
        let cleanup = client.delete_collection(&collection).await;
        result?;
        cleanup?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires AMAI_TEST_QDRANT_URL pointing to a disposable local Qdrant 1.17.0 container"]
    async fn ordered_filter_cleanup_removes_a_prior_acknowledged_insert() -> Result<()> {
        let url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to a disposable local Qdrant container")?;
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|authority| authority.parse::<u16>().ok())
            .context("Qdrant test endpoint must be an explicit bare 127.0.0.1 URL")?;
        anyhow::ensure!(
            (56335..=56399).contains(&port),
            "Qdrant integration tests are restricted to dedicated disposable ports 56335-56399; refusing {port}"
        );
        let client = Qdrant::from_url(&url).build()?;
        let collection = format!("amai_ordered_cleanup_test_{}", Uuid::new_v4().simple());
        client
            .create_collection(
                CreateCollectionBuilder::new(&collection)
                    .vectors_config(VectorParamsBuilder::new(2, Distance::Cosine)),
            )
            .await?;

        let project_id = Uuid::from_u128(701);
        let namespace_id = Uuid::from_u128(702);
        let document_id = Uuid::from_u128(703);
        let point_id = Uuid::from_u128(704);
        let unrelated_point_id = Uuid::from_u128(705);
        let test_result: Result<()> = async {
            let unrelated_payload: Payload = serde_json::json!({
                "project_id": Uuid::from_u128(706).to_string(),
                "project_code": "other-project",
                "namespace_id": Uuid::from_u128(707).to_string(),
                "namespace_code": "other-namespace",
                "document_id": Uuid::from_u128(708).to_string(),
            })
            .try_into()?;
            client
                .upsert_points(
                    UpsertPointsBuilder::new(
                        &collection,
                        [PointStruct::new(
                            unrelated_point_id.to_string(),
                            vec![0.0, 1.0],
                            unrelated_payload,
                        )],
                    )
                    .wait(true)
                    .ordering(insert_only_write_ordering()),
                )
                .await?;

            let payload: Payload = serde_json::json!({
                "project_id": project_id.to_string(),
                "project_code": "ordered-cleanup-project",
                "namespace_id": namespace_id.to_string(),
                "namespace_code": "default",
                "document_id": document_id.to_string(),
            })
            .try_into()?;
            let response = client
                .upsert_points(
                    UpsertPointsBuilder::new(
                        &collection,
                        [PointStruct::new(
                            point_id.to_string(),
                            vec![1.0, 0.0],
                            payload,
                        )],
                    )
                    .wait(false)
                    .ordering(insert_only_write_ordering())
                    .update_mode(UpdateMode::InsertOnly),
                )
                .await?;
            let status = response
                .result
                .as_ref()
                .map(|result| UpdateStatus::try_from(result.status))
                .transpose()
                .context("Qdrant acknowledged-insert fixture returned an unknown status")?
                .context("Qdrant acknowledged-insert fixture omitted its update result")?;
            anyhow::ensure!(
                matches!(status, UpdateStatus::Acknowledged | UpdateStatus::Completed),
                "wait=false fixture must be acknowledged or already completed, got {}",
                status.as_str_name()
            );

            // The staged point may still be queued. Cleanup must use the same
            // Medium ordering stream and wait for the filter delete to complete.
            prune_document_points_to_ids(
                &client,
                &collection,
                project_id,
                "ordered-cleanup-project",
                namespace_id,
                "default",
                document_id,
                &[],
            )
            .await?;

            let remaining = client
                .get_points(
                    GetPointsBuilder::new(
                        &collection,
                        [PointId::from(PointIdOptions::Uuid(point_id.to_string()))],
                    )
                    .with_payload(false)
                    .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(
                remaining.result.is_empty(),
                "completed ordered cleanup must remove the earlier acknowledged insert"
            );
            let unrelated = client
                .get_points(
                    GetPointsBuilder::new(
                        &collection,
                        [PointId::from(PointIdOptions::Uuid(
                            unrelated_point_id.to_string(),
                        ))],
                    )
                    .with_payload(false)
                    .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(
                unrelated.result.len() == 1,
                "document cleanup barrier must preserve points outside its project/namespace/document scope"
            );
            Ok(())
        }
        .await;
        let cleanup = client.delete_collection(&collection).await;
        test_result?;
        cleanup?;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires AMAI_TEST_QDRANT_URL pointing to a disposable local Qdrant 1.17.0 container"]
    async fn ordered_stale_document_clear_removes_a_prior_acknowledged_insert() -> Result<()> {
        let url = std::env::var("AMAI_TEST_QDRANT_URL")
            .context("AMAI_TEST_QDRANT_URL must point to a disposable local Qdrant container")?;
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|authority| authority.parse::<u16>().ok())
            .context("Qdrant test endpoint must be an explicit bare 127.0.0.1 URL")?;
        anyhow::ensure!(
            (56335..=56399).contains(&port),
            "Qdrant integration tests are restricted to dedicated disposable ports 56335-56399; refusing {port}"
        );
        let client = Qdrant::from_url(&url).build()?;
        let collection = format!("amai_stale_clear_test_{}", Uuid::new_v4().simple());
        client
            .create_collection(
                CreateCollectionBuilder::new(&collection)
                    .vectors_config(VectorParamsBuilder::new(2, Distance::Cosine)),
            )
            .await?;

        let project_id = Uuid::from_u128(801);
        let namespace_id = Uuid::from_u128(802);
        let document_id = Uuid::from_u128(803);
        let point_id = Uuid::from_u128(804);
        let test_result: Result<()> = async {
            let payload: Payload = serde_json::json!({
                "project_id": project_id.to_string(),
                "project_code": "stale-clear-project",
                "namespace_id": namespace_id.to_string(),
                "namespace_code": "default",
                "document_id": document_id.to_string(),
            })
            .try_into()?;
            let response = client
                .upsert_points(
                    UpsertPointsBuilder::new(
                        &collection,
                        [PointStruct::new(
                            point_id.to_string(),
                            vec![1.0, 0.0],
                            payload,
                        )],
                    )
                    .wait(false)
                    .ordering(insert_only_write_ordering())
                    .update_mode(UpdateMode::InsertOnly),
                )
                .await?;
            let status = response
                .result
                .as_ref()
                .map(|result| UpdateStatus::try_from(result.status))
                .transpose()
                .context("Qdrant stale-clear fixture returned an unknown update status")?
                .context("Qdrant stale-clear fixture omitted its update result")?;
            anyhow::ensure!(
                matches!(status, UpdateStatus::Acknowledged | UpdateStatus::Completed),
                "wait=false stale-clear fixture must be acknowledged or completed, got {}",
                status.as_str_name()
            );

            clear_document_points(
                &client,
                &collection,
                project_id,
                "stale-clear-project",
                namespace_id,
                "default",
                document_id,
            )
            .await?;

            let remaining = client
                .get_points(
                    GetPointsBuilder::new(
                        &collection,
                        [PointId::from(PointIdOptions::Uuid(point_id.to_string()))],
                    )
                    .with_payload(false)
                    .with_vectors(false),
                )
                .await?;
            anyhow::ensure!(
                remaining.result.is_empty(),
                "ordered stale-document cleanup must remove the earlier acknowledged insert"
            );
            Ok(())
        }
        .await;
        let cleanup = client.delete_collection(&collection).await;
        test_result?;
        cleanup?;
        Ok(())
    }

    #[test]
    fn qdrant_scroll_cursor_guard_requires_strict_progress() {
        let first = Uuid::from_u128(1);
        let second = Uuid::from_u128(2);

        assert!(ensure_qdrant_scroll_cursor_advances(None, Some(first)).is_ok());
        assert!(ensure_qdrant_scroll_cursor_advances(Some(first), Some(second)).is_ok());
        assert!(ensure_qdrant_scroll_cursor_advances(Some(second), None).is_ok());
        assert!(ensure_qdrant_scroll_cursor_advances(None, None).is_ok());

        for next in [first, Uuid::nil()] {
            let error = ensure_qdrant_scroll_cursor_advances(Some(second), Some(next))
                .expect_err("a repeated or regressing cursor must fail closed");
            assert!(error.to_string().contains("non-monotonic cursor"));
        }
    }

    #[test]
    fn qdrant_scroll_point_guard_rejects_below_offset_duplicates_and_regressions() {
        let first = Uuid::from_u128(1);
        let second = Uuid::from_u128(2);
        let third = Uuid::from_u128(3);

        assert!(ensure_qdrant_scroll_point_advances(Some(second), Some(first), second).is_ok());
        assert!(ensure_qdrant_scroll_point_advances(Some(second), Some(second), third).is_ok());

        assert!(ensure_qdrant_scroll_point_advances(Some(second), None, first).is_err());
        assert!(ensure_qdrant_scroll_point_advances(None, Some(second), second).is_err());
        assert!(ensure_qdrant_scroll_point_advances(None, Some(second), first).is_err());
    }

    #[test]
    fn qdrant_scroll_page_guard_requires_continuation_after_last_point() {
        let last = Uuid::from_u128(10);
        let next = Uuid::from_u128(11);

        assert!(
            ensure_qdrant_scroll_page_continues_after_last_point(Some(last), Some(next)).is_ok()
        );
        assert!(ensure_qdrant_scroll_page_continues_after_last_point(Some(last), None).is_ok());
        assert!(ensure_qdrant_scroll_page_continues_after_last_point(None, None).is_ok());
        assert!(ensure_qdrant_scroll_page_continues_after_last_point(None, Some(next)).is_err());
        assert!(
            ensure_qdrant_scroll_page_continues_after_last_point(Some(last), Some(last)).is_err()
        );
        assert!(
            ensure_qdrant_scroll_page_continues_after_last_point(Some(last), Some(Uuid::nil()))
                .is_err()
        );
    }

    #[allow(deprecated)]
    #[test]
    fn vector_point_from_retrieved_point_round_trips_dense_payload() {
        let mut payload = HashMap::<String, QdrantValue>::new();
        payload.insert(
            "document_id".to_string(),
            QdrantValue::from("00000000-0000-0000-0000-000000000000"),
        );
        let point = RetrievedPoint {
            id: Some(PointId {
                point_id_options: Some(PointIdOptions::Uuid(Uuid::nil().to_string())),
            }),
            payload,
            vectors: Some(VectorsOutput {
                vectors_options: Some(vectors_output::VectorsOptions::Vector(
                    qdrant_client::qdrant::VectorOutput {
                        data: Vec::new(),
                        indices: None,
                        vectors_count: None,
                        vector: Some(VectorOutputKind::Dense(DenseVector {
                            data: vec![1.0, 2.0, 3.0],
                        })),
                    },
                )),
            }),
            shard_key: None,
            order_value: None,
        };

        let restored = vector_point_from_retrieved_point(point).expect("restore vector point");
        assert_eq!(restored.point_id, Uuid::nil());
        assert_eq!(restored.vector, vec![1.0, 2.0, 3.0]);
        assert_eq!(
            restored.payload["document_id"].as_str(),
            Some("00000000-0000-0000-0000-000000000000")
        );
    }

    #[test]
    fn vector_point_from_retrieved_point_rejects_missing_vectors() {
        let point = RetrievedPoint {
            id: Some(PointId {
                point_id_options: Some(PointIdOptions::Uuid(Uuid::nil().to_string())),
            }),
            payload: HashMap::new(),
            vectors: None,
            shard_key: None,
            order_value: None,
        };

        let error = vector_point_from_retrieved_point(point).expect_err("must reject");
        assert!(format!("{error:#}").contains("missing vectors"));
    }

    #[allow(deprecated)]
    #[test]
    fn vector_point_from_retrieved_point_rejects_non_dense_vectors() {
        let point = RetrievedPoint {
            id: Some(PointId {
                point_id_options: Some(PointIdOptions::Uuid(Uuid::nil().to_string())),
            }),
            payload: HashMap::new(),
            vectors: Some(VectorsOutput {
                vectors_options: Some(vectors_output::VectorsOptions::Vector(
                    qdrant_client::qdrant::VectorOutput {
                        data: Vec::new(),
                        indices: None,
                        vectors_count: None,
                        vector: Some(VectorOutputKind::MultiDense(
                            qdrant_client::qdrant::MultiDenseVector {
                                vectors: vec![DenseVector {
                                    data: vec![1.0, 2.0],
                                }],
                            },
                        )),
                    },
                )),
            }),
            shard_key: None,
            order_value: None,
        };

        let error = vector_point_from_retrieved_point(point).expect_err("must reject");
        assert!(format!("{error:#}").contains("unsupported non-dense vectors"));
    }

    #[test]
    fn keyword_payload_index_detection_is_exact() {
        let mut payload_schema = HashMap::new();
        payload_schema.insert(
            "project_code".to_string(),
            PayloadSchemaInfo {
                data_type: PayloadSchemaType::Keyword as i32,
                params: None,
                points: Some(0),
            },
        );
        payload_schema.insert(
            "document_id".to_string(),
            PayloadSchemaInfo {
                data_type: PayloadSchemaType::Integer as i32,
                params: None,
                points: Some(0),
            },
        );

        assert!(
            payload_schema
                .get("project_code")
                .map(|schema| schema.data_type == PayloadSchemaType::Keyword as i32)
                .unwrap_or(false)
        );
        assert!(
            !payload_schema
                .get("document_id")
                .map(|schema| schema.data_type == PayloadSchemaType::Keyword as i32)
                .unwrap_or(false)
        );
        assert!(
            !payload_schema
                .get("missing")
                .map(|schema| schema.data_type == PayloadSchemaType::Keyword as i32)
                .unwrap_or(false)
        );
    }
}

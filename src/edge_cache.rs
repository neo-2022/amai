use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const DOCUMENT_SNIPPET_PREVIEW_MAX_CHARS: usize = 2_000;
const DOCUMENT_SNIPPET_SIDECAR_MAX_BYTES: u64 = 8 * 1024;

#[derive(Debug, Clone)]
pub struct CachedContextPackEntry {
    pub context_pack_id: String,
    pub payload_json: String,
    pub durably_persisted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedFastContextPackEntry {
    pub context_pack_id: String,
    pub payload_json: String,
    pub durably_persisted: bool,
    pub cached_at_epoch_ms: u128,
}

#[derive(Debug, Clone)]
pub struct ContextPackCacheRecord<'a> {
    pub cache_key: &'a str,
    pub scope_signature: &'a str,
    pub context_pack_id: &'a str,
    pub project_code: &'a str,
    pub namespace_code: &'a str,
    pub retrieval_mode: &'a str,
    pub payload_json: &'a str,
    pub durably_persisted: bool,
}

pub fn ensure(path: &Path) -> Result<PathBuf> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir_all(fast_context_pack_sidecar_dir(path))?;
    let conn = Connection::open(path)?;
    conn.execute_batch(
        r#"
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS cached_documents (
            doc_key TEXT PRIMARY KEY,
            project_code TEXT NOT NULL,
            namespace_code TEXT NOT NULL,
            relative_path TEXT NOT NULL,
            file_sha256 TEXT,
            snippet_preview TEXT,
            content TEXT NOT NULL,
            cached_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );

        CREATE VIRTUAL TABLE IF NOT EXISTS cached_documents_fts USING fts5(
            doc_key,
            project_code,
            namespace_code,
            relative_path,
            content
        );

        CREATE TABLE IF NOT EXISTS context_packs (
            context_pack_id TEXT PRIMARY KEY,
            project_code TEXT NOT NULL,
            retrieval_mode TEXT NOT NULL,
            payload_json TEXT NOT NULL,
            cached_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE IF NOT EXISTS context_pack_cache_entries (
            cache_key TEXT PRIMARY KEY,
            scope_signature TEXT NOT NULL,
            context_pack_id TEXT NOT NULL,
            project_code TEXT NOT NULL,
            namespace_code TEXT NOT NULL,
            retrieval_mode TEXT NOT NULL,
            payload_json TEXT NOT NULL,
            durably_persisted INTEGER NOT NULL DEFAULT 0,
            cached_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE IF NOT EXISTS fast_context_pack_cache_entries (
            fast_cache_key TEXT PRIMARY KEY,
            context_pack_id TEXT NOT NULL,
            payload_json TEXT NOT NULL,
            durably_persisted INTEGER NOT NULL DEFAULT 0,
            cached_at_epoch_ms TEXT NOT NULL
        );
        "#,
    )?;
    ensure_cached_documents_file_sha256_column(&conn)?;
    ensure_cached_documents_snippet_preview_column(&conn)?;
    ensure_cached_documents_revision_lookup_index(&conn)?;
    Ok(path.to_path_buf())
}

fn ensure_cached_documents_revision_lookup_index(conn: &Connection) -> Result<()> {
    // Revision checks are issued once per source path during incremental reconciliation.
    // Without this covering index, every lookup scans and sorts the entire cached_documents
    // table, multiplying work by the number of source files.
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_cached_documents_revision_lookup
         ON cached_documents(project_code, namespace_code, relative_path, cached_at DESC, file_sha256);",
    )?;
    Ok(())
}

fn ensure_cached_documents_file_sha256_column(conn: &Connection) -> Result<()> {
    let has_file_sha256 = {
        let mut stmt = conn.prepare("PRAGMA table_info(cached_documents)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        let mut found = false;
        for row in rows {
            if row? == "file_sha256" {
                found = true;
                break;
            }
        }
        found
    };
    if !has_file_sha256 {
        conn.execute(
            "ALTER TABLE cached_documents ADD COLUMN file_sha256 TEXT",
            [],
        )?;
    }
    Ok(())
}

fn ensure_cached_documents_snippet_preview_column(conn: &Connection) -> Result<()> {
    let has_snippet_preview = {
        let mut stmt = conn.prepare("PRAGMA table_info(cached_documents)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        let mut found = false;
        for row in rows {
            if row? == "snippet_preview" {
                found = true;
                break;
            }
        }
        found
    };
    if !has_snippet_preview {
        conn.execute(
            "ALTER TABLE cached_documents ADD COLUMN snippet_preview TEXT",
            [],
        )?;
        conn.execute(
            "UPDATE cached_documents SET snippet_preview = substr(content, 1, 2000) WHERE snippet_preview IS NULL",
            [],
        )?;
    }
    Ok(())
}

fn preview_text(content: &str, max_chars: usize) -> String {
    content.chars().take(max_chars).collect()
}

fn fast_context_pack_sidecar_dir(path: &Path) -> PathBuf {
    path.with_extension("").join("fast_context_pack_entries")
}

fn document_snippet_sidecar_dir(path: &Path) -> PathBuf {
    path.with_extension("").join("document_snippets")
}

fn document_snippet_sidecar_path(
    path: &Path,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
) -> PathBuf {
    let mut hasher = Sha256::new();
    hasher.update(project_code.as_bytes());
    hasher.update([0]);
    hasher.update(namespace_code.as_bytes());
    hasher.update([0]);
    hasher.update(relative_path.as_bytes());
    let key = format!("{:x}", hasher.finalize());
    document_snippet_sidecar_dir(path).join(format!("{key}.txt"))
}

fn write_document_snippet_sidecar(
    path: &Path,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
    snippet_preview: &str,
) -> Result<()> {
    let sidecar_path =
        document_snippet_sidecar_path(path, project_code, namespace_code, relative_path);
    let parent = sidecar_path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("document snippet sidecar path has no parent"))?;
    let file_name = sidecar_path
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("document snippet sidecar path has no file name"))?;
    let directory =
        crate::indexer::create_directory_path_no_follow(parent, 0o700).with_context(|| {
            format!(
                "failed to open snippet sidecar directory {}",
                parent.display()
            )
        })?;
    crate::indexer::atomic_write_regular_file_at(&directory, file_name, 0o600, |file| {
        file.write_all(snippet_preview.as_bytes())?;
        Ok(())
    })
    .with_context(|| format!("failed to atomically publish {}", sidecar_path.display()))
}

fn read_document_snippet_sidecar(
    path: &Path,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
) -> Result<Option<String>> {
    let sidecar_path =
        document_snippet_sidecar_path(path, project_code, namespace_code, relative_path);
    let parent = sidecar_path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("document snippet sidecar path has no parent"))?;
    let file_name = sidecar_path
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("document snippet sidecar path has no file name"))?;
    let directory = match crate::indexer::open_directory_path_no_follow(parent) {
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
                    "failed to open snippet sidecar directory {}",
                    parent.display()
                )
            });
        }
    };
    let Some(bytes) = crate::indexer::read_bounded_regular_file_at(
        &directory,
        file_name,
        &sidecar_path,
        DOCUMENT_SNIPPET_SIDECAR_MAX_BYTES,
    )?
    else {
        return Ok(None);
    };
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

fn fast_context_pack_sidecar_path(path: &Path, fast_cache_key: u128) -> PathBuf {
    fast_context_pack_sidecar_dir(path).join(format!("{fast_cache_key}.json"))
}

fn write_fast_context_pack_sidecar(
    path: &Path,
    fast_cache_key: u128,
    entry: &CachedFastContextPackEntry,
) -> Result<()> {
    let sidecar_path = fast_context_pack_sidecar_path(path, fast_cache_key);
    let parent = sidecar_path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("fast cache sidecar path has no parent"))?;
    fs::create_dir_all(parent).with_context(|| format!("failed to create {}", parent.display()))?;
    let temp_path = sidecar_path.with_extension("json.tmp");
    fs::write(&temp_path, serde_json::to_vec(entry)?)
        .with_context(|| format!("failed to write {}", temp_path.display()))?;
    fs::rename(&temp_path, &sidecar_path).with_context(|| {
        format!(
            "failed to rename {} to {}",
            temp_path.display(),
            sidecar_path.display()
        )
    })?;
    Ok(())
}

fn read_fast_context_pack_sidecar(
    path: &Path,
    fast_cache_key: u128,
) -> Result<Option<CachedFastContextPackEntry>> {
    let sidecar_path = fast_context_pack_sidecar_path(path, fast_cache_key);
    let bytes = match fs::read(&sidecar_path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("failed to read {}", sidecar_path.display()));
        }
    };
    let entry = serde_json::from_slice::<CachedFastContextPackEntry>(&bytes)
        .with_context(|| format!("failed to decode {}", sidecar_path.display()))?;
    Ok(Some(entry))
}

pub fn upsert_document(
    path: &Path,
    doc_key: &str,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
    file_sha256: &str,
    content: &str,
) -> Result<()> {
    let mut conn = Connection::open(path)?;
    let snippet_preview = preview_text(content, DOCUMENT_SNIPPET_PREVIEW_MAX_CHARS);
    let tx = conn.transaction()?;
    // The logical cache identity is the complete scope/path tuple. Remove
    // legacy rows that may have been stored under a different doc_key too.
    tx.execute(
        "DELETE FROM cached_documents_fts WHERE project_code = ?1 AND namespace_code = ?2 AND relative_path = ?3",
        params![project_code, namespace_code, relative_path],
    )?;
    tx.execute(
        "DELETE FROM cached_documents WHERE project_code = ?1 AND namespace_code = ?2 AND relative_path = ?3",
        params![project_code, namespace_code, relative_path],
    )?;
    tx.execute(
        "INSERT INTO cached_documents(doc_key, project_code, namespace_code, relative_path, file_sha256, snippet_preview, content) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![doc_key, project_code, namespace_code, relative_path, file_sha256, snippet_preview, content],
    )?;
    tx.execute(
        "INSERT INTO cached_documents_fts(doc_key, project_code, namespace_code, relative_path, content) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![doc_key, project_code, namespace_code, relative_path, content],
    )?;
    tx.commit()?;

    // SQLite rows are authoritative. The sidecar is only a rebuildable read optimization;
    // failure after the transaction must not make a committed cache update look unsuccessful.
    if let Err(error) = write_document_snippet_sidecar(
        path,
        project_code,
        namespace_code,
        relative_path,
        &snippet_preview,
    ) {
        tracing::warn!(
            project_code,
            namespace_code,
            relative_path,
            error = %format!("{error:#}"),
            "Edge Cache document snippet sidecar update failed; canonical SQLite preview remains available"
        );
    }
    Ok(())
}

pub fn document_revision_matches(
    path: &Path,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
    file_sha256: &str,
) -> Result<bool> {
    let conn = Connection::open(path)?;
    let stored_hash = conn
        .query_row(
            "SELECT file_sha256 FROM cached_documents WHERE project_code = ?1 AND namespace_code = ?2 AND relative_path = ?3 ORDER BY cached_at DESC, rowid DESC LIMIT 1",
            params![project_code, namespace_code, relative_path],
            |row| row.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten();
    Ok(stored_hash.as_deref() == Some(file_sha256))
}

/// Return source paths whose canonical Edge Cache revision is absent or differs.
/// Reuse one SQLite connection and prepared statement for a bounded inventory page.
pub fn document_revision_mismatches(
    path: &Path,
    project_code: &str,
    namespace_code: &str,
    source_revisions: &[(String, String)],
) -> Result<Vec<String>> {
    let conn = Connection::open(path)?;
    let mut stmt = conn.prepare(
        "SELECT file_sha256 FROM cached_documents WHERE project_code = ?1 AND namespace_code = ?2 AND relative_path = ?3 ORDER BY cached_at DESC, rowid DESC LIMIT 1",
    )?;
    let mut mismatches = Vec::new();
    for (relative_path, expected_hash) in source_revisions {
        let stored_hash = stmt
            .query_row(
                params![project_code, namespace_code, relative_path],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten();
        if stored_hash.as_deref() != Some(expected_hash.as_str()) {
            mismatches.push(relative_path.clone());
        }
    }
    Ok(mismatches)
}

pub fn delete_document(
    path: &Path,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
) -> Result<()> {
    let mut conn = Connection::open(path)?;
    let tx = conn.transaction()?;
    tx.execute(
        "DELETE FROM cached_documents_fts WHERE project_code = ?1 AND namespace_code = ?2 AND relative_path = ?3",
        params![project_code, namespace_code, relative_path],
    )?;
    tx.execute(
        "DELETE FROM cached_documents WHERE project_code = ?1 AND namespace_code = ?2 AND relative_path = ?3",
        params![project_code, namespace_code, relative_path],
    )?;
    tx.commit()?;

    // A stale sidecar cannot be returned without a matching SQLite row (see the read path below),
    // so cleanup is best-effort and cannot roll back or misreport the committed SQL deletion.
    let sidecar = document_snippet_sidecar_path(path, project_code, namespace_code, relative_path);
    if let Err(error) = crate::indexer::remove_regular_file_no_follow(&sidecar) {
        tracing::warn!(
            sidecar = %sidecar.display(),
            error = %error,
            "Edge Cache snippet sidecar cleanup failed; stale sidecars are ignored without a canonical SQLite row"
        );
    }
    Ok(())
}

pub fn get_cached_document_snippet_by_path(
    path: &Path,
    project_code: &str,
    namespace_code: &str,
    relative_path: &str,
    max_bytes: usize,
) -> Result<Option<String>> {
    let conn = Connection::open(path)?;
    let mut stmt = conn.prepare(
        r#"
        SELECT COALESCE(snippet_preview, substr(content, 1, ?4))
        FROM cached_documents
        WHERE project_code = ?1
          AND namespace_code = ?2
          AND relative_path = ?3
        ORDER BY cached_at DESC, rowid DESC
        LIMIT 1
        "#,
    )?;
    let mut rows = stmt.query(params![
        project_code,
        namespace_code,
        relative_path,
        max_bytes as i64
    ])?;
    let Some(row) = rows.next()? else {
        // A sidecar alone is never evidence that a document is still cached.
        return Ok(None);
    };
    let canonical_preview = row.get::<_, String>(0)?;

    // The sidecar is optional and may lag a committed SQLite update. Use it only if it exactly
    // matches the current canonical preview; otherwise fall back to the SQLite value.
    let preview =
        match read_document_snippet_sidecar(path, project_code, namespace_code, relative_path) {
            Ok(Some(sidecar)) if sidecar == canonical_preview => sidecar,
            _ => canonical_preview,
        };
    Ok(Some(preview.chars().take(max_bytes).collect()))
}

pub fn get_cached_document_snippet_by_project_path(
    path: &Path,
    project_code: &str,
    relative_path: &str,
    max_bytes: usize,
) -> Result<Option<String>> {
    let conn = Connection::open(path)?;
    let mut stmt = conn.prepare(
        r#"
        SELECT COALESCE(snippet_preview, substr(content, 1, ?3))
        FROM cached_documents
        WHERE project_code = ?1
          AND relative_path = ?2
        ORDER BY cached_at DESC, rowid DESC
        LIMIT 1
        "#,
    )?;
    let mut rows = stmt.query(params![project_code, relative_path, max_bytes as i64])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    Ok(Some(row.get(0)?))
}

pub fn cache_context_pack(
    path: &Path,
    context_pack_id: &str,
    project_code: &str,
    retrieval_mode: &str,
    payload_json: &str,
) -> Result<()> {
    let conn = Connection::open(path)?;
    conn.execute(
        "DELETE FROM context_packs WHERE context_pack_id = ?1",
        params![context_pack_id],
    )?;
    conn.execute(
        "INSERT INTO context_packs(context_pack_id, project_code, retrieval_mode, payload_json) VALUES (?1, ?2, ?3, ?4)",
        params![context_pack_id, project_code, retrieval_mode, payload_json],
    )?;
    Ok(())
}

pub fn upsert_context_pack_cache_entry(
    path: &Path,
    record: &ContextPackCacheRecord<'_>,
) -> Result<()> {
    let conn = Connection::open(path)?;
    conn.execute(
        r#"
        INSERT INTO context_pack_cache_entries(
            cache_key,
            scope_signature,
            context_pack_id,
            project_code,
            namespace_code,
            retrieval_mode,
            payload_json,
            durably_persisted
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        ON CONFLICT (cache_key) DO UPDATE SET
            scope_signature = excluded.scope_signature,
            context_pack_id = excluded.context_pack_id,
            project_code = excluded.project_code,
            namespace_code = excluded.namespace_code,
            retrieval_mode = excluded.retrieval_mode,
            payload_json = excluded.payload_json,
            durably_persisted = excluded.durably_persisted,
            cached_at = CURRENT_TIMESTAMP
        "#,
        params![
            record.cache_key,
            record.scope_signature,
            record.context_pack_id,
            record.project_code,
            record.namespace_code,
            record.retrieval_mode,
            record.payload_json,
            if record.durably_persisted { 1 } else { 0 }
        ],
    )?;
    Ok(())
}

pub fn get_context_pack_cache_entry(
    path: &Path,
    cache_key: &str,
    scope_signature: &str,
) -> Result<Option<CachedContextPackEntry>> {
    let conn = Connection::open(path)?;
    let mut stmt = conn.prepare(
        r#"
        SELECT context_pack_id, payload_json, durably_persisted
        FROM context_pack_cache_entries
        WHERE cache_key = ?1 AND scope_signature = ?2
        "#,
    )?;
    let mut rows = stmt.query(params![cache_key, scope_signature])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };

    Ok(Some(CachedContextPackEntry {
        context_pack_id: row.get(0)?,
        payload_json: row.get(1)?,
        durably_persisted: row.get::<_, i64>(2)? != 0,
    }))
}

pub fn upsert_fast_context_pack_cache_entry(
    path: &Path,
    fast_cache_key: u128,
    context_pack_id: &str,
    payload_json: &str,
    durably_persisted: bool,
    cached_at_epoch_ms: u128,
) -> Result<()> {
    let entry = CachedFastContextPackEntry {
        context_pack_id: context_pack_id.to_string(),
        payload_json: payload_json.to_string(),
        durably_persisted,
        cached_at_epoch_ms,
    };
    write_fast_context_pack_sidecar(path, fast_cache_key, &entry)?;
    let conn = Connection::open(path)?;
    conn.execute(
        r#"
        INSERT INTO fast_context_pack_cache_entries(
            fast_cache_key,
            context_pack_id,
            payload_json,
            durably_persisted,
            cached_at_epoch_ms
        )
        VALUES (?1, ?2, ?3, ?4, ?5)
        ON CONFLICT (fast_cache_key) DO UPDATE SET
            context_pack_id = excluded.context_pack_id,
            payload_json = excluded.payload_json,
            durably_persisted = excluded.durably_persisted,
            cached_at_epoch_ms = excluded.cached_at_epoch_ms
        "#,
        params![
            fast_cache_key.to_string(),
            context_pack_id,
            payload_json,
            if durably_persisted { 1 } else { 0 },
            cached_at_epoch_ms.to_string()
        ],
    )?;
    Ok(())
}

pub fn get_fast_context_pack_cache_entry(
    path: &Path,
    fast_cache_key: u128,
) -> Result<Option<CachedFastContextPackEntry>> {
    if let Some(entry) = read_fast_context_pack_sidecar(path, fast_cache_key)? {
        return Ok(Some(entry));
    }
    let conn = Connection::open(path)?;
    let mut stmt = conn.prepare(
        r#"
        SELECT context_pack_id, payload_json, durably_persisted, cached_at_epoch_ms
        FROM fast_context_pack_cache_entries
        WHERE fast_cache_key = ?1
        "#,
    )?;
    let mut rows = stmt.query(params![fast_cache_key.to_string()])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };

    let cached_at_epoch_ms = row.get::<_, String>(3)?.parse::<u128>()?;
    Ok(Some(CachedFastContextPackEntry {
        context_pack_id: row.get(0)?,
        payload_json: row.get(1)?,
        durably_persisted: row.get::<_, i64>(2)? != 0,
        cached_at_epoch_ms,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_cache() -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("amai-edge-cache-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create temporary Edge Cache directory");
        let path = root.join("edge-cache.sqlite");
        ensure(&path).expect("initialize temporary Edge Cache");
        (root, path)
    }

    fn document_key() -> &'static str {
        "project::namespace::src/lib.rs"
    }

    #[test]
    fn ensure_migrates_legacy_document_cache_schema_with_nullable_source_hash() {
        let root =
            std::env::temp_dir().join(format!("amai-edge-cache-migrate-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create temporary Edge Cache directory");
        let path = root.join("edge-cache.sqlite");
        let conn = Connection::open(&path).expect("open legacy cache");
        conn.execute_batch(
            "CREATE TABLE cached_documents (
                doc_key TEXT PRIMARY KEY,
                project_code TEXT NOT NULL,
                namespace_code TEXT NOT NULL,
                relative_path TEXT NOT NULL,
                content TEXT NOT NULL,
                cached_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            INSERT INTO cached_documents(doc_key, project_code, namespace_code, relative_path, content)
            VALUES ('legacy-key', 'project', 'namespace', 'src/legacy.rs', 'legacy content');",
        )
        .expect("create legacy cache schema");
        drop(conn);

        ensure(&path).expect("migrate legacy Edge Cache schema");
        let conn = Connection::open(&path).expect("reopen migrated cache");
        let mut stmt = conn
            .prepare("PRAGMA table_info(cached_documents)")
            .expect("prepare migrated column inspection");
        let columns = stmt
            .query_map([], |row| row.get::<_, String>(1))
            .expect("read migrated columns")
            .collect::<rusqlite::Result<Vec<_>>>()
            .expect("collect migrated columns");
        drop(stmt);
        assert!(columns.iter().any(|column| column == "file_sha256"));
        assert!(columns.iter().any(|column| column == "snippet_preview"));
        let mut indexes = conn
            .prepare("PRAGMA index_list(cached_documents)")
            .expect("prepare migrated index inspection");
        let index_names = indexes
            .query_map([], |row| row.get::<_, String>(1))
            .expect("read migrated indexes")
            .collect::<rusqlite::Result<Vec<_>>>()
            .expect("collect migrated indexes");
        assert!(
            index_names
                .iter()
                .any(|name| { name == "idx_cached_documents_revision_lookup" })
        );
        drop(indexes);
        drop(conn);

        assert!(
            !document_revision_matches(
                &path,
                "project",
                "namespace",
                "src/legacy.rs",
                "unknown-source-hash",
            )
            .expect("legacy row has no trusted source hash")
        );
        assert_eq!(
            get_cached_document_snippet_by_path(
                &path,
                "project",
                "namespace",
                "src/legacy.rs",
                2000,
            )
            .expect("read migrated legacy snippet")
            .as_deref(),
            Some("legacy content")
        );
        fs::remove_dir_all(root).expect("remove temporary Edge Cache directory");
    }

    #[test]
    fn document_revision_matches_detects_missing_stale_and_current_cache_rows() {
        let (root, path) = temporary_cache();
        assert!(
            !document_revision_matches(&path, "project", "namespace", "src/lib.rs", "sha-a")
                .expect("check missing cache revision")
        );

        upsert_document(
            &path,
            document_key(),
            "project",
            "namespace",
            "src/lib.rs",
            "sha-a",
            "canonical content",
        )
        .expect("insert cache row with source revision");
        assert!(
            document_revision_matches(&path, "project", "namespace", "src/lib.rs", "sha-a")
                .expect("check current cache revision")
        );
        assert!(
            !document_revision_matches(&path, "project", "namespace", "src/lib.rs", "sha-b")
                .expect("check stale cache revision")
        );

        delete_document(&path, "project", "namespace", "src/lib.rs").expect("delete cache row");
        assert!(
            !document_revision_matches(&path, "project", "namespace", "src/lib.rs", "sha-a")
                .expect("check deleted cache revision")
        );
        fs::remove_dir_all(root).expect("remove temporary Edge Cache directory");
    }

    #[test]
    fn document_upsert_collapses_legacy_rows_for_the_same_logical_path() {
        let (root, path) = temporary_cache();
        upsert_document(
            &path,
            "legacy-doc-key",
            "project",
            "namespace",
            "src/lib.rs",
            "sha-old",
            "old legacy content",
        )
        .expect("insert first legacy cache row");

        let conn = Connection::open(&path).expect("open cache for legacy duplicate fixture");
        conn.execute(
            "UPDATE cached_documents SET cached_at = ?1 WHERE doc_key = ?2",
            params!["2099-01-01 00:00:00", "legacy-doc-key"],
        )
        .expect("align legacy duplicate timestamps to exercise rowid tie-break");
        conn.execute(
            "INSERT INTO cached_documents(doc_key, project_code, namespace_code, relative_path, file_sha256, snippet_preview, content, cached_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                "second-legacy-doc-key",
                "project",
                "namespace",
                "src/lib.rs",
                "sha-later",
                "later legacy content",
                "later legacy content",
                "2099-01-01 00:00:00"
            ],
        )
        .expect("insert second legacy cache row");
        conn.execute(
            "INSERT INTO cached_documents_fts(doc_key, project_code, namespace_code, relative_path, content) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                "second-legacy-doc-key",
                "project",
                "namespace",
                "src/lib.rs",
                "later legacy content"
            ],
        )
        .expect("insert second legacy FTS row");
        drop(conn);

        assert_eq!(
            get_cached_document_snippet_by_path(&path, "project", "namespace", "src/lib.rs", 2000)
                .expect("read newest legacy path revision"),
            Some("later legacy content".to_string())
        );
        assert!(
            document_revision_matches(&path, "project", "namespace", "src/lib.rs", "sha-later")
                .expect("read newest legacy path hash")
        );
        assert!(
            document_revision_mismatches(
                &path,
                "project",
                "namespace",
                &[("src/lib.rs".to_string(), "sha-later".to_string())]
            )
            .expect("batch-check newest legacy path hash")
            .is_empty(),
            "batch revision lookup must use the same deterministic latest-row rule"
        );
        assert_eq!(
            document_revision_mismatches(
                &path,
                "project",
                "namespace",
                &[("src/lib.rs".to_string(), "sha-old".to_string())]
            )
            .expect("batch-check superseded legacy path hash"),
            vec!["src/lib.rs".to_string()]
        );

        upsert_document(
            &path,
            document_key(),
            "project",
            "namespace",
            "src/lib.rs",
            "sha-current",
            "new canonical content",
        )
        .expect("replace all legacy rows with one canonical path row");

        let conn = Connection::open(&path).expect("open cache to verify path uniqueness");
        let cached_rows: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM cached_documents WHERE project_code = ?1 AND namespace_code = ?2 AND relative_path = ?3",
                params!["project", "namespace", "src/lib.rs"],
                |row| row.get(0),
            )
            .expect("count canonical cache rows");
        let fts_rows: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM cached_documents_fts WHERE project_code = ?1 AND namespace_code = ?2 AND relative_path = ?3",
                params!["project", "namespace", "src/lib.rs"],
                |row| row.get(0),
            )
            .expect("count canonical FTS rows");
        assert_eq!(
            cached_rows, 1,
            "upsert must collapse legacy path duplicates"
        );
        assert_eq!(
            fts_rows, 1,
            "FTS must contain one row per logical cache path"
        );
        drop(conn);

        assert_eq!(
            get_cached_document_snippet_by_path(&path, "project", "namespace", "src/lib.rs", 2000)
                .expect("read canonical path revision"),
            Some("new canonical content".to_string())
        );
        assert!(
            document_revision_matches(&path, "project", "namespace", "src/lib.rs", "sha-current")
                .expect("read canonical path hash")
        );
        assert!(
            !document_revision_matches(&path, "project", "namespace", "src/lib.rs", "sha-later")
                .expect("reject superseded legacy path hash")
        );
        fs::remove_dir_all(root).expect("remove temporary Edge Cache directory");
    }

    #[test]
    fn batched_document_revision_check_finds_missing_and_stale_rows() {
        let (root, path) = temporary_cache();
        upsert_document(
            &path,
            document_key(),
            "project",
            "namespace",
            "src/lib.rs",
            "sha-current",
            "canonical content",
        )
        .expect("insert current cache revision");
        upsert_document(
            &path,
            "legacy-document-key",
            "project",
            "namespace",
            "src/legacy.rs",
            "sha-legacy",
            "legacy content",
        )
        .expect("insert legacy cache row");
        let conn = Connection::open(&path).expect("open cache for legacy-row migration");
        conn.execute(
            "UPDATE cached_documents SET file_sha256 = NULL WHERE project_code = ?1 AND namespace_code = ?2 AND relative_path = ?3",
            params!["project", "namespace", "src/legacy.rs"],
        )
        .expect("mark legacy cache row without trusted hash");
        drop(conn);
        let revisions = vec![
            ("src/lib.rs".to_string(), "sha-current".to_string()),
            ("src/stale.rs".to_string(), "sha-stale".to_string()),
            ("src/legacy.rs".to_string(), "sha-legacy".to_string()),
        ];
        assert_eq!(
            document_revision_mismatches(&path, "project", "namespace", &revisions)
                .expect("inspect batch revisions"),
            vec!["src/stale.rs".to_string(), "src/legacy.rs".to_string()]
        );
        let conn = Connection::open(&path).expect("open cache to inspect revision query plan");
        let mut plan = conn
            .prepare(
                "EXPLAIN QUERY PLAN SELECT file_sha256 FROM cached_documents \
                 WHERE project_code = 'project' AND namespace_code = 'namespace' \
                 AND relative_path = 'src/lib.rs' ORDER BY cached_at DESC, rowid DESC LIMIT 1",
            )
            .expect("prepare indexed revision query plan");
        let details = plan
            .query_map([], |row| row.get::<_, String>(3))
            .expect("read revision query plan")
            .collect::<rusqlite::Result<Vec<_>>>()
            .expect("collect revision query plan");
        assert!(
            details.iter().any(|detail| detail
                .contains("USING COVERING INDEX idx_cached_documents_revision_lookup")),
            "revision lookup must use the composite covering index, got: {details:?}"
        );
        drop(plan);
        drop(conn);
        fs::remove_dir_all(root).expect("remove temporary Edge Cache directory");
    }

    #[test]
    fn document_upsert_rolls_back_sql_and_fts_together_on_failure() {
        let (root, path) = temporary_cache();
        upsert_document(
            &path,
            document_key(),
            "project",
            "namespace",
            "src/lib.rs",
            "old-sha",
            "old canonical content",
        )
        .expect("insert initial cache row");

        let conn = Connection::open(&path).expect("open test cache");
        conn.execute_batch(
            "CREATE TRIGGER fail_cached_document_insert
             BEFORE INSERT ON cached_documents
             BEGIN SELECT RAISE(ABORT, 'injected cached document insert failure'); END;",
        )
        .expect("install failure trigger");
        drop(conn);

        assert!(
            upsert_document(
                &path,
                document_key(),
                "project",
                "namespace",
                "src/lib.rs",
                "new-sha",
                "new replacement content",
            )
            .is_err(),
            "injected SQL failure must fail the cache update"
        );

        let conn = Connection::open(&path).expect("reopen test cache");
        let cached_content: String = conn
            .query_row(
                "SELECT content FROM cached_documents WHERE doc_key = ?1",
                params![document_key()],
                |row| row.get(0),
            )
            .expect("read canonical cached document");
        let fts_content: String = conn
            .query_row(
                "SELECT content FROM cached_documents_fts WHERE doc_key = ?1",
                params![document_key()],
                |row| row.get(0),
            )
            .expect("read FTS cached document");
        assert_eq!(cached_content, "old canonical content");
        assert_eq!(fts_content, "old canonical content");
        drop(conn);

        assert_eq!(
            get_cached_document_snippet_by_path(&path, "project", "namespace", "src/lib.rs", 2000,)
                .expect("read canonical snippet")
                .as_deref(),
            Some("old canonical content")
        );
        fs::remove_dir_all(root).expect("remove temporary Edge Cache directory");
    }

    #[test]
    fn document_delete_rolls_back_both_tables_and_stale_sidecars_are_never_authoritative() {
        let (root, path) = temporary_cache();
        upsert_document(
            &path,
            document_key(),
            "project",
            "namespace",
            "src/lib.rs",
            "canonical-sha",
            "canonical content",
        )
        .expect("insert initial cache row");

        let sidecar = document_snippet_sidecar_path(&path, "project", "namespace", "src/lib.rs");
        fs::write(&sidecar, "stale sidecar content").expect("write stale sidecar");

        assert_eq!(
            get_cached_document_snippet_by_path(&path, "project", "namespace", "src/lib.rs", 2000,)
                .expect("read snippet")
                .as_deref(),
            Some("canonical content"),
            "a stale sidecar must not override the SQLite row"
        );

        let conn = Connection::open(&path).expect("open test cache");
        conn.execute_batch(
            "CREATE TRIGGER fail_cached_document_delete
             BEFORE DELETE ON cached_documents
             BEGIN SELECT RAISE(ABORT, 'injected cached document delete failure'); END;",
        )
        .expect("install failure trigger");
        drop(conn);

        assert!(
            delete_document(&path, "project", "namespace", "src/lib.rs").is_err(),
            "injected SQL failure must abort deletion"
        );
        let conn = Connection::open(&path).expect("reopen test cache");
        let cached_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM cached_documents WHERE doc_key = ?1",
                params![document_key()],
                |row| row.get(0),
            )
            .expect("count canonical rows");
        let fts_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM cached_documents_fts WHERE doc_key = ?1",
                params![document_key()],
                |row| row.get(0),
            )
            .expect("count FTS rows");
        assert_eq!(cached_count, 1);
        assert_eq!(fts_count, 1);
        conn.execute_batch("DROP TRIGGER fail_cached_document_delete")
            .expect("remove failure trigger");
        drop(conn);

        delete_document(&path, "project", "namespace", "src/lib.rs")
            .expect("delete cache document");
        fs::write(&sidecar, "orphaned sidecar content").expect("restore stale sidecar");
        assert_eq!(
            get_cached_document_snippet_by_path(&path, "project", "namespace", "src/lib.rs", 2000,)
                .expect("read deleted document snippet"),
            None,
            "a sidecar without a canonical SQLite row must never resurrect a deleted document"
        );
        fs::remove_dir_all(root).expect("remove temporary Edge Cache directory");
    }

    #[test]
    fn document_sidecar_failure_does_not_fail_committed_sql_cache_update() {
        let (root, path) = temporary_cache();
        let sidecar = document_snippet_sidecar_path(&path, "project", "namespace", "src/lib.rs");
        fs::create_dir_all(&sidecar).expect("create conflicting sidecar directory");

        upsert_document(
            &path,
            document_key(),
            "project",
            "namespace",
            "src/lib.rs",
            "cache-sha",
            "sqlite remains authoritative",
        )
        .expect("sidecar failure must not fail committed SQLite update");

        assert_eq!(
            get_cached_document_snippet_by_path(&path, "project", "namespace", "src/lib.rs", 2000,)
                .expect("read SQLite fallback")
                .as_deref(),
            Some("sqlite remains authoritative")
        );
        fs::remove_dir_all(root).expect("remove temporary Edge Cache directory");
    }
}

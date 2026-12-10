# Stage 2 pre-implementation audit: document snippet sidecar filesystem safety

Дата: 2026-11-09 20:34 MSK  
Активная задача: `IDX-S2-01`; bounded slice `IDX-S2-DOCUMENT-SIDECAR-SAFETY-01`.  
Статус: PRE-IMPLEMENTATION REVIEW.

## Finding

The document snippet sidecar is a rebuildable optimization; SQLite `cached_documents.snippet_preview` is canonical. However:
- `write_document_snippet_sidecar()` uses path-based `fs::create_dir_all` + `fs::write`, which follows a pre-existing symlink at the sidecar directory or target path and is not atomic.
- `read_document_snippet_sidecar()` uses unbounded `fs::read`, follows symlinks, and can allocate the entire file even though a valid preview is at most 2,000 Unicode characters (at most 8,000 UTF-8 bytes).
- `delete_document()` uses path-based `fs::remove_file`, which follows a symlinked parent directory.
- The read path compares sidecar bytes with the canonical SQLite preview and falls back to SQLite on mismatch/error, which limits content-authority risk but does not prevent unbounded allocation or unsafe filesystem access.

The indexer already exposes descriptor-relative primitives in `src/indexer.rs`: `create_directory_path_no_follow`, `open_directory_path_no_follow`, `atomic_write_regular_file_at`, `read_bounded_regular_file_at`, and `remove_regular_file_no_follow`. Reuse them instead of adding another filesystem implementation.

## Pre-implementation role audit

| Perspective | Assessment | Required control |
|---|---|---|
| System architecture | PASS for proposed direction | Sidecar remains an optional projection; SQLite preview remains authoritative. |
| Data correctness | REVIEW | Sidecar write failure must remain best-effort after SQLite commit; sidecar mismatch must always fall back to SQLite. |
| Security / isolation | REVIEW | Pin the sidecar directory without symlinks; descriptor-relative atomic write; bounded no-follow read; no-follow deletion. |
| Adversarial QA | REVIEW | Test symlinked directory, symlinked target file, oversized sidecar, failed sidecar write, canonical SQLite fallback, and external target preservation. |
| SRE / recovery | REVIEW | Sidecar failure must not make a committed SQLite upsert/delete appear failed; rebuild is safe. |
| Performance / resources | REVIEW | Cap sidecar read at 8 KiB (2,000 Unicode characters × max 4 UTF-8 bytes); avoid unbounded allocation. |
| Maintainability | PASS for proposed shape | Reuse the existing descriptor-relative helpers; no duplicate openat/rename implementation. |
| Independent acceptance | BLOCKED | Governor heavy admission is closed; pure Edge Cache tests cannot run yet. |

## Proposed bounded implementation

1. Write: create/open the snippet sidecar directory with `create_directory_path_no_follow(..., 0o700)`; publish via `atomic_write_regular_file_at(..., 0o600, ...)`.
2. Read: open the parent directory with `open_directory_path_no_follow`; read only a regular file through `read_bounded_regular_file_at` with an 8 KiB cap. Missing, symlinked, non-regular or oversized sidecars are treated as absent and SQLite preview remains the fallback.
3. Delete: use `remove_regular_file_no_follow`; symlinked/unavailable sidecar cleanup is warning-only after the canonical SQLite transaction.
4. Add temporary-filesystem tests for symlinked parent/target, oversized file, and best-effort SQLite fallback.

## Boundaries

No live Edge Cache database inspection/mutation, PostgreSQL/Qdrant mutation, schema migration, service restart, release, or test bypass. Tests must use temporary directories/SQLite fixtures and remain in the existing `edge_cache::tests` allowlist.

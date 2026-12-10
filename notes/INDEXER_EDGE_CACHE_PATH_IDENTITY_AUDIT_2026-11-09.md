# Stage 2 pre-implementation audit: Edge Cache path identity and duplicate rows

Дата: 2026-11-09 20:29 MSK  
Активная задача: `IDX-S2-01`; bounded slice `IDX-S2-EDGE-PATH-IDENTITY-01`.  
Статус: PRE-IMPLEMENTATION REVIEW.

## Finding

The canonical logical identity of an Edge Cache document is the tuple `(project_code, namespace_code, relative_path)`, but the SQLite table's primary key is `doc_key` only. The schema has a non-unique revision lookup index on the logical path, not a unique path constraint.

Current source behavior:
- `upsert_document()` deletes rows/FTS entries only by the supplied `doc_key`, then inserts the new row. A legacy or alternate `doc_key` for the same project/namespace/path can survive as a duplicate.
- `document_revision_matches()` and `document_revision_mismatches()` choose the newest row by `cached_at DESC`.
- `get_cached_document_snippet_by_project_path()` also orders by `cached_at DESC`.
- Namespace-specific `get_cached_document_snippet_by_path()` uses `LIMIT 1` without `ORDER BY`, so duplicate logical paths can produce an unspecified canonical row and a stale snippet.
- `delete_document()` already deletes by project/namespace/path, so upsert and delete currently use different identity semantics.

The API itself permits arbitrary `doc_key` values, and existing tests include a legacy-key row. Therefore path-level duplicates are representable even though normal current callers use a deterministic key.

## Pre-implementation role audit

| Perspective | Assessment | Required control |
|---|---|---|
| Architecture | REVIEW | Treat project + namespace + relative path as the canonical cache identity; keep doc_key as an internal storage key. |
| Data correctness | REVIEW | Upsert must collapse every legacy row for the logical path; path reads and revision checks must select one deterministic newest row. |
| Adversarial QA | REVIEW | Fixture with two different doc_keys for one logical path, different timestamps/content, and stale sidecar; verify read selects newest and upsert leaves exactly one canonical row + one FTS row. |
| Security / isolation | PASS for proposed scope | All cleanup predicates must include all three identity fields; no broad project/namespace deletion and no filesystem/path traversal. |
| SRE / recovery | REVIEW | Keep cached_documents + FTS deletion/insertion in one SQLite transaction; preserve rollback tests and sidecar-best-effort semantics. |
| Performance | REVIEW | Reuse the existing composite path index; no full-table scan or schema rebuild. Measure only if query plan regresses. |
| Maintainability | PASS for proposed shape | One canonical path predicate shared by upsert/read/delete; no new configuration or schema migration. |
| Independent acceptance | BLOCKED | Governor admission is closed; tests cannot run yet. |

## Proposed bounded fix

1. Change `upsert_document()` to delete existing `cached_documents_fts` and `cached_documents` rows by the complete logical path tuple inside its existing SQLite transaction, then insert exactly one row using the supplied canonical key.
2. Add deterministic `ORDER BY cached_at DESC, rowid DESC` to namespace-specific path reads and revision lookups (and align project-path reads) so legacy duplicates resolve consistently until they are collapsed.
3. Add a pure SQLite regression that creates legacy duplicate keys for the same path, verifies the newest row is returned, then upserts a new revision and asserts one cached row and one FTS row remain.
4. Preserve the sidecar contract: sidecar remains best-effort, never authoritative, and must not override a canonical SQLite row.

## Boundaries

No live Edge Cache database inspection/mutation, PostgreSQL/Qdrant mutation, schema migration, service restart, release, or test bypass. Use only temporary SQLite fixtures. Keep Stage 2 PARTIAL until the test suite and authorized lifecycle proof run.

# Stage 2 post-implementation audit: Edge Cache logical path identity

Дата: 2026-11-09 20:32 MSK  
Связанный pre-audit: `notes/INDEXER_EDGE_CACHE_PATH_IDENTITY_AUDIT_2026-11-09.md`.  
Активная задача: `IDX-S2-01`; bounded slice `IDX-S2-EDGE-PATH-IDENTITY-01`.  
Итог: source implementation complete; test acceptance BLOCKED by Resource Governor.

## Implemented

- `upsert_document()` now treats `(project_code, namespace_code, relative_path)` as the logical identity. Inside the existing SQLite transaction it removes every cached_documents and FTS row for that exact tuple, regardless of legacy/alternate `doc_key`, then inserts the one supplied canonical key/revision.
- Namespace-specific `get_cached_document_snippet_by_path()`, project-path reads, `document_revision_matches()`, and `document_revision_mismatches()` now use deterministic `ORDER BY cached_at DESC, rowid DESC` when resolving legacy duplicate rows.
- No schema migration, unique-index creation, live cache inspection/mutation, PostgreSQL/Qdrant change, or service operation.
- Existing SQLite transaction boundary is preserved: cached_documents and FTS are updated atomically; snippet sidecar remains post-commit best-effort and cannot override a canonical SQLite preview.

## Regression coverage added

New pure temporary-SQLite test: `document_upsert_collapses_legacy_rows_for_the_same_logical_path`.
- Inserts two different legacy doc_keys for the same scope/path with different revisions.
- Verifies namespace-specific path read and revision check choose the newest row.
- Upserts the canonical doc_key and verifies exactly one cached_documents row and one FTS row remain for the tuple.
- Verifies canonical snippet/hash are returned and superseded hash no longer matches.

The fixed local allowlist already selects all `edge_cache::tests`; no allowlist broadening was needed. The test has not run because heavy admission is closed.

## Post-implementation role audit

| Review perspective | Result | Evidence / remaining gap |
|---|---|---|
| System architecture | PASS at source level | Logical identity is explicit and consistent with delete_document; doc_key remains storage key only. |
| Data / correctness | PASS at source level | Upsert collapses legacy duplicates in one transaction; path/revision reads deterministically select latest row; FTS is cleaned by the same tuple. |
| Security / isolation | PASS at source level | Deletes are constrained by project + namespace + relative path; no broad deletes, live DB access or schema migration. |
| Adversarial QA | REVIEW | Regression covers two legacy keys, stale hash, path read, FTS count and canonical replacement; must execute when Governor opens. |
| SRE / recovery | PASS for transaction design; REVIEW for execution | Existing transaction rollback/failure-injection tests remain; new duplicate-path fixture not executed. |
| Performance / resources | REVIEW | Existing composite lookup index is reused; rowid tie-breaker may require sorting among duplicates. The EXPLAIN assertion was updated to the new ordering but not executed. |
| Maintainability | PASS at source level | One path tuple used by upsert/delete/read; no migration/config knob. |
| Independent acceptance | BLOCKED | Cargo test/build and service-backed proof remain disallowed by current Governor/proof policy. |

## Checks actually run

- `rustfmt --edition 2024 --check src/edge_cache.rs src/indexer.rs src/postgres/postgres_index_maintenance.rs src/maintenance.rs` — PASS.
- `bash -n scripts/test_local_indexer_unit.sh` — PASS.
- `git diff --check` — PASS.
- Not run: Cargo tests, cargo check/build, local allowlist, live Edge Cache query, PG/Qdrant proof, release or service restart.

## Next

- Add this slice to the current implementation-status checkpoint after the active `docs/IMPLEMENTATION_STATUS.md` indexing pass finishes; refresh `maintainability_gate.sh --json` then `implementation_status_sync_guard.sh --json`.
- Keep Stage 2 PARTIAL. Execute `edge_cache::tests` through the existing fixed allowlist only after heavy admission opens; do not run ad hoc SQLite tests outside the authorized suite.

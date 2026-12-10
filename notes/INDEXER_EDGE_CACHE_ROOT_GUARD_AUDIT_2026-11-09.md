# IDX-S2 — pre-implementation audit: registered-root guard for Edge Cache repair

Дата: 2026-11-09 20:15 MSK  
Активная задача: `IDX-S2-01` — полнота и корректность filesystem → PostgreSQL/Qdrant.  
Bounded slice: `IDX-S2-CACHE-ROOT-GUARD-01`.  
Статус: PRE-IMPLEMENTATION REVIEW; implementation not yet changed.

## Scope and observed evidence

Проверены:
- `src/indexer.rs`: incremental selection in `index_project_with_batch_limit` (cache-repair branch around lines 2630–2700);
- `repair_edge_cache_document_if_revision_mismatch` (around line 5154);
- `lock_project_repo_root_for_index_mutation` in `src/postgres/postgres_index_maintenance.rs`;
- Edge Cache retrieval consumers in `src/retrieval/retrieval_context_pack_prepare_scope.inc`;
- existing root-relocation lifecycle test in `src/indexer.rs`.

Observed control flow:
1. When PostgreSQL document SHA/root/absolute path already match the current source, the incremental selector puts the file into `cache_repair_files`.
2. Production then calls `repair_edge_cache_document_if_revision_mismatch` directly.
3. That helper reads and hashes the source, checks Edge Cache revision, and may write SQLite Edge Cache. It does not check the currently registered PostgreSQL project root and does not revalidate the current path-policy digest/selection before the cache write.
4. Existing root-row guard covers canonical document publication and stale PostgreSQL deletion, but not this cache-repair write.
5. Edge Cache document snippets are consumed by retrieval/context-pack preparation; therefore this is a user-visible projection, even though PostgreSQL remains canonical.

Risk:
- A root relocation can commit after the pass selected an old root but before the old-root cache-repair write. The old-root pass can then repopulate Edge Cache after the project registration has moved.
- A path-policy change after selection can similarly leave a cache-repair write for a path that is no longer eligible.
- This does not by itself overwrite PostgreSQL or Qdrant canonical records; the immediate risk is stale projection content until the next successful reconciliation.

## Pre-implementation role audit

| Review perspective | Finding | Status |
|---|---|---|
| System architecture | Cache repair is part of index lifecycle and must obey the same registered-root and path-selection contract as publication. A narrow guard can preserve PostgreSQL as source of truth without changing Qdrant or schema. | PASS for proposed direction |
| Data / storage | Edge Cache is derived, but its snippets are consumed by retrieval. It must not be repopulated from a root/policy revision that is no longer current. | REVIEW until guard is implemented and tested |
| Adversarial QA | Required negative cases: root changes after cache-repair selection; policy excludes the path after selection; source disappears/changes before write; cache already matches (must avoid needless lock/write); lock timeout/error must leave cache unchanged. | REVIEW |
| Security / isolation | Reuse the existing root-confined source reader and path-policy predicate. No new DB grants, schema, secrets, or filesystem permissions are needed. | PASS at design level |
| SRE / recovery | Root/policy drift must be classified as recoverable source-generation drift and requeued, not counted as an infrastructure failure. Transaction must always commit/rollback and release the row lock. | REVIEW |
| Performance / resources | A per-document row lock around only the cache-repair operation adds a DB round trip and may hold a project-row lock during bounded source read/hash and SQLite write. Measure after admission opens; do not hold one lock across the entire batch. | REVIEW |
| Maintainability | Prefer one guarded wrapper around the existing helper; retain the pure helper for isolated unit tests. Avoid duplicating identity/policy checks across callers. | PASS for proposed shape |
| Independent acceptance | No implementation proof yet. The isolated PostgreSQL/Qdrant test and local allowlisted tests remain gated. | BLOCKED |

## External evidence

The deployed PostgreSQL major version is the project-pinned PostgreSQL 16 line (verify exact live server version before any release claim). PostgreSQL 16 official documentation, section 13.3.2, states that row-level locks are held until transaction end and that `FOR SHARE` blocks concurrent `UPDATE` and `DELETE` on the same row. This supports using the existing `lock_project_repo_root_for_index_mutation` helper to serialize a cache repair against `ami.projects.repo_root` updates:
- https://www.postgresql.org/docs/16/explicit-locking.html (accessed 2026-11-09; lines 94–123, especially 108–110).

## Proposed bounded implementation

- Add a production-only wrapper for Edge Cache repair that first avoids work when the cache revision already matches.
- For an actual repair, open a PostgreSQL transaction and call the existing `lock_project_repo_root_for_index_mutation` with the expected canonical root.
- Revalidate the current path-policy digest and that the source remains indexable under the same policy before writing the cache entry.
- Keep the row lock only for this one document repair; never hold it across a whole root/batch.
- Preserve the existing low-level helper for pure temporary-filesystem unit tests.
- Treat `RegisteredProjectRootChanged`, `SourcePathPolicyChanged`, and `SourceInventoryChanged` as recoverable generation drift; preserve existing canonical PG/Qdrant state and fast-retry behavior.
- Add a regression to the existing isolated PG/Qdrant lifecycle test: old-root cache repair after relocation must fail closed and preserve the new-root cache revision; add policy-change negative coverage if the fixture can prove it without introducing a new test backend.

## Explicit boundaries

No PostgreSQL/Qdrant production mutation, service restart, release, schema/grant change, credential change, cleanup, or proof-manifest change is authorized by this slice. The Resource Governor currently denies heavy and infrastructure admission; do not run Cargo build/tests or service-backed proofs until the relevant gate opens. Stage 2 remains PARTIAL.

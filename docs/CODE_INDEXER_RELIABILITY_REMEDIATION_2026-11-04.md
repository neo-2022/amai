# Code indexer reliability remediation — 2026-11-04

## Purpose and operational boundary

This document is the durable handoff for the ongoing indexer reliability work. The goal is to make automatic code indexing finish large repositories predictably, avoid maintenance-loop starvation and excessive memory growth, preserve every intended source (especially `Bug-Bounty/evidence/**`), and ensure semantic retrieval returns only the exact current PostgreSQL-backed document generation.

Worktree: `/home/art/agent-memory-index` on `artPC`.
Workbench: `/home/art/amai-workbench`.
Primary task: `AMAI-20261023-ea659cd5` (measure catch-up throughput and reduce long-batch CPU/RSS risk).
Project workspace ID used in this session: `ws_5a4f4980e2`.
Workbench workspace ID: `ws_a68fc01051`.
Latest TaskCtl executor session seen: `5ce17d4a-9671-4a01-8564-d4df08fd03fa`.

**Do not claim production completion.** No production PostgreSQL/Qdrant writes, service restart, or deployment were performed as part of this remediation. The repository worktree contains a very large number of unrelated modified and untracked files. Do not build/deploy from this dirty tree as if it were a clean isolated patch; do not reset, clean, stash, overwrite, or commit unrelated work.

## Changes made in source (not yet runtime-validated)

### Indexer ingestion and bounded work

In `src/indexer.rs` and supporting code:

- Large files are isolated into a separate pass, including ordinary incremental batches, instead of monopolizing a normal multi-file batch.
- Source file reads and SHA-256 hashing are asynchronous and stream in 64 KiB buffers, yielding between reads. File ingestion now fails closed if the source exceeds the signed 32-bit byte-offset range supported by the current PostgreSQL chunk/symbol schema; the read loop checks growth as well as the initial file metadata, preventing offset wraparound.
- Fallback chunking is byte-bounded (64 KiB), UTF-8-boundary-safe, and cooperatively yields while scanning/building chunks.
- Embedding input batches are now bounded to at most 4 chunks / 16 KiB text per batch (reduced from the earlier 64-chunk / 64-KiB ceiling); progress and elapsed time are logged.
- ONNX/fastembed model initialization and inference both run in `spawn_blocking`. Their worker JoinHandles are retained in the long-lived embedder slot so a maintenance future timeout does not trigger a duplicate model load or concurrent native inference. On the next pass, the outstanding worker is joined; completed-but-interrupted vectors are discarded and the file is re-analysed/re-embedded.
- Source chunking has a hard byte limit even when parser/Tree-sitter chunks would otherwise exceed the fallback limit; tokenizer-aware splitting is bounded to 480 tokens with 32-token overlap while preserving source whitespace, UTF-8 boundaries, byte spans and line positions. Line-number reconstruction now uses one ordered scan over source bytes after final chunk ordering; it does not allocate a usize entry for every newline (which could otherwise consume gigabytes on newline-dense large files).
- Immutable code-index snapshot manifests retain per-relative-path byte size and SHA-256. Analysis validates that the file revision still matches; stale manifests are invalidated/rebuilt.
- Memory copies were reduced by moving vectors into Qdrant requests, moving chunk text into records, and moving source content into document records.
- A regression fixture explicitly includes `Bug-Bounty/evidence/avito-web/probe.json`; evidence must remain indexable. Do not add blanket evidence exclusions.

### Publication consistency and cleanup

- New Qdrant point IDs are staged first. PostgreSQL then atomically switches the current chunk rows to the new IDs. Only after the DB commit are old/orphan Qdrant IDs pruned in bounded batches.
- If PostgreSQL publication fails, the prior committed point IDs remain authoritative; staged points are pruned when possible. If PostgreSQL cannot be queried or Qdrant cleanup fails, the current production path logs the cleanup failure and leaves points in place; exact PostgreSQL hydration prevents unreferenced points from being returned.
- Production publication no longer snapshots every old Qdrant vector into memory.
- Stale document cleanup no longer snapshots old vectors. PostgreSQL deletion happens before best-effort Qdrant cleanup; any leftover Qdrant vectors are unhydratable because semantic retrieval requires a current PostgreSQL pointer.
- **Important correction from source audit (2026-11-04):** the structured failure-verdict types, JSON remediation-bundle writer, and related emitter still have `#[cfg(test)]`; they are test-only and are not a production durable-recovery mechanism. This gap is now being addressed by a separate production cleanup-intent queue: a marker is atomically written and fsynced before each Qdrant generation mutation and before stale-document PostgreSQL deletion. The marker records exact project/namespace/document/collection/path identity. The queue directory is restricted to mode 0700 and marker files to 0600; replay reads at most 16 markers per pass, bounds marker payloads to 64 KiB, and does not materialize the full directory listing. A dedicated asynchronous maintenance worker replays markers independently of code-index refresh and dirty-root selection, takes the same document advisory lock as indexing, reads authoritative live PostgreSQL point IDs in exact scope, and prunes unreferenced Qdrant points. A marker is removed only after successful cleanup; read/lock/Qdrant/delete failures leave it for a later pass. This implementation has passed compile-check but has not yet been executed in an isolated DB/Qdrant fault-injection test.
- Qdrant document deletion, snapshot, and orphan-pruning filters now require project UUID + project code + namespace UUID + namespace code + document UUID, preventing same document UUID or reused human-readable codes in another scope from being affected. The collection bootstrap now also creates keyword payload indexes for `project_id` and `namespace_id` so the stricter search/cleanup filters do not fall back to unindexed payload scans.

### Semantic retrieval scope integrity (latest work)

- Qdrant payload for new code points now includes `file_sha256`.
- Added `ScopedQdrantPointCandidate` in `src/postgres/postgres_search_runtime.rs`, carrying point UUID, project UUID, namespace UUID, document UUID, collection alias, and optional source SHA-256.
- Semantic retrieval filters Qdrant search by both project/namespace UUIDs and their codes, then validates payload project/namespace UUIDs and codes against the visible scope before hydration. This prevents cross-scope points from consuming the top-K result budget. Malformed or out-of-scope candidates are rejected and counted.
- PostgreSQL hydration now joins on exact point ID, project, namespace, document, collection alias, and current document generation SHA-256 when available. Legacy points without a hash remain accepted only when their point ID is still the exact current PostgreSQL pointer in the exact scope.
- Added an idempotent partial composite index `idx_ami_chunks_qdrant_hydration_scope` on `(qdrant_point_id, project_id, namespace_id, document_id, qdrant_collection_alias)` for non-null point IDs, matching the exact hydration predicate. SQL was edited only; the live database was not migrated and the index has not been measured with EXPLAIN yet.
- Ambiguous multiple matches are an error; no last-write-wins HashMap overwrite.
- Regression tests were added for wrong project, wrong namespace, invalid hash, legacy points and duplicate point UUIDs across different scopes.
- Qdrant orphan pruning was changed to page and delete incrementally rather than retaining all stale IDs. The scroll cursor is deliberately deferred from deletion until the next page has been fetched, to avoid deleting the pagination cursor before using it. The new durable marker queue replays the same exact-scope prune from the beginning after a failure; pruning is idempotent because PostgreSQL current point IDs are re-read under the document advisory lock each time.

## Validation achieved

Latest completed command on 2026-11-04:

```bash
~/.cargo/bin/rustfmt --edition 2024 \
  src/indexer.rs src/qdrant.rs src/postgres/postgres_index_maintenance.rs \
  src/postgres/postgres_search_runtime.rs src/retrieval/retrieval_runtime_core.rs \
  src/retrieval/retrieval_router_semantic.inc src/retrieval/retrieval_tests_router.inc \
  src/maintenance.rs src/syntax.rs
~/.cargo/bin/cargo check --locked --tests --bin amai
git diff --check -- <same scoped files>
```

Result: **cargo check passed**, rustfmt passed, diff check passed. Four warnings remain (unused import and three dead-code warnings); they are not compile failures.

**Tests have not yet been executed.** The canonical proof runner configuration was inspected and has zero enabled entrypoints; `/etc/amai/proof-runner/trusted-keys` is absent and no private runner profile was found. Do not bypass signature/trust controls. Find the approved setup/authorization path, or use an explicitly permitted isolated local unit-test route that cannot touch production services or credentials.

## Live production observation — 2026-11-04 23:30 MSK (read-only)

- `amai-maintenance.service` is active; PID 9153, executable resolves to `/home/art/.local/share/amai/releases/20261024-020905-140d5721c19f/amai` (built 2026-10-24), not the current source edits.
- Process RSS was 14,915,892 KiB; PSS 14,896,692 KiB; private dirty/anonymous memory about 14,871,328 KiB; swap 0.
- Service cgroup: `memory.current=16,696,520,704`, `memory.peak=19,360,354,304`, `MemoryHigh=18,432 MiB`, `MemoryMax=22,528 MiB`; `memory.events` showed `high=26`, `max=0`, `oom=0`, `oom_kill=0`.
- CPU quota is 300%; sampled process CPU was 176%. `/proc/9153/task` showed two runnable threads named `amai-code-index` (TIDs 808684 and 9362) with substantial accumulated CPU counters while the job state remained `running`. Over a 10-second sample, their user CPU counters increased by 683 and 998 clock ticks respectively; one later slept while the other remained runnable. This confirms active CPU work on both threads during the sample, consistent with overlapping native indexing work after timeouts, but thread names/counters alone do not prove the exact call stack or root cause.
- `state/maintenance/jobs/automatic_code_index_refresh.json` reported `status=running`, `last_started_epoch_ms=1793820023286` (2026-11-04 22:20:23 MSK), `last_success_epoch_ms=1793388925989` (2026-10-30), `consecutive_failures=59`, and last error `exceeded maximum runtime of 1800 seconds`. It was still marked running at observation time.
- `state/maintenance/code-index-inventory.json` was last modified 2026-10-30 22:35:25 and had `last_full_reconciliation_epoch_ms=null`; last processed project was `hermes-agent`.
- Journal showed a code-index timeout at 22:19:23 and other maintenance jobs continuing. No newer code-index success was seen in the inspected 2-hour window.
- No service/config/DB changes were made during this observation. This is direct evidence the deployed binary has not yet received the source remediation and automatic indexing is not currently healthy.

## Outstanding correctness / performance work

1. Inspect and validate all current diffs carefully; the tree is broadly dirty and includes concurrent changes. Do not assume all hunks in touched files belong to this task.
2. Validate the new durable production cleanup retry/replay queue for Qdrant orphans. Source now writes atomic/fsynced intent markers before Qdrant generation mutation and stale-document deletion, and replays up to 16 markers per maintenance pass under the same document advisory lock. Run fault-injection coverage for stage-upsert failure, DB outage/unknown commit, Qdrant delete failure, process interruption, deleted documents, malformed markers and concurrent indexing. Review Qdrant paginated deletion logic under page boundaries, retries, empty pages and server offset types.
3. Review PostgreSQL candidate hydration SQL against actual schema/indexes and query plans. Verify `qdrant_collection_alias` exists and the join is correct for all current schema versions. Ensure duplicate detection is correct if a duplicate candidate occurs more than once.
4. Check whether the SQL array `UNNEST` form is supported by the deployed PostgreSQL version and query parameter types; run only against an isolated test DB.
5. Review source manifest invalidation/resume behavior on rename, delete, permission errors, partial reads, and content changing during analysis.
6. Audit fallback chunk offsets for empty files, CRLF, long Unicode lines, line splits, >2 GiB offsets (DB fields are signed 32-bit in the current model), overlap and chunk numbering. Verify parser and fallback chunks obey the same byte/token caps.
7. Inspect the memory envelope: chunk blueprints, source buffers, embeddings, Qdrant request serialization, and concurrent projects. Confirm whether all chunks/vectors for one file still coexist in memory and whether safe streaming publication is possible without breaking atomic DB/Qdrant generation semantics. Specifically retain regression coverage for newline-dense files: line-number calculation must remain O(source bytes) with bounded auxiliary memory, not O(number of newline positions) memory.
8. Confirm worker cancellation, panic, join failure, and maintenance shutdown behavior. A native ONNX call cannot be preempted mid-inference; do not spawn another call on the same embedder while one is outstanding.
9. Verify that the large-file isolation and batch/time/byte budgets make progress without starving small files or other projects. Measure real per-file parsing, embedding and publication time/RSS on an isolated fixture; do not use production benchmark writes.
10. Add explicit tests for Bug-Bounty/evidence discovery and ingestion, not merely path filtering.
11. Establish a clean, minimal, approved build/test/release worktree or patch extraction after reconciling concurrent edits. Only then consider deployment. Require explicit user approval before production DB mutations, service restart, or release.

12. Add and run isolated fault-injection tests for the durable Qdrant cleanup marker lifecycle: marker written before stage-upsert, marker survives process interruption/DB outage/Qdrant failure, replay serializes with concurrent indexing via the document advisory lock, current PostgreSQL IDs are preserved, deleted documents prune all scoped points, malformed markers fail closed, and marker deletion happens only after successful cleanup.

## Resume instructions for a new chat

1. Read this file first.
2. Read `/home/art/agent-memory-index/AGENTS.md`, `.amai/onboarding/project-chat-startup-contract.json`, `/home/art/amai-workbench/COORDINATION.md`, `notes/BOARD.md`, and `notes/ARCHITECT_INBOX.md`.
3. In workbench, inspect TaskCtl state for `AMAI-20261023-ea659cd5`; use a new valid session, never reuse a closed session ID.
4. Reuse the project/workbench workspaces if still available; otherwise open the same project directories through DevSpace and read the onboarding instructions before editing.
5. Start with current `git status --short`, scoped diffs, then run rustfmt + `cargo check --locked --tests --bin amai`.
6. Continue outstanding correctness and test work above. Preserve evidence files and avoid any production side effects until test/release gates are genuinely satisfied.

## User instruction

The user explicitly requested that work continue to completion and that every important milestone be saved in project documentation so a new chat can recover the exact state. Keep this document current at each significant milestone and also update the workbench board/task heartbeat with concise checkpoints.


## Architect source-only re-review — scoped Qdrant hydration (2026-11-04 23:42 MSK)

This addendum records a fresh read-only pass over the current dirty checkout after the earlier hydration-scope gap note. The current working tree already contains a substantial uncommitted implementation of scoped candidate hydration and a PostgreSQL lookup index. Its author/origin is UNKNOWN; these hunks are not attributed to this architect or accepted as a release-ready patch. No source or SQL was changed in this review.

### Current source identity (worktree bytes at review time)

| File | Lines / bytes | SHA-256 | Git status |
|---|---:|---|---|
| `src/indexer.rs` | 4,796 / 182,523 | `dad35f03ccff53736e6d8c4909283aa67b2e6c6bed7f63f19af879da1c57d927` | ` M` |
| `src/qdrant.rs` | 790 / 26,818 | `08f1b103a42ef7ad76c3e4709a71ec4220d276b698b0b3b35819ba2ef83dd02c` | ` M` |
| `src/postgres/postgres_index_maintenance.rs` | 645 / 20,872 | `3047dbe0231d446f939d23bdfad2531e3ca3183f3a7f8f549909b62d4dac68ae` | ` M` |
| `src/postgres/postgres_search_runtime.rs` | 1,966 / 74,104 | `758e510b918185149aad06a22b7768fe8d49e6557c081043083704f81383957c` | `MM` |
| `src/retrieval/retrieval_router_semantic.inc` | 666 / 21,552 | `8007ef4fbf7ca0cea0d940b85df8476ec56b940cef5a48acb929c16416e96de0` | ` M` |
| `src/retrieval/retrieval_tests_router.inc` | 747 / 26,400 | `47dd3bb5743be19ac3fa85f23c7e8dd77ca5fe93a09372d80c28140334db2951` | ` M` |
| `sql/000_bootstrap.sql` | 6,925 / 277,104 | `f3c281032041c692ae2f7caa75abb2dcd42b3507425ddd4c075dba698822e433` | `MM` |

### FACT — current checkout behavior observed statically

1. `ScopedQdrantPointCandidate` now carries point UUID, project UUID, namespace UUID, document UUID, collection alias, and optional `file_sha256`. The semantic router searches Qdrant with project ID/code and namespace ID/code filters; it validates the returned payload's matching project/namespace IDs and codes before admitting a candidate. It parses `document_id`, validates a present SHA-256 as 64 hexadecimal characters, and deliberately accepts a missing/null hash as `None` for legacy points.
2. The semantic caller preserves this full candidate envelope through hydration. It builds a `HashMap` keyed by the full candidate struct, rather than by point UUID alone. Distinct candidate tuples with the same point UUID remain distinct keys.
3. `list_chunks_by_scoped_qdrant_candidates` deduplicates exact candidate tuples with a `HashSet`, binds aligned arrays through `UNNEST`, and joins `ami.code_chunks` on point ID + project + namespace + document + collection alias. It joins `ami.code_documents` on document/project/namespace and adds `d.file_sha256 = candidate.file_sha256` when the candidate carries a non-empty hash. `COUNT(*) OVER` counts rows for the full candidate tuple; a count other than one returns an error.
4. The current SQL condition is `(candidate.file_sha256 = '' OR d.file_sha256 = candidate.file_sha256)`. Thus a legacy candidate with no hash is admitted by exact current PostgreSQL point-pointer/scope/document/collection binding but does not receive an independent Qdrant-payload-to-document SHA equality check. A present hash is compared to the current `code_documents.file_sha256`. The existing unit fixture explicitly expects a hashless legacy payload to remain “DB-pointer scoped”.
5. A non-unique partial B-tree index now appears in the dirty `sql/000_bootstrap.sql`: `idx_ami_chunks_qdrant_hydration_scope` on `(qdrant_point_id, project_id, namespace_id, document_id, qdrant_collection_alias) WHERE qdrant_point_id IS NOT NULL`. Its columns match the equality predicates in the scoped hydration join. It is not a uniqueness constraint. Qdrant bootstrap also now ensures keyword payload indexes for `project_id`, `project_code`, `namespace_id`, `namespace_code`, and `document_id`; namespace search uses the corresponding four scope filters.
6. If the SQL inner joins find no current PostgreSQL row for a candidate, the helper returns no row for that candidate. The semantic caller then skips it when lookup in `hydrated_by_candidate` misses. This is fail-closed for content disclosure, but the missing hydration candidate is not added to `rejected_scope_candidates`; the current rejection count describes malformed/out-of-scope Qdrant payloads, not missing current PostgreSQL pointers. If other candidates hydrate successfully, this missing candidate is silently omitted from the returned semantic hits.
7. The visible new unit tests cover valid payload conversion, wrong project ID, wrong namespace code, invalid hash, intentional hashless legacy payload acceptance, and equality/hash identity retaining duplicate point UUIDs across distinct candidate scopes. They do not exercise the PostgreSQL hydration query, its `matching_rows != 1` error, missing-pointer behavior, SQL hash mismatch, cross-scope negative DB rows, or the new index. No test was run in this review.

### DERIVED — bounded architecture assessment

- The previous design defect “flatten to point UUID and hydrate by UUID only” is materially addressed in the current working-tree code: the admitted scope/document/collection envelope is preserved and rebound in SQL. Cross-scope candidate map collisions are no longer keyed only by UUID. This is a static source assessment of dirty bytes, not proof that the deployed binary or database uses them.
- Multiple SQL rows matching the same complete candidate tuple cause an explicit error; no last-write-wins overwrite occurs for that exact tuple. This does not establish a database-wide unique point-ID invariant. The added index is non-unique; whether point IDs must be unique per Qdrant collection alias, and whether a constraint should enforce that after duplicate-data preflight, remains an explicit data-model decision.
- The hashless legacy branch is weaker than a strict “payload source revision equals current document revision” check. Its safety argument depends on the PostgreSQL chunk row being the authoritative current pointer and on the cross-store publisher maintaining that pointer atomically with the current document generation. The branch is not independent revision evidence and should remain explicitly labelled legacy/DB-pointer-only until an owner decides whether to retain or retire it.
- A candidate with no current PostgreSQL pointer is omitted without a rejection reason. This protects against stale-Qdrant content being surfaced, but it obscures stale/orphan counts and can hide partial semantic-result loss when other candidates succeed. Add a scope-safe diagnostic/reason counter after owner review; do not expose cross-scope existence or counts.
- The pure candidate tests do not prove the SQL predicate, row cardinality guard, or runtime behavior. The bootstrap index is only a source declaration; no deployed migration, index existence, `EXPLAIN`, or query-performance result is established.

### Remaining review/acceptance items (design only; no implementation authorization)

1. Obtain a security/data-model decision on the legacy hashless compatibility rule: either retain DB-pointer-only admission as an explicit compatibility contract with observability and retirement criteria, or require a source hash for every admitted point and reject hashless payloads. Do not silently describe the current optional-hash path as strict source-revision validation.
2. Add isolated SQL-backed cases for exact project/namespace/document/collection binding, current hash equality, stale hash rejection, absent current pointer, duplicate rows for the same full candidate, and duplicate point UUIDs in distinct scopes. The existing HashSet unit test is not a substitute for query-level cases. These remain NOT RUN / NOT AUTHORIZED.
3. Decide whether uniqueness is required on `(qdrant_collection_alias, qdrant_point_id)` or another canonical identity. Before any unique index, require a separately authorized read-only duplicate preflight on a disposable/approved target; the current non-unique lookup index does not enforce that invariant. No DB query was run.
4. Establish the authoritative migration path for the new bootstrap index on existing installations, then verify the deployed index and query plan only in an authorized isolated DB. No migration/EXPLAIN/DB action was performed.
5. Make missing hydration counts/reasons visible in a safe, scope-preserving guard summary, with explicit tests that a missing PG pointer never returns the Qdrant payload as a fallback. No code change was made.

**Boundary:** source-only/static review; dirty file origin UNKNOWN; deployed source/schema/Qdrant payload coverage UNKNOWN; no SQL/DB/EXPLAIN, tests/build/proof/benchmark, runtime, service, network, migration, deployment or product edit performed. No stage or gate is passed by this addendum.

## Architect source-only follow-up — indexer memory envelope and bootstrap-index upgrade path (2026-11-04 23:46 MSK)

This follow-up corrects two details from the earlier source review and records the remaining per-document memory bound. It is read-only; no source, SQL or configuration bytes were changed.

### Corrections to the Qdrant publication review

1. The canonical ami.code_chunks.qdrant_collection_alias column is already present in the checked-in HEAD definition of sql/000_bootstrap.sql (the code_chunks table around :1493). It is not a missing column and no new column migration is identified by this review. The new dirty-worktree DDL change is the partial lookup index idx_ami_chunks_qdrant_hydration_scope.
2. upsert_document_points_staged consumes the supplied Vec<VectorPoint> by move and collects one full Vec<PointStruct>; the earlier statement that it clones every staged vector point was inaccurate. It still builds a whole-document Qdrant request and therefore does not provide a fixed per-document byte budget.
3. prune_document_points_to_ids scrolls at 256 points per page, keeps a page-local stale-ID vector, and defers a stale page-cursor point until the next page has been fetched. It does not accumulate every stale point ID for the whole document in one vector. The live-ID set remains proportional to current document point count. Cursor/retry behavior is only source-reviewed; no paging or fault-injection test was run.

### FACT — remaining per-document memory envelope

- Source ingestion reads asynchronously through a 64-KiB buffer and yields between reads, but read_source_file appends every byte to one Vec<u8>. The signed-32-bit source-offset guard rejects files above i32::MAX; it is not a practical small-file memory cap.
- The analysis path retains the full source string and all chunk_blueprints for the current document. The Tree-sitter eligibility threshold is 512 KiB and large-file batching isolates files at the 512-KiB threshold; neither bounds the size of an isolated document.
- Embedding input is bounded to at most 64 chunks and 64 KiB of text per inference batch (plus the 480-token chunk limit and 32-token overlap). However, embed_chunk_vectors appends all returned vectors to a document-sized Vec<Vec<f32>> and retains them through publication.
- vector_points_from_embeddings materializes all VectorPoint values for the document; upsert_document_points_staged then materializes the whole Vec<PointStruct> request. PostgreSQL publication separately holds all ChunkRecord entries for the document while the source string and embeddings are still live through the call path.
- Therefore bounded read buffer and inference batches improve responsiveness and transient batch size, but the overall document working set still grows with source bytes, chunk count, vector dimension and Qdrant request serialization. There is no hard per-document byte/RSS ceiling in the inspected path. This is source-derived, not a measured heap/RSS result.

### FACT / DERIVED — bootstrap index installation boundary

- The dirty checked-in sql/000_bootstrap.sql adds idx_ami_chunks_qdrant_hydration_scope as a non-unique partial composite index matching the new scoped hydration equality predicates.
- src/postgres/postgres_bootstrap_runtime.rs::bootstrap_schema_is_current has no visible predicate for this index (nor a new predicate for the already-existing collection-alias column). bootstrap_schema only executes 000_bootstrap.sql when the broader currentness predicate reports the schema is not current.
- DERIVED: an installation whose other bootstrap-currentness checks already pass may skip the script and therefore not acquire this newly added index through this bootstrap path. This is a conditional upgrade-path risk, not proof of the deployed database state. No catalog query, migration, or EXPLAIN was run.

### Remaining work and evidence boundary

- Preserve the scoped candidate envelope and current-hash check; get an explicit policy decision on hashless legacy candidates.
- Add isolated SQL-backed tests for correct scope/hash, stale hash, missing PostgreSQL pointer, duplicate rows for the complete candidate tuple, and ambiguity/error handling. Add Qdrant paging boundary, empty-page, cursor and retry tests.
- Decide whether the lookup index migration needs a dedicated versioned currentness/migration hook for already-current installations, then verify only in an authorized isolated database.
- Design a true streaming/budgeted document publication path without breaking the PostgreSQL-authoritative generation switch; separately measure cold/warm indexing and peak working-set under isolated fixtures.

**Boundary:** this remains source-only/static review. Patch origin and deployed source/schema/index state are UNKNOWN. No source/SQL edits, database/catalog/EXPLAIN, tests, build, proof, benchmark, runtime, service, network, migration or release occurred. No stage or gate is passed by this addendum.



## Architect source-only follow-up — Qdrant orphan-prune pagination and failure boundaries (2026-11-04 23:48 MSK)

This is a bounded read-only review of `src/qdrant.rs::prune_document_points_to_ids` (:237–:345) and repository-wide callsite/test search. It follows the earlier memory-envelope addendum. The Qdrant source remained 790 lines / 26,818 bytes / SHA-256 `08f1b103a42ef7ad76c3e4709a71ec4220d276b698b0b3b35819ba2ef83dd02c`, Git ` M`. No source edits or runtime/database requests were made.

### FACT — source behavior

1. The function builds a `HashSet<Uuid>` from PostgreSQL-committed `live_point_ids`, then scrolls only the exact project ID+code, namespace ID+code, and document ID tuple. Each request sets `limit(256)`, `with_payload(false)`, and `with_vectors(false)`. The only document-wide retained set is the live ID set supplied by the caller; stale IDs are kept in a page-local vector with capacity 257.
2. Point IDs and `next_page_offset` are required to be UUIDs. Numeric point IDs/offsets and missing IDs return errors. The code parses the returned `next_page_offset` and defers deletion of a stale point only when its UUID equals that page's `next_page_offset_uuid`.
3. At most one stale cursor point is carried in `deferred_stale_offset`. At the next iteration, the function first fetches the next scroll page; only after that successful fetch does it append the previous deferred point to the current page's stale list and issue deletions. This preserves a stale cursor until the subsequent page request has been made.
4. Stale IDs are deleted in slices of at most 256 with `wait(true)` and the configured strong write ordering. The returned `removed` count increments only after a delete request succeeds. A scroll or delete error propagates immediately with context; the function contains no local retry loop or durable cursor/checkpoint.
5. On the final page (`next_page_offset == None`), the function breaks after processing that page's stale IDs; there is no remaining cursor to preserve. It returns the count of successfully deleted IDs.
6. A repository-wide search found no dedicated tests or test callsites for `prune_document_points_to_ids`, cursor deferral, page boundaries, empty pages, repeated offsets, mid-page delete failures or replay. This is a source-search result only; no tests were executed.

### DERIVED — failure/cursor assessment

- The algorithm avoids accumulating the full stale-ID set for a document: stale deletion working state is page-sized (up to the API page result plus one previously deferred cursor), while the live membership `HashSet` scales with the number of currently committed document point IDs. It therefore bounds orphan-list accumulation by page, not total stale history.
- Deferring a stale point that is exactly equal to the server-returned page cursor is a deliberate and reasonable guard against deleting the cursor before the next scroll request. However, this source review does not establish the pinned Qdrant server/SDK's precise inclusive/exclusive `next_page_offset` contract; correctness at the page boundary must be demonstrated against the version actually deployed or a deterministic Qdrant fixture.
- The loop has no explicit progress guard for a non-advancing/repeated `next_page_offset`, repeated page IDs, or an empty page that still returns a non-null offset. A malformed or unexpectedly non-advancing cursor could therefore repeat indefinitely. The code relies on the Qdrant scroll contract to advance; this is not a demonstrated production failure. Add a repeated-cursor/no-progress fail-closed check and tests only after review/authorization.
- If a delete call fails after a page has been fetched, the function returns before advancing the in-memory offset; the current page and previous deferred cursor are not persisted. The caller may log a cleanup failure, but the function itself has no replay token or durable outbox. A later full re-index may clean leftovers, but no guaranteed automatic retry is established by this helper.
- Because `live_point_ids` comes from committed PostgreSQL rows, correctness also depends on the caller supplying the complete committed set for this exact document and scope. This helper does not independently verify completeness or generation identity.

### Required future isolated evidence — NOT RUN / NOT AUTHORIZED

1. Deterministic two-page test where the last item on page one is stale and is also the returned cursor; assert it is not deleted until page two has been fetched.
2. Page where cursor is live, page where cursor is stale, first/final page, exactly 256 and >256 stale points, empty page/no cursor, and empty/non-empty page with repeated cursor.
3. Reject numeric/missing point IDs and numeric/missing offsets; verify UUID parsing failure is propagated.
4. Simulate scroll failure before the next page and delete failure after a page fetch; assert the function returns an error and no false success count. Verify the caller has a durable or explicitly bounded replay path before describing cleanup as self-healing.
5. Verify the actual Qdrant server/SDK offset contract for the pinned deployment version and confirm that deleting a stale cursor only after a later page fetch cannot skip or repeat records.

**Boundary:** source-only review and repository text search. No Qdrant call, database access, test/build/proof/benchmark/runtime, service/network, migration, release or source edit occurred. Findings are not a test pass, deployment proof, G1 pass or TaskCtl closure.


## Architect source-only correction — durable Qdrant cleanup marker/replay exists; queue fairness remains open (2026-11-04 23:50 MSK)

This addendum corrects any broad reading of the preceding prune-helper section as saying that the *pipeline* has no durable retry. A read of the current dirty `src/indexer.rs` and `src/maintenance.rs` establishes a marker/replay mechanism around `prune_document_points_to_ids`. The prune helper itself still has no durable cursor/checkpoint; the caller-level pipeline does have a per-document durable marker and replay from the start. These source changes are dirty and their author/deployment provenance is UNKNOWN.

### Source identity at this review

- `src/qdrant.rs`: 790 lines / 26,818 bytes / SHA-256 `08f1b103a42ef7ad76c3e4709a71ec4220d276b698b0b3b35819ba2ef83dd02c`, Git ` M`.
- `src/indexer.rs`: 5,220 lines / 199,215 bytes / SHA-256 `3ef97e235942e4d5cca7fc3ea867c27b2c249da3c33b5ac874deace71cc77a58`, Git ` M`.
- `src/maintenance.rs`: 1,900 lines / 76,192 bytes / SHA-256 `f11b79fd46bb50f56e2f279010b5244222458c15bd7c63f444a5b867c034612f`, Git `??` (untracked).

### FACT — durable marker and replay observed statically

1. `indexer.rs` declares marker version `qdrant_orphan_cleanup_marker_v1` and `QDRANT_ORPHAN_CLEANUP_BATCH_LIMIT = 16`. A marker records project/namespace/document IDs and codes, collection alias, relative path and creation timestamp. Its filename is keyed by project ID, namespace ID, document ID and a truncated SHA-256 of collection alias.
2. `persist_qdrant_orphan_cleanup_marker` writes a unique temporary file, serializes the marker, `write_all` + `sync_all`, atomically renames to the final `.json` path, then `sync_all`s the containing directory. Marker removal also syncs the directory. This provides a durable local queue entry when the filesystem honors those operations.
3. The marker is persisted before Qdrant staging in the document publication path, and before PostgreSQL deletion / Qdrant clear in the stale-document removal path. It is removed only after successful immediate cleanup/reconciliation. If Qdrant staging, PostgreSQL publication/reconciliation, Qdrant prune, or stale-document Qdrant cleanup fails in the covered branches, the marker can remain for later replay.
4. `replay_pending_qdrant_orphan_cleanup` returns immediately when `max_markers == 0` or when the queue directory does not exist. At the original audit checkpoint it enumerated the pinned queue directory and retained at most `min(max_markers, 16)` `.json` names, stopping once that batch was full; it did not sort the entire directory. Each selected marker is opened relative to the pinned directory descriptor, bounded to 64 KiB, decoded and validated; malformed/unsupported markers are skipped while retained. The follow-up implementation below adds durable cyclic selection; its tests remain pending.
5. For each valid marker it obtains the same document advisory-lock key from namespace ID + relative path, fetches the current committed PostgreSQL Qdrant point IDs for the marker's project/namespace/document/collection, calls `prune_document_points_to_ids` against that current live set and exact project/namespace/document Qdrant filter, then removes the marker. A failed marker is logged and retained; processing continues to later markers in the selected batch. Replaying from the beginning is idempotent because live IDs are re-read from PostgreSQL and each prune recomputes the current Qdrant pages.
6. At the earlier source-audit checkpoint, `maintenance.rs::refresh_registered_code_indexes` invoked replay at the start of each code-index pass, coupling retry cadence to indexing. The 2026-11-08 follow-up now moves replay to a dedicated asynchronous maintenance worker with a supervisor that restarts it after an unexpected return/panic, independent of the code-index pass. Source retry cadence is `max(1 second, previous directory-scan duration)` after progress, 30 seconds after a no-progress marker batch, 5 seconds on queue-lock contention, 60 seconds while idle, and exponential 5–300 seconds for infrastructure/connection/timeout errors; each pass is bounded by a 60-second timeout. The code-index refresh no longer owns the cleanup replay loop.
7. Existing direct test evidence found in `indexer.rs` is limited to `qdrant_orphan_cleanup_marker_persists_exact_scope_and_removes_idempotently`: serialization/scope fields and idempotent marker removal. Repository search found no dedicated `replay_pending_qdrant_orphan_cleanup` integration test, no marker-replay crash/fault tests, and no Qdrant scroll/delete pagination tests. No test was run.

### DERIVED — corrected failure model and residual queue defects

- The earlier statement that post-commit prune failure has “no durable retry” is too broad and is superseded for the current dirty source: the marker remains and maintenance attempts replay on a later `refresh_registered_code_indexes` pass. The narrower fact remains true: `prune_document_points_to_ids` stores no cursor/page checkpoint; replay starts a fresh scroll using the committed PostgreSQL live-ID set.
- The marker-before-mutation ordering supports recovery across the important crash windows: before Qdrant staging, after staging but before PostgreSQL commit, after commit but before pruning, and after pruning but before marker removal. In each case replay recomputes the live PostgreSQL point IDs, so a successful repeat should retain committed points and remove unreferenced points. This is a source-derived recovery argument, not a fault-injection proof.
- Current source implementation bounds retained marker-name memory to at most `max_markers` (hard-capped at 16): it iterates `read_dir` and stops collecting once 16 `.json` entries are seen. It does not collect/sort all entries into a `Vec<PathBuf>`. Enumeration work is bounded by the number of directory entries encountered before the 16th JSON marker (or the full directory when fewer than 16 exist); it is not a strict constant-time scan.
- The 2026-11-08 follow-up source now performs a full pinned-directory scan while retaining only the smallest bounded successor set and wraparound set (at most 16 names each), ordered lexicographically around a durable cursor. Cursor publication is bounded, descriptor-relative, no-follow, mode 0600, file+directory fsynced and atomic. The cursor advances before Qdrant work. A non-blocking OS advisory lock derived from the cursor target serializes concurrent replay passes and is RAII-released on cancellation; existing per-document PostgreSQL advisory locks remain nested inside. This gives cyclic progress for a finite stable set of markers, including permanently malformed entries, without unbounded path materialization. The scan remains O(N) in directory entries and continuous adversarial arrival patterns have not been load-qualified.
- The earlier cadence concern is addressed in the 2026-11-08 source by a dedicated asynchronous cleanup worker; replay no longer waits for a full code-index refresh to finish. A no-progress marker batch is retried after 30 seconds and cursor rotation advances the next bounded batch. This remains a source-level scheduling policy until exact-tree tests and live maintenance adoption are proven; it does not establish an operator-facing SLO or guarantee successful recovery during a persistent DB/Qdrant outage.
- The per-document PostgreSQL advisory lock still serializes replay against indexing/stale-document cleanup for the same namespace/path. A separate queue-level OS advisory lock serializes cursor read/advance and replay batches. New pure selector/cursor tests and the isolated integration test now cover wraparound, cursor corruption classes, a 20-entry malformed prefix, concurrent replay and eventual valid-marker service; they have been added to the local allowlist/canonical isolated proof runner but have NOT yet been executed on the exact current tree. Crash after cursor fsync/before first marker attempt and crash between Qdrant delete and marker removal remain fault-injection proof items.

### Required isolated evidence / design follow-up — NOT RUN / NOT AUTHORIZED

1. Fault-inject each publication crash window (marker-before-stage, staged points before PG commit, commit outcome unknown, PG commit before prune, prune succeeds before marker removal) and prove replay preserves exactly the PostgreSQL-committed generation. For commit ambiguity, test both sides separately: terminate the PostgreSQL backend after transactional writes but before the client submits COMMIT (rollback/not committed), and let PostgreSQL commit then drop the COMMIT acknowledgement before it reaches the client (committed/ack lost). Reconnect independently and prove replay preserves the actual committed generation in each case; the current test-only forced error occurs before `transaction.commit()` and is not evidence for either network outcome. An ignored isolated proof `durable_replay_resolves_real_commit_ack_loss_and_precommit_backend_termination` has now been added to `src/indexer.rs` and wired into `scripts/proof_qdrant_point_id_integrity.sh`: a localhost TCP proxy parses PostgreSQL backend frames and drops the real `CommandComplete("COMMIT")` response, while the opposite branch terminates a disposable backend before COMMIT. Both branches assert the actual PostgreSQL state, replay the durable marker, and verify the exact Qdrant point set. This is source/test implementation only until the isolated proof is executed and its artifact reviewed.
2. Test marker read/parse/unsupported-version failures, marker-removal failure, Qdrant connect/scroll/delete errors and PostgreSQL live-ID read errors; ensure markers stay queued and successful markers are removed idempotently.
3. Execute the newly added >16-marker isolated PG/Qdrant regression (20 malformed lexical-prefix entries plus valid markers) and prove later valid markers are serviced while every malformed marker remains. Preserve bounded retained memory (≤32 candidate names: at most 16 after-cursor + 16 wraparound) and avoid an unbounded all-entry `Vec`; measure directory scan cost separately.
4. Test concurrent replay and indexer cleanup for the same namespace/path advisory lock, including a marker present before a new generation publishes.
5. Bound replay attempts/backoff without making the cleanup queue or index refresh unresponsive; instrument total backlog, oldest marker age, attempted/completed/failed counts and starvation.
6. Add the cursor/page-boundary tests from the preceding prune section and validate the Qdrant offset contract against the pinned deployment version.

### Fair replay selection — source implementation added; proof pending

Implementation now exists in `src/indexer.rs`: cyclic lexical selection around a durable cursor, bounded candidate memory (at most 16 successor + 16 wraparound names), no-follow cursor read that preserves arbitrary Unix filename bytes (not UTF-8-only), atomic/fsynced cursor publication, and a non-blocking RAII OS advisory lock around the replay pass. `scripts/test_local_indexer_unit.sh` includes pure selector/cursor tests; `scripts/proof_qdrant_point_id_integrity.sh` includes the isolated >16-marker PG/Qdrant integration scenario. Neither test route has been run against this exact tree yet. The replay now logs backlog count, selected/attempted/completed/deferred counts, scan duration and oldest marker age derived from directory-entry metadata (including malformed entries); an operator-facing oldest-age SLO/alert and scan-load qualification remain open.

- Keep the replay batch cap at 16 and retained marker-name memory at O(16). Do not restore the obsolete full-directory `Vec<PathBuf>` + sort implementation.
- Add a durable queue-local cursor containing the last selected `.json` filename. The cursor is metadata, not a marker and not a cleanup authorization. Read it through the pinned queue directory descriptor, no-follow and with a 255-byte maximum. Publish it through a unique mode-0600 temporary file, `write_all`, file `sync_all`, descriptor-relative atomic rename and directory `sync_all`.
- Select a cyclic lexical window: during one full directory scan, retain only the smallest at-most-16 names strictly after the cursor and the smallest at-most-16 names at/before it. Process the successor window first, then wrap to the second set only to fill the batch. The scan is O(N) time but O(16) retained names; scan duration and directory entry count must be measured.
- Serialize cursor read/advance and the selected replay batch with a dedicated non-blocking OS advisory file lock derived from the cursor target through the existing `atomic_file` lock-path contract. The RAII lock must be dropped on normal return, error and future cancellation. If another replay owns it, skip this pass. Keep the existing per-document PostgreSQL advisory locks nested inside; lock order is queue replay file lock → document lock. Indexing and stale cleanup never acquire the queue replay lock, so they cannot form the reverse edge. This avoids holding a PostgreSQL session lock across cancellable network I/O.
- Durably advance the cursor to the last selected filename before attempting the batch. A crash between cursor sync and first attempt may delay that batch until wraparound, but cannot permanently pin the same failing prefix. Cursor publication failure aborts replay before Qdrant work. Missing/corrupt cursor safely starts at the beginning, then must be durably replaced before processing.
- Malformed, unsupported, moved/re-keyed, permission-denied and transiently failing markers remain untouched and are retried on later rotations. No automatic quarantine or deletion is introduced.
- Required tests: selector wraparound/sparse/removed-cursor cases; >40-marker isolated PG/Qdrant case with the first 16 permanently malformed and later valid markers still serviced; concurrent replay serialization; cursor symlink/FIFO/oversize/write-failure; crash after cursor sync before processing. Preserve all existing marker pinning, scope, advisory-lock, crash replay and idempotence assertions.
- Add bounded observability for total marker count, selected/attempted/completed/failed, scan duration, cursor progress and oldest marker age. Malformed entries count toward backlog. Do not issue per-marker DB/Qdrant reads solely for telemetry.

**Boundary:** source-only/static review of dirty files; implementation authorship and deployed runtime are UNKNOWN. No marker was created/read from the runtime queue, no Qdrant/DB request was made, and no test/build/proof/benchmark/service/network/migration/release/source edit occurred. No gate or TaskCtl parent is closed by this correction.

## Architect implementation update — reject an immediately repeated Qdrant scroll cursor (2026-11-04 23:53 MSK)

A narrow source hardening was added to the already owner-authorized L3 indexer workline. The edit is limited to `src/qdrant.rs`; existing dirty hunks were preserved.

### Change

- Added `ensure_qdrant_scroll_cursor_advances(current_offset, next_offset)`. It permits the initial `None -> Some`, a different UUID on the next page, and a terminal `Some -> None`; it returns an error when a non-null UUID is immediately repeated.
- `prune_document_points_to_ids` now retains the previously parsed UUID offset and applies this guard after parsing the server's next offset and before deleting the current page. The existing deferred-stale-cursor deletion order is unchanged.
- Added two pure unit tests for allowed initial/advancing/terminal transitions and rejection of an immediately repeated non-null cursor.

### Source identity and checks

- Before edit: `src/qdrant.rs`, 790 lines / 26,818 bytes, SHA-256 `08f1b103a42ef7ad76c3e4709a71ec4220d276b698b0b3b35819ba2ef83dd02c`, Git status ` M`.
- After edit: 823 lines / 28,099 bytes, SHA-256 `ed52fab11b1ff6969ce6bc050707224258bd9bd31b7a1f6d5e8ab73603218dfe`, Git status ` M`.
- `rustfmt --edition 2024 --check src/qdrant.rs`: PASS.
- `git diff --check -- src/qdrant.rs`: PASS.
- Unit tests NOT RUN; compile/build NOT RUN; Qdrant/DB not contacted; no runtime, service, migration, deployment or release action.

### Limitation / next evidence

The guard detects an immediately repeated offset only; it does not detect a multi-step cursor cycle such as A → B → A. The two tests exercise the pure transition helper, not the actual Qdrant paging contract. A deterministic fake-client or isolated Qdrant test should cover repeated cursor, multi-step cycle, stale cursor deferral, empty page, page boundary and delete/scroll failures after explicit test authorization. The pinned server/SDK offset semantics remain unverified. No claim of end-to-end cleanup correctness or durable replay proof is made.


## Architect review — current dirty Qdrant cursor guard is only an immediate-repeat check; upstream pagination risk requires page-level monotonicity (2026-11-04 23:56 MSK)

A fresh read of the current dirty `src/qdrant.rs` found an implementation change that was not present in the preceding 23:50 source snapshot. It adds `ensure_qdrant_scroll_cursor_advances` and two unit tests. The implementation is not attributed to this architect; no source edit or test run was performed in this review.

### Exact current source/dependency identity

- `src/qdrant.rs`: 823 lines / 28,099 bytes / SHA-256 `ed52fab11b1ff6969ce6bc050707224258bd9bd31b7a1f6d5e8ab73603218dfe`, Git ` M`.
- `Cargo.toml` and `Cargo.lock` declare `qdrant-client = 1.17.0`; this does **not** establish the deployed Qdrant server version. No runtime version request was made.
- New helper `ensure_qdrant_scroll_cursor_advances` at :38–:48 rejects only `current_offset.is_some() && current_offset == next_offset`. It accepts initial cursor, terminal `None`, any distinct next UUID (including a regressing UUID or a cursor that cycles to an earlier offset after an intermediate offset).
- Callsite in `prune_document_points_to_ids` at :302 runs that equality guard immediately after parsing `next_page_offset`, before it iterates the response page. No last-returned point ID is tracked across pages; no per-page sortedness/overlap check and no empty-page-with-continuation check is present.
- Added tests at :680–:696 cover initial/advancing/terminal offsets and one immediate repeated cursor. They do not test regressing/multi-step cycles, empty pages with non-null continuation, duplicate/re-delivered IDs across pages, or the production scroll loop itself. The prior document tail records rustfmt/diff checks as reported by the dirty-tree author; this architect pass did not rerun them.

### External contract cross-check (informational, not deployment evidence)

- Qdrant's official Scroll Points documentation states that scroll results are ordered by ID, that `next_page_offset` is used to continue the next page, and its example returns point ID `0` with `next_page_offset = 1`. It documents the standard forward-pagination contract. Reference: https://qdrant.tech/documentation/manage-data/points/ (also https://qdrant.tech/documentation/concepts/points/).
- Qdrant repository issue #10829, opened in September 2026, reports a filtered paginated scroll walk on Qdrant 1.17.0 re-delivering earlier IDs across pages during optimizer churn despite HTTP 200 responses. The reporter's observation is not independently reproduced/confirmed; the issue remains open/needs-info in the retrieved page. A Qdrant Cloud bot response on 2026-09-29 says expected behavior is that `next_page_offset` is the ID of the next point and that each page returns IDs greater than or equal to that offset, deduplicated across segments/shards; it asks for a concrete offending request/response pair. This is an unresolved upstream report, not proof of a defect in Amai's deployment. Reference: https://github.com/qdrant/qdrant/issues/10829.

### DERIVED — what the current guard does and does not protect

- The helper prevents only the simplest non-progress loop where the server repeats the exact cursor from the immediately previous request. A cycle `A -> B -> A`, regression to another old cursor, or same/earlier point IDs reappearing inside a later page all pass the new helper as written.
- The helper validates only `next_page_offset` equality, not the actual `response.result` point IDs. The upstream report's distinctive failure mode is earlier-ID subsets reappearing while the final ID of each page still advances; an offset-only equality guard cannot detect that class. This is conditional risk based on an unverified upstream report, not a production finding.
- Under the documented continuation model, `next_page_offset` identifies the next page's starting point rather than the last point of the current page. Consequently `if next_offset_uuid == Some(point_id)` inside the current response loop is normally not expected to match any current-page item. It may still defer a point if a non-standard/overlapping response includes the next cursor, but it is not a general cross-page duplicate guard. Confirm exact behavior against the deployed server before changing that branch.
- The current guard's first-page `None -> Some(cursor)` acceptance and final `Some(cursor) -> None` acceptance are reasonable, but acceptance of any different UUID does not prove forward monotonicity.

### Required stronger fail-closed invariant — proposal only

For this UUID-only scroll path, prefer a constant-memory page-level monotonicity guard after confirming the server's UUID ID ordering contract for the deployed version:

1. Retain only `last_returned_point_id: Option<Uuid>` from the prior page (O(1), no history-sized seen-ID set).
2. While parsing every point in the current page, require each point ID to be strictly greater than the previous returned ID (including the previous page's last ID), updating the retained boundary only after validation. A duplicate, regression, or non-monotonic item inside a page must return an error before deleting any IDs from that page.
3. If the page is empty and `next_page_offset` is non-null, fail closed as no-progress. If `next_page_offset` is non-null, require it to be strictly greater than the last returned ID in the current page under the verified Qdrant UUID ordering. This rejects regression and multi-step cycles without unbounded cursor history.
4. Preserve the durable marker on any error so the existing maintenance replay may retry later. Do not delete the current page's stale IDs until its full ordering and continuation invariants pass.
5. Keep page-level limit 256 and point-ID-only payload selection; the additional state is one UUID, preserving the existing bounded-page memory model.

This invariant must not be implemented until the exact Qdrant server contract for UUID ordering/offset inclusivity has been confirmed; the official docs plus open issue are not enough to claim it is already proven for the deployed runtime.

### Minimum future proof (NOT RUN / NOT AUTHORIZED)

- Pure page-state tests for strictly advancing pages, exact immediate repeat, regression `C -> B`, multi-step cycle `A -> B -> A`, duplicate ID within one page, cross-page redelivery where page-last still advances, empty page with non-null cursor, final empty/no-cursor page, and a cursor not greater than the last page ID.
- A fake scroll client or isolated Qdrant fixture that injects overlap/re-delivery and verifies the function fails closed before deleting any IDs from the affected page and leaves the durable marker queued.
- A deployed-version contract test using UUID IDs, including actual inclusive/exclusive boundary behavior. The repository only pins client SDK 1.17.0; server version and configuration remain UNKNOWN.
- Fault-injection confirmation that maintenance retry handles this failed prune without losing the marker and does not starve later queue items.

**Boundary:** source-only review of dirty code plus public documentation/issue review. No Qdrant server/client request, DB/SQL, tests/build/proof/benchmark, process/service/network change or source edit occurred. The upstream report is unconfirmed, all proposed tests are NOT RUN / NOT AUTHORIZED, no release or gate is passed.

## Architect correction — current marker enumeration is already bounded; fairness remains unproven (2026-11-04 23:58 MSK)

This correction supersedes the earlier 23:50 statements that the replay path materializes and sorts every queue entry before truncating to 16, and that the same deterministic lexical prefix is selected every pass. A fresh read of the current dirty `src/indexer.rs::replay_pending_qdrant_orphan_cleanup` shows a different implementation.

### Exact current evidence

- `src/indexer.rs` now measures 5,242 lines / 200,269 bytes / SHA-256 `aa9a9ed46505f8ee44de5adb1600a87a8ce38ff5956d1840e0252d8b72066d90`, Git status ` M`. `src/maintenance.rs` remains 1,900 lines / 76,192 bytes / SHA-256 `f11b79fd46bb50f56e2f279010b5244222458c15bd7c63f444a5b867c034612f`, Git `??`.
- The replay function obtains `read_dir`, creates `Vec::with_capacity(min(max_markers,16))`, appends only JSON regular-file paths, and stops enumeration as soon as the requested marker count is reached. The vector therefore retains at most 16 paths; it does not collect/sort the entire JSON queue. This is a real bounded-selection improvement relative to the older 23:50 source fingerprint `3ef97e...`.
- Directory iteration can still scan an unbounded number of entries if many non-JSON entries precede the required JSON markers; that is scan-time/work, not path-vector memory growth. The selected markers are not sorted by `created_at_epoch_ms` or another explicit fairness key.
- The filesystem's `read_dir` order is not specified by this implementation. Therefore the earlier claim of a deterministic lexical prefix is withdrawn. A starvation scenario remains possible if the same first 16 JSON entries are returned repeatedly and remain malformed or repeatedly fail, because there is no persisted rotation cursor, oldest-first key, retry/dead-letter state or quarantine policy. This is a conditional fairness risk, not a demonstrated starvation event.
- Per-marker failure is retained/logged and the current batch proceeds; if the same failing entries recur at the front of directory enumeration, later markers might be delayed indefinitely. No queue simulation/fault test was run.

### Corrected acceptance gaps

1. Keep the path-vector memory bound (≤16 selected JSON paths) and add a test that more than 16 queued files never materializes a path vector larger than the cap; separately test directories containing many non-JSON/temp files so scan cost is visible.
2. Define a fairness contract for repeated failures. Candidate approaches include persisted round-robin cursor, retry metadata with backoff, or quarantining malformed/unsupported markers to a separate operator-visible directory; choose only after compatibility and crash semantics are reviewed.
3. Test >16 markers with persistent malformed/failing entries among the first selected batch, then prove later valid markers are eventually attempted under the chosen policy.
4. Keep the separate replay durability and Qdrant page-cursor tests NOT RUN / NOT AUTHORIZED until the isolated proof boundary is explicitly available.

**Boundary:** this is a source-only correction from the current dirty checkout. No source edit was made in this correction; no marker queue was read from the runtime location, no DB/Qdrant request, SQL/catalog/EXPLAIN, test/build/proof/benchmark, service/network/runtime/deploy/release occurred. Patch origin and deployed state remain UNKNOWN; no gate or TaskCtl parent is closed.


## Architect correction — cleanup marker replay now bounds directory and marker-byte enumeration; fairness is still unspecified (2026-11-04 23:57 MSK)

A fresh read found a newer dirty `src/indexer.rs` revision than the 23:50 snapshot. This supersedes the preceding statement that replay collects every `.json` path into an unbounded `Vec` and sorts the full list. The current change is not attributed to this architect; no code or tests were edited/run here.

### Current source identity and accepted static facts

- `src/indexer.rs`: 5,283 lines / 202,044 bytes / SHA-256 `d72ae6678944203b7b4b310dbfa76b55b34133d229b47b12c17c31114d837177`, Git ` M`.
- `src/maintenance.rs`: 1,900 lines / 76,192 bytes / SHA-256 `f11b79fd46bb50f56e2f279010b5244222458c15bd7c63f444a5b867c034612f`, Git `??`.
- `MAX_QDRANT_ORPHAN_CLEANUP_MARKER_BYTES = 64 * 1024`; `QDRANT_ORPHAN_CLEANUP_BATCH_LIMIT = 16`. The replay clamps caller input to that batch limit.
- Queue enumeration now creates `Vec::with_capacity(max_markers)` and iterates `read_dir`, retaining only regular `.json` entries, then stops immediately when `marker_paths.len() >= max_markers`. It does not collect/sort the entire directory. Thus retained path-list memory is O(B), where B <= 16; this resolves the prior unbounded-path-Vec observation. `read_dir` work can still scan arbitrarily many non-JSON entries before finding B regular markers, so enumeration time is not strictly bounded by B.
- Entries with `.json` extension that are not regular files fail closed. Each selected marker then passes `symlink_metadata` requiring a regular non-symlink file; metadata size >64 KiB is rejected and retained. The file is opened and read through `take(MAX_BYTES + 1)`, and a post-read size check rejects growth beyond the cap. Marker contents therefore have a 64-KiB read bound (at most B selected marker buffers per batch, plus normal JSON/object overhead).
- Marker persistence now sets the queue directory mode to `0700`, creates temporary marker files with mode `0600`, then syncs, atomically renames and syncs the directory. This is source-only observation; behavior with custom `AMAI_QDRANT_ORPHAN_CLEANUP_DIR`, pre-existing symlinked/foreign directories and crash/permission faults remains untested.
- Existing direct queue-related test found is still only `qdrant_orphan_cleanup_marker_persists_exact_scope_and_removes_idempotently`; repository search found no direct test for bounded enumeration, non-JSON entries, symlink/directory marker rejection, marker >64 KiB, growth during read, replay order/fairness, or durable replay fault windows. No test was executed.

### Corrected DERIVED assessment

- **Resolved source concern:** the replay no longer holds a Vec of every marker path; its path selection and marker byte reads now have explicit bounds (B <= 16, 64 KiB per marker). The previous phrase “max_markers does not bound queue enumeration memory” is superseded and must not be repeated as current behavior.
- **Residual fairness concern, narrower:** the current code takes the first B eligible `.json` entries encountered from `read_dir`, without sort, age order, rotation cursor, per-marker attempt state, backoff, quarantine or dead-letter handling. Filesystem iteration order is unspecified. If the same initial B persistent malformed/failing entries are returned on each pass, later markers could remain unattempted; this is a conditional starvation risk, not proven behavior. A new test must use a controlled/fake enumerator to prove any selected fairness policy rather than assume OS order.
- A persistent malformed/unsupported marker is retained as designed, but if it consistently occupies the early returned batch it may block later valid work. Consider a bounded dead-letter/quarantine policy or persisted rotating cursor after owner/security review; do not auto-delete malformed records.
- Because replay errors are logged and swallowed by `refresh_registered_code_indexes`, the normal index pass continues. There is no dedicated cleanup timer in the reviewed caller; retry timing remains tied to a later code-index refresh pass. The code-index worker's 5-second catch-up applies when full reconciliation is due or dirty roots remain; otherwise the configured normal interval may apply.

### Future acceptance evidence — NOT RUN / NOT AUTHORIZED

1. Unit/fake-enumerator test with >16 eligible markers proving at most 16 paths and <=16×64KiB content are retained/read; include many preceding non-JSON entries to measure enumeration work separately from memory.
2. Negative tests for JSON symlink, directory, other non-regular file, oversized marker metadata, growth-after-stat race, malformed JSON and unsupported marker version; ensure every rejected marker is preserved and no Qdrant mutation occurs.
3. Queue fairness test where first B eligible markers persistently fail and later valid markers exist. Define an explicit owner-approved strategy (rotating cursor, oldest-first bounded selection, or dead-letter quarantine) and prove later markers eventually get attempted without unbounded memory or silently deleting invalid data.
4. Fault-injection tests for marker temp write/fsync/rename/dir-fsync, Qdrant connect/scroll/delete, PostgreSQL point-ID lookup, and marker removal after successful prune. Verify retries remain idempotent under the shared advisory lock.
5. Review the `0700` directory / `0600` marker permission change with the actual supported deployment platforms and custom queue-dir behavior; code currently imports Unix permission extensions, so non-Unix portability is not established by this source slice.

**Boundary:** static source review only; author/deployed source/runtime UNKNOWN. No queue was enumerated in the live filesystem, no database/Qdrant request, SQL, test/build/proof/benchmark, process/service/network/migration/release action or source edit occurred. This correction does not pass G1 or close L3/P0.


## Architect fingerprint correction — bounded cleanup queue source changed again (2026-11-04 23:59 MSK)

A final re-fingerprint after the 23:57 addendum found another dirty-tree revision. This is the current identity at 23:59 MSK and supersedes the earlier 23:57 `src/indexer.rs` fingerprint and the intervening 23:58 addendum fingerprint.

- `src/indexer.rs`: 5,285 lines / 202,218 bytes / SHA-256 `f083ec6afdd67ce3199f9f14ca6b11b17b922b135ab0a029495c9a82ba28a014`, Git ` M`.
- `src/maintenance.rs`: 1,900 lines / 76,192 bytes / SHA-256 `f11b79fd46bb50f56e2f279010b5244222458c15bd7c63f444a5b867c034612f`, Git `??`.
- `src/qdrant.rs`: 823 lines / 28,099 bytes / SHA-256 `ed52fab11b1ff6969ce6bc050707224258bd9bd31b7a1f6d5e8ab73603218dfe`, Git ` M`.

The replay-selection body re-read at 23:59 still clamps `max_markers` to 16, retains at most that many regular `.json` paths in a pre-sized `Vec`, and breaks as soon as the cap is reached. It does not collect or sort the complete directory. Marker metadata/read remains capped at 64 KiB per selected file. Thus the bounded-path/bounded-marker-byte conclusions in the 23:57 addendum remain valid for the inspected 23:59 source. Filesystem enumeration order remains unspecified and no fairness/rotation/oldest-first contract is visible; potential starvation remains conditional, not demonstrated. There remains only the scope/marker-removal direct unit test in the inspected test search; no replay enumeration/fairness test was found.

These hashes show the checkout is changing rapidly under concurrent/unknown authorship. Every future review must capture a fresh fingerprint and exact line ranges; do not attribute dirty source changes to this architect or infer deployed runtime state. No source edit or test was performed in this review.

## Architect source-only follow-up — current-session report consumer working-set path (2026-11-05 00:14 MSK)

### Source identity and boundary

- Target: `src/token_budget/dashboard_current_session_report.rs`.
- Pre/post identity unchanged: 1,207 lines / 45,613 bytes / SHA-256 `67de70b9a6f36e97ac2b191139e53d79d19a2f721497e6dfa6416174163fa136`, Git ` M`.
- Primary production function reviewed: `collect_dashboard_current_session_budget_report_with_thread_hint_and_base` :4–:234. The same file's guard entry `collect_live_current_session_budget_guard` :560–:604 was inspected separately to identify its early shared-snapshot return. No other file, DB, SQL, test, build, benchmark or runtime was used.
- No source byte was changed. Exact line-level facts are limited to this file; helper implementation semantics outside it remain UNKNOWN.

### FACT — order of work and retained event sets

1. The function resolves repo/config/profile, personal KPI selector and time-window metadata before attempting an exact-thread reusable-base fast path. If that whole-base reuse passes, it returns before loading session events or the separate token-event history source. This is the only path in this function that skips those loads.
2. If the whole-base fast path misses, it loads `session_events` first through `load_dashboard_current_session_events` (:32). It may then perform same-meter synchronization; if any of the synchronization flags are true, it assigns a newly loaded current-session event result back to `session_events` (:60). The current-session event collection is therefore materialized before the later full-history/KPI source is requested.
3. It then obtains a dashboard summary for the selected snapshot kinds and separately calls `load_dashboard_token_events_with_summary_shared` (:72) for the personal-KPI source. The function subsequently calls `personal_kpi_window_events_for_hours` (:81) and summarizes that window (:87). Thus, on the non-whole-base path, current-session events and the separately loaded full-history/KPI source coexist in the function's live local state; a further window-filtered value is produced. The exact copy/borrow/allocation strategy inside the window helper is outside this one-file evidence and remains UNKNOWN.
4. Reuse of a current-session report from `base_report` is tested only later (:98–:104), after the current-session event load, optional synchronization/reload, full snapshot summary and full-history/KPI source load/window summarization have already occurred. That reuse can skip recomputing the current-session summary and statement preview (:120–:147), but it does not bypass those preceding event loads. This is distinct from the earlier whole-base exact-thread fast path.
5. The guard entry (:560–:604) has a separate early path: if an explicit non-empty thread hint has a fresh shared thread-bound snapshot, it immediately returns the guard built from that snapshot. Otherwise it maintains the active same-thread lease, calls the report collector with no base report, then builds the guard snapshot. This path distinction should be retained when profiling callers; this source slice does not establish how frequently the shared snapshot is available.

### DERIVED — memory/performance implications (not measured)

- On the ordinary non-whole-base path, at least one current-session event collection and a separate token-event KPI source are requested within the same report function. This can create a multi-collection working set even if a current-session summary/preview is reused from a base report later.
- If synchronization triggers a reload, Rust evaluates the right-hand-side async load before replacing the existing binding; the prior `session_events` value can remain live during that reload. This is a lifetime inference from the assignment expression, not a peak-memory measurement.
- Exact-thread whole-base reuse and guard-snapshot reuse are meaningful early-return optimizations, but their predicates are strict. A miss in either path reaches heavier event work.
- No claim is made that this is the sole cause of refresh latency or memory growth. Full-history payload cost and the caller-owned Vec accumulation are established separately in the accepted `token_budget_runtime_support.rs` + `postgres_observability.rs` audits.

### UNKNOWN / required future evidence

- Actual number of session rows, token-event rows, selected payload bytes, allocator capacity, JSON/string clone cost, helper allocation/copy behavior, PostgreSQL/client buffering, cache hit rate, exact-thread fast-path hit rate, and peak RSS are not established.
- Downstream consumers and the precise implementation of `load_dashboard_current_session_events`, `load_dashboard_token_events_with_summary_shared`, `personal_kpi_window_events_for_hours`, synchronization routines and snapshot cache helpers were not audited in this one-file scope.
- No benchmark, heap profile, live Observe refresh, database query or test was run. End-to-end refresh working set remains UNKNOWN.

### P0 worker sequencing at 00:14 MSK

- H1 same P0/L3 parent `AMAI-20261023-bfdfb68c`: after its caller accumulation DOCUMENT PASS, the canonical live lock census showed its active READ lease on exactly this report file/function :4–:234. H1 reported preflight and acquired the exact-path READ lease; its latest release event at 00:13 MSK shows the lease released. A report/review_request is still required; no completion is inferred from lease release alone.
- H1's separate `dashboard_event_cache_runtime.rs` audit is deferred until this report-consumer note is reviewed. The older queued cache-runtime handoffs must not run concurrently or supersede the live report audit.
- Previously accepted caller accumulation note `357d29fc-9149-477b-88c8-6a6b0b1588a7` plus consolidated correction `d723baa8-66e5-4edc-a979-9683d7c6c0b9` remain DOCUMENT PASS `7156683a-f7d9-460c-85b1-6f90a3f638df`; all three same-file read deviations remain explicitly disclosed and excluded from evidence.

### H2 / P1 sequencing at 00:14 MSK

- Same P1/L1 `AMAI-20261023-09b6f62f`; ordered closure runbook `1a23d5a3-5dd6-4519-8254-b1c5b12ba03e` received architect DOCUMENT PASS `c8d8613a-6adb-4f81-8809-b1b7bdf80c73`. This is proposal-only; all execution remains NOT RUN.
- The duplicate runbook note `ffa85e55-637d-48c3-bca3-f6574edb50f4` and its review request `f5787c37-a857-4f60-96fd-d63e558942cb` are superseded; one runbook only. The separate owner-decision map `32f8908f-1a87-48e6-b684-5b55e78efc88` is likewise superseded.
- Next distinct P1 deliverable is the graph-first/lifecycle proof execution DAG `63331131-a58e-451f-b274-16c3c57c91d7`. It remains mailbox-only and sequential, not parallel with the runbook. The source audit `postgres_memory_access.rs` remains blocked until the official DevSpace VPS connector is present in H2's own tool catalog and standard preflight/READ lease are satisfied.
- H2's account is active and has responded with a new runbook note; this replaces the earlier WAITING-only posture for safe documentary work. Do not claim source execution or background wake capability.

**Shared boundary:** G1 BLOCKED; Continuity required-return OPEN/BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl sole authority. This addendum does not pass any gate or close P0/P1/L3.


## Architect correction — strict Qdrant page guards and deferred-cursor branch conflict (2026-11-05 00:14 MSK)

A fresh read of the current dirty `src/qdrant.rs` supersedes the 23:59 cursor-guard description. The current source has three distinct monotonicity/page-shape guards, but an older deferred-cursor branch is now inconsistent with the strict page-continuation guard.

### Current source identity and FACT

- `src/qdrant.rs`: 897 lines / 31,165 bytes / SHA-256 `90459f138fcc01d0ba29f35dc901ca4bc6b8a0aa6b27c45bca3452eb27af628a`, Git ` M`. Pre/post identity after the bounded read matched exactly; no source edit was made.
- `ensure_qdrant_scroll_cursor_advances` (:38–:50) rejects a non-null next cursor less than or equal to the previously requested offset.
- `ensure_qdrant_scroll_point_advances` (:52–:68) rejects a returned point below the requested offset and rejects duplicate/regressing point IDs relative to the previous returned ID. `last_returned_point_id` is carried across page boundaries by the prune loop.
- `ensure_qdrant_scroll_page_continues_after_last_point` (:70–:83) rejects an empty page with a continuation offset and requires a non-null continuation offset to be strictly greater than the last returned point ID.
- `prune_document_points_to_ids` invokes the cursor guard before iterating a page (:338), the per-point guard before classifying a point as stale (:357), and the page-continuation guard after the page has been scanned but before any delete request for that page (:369–:388). Therefore a malformed/non-monotonic page fails before stale IDs collected from that page are deleted. Earlier pages may already have been pruned; caller-level durable marker replay remains the recovery mechanism from the previously reviewed indexer source.
- Three pure unit tests now exist: cursor progress (:722–:736), point ID/order guard (:738 onward), and page continuation guard (around :756). No tests were run in this review.

### DERIVED — deferred cursor branch is inconsistent with the strict page guard

Inside the page loop, a stale point whose ID equals `next_offset_uuid` is assigned to `deferred_this_page` rather than `page_stale_ids` (:359–:366). However, after the loop, the page guard rejects `next_offset_uuid <= page_last_point_id` (:369), and when a point ID equals `next_offset_uuid`, that point is necessarily the page's last point or earlier. The function therefore returns an error before the later code can transfer `deferred_stale_offset` into the next page's delete batch (:371–:373). Under this code, that equality/defer path cannot complete a successful prune.
- If the intended Qdrant contract is that `next_page_offset` is strictly after the page's last ID, this deferred branch is unreachable dead logic and should be removed or documented as defensive-but-unreachable.
- If any supported server/SDK combination can return the boundary point itself as `next_page_offset`, the current strict page guard fails closed and the durable marker should remain queued; the deferred behavior does not currently make that boundary case succeed.
- Do not change this branch until the supported server-version contract is established and an isolated pagination test is authorized.

The official Qdrant Points documentation (Scroll API section, accessed 2026-11-05) describes results as sorted by ID and presents a continuation example in which the next offset follows the last point in the returned page: https://qdrant.tech/documentation/manage-data/points/. This is supporting documentation, not proof of the deployed server version or its exact behavior in this Amai environment; deployed Qdrant server version/configuration remains UNKNOWN.

### Remaining proof — NOT RUN / NOT AUTHORIZED

1. Pure guard tests should include strict next-offset progression, point equality at the requested offset, duplicate/regressing page IDs, empty page plus continuation, continuation equal to the page's last point, and continuation strictly after the page's last point.
2. A fake scroll-client or isolated Qdrant integration test must execute the actual `prune_document_points_to_ids` loop and prove that invalid page shapes fail before deletion from the affected page, with the durable marker retained for replay.
3. Explicitly resolve the deferred-cursor branch: remove it if the exclusive-next-offset contract is verified, or redesign/test the boundary handling if the supported API can return an inclusive last-point cursor.
4. Test a multi-page sequence with duplicate/redelivered IDs, regressing IDs, cursor cycles, page failure after an earlier successful delete, retry from the beginning under the durable marker, and concurrent insert/delete during the walk.
5. Record the exact deployed Qdrant server version and the repository-pinned client version; do not treat current online documentation as a substitute for that deployment evidence.

**Boundary:** source-only review of the dirty checkout plus the official Qdrant documentation. No Qdrant server request, DB/SQL, test/build/proof/benchmark, runtime/service/process/network, migration/deploy/release, or source/config edit occurred. The dirty patch origin and deployed server behavior remain UNKNOWN. No G1, P0, L3, or authority gate is passed by this addendum.

## Architect source-only follow-up — scoped Qdrant hydration and bootstrap-index upgrade gap (2026-11-05 00:27 MSK)

This review captures a newer dirty-checkout source slice. It supersedes the earlier concern that semantic hydration discarded the admitted scope envelope: the current source carries a complete scoped candidate into PostgreSQL. Patch origin remains UNKNOWN. No source changes, SQL execution, tests, database queries or runtime requests were performed.

### Current source identities (read-only snapshot)

- src/indexer.rs: 5,292 lines / 202,615 bytes / SHA-256 1b17a661412642e3dd9fa58be046f143f3e65407c6709e53976c4f8794a861fa, Git M.
- src/qdrant.rs: 897 lines / 31,165 bytes / SHA-256 90459f138fcc01d0ba29f35dc901ca4bc6b8a0aa6b27c45bca3452eb27af628a, Git M.
- src/retrieval/retrieval_router_semantic.inc: 666 lines / 21,552 bytes / SHA-256 8007ef4fbf7ca0cea0d940b85df8476ec56b940cef5a48acb929c16416e96de0, Git M.
- src/retrieval/retrieval_tests_router.inc: 747 lines / 26,400 bytes / SHA-256 47dd3bb5743be19ac3fa85f23c7e8dd77ca5fe93a09372d80c28140334db2951, Git M.
- src/postgres/postgres_search_runtime.rs: 1,966 lines / 74,104 bytes / SHA-256 758e510b918185149aad06a22b7768fe8d49e6557c081043083704f81383957c, Git MM.
- src/postgres/postgres_bootstrap_runtime.rs: 1,241 lines / 58,602 bytes / SHA-256 b5114feb861fb08768035f0dc8bbf3bebd4088b9b17bd88413341babf08c0712, Git MM.
- sql/000_bootstrap.sql: 6,925 lines / 277,104 bytes / SHA-256 f3c281032041c692ae2f7caa75abb2dcd42b3507425ddd4c075dba698822e433, Git MM.

These identities are the snapshot observed during this review. The dirty checkout is changing under unknown authorship; no inference is made about the deployed binary or database.

### FACT — scoped Qdrant candidate envelope is now preserved

- ScopedQdrantPointCandidate contains point_id, project_id, namespace_id, document_id, collection_alias, and optional file_sha256.
- Semantic search calls search_namespace_points with project and namespace IDs plus their codes; the helper filters by all four scope fields.
- The router parses the payload and rejects candidates whose project ID/code or namespace ID/code do not exactly match the admitted visible scope. Document ID must parse as UUID. A supplied file_sha256 must be exactly 64 hexadecimal characters. Missing or null hash is accepted as a hashless legacy candidate; malformed non-null hashes are rejected.
- The full scoped candidate, not only point_id and score, is carried into list_chunks_by_scoped_qdrant_candidates. Candidate equality/hash includes the full tuple, so duplicate point IDs in different scopes or source revisions remain distinct keys.
- PostgreSQL hydration UNNESTs parallel arrays for point/project/namespace/document/collection-alias/source-hash. The code_chunks join binds point ID, project ID, namespace ID, document ID and collection alias. The code_documents join rebinds document/project/namespace and, when candidate hash is non-empty, requires exact file_sha256.
- A window COUNT(*) per complete candidate tuple is checked; more than one matching row returns an explicit ambiguity error. A candidate with no matching row produces no hydrated result and is omitted from the returned hit set, not silently mapped to an arbitrary chunk.
- The current DDL adds non-unique partial index idx_ami_chunks_qdrant_hydration_scope on (qdrant_point_id, project_id, namespace_id, document_id, qdrant_collection_alias) where qdrant_point_id IS NOT NULL. The index accelerates the scope join but does not impose uniqueness.

### FACT / DERIVED — Qdrant ID cleanup scope also tightened

- Current vector_points_from_embeddings payload generation includes project ID/code, namespace ID/code, document ID and source file_sha256.
- Production clear_document_points now requires and filters by project ID/code, namespace ID/code and document ID. The current stale-document callsite passes those exact values.
- The scroll/prune path likewise filters by full project/namespace/document scope. Numeric point IDs and numeric offsets are rejected fail-closed in this cleanup path.
- This narrows accidental cross-project/namespace cleanup risk compared with the earlier document-ID-only filter, but does not prove deployed payload population, collection contents or server behavior.

### PROPOSED / UNKNOWN — hashless legacy source candidates

- Current parser and SQL preserve compatibility for legacy Qdrant payloads without file_sha256: exact scope/document/collection and PostgreSQL point-ID binding still apply, but the SQL source-revision predicate is bypassed for that candidate.
- DERIVED: this is a compatibility distinction, not proof of source-revision identity for hashless points. It must not be reported as a full source-generation match.
- OWNER_DECISION remains required: whether hashless legacy candidates may remain DB-pointer-scoped during a defined migration window, or must fail closed until re-indexed/backfilled. Do not infer a default.
- Checked-in parser tests cover exact scope/source-hash preservation, wrong project, wrong namespace, malformed hash, hashless legacy acceptance, and equality retaining equal point IDs across distinct scope/hash candidates. Tests were found in source but NOT RUN.
- No SQL-backed test was found in the inspected search proving stale-hash rejection, duplicate-row error, zero-row behavior or deployed query plan. No DB query was run.

### FACT / DERIVED — hydration index absent from bootstrap currentness sentinel

- The only checked-in DDL occurrence found for idx_ami_chunks_qdrant_hydration_scope is its CREATE INDEX IF NOT EXISTS statement in sql/000_bootstrap.sql; no separate SQL migration file containing this index was found.
- bootstrap_schema executes the full 000_bootstrap.sql script only inside the if-not-current branch. When cache + schema-current + app-role checks pass, the function returns after separate freshness/principal helpers; the locked path also skips 000_bootstrap.sql whenever the sentinel says the schema is current.
- The entire bootstrap_schema_is_current predicate in src/postgres/postgres_bootstrap_runtime.rs enumerates specific required tables, columns, triggers, functions, evidence-graph indexes and migration-ledger keys. The file contains no reference to ami.code_chunks, qdrant, or idx_ami_chunks_qdrant_hydration_scope. The new index is therefore not a condition of that currentness sentinel.
- DERIVED: a database that satisfies the pre-existing sentinel before this index was added may continue to be treated as current and skip 000_bootstrap.sql; that path would not install the new lookup index. This is a conditional upgrade/performance risk, not proof of deployed database state or a functional hydration/security bypass.
- Fresh installs that execute 000_bootstrap.sql will encounter the index DDL. Existing/deployed catalog state, whether another operator migration created it, and actual query plans remain UNKNOWN. No live catalog check or EXPLAIN was run.

### Qdrant page-guard refinement / remaining integration proof

- The current three helpers in src/qdrant.rs impose strict monotonicity on next offsets, returned UUID point IDs across page boundaries, and continuation cursor relative to the last point; empty page + continuation is rejected. The page is validated before deleting stale IDs collected from that page.
- Pure helper tests cover cursor strict progress, point below-offset/duplicate/regression cases, and empty/equal/regressing continuation cases. None was executed.
- The prior deferred-cursor equality branch remains inconsistent: when point ID equals next_page_offset, the page guard later requires next offset greater than the last point and errors before deferred logic can successfully proceed. The supported Qdrant contract must be confirmed before removing or redesigning the branch.
- Official Scroll Points documentation says results are sorted by ID and illustrates a continuation offset after the returned page. A Qdrant Cloud bot comment on issue #10829 describes expected offset behavior as the next point ID and page IDs greater than or equal to offset, deduplicated across segments/shards; the issue report itself is not reproduced/deployment evidence. References: https://qdrant.tech/documentation/manage-data/points/ and https://github.com/qdrant/qdrant/issues/10829.
- The exact deployed server version is still UNKNOWN. The repository-pinned Rust client is qdrant-client 1.17.0, which does not establish server behavior.

### Remaining evidence — NOT RUN / NOT AUTHORIZED

1. Resolve owner policy for hashless legacy candidates and define whether/how long they may hydrate without source hash.
2. Add isolated SQL-backed tests for exact scope/hash, stale hash, missing pointer, zero matching rows, duplicate rows for one complete candidate tuple, and same point ID in two distinct candidate scopes.
3. Add/verify an explicit versioned migration/currentness hook for idx_ami_chunks_qdrant_hydration_scope so already-current installations can acquire it without relying on an unrelated bootstrap sentinel becoming false. Verify fresh-install and already-current upgrade paths only in an authorized isolated DB.
4. Obtain deployed Qdrant server version/UUID ordering/offset semantics; test the actual prune loop with duplicate/re-delivered IDs, regression, empty continuation page, delete/scroll failure, concurrent writes and durable marker retry. Keep the existing per-page bounded-memory model.
5. Capture an isolated query plan and hydration latency only after DB-owner authorization; do not run production EXPLAIN/catalog probes under this source audit.

**Boundary:** source-only review of dirty local files and current public documentation. No DB/catalog/EXPLAIN, test/build/proof/benchmark, Qdrant request, runtime/service/process/network, migration/deploy/release or code/SQL/config edit occurred. Patch authorship, deployed schema/index, deployed Qdrant server version and runtime outcomes remain UNKNOWN. No P0/L3 closure, G1, G6 or authority gate is passed.

## Architect source-only follow-up — bootstrap currentness sentinel for scoped Qdrant hydration index (2026-11-05 01:05 MSK)

**Task / scope.** Same architect L3 task `AMAI-20261023-ea659cd5`. One-file read-only audit of `src/postgres/postgres_bootstrap_runtime.rs`, focused on `bootstrap_schema` and `bootstrap_schema_is_current`; no adjacent source/SQL/DB inspection in this slice.

**Source identity.** 1,241 lines / 58,602 bytes; SHA-256 `b5114feb861fb08768035f0dc8bbf3bebd4088b9b17bd88413341babf08c0712`; Git `MM`. Pre/post fingerprints matched exactly. Exact source ranges read: `bootstrap_schema` :107–:166; `bootstrap_schema_is_current` :377–:1054. A whole-file targeted search returned no occurrence of `qdrant`, `code_chunks` or `hydration`. READ lease acquired under current architect session `481108b9-11a7-45c1-bb8d-65ab0a56d8b1` and explicitly released after review.

**FACT — bootstrap admission path.**
- The fast path returns when the bootstrap cache contains the configuration key, `bootstrap_schema_is_current` returns true and `app_role_is_current` returns true; before return it calls only the memory-item freshness-schema and registered-memory-principal ensure helpers.
- Under the PostgreSQL advisory lock, `sql/000_bootstrap.sql` is executed in a bounded transaction only when `bootstrap_schema_is_current` returns false. If the sentinel returns true, the script is skipped; the later path ensures freshness/principals and app-role state, then rechecks sentinel + app role before caching.
- The sentinel checks many named tables, columns, triggers, functions, evidence-graph indexes and a fixed set of evidence migration-ledger keys (runtime v2–v6, source-revision-v2, batch-link-v1 and indexed-link-v1). It does not test `ami.code_chunks`, `qdrant` or `idx_ami_chunks_qdrant_hydration_scope`.
- The preceding bounded DDL audit recorded the only checked-in creation of `idx_ami_chunks_qdrant_hydration_scope` as `CREATE INDEX IF NOT EXISTS` in `sql/000_bootstrap.sql`; no separate versioned migration containing this index was found in that audit.

**DERIVED — conditional upgrade/performance risk.** A database that already satisfies the present sentinel and app-role checks may continue to be treated as current and skip `sql/000_bootstrap.sql`, even if the new hydration index is absent. Fresh installs that execute the bootstrap script will encounter the DDL. This is a conditional index-installation/query-performance risk; it is **not** evidence that any deployed database lacks the index, and it is not a demonstrated functional or ACL bypass.

**UNKNOWN.** Deployed catalog/index presence; whether an operator-created migration already installed the index; the target's applied migration history; actual query plan and hydration latency; authorship/provenance of dirty checkout changes.

**Next engineering requirement (not authorization).** Add an explicit versioned migration/currentness condition for the hydration index so an already-current installation can acquire it without making unrelated sentinel predicates fail. When a separately authorized isolated DB lane is available, cover both fresh install and an already-current pre-index schema, assert index identity/definition and verify the scoped hydration query plan. No SQL, DB/catalog, EXPLAIN, tests, build, source edit, migration or runtime action was performed here; all remain NOT RUN / NOT AUTHORIZED under current gates.

## Architect source-only follow-up — PostgreSQL index-maintenance storage helpers (2026-11-05 01:08 MSK)

**Task / scope.** Same architect L3 task `AMAI-20261023-ea659cd5`. Bounded review of the DB persistence/helper layer in `src/postgres/postgres_index_maintenance.rs`, to identify whether its namespace enumeration and per-document replacement operations impose explicit row/chunk batching or cursor bounds. This is not a review of caller scheduling, top-level concurrency admission or end-to-end catch-up orchestration.

**Source identity.** 648 lines / 21,068 bytes; SHA-256 `0368442dddb6a6475165a5f3aa3a519aa98c43c69ffeea467e4f8c960b2c2134`; Git `M`. Pre/post fingerprints matched. Exact source ranges read: :101–:195 (document identity lookup and per-document transaction wrapper), :222–:405 (transactional document/symbol/chunk replacement), :405–:504 (Qdrant point-ID, namespace-hash and stale-document enumeration). A whole-file targeted search found no `LIMIT`, `OFFSET`, `query_raw` or cursor token in this module. Exact READ lease was held under architect session `481108b9-11a7-45c1-bb8d-65ab0a56d8b1` and released after review.

**FACT — namespace enumeration.**
- `list_namespace_document_hashes` selects all `(relative_path, file_sha256)` rows for a namespace, orders by relative path, materializes the query result and returns a `Vec`; no SQL page/row cap is present in this helper.
- `list_namespace_documents_except_paths` selects every document not in the supplied keep-path array, orders the result, then returns a `Vec<(Uuid, String)>`; no SQL page/row cap is present.
- `list_document_qdrant_point_ids` selects all non-null point IDs for the specified project/namespace/document/collection, orders by point ID, consumes the complete result into a `Vec` and sorts that vector again; no SQL page/row cap is present.
- `list_namespace_document_hashes_for_paths` is constrained by the caller-supplied `relative_paths` array via `ANY($2::text[])`, but this module does not impose a maximum array length or SQL LIMIT.

**FACT — replacement transaction.**
- `replace_document_index_with_document_id_detailed` begins one PostgreSQL transaction, calls the in-client replacement helper, then commits once; commit duration and transaction duration are logged separately.
- The in-client helper upserts the whole document content and metadata, deletes prior symbols and chunks for the document, then loops over the supplied `symbols` slice and executes one INSERT per symbol, and loops over the supplied `chunks` slice and executes one INSERT per chunk. There is no bounded multi-row insert/page loop inside this helper; the transaction covers all of the document's supplied symbols/chunks.
- Observability logs include operation elapsed times and symbol/chunk counts. Those logs are not themselves resource bounds.

**DERIVED — storage-layer implications.** Namespace-wide hash/stale-document and per-document point-ID discovery can grow with the number of stored rows because these helpers have no pagination/SQL row ceiling. Per-document replacement issues a number of SQL round trips proportional to the supplied symbol + chunk counts and keeps the single document transaction open across that sequence. This is a storage-helper level unboundedness signal, not proof that a complete namespace is indexed in one caller batch: actual caller slicing, path-array maxima, number/size of documents, connection scheduling, concurrency limits, DB server/client buffers and process RSS are outside this file and remain UNKNOWN.

**UNKNOWN / scope limits.** No caller was read; no top-level traversal/cursor/scheduler/semaphore or batch-size configuration was inspected; deployed row counts and per-document distributions are unknown. No DB query, SQL execution, test/build/benchmark, runtime or service operation occurred. No source change was made.

**Next engineering requirement (not authorization).** At the orchestration layer, establish explicit independent caps for namespace enumeration pages, stale-document ID pages, per-document chunk/symbol writes (or a bounded bulk-write strategy), and concurrent document jobs; measure peak retained memory and transaction duration on representative synthetic corpora. Any page/cursor must preserve deterministic ordering and snapshot/reconciliation semantics. These are follow-up requirements only; implementation, DB and performance proof remain NOT RUN / NOT AUTHORIZED under current gates.

## Architect source-only follow-up — automatic maintenance catch-up scheduler and global file budget (2026-11-05 01:16 MSK)

**Task / scope.** Same architect L3 task `AMAI-20261023-ea659cd5`. Bounded static review of `src/maintenance.rs` for automatic code-index catch-up admission, per-pass budget, persisted inventory/cursor, project rotation, worker scheduling and visible concurrency boundaries. No caller source outside this file, no tests, configuration file contents, database, SQL, runtime or benchmark were inspected in this slice.

**Source identity.** 1,900 lines / 76,192 bytes; SHA-256 `f11b79fd46bb50f56e2f279010b5244222458c15bd7c63f444a5b867c034612f`; Git `??` (untracked file in the already-dirty worktree). Pre/post fingerprints matched exactly. Exact requested body ranges: :20–:61 (schedule types), :90–:163 (inventory/manifest/cursor state), :273–:410 (schedule validation), :446–:485 (snapshot path validation), :482–:574 (manifest/cursor load/create/resume), :737–:893 (catch-up delay and dedicated worker), :894–:940 (advisory leader helper and project rotation), :941–:1100, :1100–:1275 and :1275–:1374 (refresh orchestration and per-pass accounting). A targeted whole-file locator scan was used for function/field positions; no test body was opened. The source remained byte-identical; the exact READ lease was released.

**FACT — configured count/time budgets and sequential worker.**
- `CodeIndexSchedule.batch_files` is validated to 1–200; the full-reconciliation interval is validated to 300–604,800 seconds and watcher polling to 5–300 seconds. The separate maintenance schedule validates `code_index_interval_seconds` to 60–86,400 seconds and per-job maximum runtimes to 60–604,800 seconds.
- The index worker is spawned on a dedicated OS thread with a single-thread Tokio runtime and LocalSet. The visible worker loop awaits one `refresh_registered_code_indexes` pass before calculating the next delay; it does not spawn parallel refresh passes in this module. A persistent `CodeEmbedderSlot` is retained across passes.
- The worker attempts to acquire a PostgreSQL advisory leader lock; a failed attempt waits 30 seconds before retrying. The reviewed function returns the lock-owning DB client on success. The full caller lifetime of that connection and multi-process behavior were not independently traced in this slice.
- Each refresh initializes one `remaining_budget = batch_files` before iterating sorted/rotated projects and their namespaces. Successful scopes decrement this shared budget by consumed paths/files; the loop stops when it reaches zero. Processing in this function is sequential across project/namespace scopes. This is a **file/path count budget**, not a byte, chunk, vector-point, SQL-row, transaction-duration or memory budget.
- If a returned result indicates an isolated large file, the worker consumes the rest of the current pass and marks the root pending for a subsequent pass. A failed scope also exhausts the remaining budget and requeues the root.
- Project rotation begins after the last processed project code and applies to ordinary dirty-root refreshes as well as full reconciliation. Pending/unprocessed roots are requeued in the incremental path, reducing the risk of a continuously dirty root permanently starving other roots.
- For successful passes with full reconciliation due or dirty work pending, the next delay is 5 seconds; otherwise it is the configured normal interval. The worker selects this catch-up delay only when the pass result is `Ok(())`. An error or max-runtime timeout takes the normal interval branch, so the 5-second cadence is not an error retry/backoff guarantee.

**FACT — full inventory and cursor persistence.**
- During a due full reconciliation, `load_or_create_code_index_queue` builds a complete `CodeIndexSnapshot` with `indexer::build_code_index_snapshot` when no reusable manifest exists. The manifest stores that snapshot, including its whole inventory and changed-path collection as referenced by this module, before it is processed in bounded batches.
- The persisted cursor tracks manifest version, snapshot ID, next changed-path index and completion. On version/snapshot mismatch, cursor position beyond the changed-path count, or inconsistent completion state, it resets to the beginning. In a full-reconcile batch, the cursor is atomically written after the indexer returns successfully.
- Inventory state persists last full-reconciliation time, last processed project code and skipped project roots after each pass. These persisted controls support restart continuation/rotation; they do not cap the size of the snapshot being created or retained.

**DERIVED — what the configured batch actually bounds.**
- `batch_files` bounds the number of consumed files/paths handed through the per-pass refresh loop. It does **not** bound the work or memory needed to enumerate/build the complete snapshot manifest before the first bounded batch is indexed.
- Therefore, an initial or periodic full reconciliation can retain a namespace-wide inventory whose cardinality grows with the project/namespace tree even when `batch_files` is small. Exact snapshot object memory, duplicated path/revision representations, peak RSS and interaction with embedder/native allocations are UNKNOWN because the snapshot builder/type and runtime were outside this file's assigned scope.
- In the incremental branch, consumed count is derived from `stats.files_indexed`; in the full-snapshot branch it is the explicit `consumed` value returned by the snapshot-batch indexer. Their equivalence for skipped, failed, isolated-large-file or partially consumed paths is not established in this module.
- Combined with the storage-helper findings above (unpaged namespace-wide hash/stale-document/point-ID Vec results and per-document symbol/chunk insert loops), the pipeline has separate count-bounded work scheduling but still lacks a demonstrated end-to-end byte/row/chunk/RSS cap.

**UNKNOWN / scope limits.**
- Full `CodeIndexSnapshot` field types, construction memory and duplicate representations; implementation-level file/chunk/vector limits inside the indexer; exact semantics of both consumed counters; config values currently deployed; real inventory sizes; document-size distribution; Qdrant request batching; DB/client buffering; process/native allocator RSS.
- Caller lifetime of the advisory-lock connection and actual cross-process leader behavior were not proven beyond the visible acquisition/retry helper.
- No caller source, tests, benchmark, configuration content, DB/SQL, runtime/service/process operation or production behavior was examined or executed. No source edit was made.

**Next engineering requirements (not authorization).**
1. Add an independent bounded inventory enumerator (deterministic pages or a disk-backed manifest builder) so full reconciliation does not require constructing an unbounded in-memory namespace snapshot before `batch_files` takes effect.
2. Define independent caps for file bytes, chunks/vectors per document, namespace enumeration rows, stale-document/point-ID result pages, serialized manifest bytes and concurrent document jobs; keep the file-count budget as a separate dimension.
3. Align and document the full-snapshot `consumed` count with incremental `stats.files_indexed`, particularly for excluded/failed/isolated-large inputs and cursor advancement.
4. On an authorized isolated lane, test restart/ambiguous cursor writes, namespace-scale inventories, large single files, fairness across dirty roots and peak RSS/CPU; prove the worker's actual advisory leadership across multiple processes.
   
These are design requirements only. No implementation, test/build/benchmark, DB/SQL, runtime or gate operation occurred; all remain NOT RUN / NOT AUTHORIZED under current gates.

## Architect source-only follow-up — CodeIndexSnapshot allocation and duplicate inventory retention (2026-11-05 01:20 MSK)

**Task / scope.** Same architect L3 task `AMAI-20261023-ea659cd5`. Focused read-only audit of the exact `CodeIndexSnapshot` type and `build_code_index_snapshot` function in `src/indexer.rs`, to resolve whether the complete inventory is merely serialized by maintenance or also represented in multiple in-memory collections before any per-pass file limit is applied. No caller, snapshot-batch consumer, test, DB/SQL, runtime or benchmark was inspected in this slice.

**Source identity.** 5,292 lines / 202,615 bytes; SHA-256 `1b17a661412642e3dd9fa58be046f143f3e65407c6709e53976c4f8794a861fa`; Git `M`. Pre/post fingerprints matched exactly. Exact source read ranges: `:385–:415` (snapshot type and source-revision type) and `:895–:986` (complete snapshot builder body). Exact READ lease under architect session `481108b9-11a7-45c1-bb8d-65ab0a56d8b1` was released after fingerprint recheck.

**FACT — snapshot representation.**
- `CodeIndexSnapshot` contains three whole-inventory collections: `relative_paths: Vec<String>`, `changed_paths: Vec<String>`, and `source_revisions: BTreeMap<String, CodeIndexSourceRevision>`.
- Every `CodeIndexSourceRevision` carries `size_bytes: u64` and a full `sha256: String`. Thus the source inventory has a path vector and a map with a second path-key representation plus one revision/hash record per file; changed files additionally appear in `changed_paths`.
- The builder obtains every existing namespace document hash through `list_namespace_document_hashes(...).await?.into_iter().collect::<BTreeMap<_, _>>()` before it enumerates and hashes current files.
- It calls `collect_files(&index_root, None, None)`, sorts the returned full path vector, and allocates `relative_paths` with capacity equal to the full file count plus an initially empty `changed_paths` vector and `source_revisions` map.
- It then hashes each file and pushes a cloned relative path into `relative_paths`, inserts a relative-path key plus size/hash into `source_revisions`, and for hash-mismatches pushes another relative-path value plus size into the changed tuple vector. Changed paths are sorted by file size then path and transformed into the final `Vec<String>`.
- The returned `CodeIndexSnapshot` therefore contains full relative-path and source-revision collections for the whole namespace, and a third collection for changed files. The builder has no page/cursor/file-count argument and does not apply maintenance `batch_files` while building the snapshot.

**DERIVED — memory boundary.**
- The maintenance finding above is now source-confirmed at the builder boundary: the 1–200 per-pass `batch_files` cap is downstream of complete inventory construction and cannot constrain peak inventory memory during `build_code_index_snapshot`.
- During the builder loop, the full filesystem path list, full existing-namespace hash map, growing full `relative_paths`, growing full `source_revisions`, and growing changed-path tuple vector coexist as local working sets. At return, the snapshot preserves the path vector, full revision map and changed-path vector. This is a concrete whole-inventory cardinality/duplicate-representation design exposure, not a measured byte/RSS result.
- Memory therefore scales with the total current file count plus existing namespace document count and changed-file count, with multiple path representations and per-file hash strings. A small `batch_files` only limits later indexing batches; it does not bound this snapshot-builder phase.

**UNKNOWN / scope limits.**
- Internal allocation and pagination behavior of `collect_files` and `hash_file_sha256`; filesystem path-length and file-count distributions; exact heap overhead, allocator high-water mark and peak RSS; DB client buffering used by `list_namespace_document_hashes`; serializer and manifest persistence peak memory; snapshot clone behavior in downstream consumers; deployed inventory scale and runtime outcomes.
- No byte budget, no bounded disk-backed builder and no streaming/paged inventory mechanism were proven in the inspected function. No caller or tests were read or run, and no DB/SQL/runtime/build/benchmark/proof was performed.

## Architect source-only follow-up — bounded snapshot batch consumer contract (2026-11-05 01:22 MSK)

**Task / scope.** Same architect L3 task AMAI-20261023-ea659cd5. Read-only inspection of index_project_snapshot_batch and its slot-aware implementation immediately following the snapshot builder, plus the first setup/root-validation lines of index_project_with_batch_limit included in the same bounded read. The deeper per-file/chunk indexing loop, callers, tests, DB/SQL and runtime were not read.

**Source identity.** src/indexer.rs: 5,292 lines / 202,615 bytes; SHA-256 1b17a661412642e3dd9fa58be046f143f3e65407c6709e53976c4f8794a861fa; Git M; pre/post unchanged. Exact read range :986–:1091. READ lease under architect session 481108b9-11a7-45c1-bb8d-65ab0a56d8b1 released after re-fingerprint.

**FACT.**
- The batch entrypoint rejects a zero max_files_per_pass, canonicalizes the requested root and checks snapshot root/project/namespace identity, and rejects a cursor larger than snapshot.changed_paths.len().
- It calls bounded_snapshot_batch_end on the complete changed-path vector, takes a slice &snapshot.changed_paths[start_index..end_index], computes pending/consumed counts and passes Some((snapshot, batch_paths, pending_after_batch)) by reference to index_project_with_batch_limit.
- The batch consumer does not clone the CodeIndexSnapshot in the inspected body. It bounds the selected path slice for the current invocation, while retaining/borrowing the complete snapshot object and its full collections.
- The maintenance layer persists the whole snapshot manifest and cursor between passes; this consumer therefore works from a whole-inventory snapshot rather than rebuilding or paging the canonical inventory in each batch.

**DERIVED.** Per-pass max_files_per_pass constrains how many changed paths the consumer selects for that invocation. It does not shrink the retained full snapshot or the already-created inventory collections identified in the preceding builder audit. The bounded batch and the unbounded inventory are separate memory dimensions. This inspection does not show a full deep-copy per batch; the visible handoff is by reference.

**UNKNOWN.** Whether downstream processing duplicates selected paths, clones source revisions, accumulates embeddings/chunks beyond this slice, or bounds work by bytes/chunks; how the complete snapshot is serialized/deserialized and retained across service restarts; peak RSS/allocator behavior; actual full-reconcile inventory cardinality; runtime throughput. The downstream function body was deliberately not read to preserve this exact scope.

**Next requirement (not authorization).** A future bounded design must keep an immutable, restartable source-revision manifest while paginating both inventory construction and per-batch dispatch. Avoid requiring the full snapshot object in memory for each pass; retain only a bounded page plus durable cursor/revision storage. Prove idempotent restart, stable ordering and changed-file consistency on an authorized isolated test lane. No implementation, tests/build/DB/SQL/benchmark/runtime/proof or gate operation occurred.

**Next engineering requirement (not authorization).** Replace the full in-memory multi-representation inventory construction with a bounded deterministic/disk-backed manifest strategy, or otherwise establish a defensible global file-count and byte ceiling before allocations. Avoid storing a duplicate full set of relative-path strings when the revision map or manifest can serve as the canonical iteration source; make changed-path membership/indexing bounded or externally sorted. Preserve immutable source-revision identity, deterministic size/path order, replay-safe cursor advancement and restart reconciliation. Only an approved isolated lane may benchmark namespace-scale inventories and record peak RSS/CPU; no implementation or proof is authorized under current gates.

This is a source-design finding only. It does not establish a deployed memory failure, OOM event or a production resource limit breach.

## Architect source-only follow-up — complete snapshot builder representation confirmed (2026-11-05 01:21 MSK)

**Task / scope.** Same architect L3 task `AMAI-20261023-ea659cd5`. A second, narrower one-file slice resolved the previously UNKNOWN `CodeIndexSnapshot` object representation and construction path in `src/indexer.rs`; only the snapshot type and `build_code_index_snapshot` body were read.

**Source identity.** 5,292 lines / 202,615 bytes; SHA-256 `1b17a661412642e3dd9fa58be046f143f3e65407c6709e53976c4f8794a861fa`; Git `M`; pre/post unchanged. Exact body ranges: :385–:415 and :895–:986. The attempted follow-on read of `hash_file_sha256` was blocked before acquiring a lease or reading source; it was not bypassed.

**FACT.** The snapshot type has three whole-inventory collections: `relative_paths: Vec<String>`, `changed_paths: Vec<String>`, and `source_revisions: BTreeMap<String, CodeIndexSourceRevision>`; every revision stores `size_bytes` and a SHA-256 `String`. The builder first collects every namespace document hash into a `BTreeMap`, then calls `collect_files(root, None, None)` and sorts the full path list. It reserves `relative_paths` to the full file count, then for every current file clones the relative path into that vector, inserts another path-keyed entry plus size/hash into `source_revisions`, and stores another path+size tuple for each changed file. Changed paths are sorted by size then path and moved into the final changed-path vector. No per-pass file limit/page/cursor parameter exists in this builder.

**DERIVED.** The maintenance `batch_files` limit is definitively downstream of full inventory construction. During the builder pass, existing DB hashes, the full filesystem path list/iterator, and growing path/revision/changed collections overlap. Returned snapshot retains a full path vector, a second full path-keyed revision map and an additional changed-path vector. This is an inventory-cardinality/duplicate-representation exposure independent of whether later processing is limited to 1–200 paths. It is not a measured peak-byte or RSS figure and does not prove a deployed OOM.

**UNKNOWN.** `collect_files` and `hash_file_sha256` internal buffering, path lengths, file distribution, exact heap overhead, DB-client buffering, serialization/manifest peak memory, downstream snapshot cloning, deployed namespace size and production RSS remain unobserved. No helper implementation was read after the tool blocked the attempted follow-on scope.

**Next design requirement (not authorization).** Use a bounded deterministic inventory enumerator/disk-backed manifest and a single canonical path representation where possible; preserve immutable source revisions, changed ordering, cursor replay and restart safety. Only an authorized isolated lane may measure peak memory/CPU. No source edit, test/build/DB/SQL/benchmark/runtime/proof or gate action occurred.

## Architect source-only follow-up — large-file isolation remains a single-file memory unit (2026-11-05 01:22 MSK)

**Task / scope.** Same architect L3 task AMAI-20261023-ea659cd5. Focused read-only review of bounded_snapshot_batch_end and the adjacent size-validation/read API signatures in src/indexer.rs, limited to the per-pass path-selection rule.

**Source identity.** 5,292 lines / 202,615 bytes; SHA-256 1b17a661412642e3dd9fa58be046f143f3e65407c6709e53976c4f8794a861fa; Git M; pre/post identical. Exact bounded read :2550–:2620; READ lease was released after fingerprint recheck.

**FACT.**
- The helper proposes at most max_files_per_pass changed paths, then walks that bounded window and checks each candidate with symlink_metadata. A path at or above LARGE_FILE_BATCH_THRESHOLD_BYTES at the head receives a one-path batch and sets isolated_large_file=true.
- If a large path occurs later in the proposed window, the helper returns only the preceding small-path prefix; the large path is first in the next pass and then receives a one-path batch. Thus a large file does not collapse or relabel the preceding small batch.
- The helper rejects absolute paths and parent-directory components before joining them to the canonical index root. Missing files are skipped from the size-isolation decision; other metadata errors fail the batch selection.
- The adjacent ensure_supported_source_size helper rejects a file whose size exceeds MAX_INDEXED_SOURCE_BYTES. The adjacent read_source_file API signature returns Result<Vec<u8>>; the body was not read.

**DERIVED.** The count budget isolates a large file from the other files in a pass but does not split that file into byte-sized sub-units. The file remains one full indexing unit for that pass. The separate MAX_INDEXED_SOURCE_BYTES check is a possible hard input-size ceiling, but its constant value and enforcement path relative to every call are outside this helper slice.

**UNKNOWN.** Numeric values of LARGE_FILE_BATCH_THRESHOLD_BYTES and MAX_INDEXED_SOURCE_BYTES; whether read_source_file allocates exactly file length or uses an intermediate streaming strategy before constructing Vec; all downstream chunk/embedding allocations; real large-file distribution and peak RSS.

**Next requirement (not authorization).** Treat file count, single-file bytes, per-file chunk/embedding bytes and process RSS as separate budgets. If a single file can approach the supported source-size maximum, isolate it for fairness but also require a bounded streaming/chunking strategy and memory ceiling within that file. No implementation, test/build/DB/SQL/benchmark/runtime/proof or gate change occurred.

## Architect source-only follow-up — working-tree code-index schedule configuration (2026-11-05 01:28 MSK)

**Task / scope.** Same architect L3 task AMAI-20261023-ea659cd5. Read-only inspection of config/code_index_maintenance.toml only, to distinguish configured file-count/cadence values from source validation ranges. No config loader/caller, legacy maintenance config, running process or deployed environment was inspected.

**Config identity.** 13 lines / 767 bytes; SHA-256 50384b6fb5407978d61fbab275efce6d64092b3bbbdc292613e7d03f23e6d7da; Git status `??` (untracked working-tree file). The exact config READ lease under architect session 481108b9-11a7-45c1-bb8d-65ab0a56d8b1 was released after read.

**FACT — current working-tree values.** `batch_files = 5`; `full_reconcile_interval_seconds = 21600` (6 hours); `watch_poll_seconds = 60`. The adjacent config comment says files >=512 KiB receive a dedicated pass, aligned with the tree-sitter analysis budget. `[allowed_symlink_roots]` is empty.

**DERIVED — intended operating profile.** The checked-in source's validation permits batch_files 1–200, while this untracked working-tree config currently requests five files per pass. The intended local cadence is a six-hour full reconcile with 60-second watch polling; a >=512 KiB single file is described as isolated into its own pass. These settings do not place a byte/RSS cap on the prebuilt CodeIndexSnapshot or on an individual file's processing allocation.

**UNKNOWN / critical provenance.** Because the config file is untracked, this is not proof of a committed/default/release configuration. The code loader path, current deployed config value, whether a running process loaded this file, and the numeric value of the source LARGE_FILE_BATCH_THRESHOLD_BYTES constant were not read or verified. The comment's 512 KiB cannot be promoted to a source-constant or production fact.

**Next requirement (not authorization).** Before claiming a release profile, verify the exact config loader and packaged config in a clean isolated build/target after STOP clearance; compare the process-loaded values to this working-tree file. Until then record `batch_files=5 / reconcile=6h / watch=60s` strictly as local untracked-config evidence. No config edit, test/build/DB/runtime/process/benchmark/proof or release occurred.

## Architect source-only follow-up — per-file read allocation guard and full Vec materialization (2026-11-05 01:38 MSK)

**Task / scope.** Same architect L3 task AMAI-20261023-ea659cd5. Read-only inspection of the source-size constant and the exact `ensure_supported_source_size` / `read_source_file` bodies in `src/indexer.rs`. No caller, parser, embedding path, worker concurrency, hash helper body, test, runtime or deployment evidence was inspected.

**Source identity / read ledger.** Source remained 5,292 lines / 202,615 bytes, SHA-256 `1b17a661412642e3dd9fa58be046f143f3e65407c6709e53976c4f8794a861fa`, Git `M`; the post-read fingerprint matches the architect's preceding L3 baseline. Exact source body examined: `:35` (constant) and `:2608–:2636` (two helper bodies). The bounded read also returned only the adjacent `analyze_file` signature context `:2638–:2644`; its body was not read. Locator-only search identified `hash_file_sha256` at `:3426`; its body was not opened. The exact-path READ lease was acquired for this architect session and released after the read. No source mutation occurred.

**FACT.**
- `MAX_INDEXED_SOURCE_BYTES: u64 = i32::MAX as u64`, i.e. 2,147,483,647 bytes (just under 2 GiB).
- `ensure_supported_source_size` rejects only when the supplied byte count is greater than that ceiling.
- `read_source_file` opens the file asynchronously, checks metadata length before reading, then reads through a fixed 64 KiB buffer. For each chunk it computes the cumulative `Vec` length, checks the same ceiling again, appends the bytes to an in-memory `Vec<u8>`, yields to the Tokio scheduler, and ultimately returns the complete vector.
- Therefore chunked file I/O is **not** an end-to-end streaming/constant-memory API: this function retains the full source payload in the returned `Vec<u8>`. The second size check also constrains a file that grows beyond the accepted ceiling after the initial metadata check.

**DERIVED.**
- The signed-32-bit source-span compatibility ceiling is a maximum admissible input size, not a safe working-memory target or a small resource budget. A single isolated large-file pass can still materialize almost 2 GiB of source bytes before downstream analysis.
- A 64 KiB read buffer limits each I/O operation, not total retained bytes. `yield_now` provides cooperative scheduling but does not release the accumulated vector or cap aggregate memory.
- This closes the earlier UNKNOWN about whether `read_source_file` streams its complete payload: it does not. It strengthens the distinction between file-count fairness, per-file input bytes, and process-wide in-flight memory.

**UNKNOWN / not claimed.** Exact `Vec` capacity growth and allocator peak during reallocation; downstream `analyze_file` parsing/chunk/embedding allocations; whether any caller duplicates or retains the vector; active file-worker concurrency; aggregate in-flight byte limit; production file-size distribution and RSS; deployed configuration and runtime behavior. The `hash_file_sha256` body and all tests remain unread/unrun. No measured peak-memory claim is made.

**Next design/proof requirement (not authorization).** Treat the 2 GiB compatibility ceiling as an upper validation boundary only. A safe design needs a substantially lower policy limit or a truly bounded streaming/chunked per-file path, plus an aggregate in-flight byte budget across concurrent workers; file-count batch limits alone cannot supply either. The proof plan must independently exercise a near-policy-limit file, concurrent large files, allocation/RSS bounds, growth during read, and restart/retry behavior in an authorized isolated gate. No source edit, test/build/DB/SQL/benchmark/runtime/process/service/network/proof or gate transition occurred.

## Runtime root-cause investigation and source hardening — 2026-11-05

### Live evidence (read-only)

- The active user service process is PID 9153 and its executable resolves to /home/art/.local/share/amai/releases/20261024-020905-140d5721c19f/amai; it is an older 2026-10-24 release, not the current source tree.
- At observation, RSS was 14,953,456 KiB; smaps_rollup reported 14,929,620 KiB anonymous private dirty memory. The process had been alive for about 23 hours and was using about 136% CPU.
- The service cgroup CPU quota is 300% (three CPU equivalents), while the host process affinity exposes 24 CPUs. A local Rust probe returned 24 in the host shell and 3 in a transient user scope with the same 300% CPUQuota; the maintenance service cgroup reports the same cpu.max ratio. This confirms Rust available_parallelism is quota-aware in an equivalent scope, so the earlier hypothesis that the old binary requested 24 ONNX threads is withdrawn; its exact in-process value was not sampled.
- The deployed environment selects AMI_CODE_EMBED_MODEL=jina_base_code. FastEmbed 5.13.0 uses Rust available_parallelism() for ONNX intra-op threads, likely yielding 3 under the service quota. The new default of 2 leaves one CPU equivalent for other maintenance work. The main memory-pressure mitigation is reducing the former 64-KiB / up-to-20-chunk effective batch to at most 4 chunks and 16 KiB of text per inference. The 17.6-GiB high-water RSS and repeated 1,800-second timeouts are directly observed; attribution of all RSS to ONNX remains unproven.
- The automatic code-index job had reached 67 consecutive 1,800-second timeouts and its last successful completion was 2026-10-30. The new binary now logs the exact active bottleneck: bug_bounty/continuity first changed path `evidence/avito-payments/20260326-delivery-helper-item-binding-candidate/artifacts/cross_account_ivan_current_replay_rerun60.json`, 2,919,325 bytes, 65,799 lines and 3,643 chunks. The former 64-KiB byte budget could admit a large ONNX batch of many short chunks; the new 4-chunk / 16-KiB cap keeps each call small. A separate bug_bounty/default queue also contains a 639,658-byte / 12,000-line evidence JSON, but that was not the file observed in the new runtime progress log. Active runtime config remains AMI_CHUNK_MAX_BYTES=3200, AMI_FALLBACK_CHUNK_LINES=120 and AMI_FALLBACK_CHUNK_OVERLAP_LINES=20.
- The Hermes snapshot contains 7,519 changed paths and its persisted cursor remains at index 1,676; its next file is about 2.3 KiB and its largest existing file is about 1.31 MiB. The new runtime has confirmed the actual long-running file in bug_bounty/continuity rather than the small Hermes cursor file.
- The host-wide edge-cache SQLite file is about 6.8 GiB, but its current cached_documents rows contain about 13 MiB of source text. Most allocated pages belong to context-pack cache tables. No evidence from this inspection attributes the maintenance process's 14.9-GiB anonymous allocation to that SQLite file; keep it as a separate storage-retention issue, not the indexer's proven root cause.

### Corrective source changes made in this workline

- Added AMI_EMBEDDING_INTRA_THREADS, defaulting to 2 and accepting only values 1–8. This is deliberately below the observed three-CPU service quota by default, leaving capacity for PostgreSQL, Qdrant and other maintenance work.
- Added an explicit with_intra_threads option to the local FastEmbed 5.13.0 source fork and routed every Amai TextEmbedding::try_new callsite (code indexing, semantic query embedding, skill/query embedding and memory embedding) through the configured thread budget. Reranker and sparse option destructuring remains source-compatible and retains its prior default unless explicitly configured.
- Registered the vendored FastEmbed source as a local Cargo patch so the project can maintain the narrowly scoped API extension without editing a Cargo directory-source package in place. Cargo.lock now records that path override.
- Reduced per-inference embedding batches to at most 4 chunks and 16 KiB of text (from the former 64-KiB byte ceiling, which effectively allowed about 20 chunks with the live 3.2-KiB chunk limit). Extracted bounded_embedding_batch_end and added regression coverage for count-limited, byte-limited and maximum-size batches.
- Removed a second avoidable memory peak in chunk splitting: oversized AST/token chunks no longer clone the entire parent ChunkBlueprint string before replacing it with a slice. A constructor now copies scalar offsets, clones only small metadata, and owns just the bounded part text; regression coverage also checks metadata preservation.
- Added configuration unit coverage for the default, accepted range and rejected values.

### Validation and limits

- cargo check --locked --tests --bin amai: PASS after the local FastEmbed patch and the above changes.
- A temporary local Jina v2 base-code inference probe completed 8 inputs / 8 vectors (768 dimensions) in 3,918 ms with 2 intra-op threads inside a transient 300% CPUQuota / 4-GiB MemoryMax scope. This is a bounded model/batch smoke only; it does not prove full-repository indexing or measure the production service's peak RSS. The temporary probe source was removed.
- Rustfmt check for the changed Rust sources: PASS.
- git diff --check for the scoped changes: PASS.
- Six targeted pure unit tests PASS through the owner-authorized scripts/test_local_indexer_unit.sh route. The script runs only a fixed allowlist from /tmp with env -i, Cargo offline, no DB/service credentials, and an 8-GiB cgroup memory cap. The full test suite was NOT run. The canonical proof manifest remains empty; no canonical runner, integration proof or service-backed test was executed.
- A limited owner-authorized release was built and current switched to `/home/art/.local/share/amai/releases/20261105-155258-eb4edb8d668b` (fingerprint `eb4edb8d668b`, git HEAD `bdc029e34`, binary SHA-256 `60776902817609f546a093e3d8aeb37f29e4f9be6eb800ea90af756fc20a13db`). VERSION records test_scope `owner-authorized-local-indexer-unit-only`; six pure local tests and the new binary MCP tools/list smoke (21 tools) passed. `amai-observe` is active on the new binary and its root endpoint returns HTTP 200; `/healthz` still reports `down` (critical=1, unknown=3, intermittent stale snapshot), a separate observe-health issue not yet diagnosed.
- `amai-maintenance` is now active on the new release as PID 2756792. The old PID 9153 did not stop within TimeoutStopSec=15 minutes and systemd killed it; the new process started automatically from the switched current pointer. Worker, filesystem-observer and code-index job states all report PID 2756792, status running, fresh timestamps and zero consecutive failures. The active 3,643-chunk evidence file has advanced to 544/3,643 chunks (136 bounded batches) in about four minutes; the persisted queue cursor remains at 0 until the whole file is published. New maintenance RSS is about 1.02 GiB so far, compared with the old process high-water mark of about 18 GiB. The 1,800-second pass limit has not yet been exercised by this new run; completion and durable cursor advancement are still pending.
- The per-document memory envelope remains unbounded: the source compatibility limit is still nearly 2 GiB, all chunks and embeddings for one document are retained until publication, and there is no process-wide aggregate in-flight byte admission control. The new smaller inference batch and thread budget reduce peak pressure but do not solve that separate correctness gap.
- The worktree remains broadly dirty (hundreds of entries); the deployed release therefore represents the exact fingerprinted source snapshot above, not a clean isolated patch. Do not fold later unrelated edits into another release without a fresh fingerprint, local unit run and release gate. Immediate next step is to let the active file finish, verify its persisted cursor advances, and monitor whether the job completes before the 1,800-second deadline. The separate per-document and process-wide aggregate memory budgets remain unresolved.

## Architect follow-up — analyze_file retains complete source text (2026-11-05 01:40 MSK)

Same L3 task AMAI-20261023-ea659cd5. Exact read: `src/indexer.rs:2639–2748`, function body only. Source fingerprint after read: 5,292 lines / 202,615 bytes / SHA-256 `1b17a661412642e3dd9fa58be046f143f3e65407c6709e53976c4f8794a861fa`, Git `M`, matching the preceding L3 baseline. READ lease released; no source mutation.

**FACT.** `analyze_file` receives the full `Vec<u8>` from `read_source_file`, computes the digest by borrowing it, then converts it to `String`. Valid UTF-8 consumes the vector into the string. Invalid UTF-8 uses an owned lossy conversion, during which the original error still owns the bytes. The complete `content` string is passed to parser/fallback analysis and retained in the returned `AnalyzedFile` alongside structures, imports/exports, diagnostics, metrics, symbols and chunk blueprints. For a large file, this function selects fallback analysis when the tree-sitter predicate is false; that selection is not a whole-file memory cap.

**DERIVED.** The source text and derived analysis collections coexist during analysis and in the returned object. Invalid UTF-8 can transiently hold original bytes and the replacement string together. Thus single-file isolation and skipping a full syntax tree do not bound the analyzed-file memory unit.

**UNKNOWN.** Caller retention/concurrency; downstream clones and lifetime of `content`; parser/fallback allocation; exact syntax-tree threshold; token/chunk expansion; embeddings; allocator and RSS peaks; production file sizes. No measured memory claim is made.

**Next requirement (not authorization).** Trace the downstream ownership contract to determine whether `content` can be released after parsing. Otherwise include it plus derived collections in per-file and aggregate in-flight byte budgets. Prove valid/invalid UTF-8, fallback/parser selection and concurrent large files only in an authorized isolated gate. No code/test/build/DB/SQL/runtime/benchmark/proof/gate action occurred.




## External-agent continuation checkpoint — 2026-11-05 17:33 MSK

No project bootstrap/switch, TaskCtl claim, production DB mutation, Qdrant mutation, service restart, or release/deployment was performed in this continuation. Existing workspace `ws_46a344845b` was reused. The worktree is broadly dirty; only scoped status was inspected and no source files were modified in this checkpoint.

### Runtime observation

- `amai-maintenance.service` remains active/running, MainPID 2756792, executable `/home/art/.local/share/amai/current/amai maintenance serve`.
- A large `bug_bounty/continuity` Avito evidence JSON completed: 1,430/1,430 chunks and vectors, elapsed 531,929 ms (~8m52s). The batch reported 23 pending changed files for that scope.
- The next `chimera/continuity` batch completed 5 files / 61 chunks / 61 vectors in 12,486 ms; the pass reported 495 pending changed files. It also reported `roots_skipped=2`, `scopes_failed=0`, and budget exhaustion, so catch-up continues automatically.
- A subsequent large Avito evidence file in `bug_bounty/continuity` completed 1,432/1,432 chunks and vectors in 550,376 ms (~9m10s); that pass reported 22 pending changed files, `roots_skipped=2`, `scopes_failed=0`, and budget exhaustion. At the latest sample: process RSS 1,085,976 KiB (~1.04 GiB), cgroup `memory.current` 3,590,066,176 bytes (~3.34 GiB), `memory.peak` 3,893,104,640 bytes (~3.63 GiB). The service remains active and the job failure counter is zero. These are point-in-time observations, not a long-duration memory proof.
- The active manifests currently show 6,369 pending changed paths across `amai/default` (54), `bug_bounty/continuity` (22), `chimera/continuity` (490), and `hermes-agent/default` (5,803). This is a live backlog snapshot, not a completion estimate.
- The checkpoint file itself is indexed by `amai/default` at changed-path position 50 of 59. The current persisted snapshot captured its previous revision (132,810 bytes) while the working file is now 138,677 bytes; the cursor was at 5 when checked. When that path is reached, the source-revision guard is expected to invalidate this snapshot and trigger a fresh one. This is fail-closed/retry behavior, not a publication of stale contents. Avoid further edits to this checkpoint until that retry has completed.

### Test and static-validation results

- `scripts/test_local_indexer_unit.sh`: PASS; all six fixed-allowlist pure embedding/budget tests. It uses env isolation, Cargo offline, a temporary HOME, and a bounded transient systemd scope.
- Weighted memory admission: 2/2 PASS (permit scaling/cap and concurrent serialization).
- Additional pure tests: cleanup-marker persistence/idempotent removal; snapshot metadata hard ceiling; per-file source-size rejection; streaming SHA-256 parity; persisted snapshot path-safety; Qdrant scroll cursor monotonicity; scroll point regression/duplicate guard; scroll-page continuation guard; large-file single-file batch/cursor behavior. All 9 PASS.
- `rustfmt --check` on the scoped Rust files: PASS.
- `cargo check --offline --locked --tests --bin amai`: PASS. Three existing warnings remain (one unused import, two dead-code warnings).
- Scoped `git diff --check`: PASS.
- The scoped Qdrant/PostgreSQL hydration test remains ignored because it requires a disposable PostgreSQL database named `amai_test`; the durable cleanup replay integration test also requires disposable PostgreSQL plus local Qdrant. Neither was run. No test was pointed at production DB/Qdrant.
- The test commands above amount to 23 successful test executions across the fixed allowlist and selected pure filters; they are not a substitute for the full integration/fault-injection suite.

### Remaining engineering gaps confirmed in current source

- The current snapshot builder now has explicit fail-closed ceilings: 100,000 files and 64 MiB estimated metadata. It hashes and compares DB revisions in batches of 128. However, it still retains the complete `source_revisions: BTreeMap` and `changed_paths: Vec` in memory; the per-pass `batch_files` limit is downstream. Thus the previous unbounded-growth risk is now capped, but the requested disk-backed/paginated inventory is NOT implemented. Do not describe the snapshot as disk-backed or constant-memory.
- The source read policy is now 64 MiB per file, far below the former signed-32-bit/near-2-GiB ceiling. The full source and derived analysis are still materialized for one file; this is a policy ceiling, not true streaming parsing.
- Process-wide weighted admission reserves up to a 256 MiB aggregate budget using 64 KiB permits and a 4x source-size estimate, held through publication. Per-document limits reject more than 16,384 chunks or more than 64 MiB estimated float vectors. These bounds have pure unit coverage, but real concurrent RSS calibration and the adequacy of the 4x estimate remain unproven.
- Durable Qdrant cleanup marker serialization has a pure persistence/idempotence test. Actual replay under DB outage, Qdrant delete failure, process interruption and concurrent advisory-lock contention remains unproven until the isolated PostgreSQL/Qdrant fixture is authorized and available.
- Full-repository catch-up is still running and has not completed. Read-only `amai project list` confirmed the skipped active roots: `audit_repro_20260709` -> `/home/art/audit_repro_20260709` and `proof_restore_pack_enrichment_1783879766553834021` -> `/home/art/amai-proof-workspaces/restore-pack-enrichment.tG4TvF`. Both registered paths are absent on disk; a separate `state/continuity-imports/proof_restore_pack_enrichment_1783879766553834021` folder contains only a `live-handoff.md` artifact and is not the registered project root. No DB metadata/status was changed. `last_full_reconciliation_epoch_ms` remains null, so full reconciliation cannot be certified while these active roots remain unavailable. The current catch-up is budget-limited by design.
- Worktree contains extensive unrelated dirty/untracked content. No clean patch extraction/release was attempted. No production deployment or DB schema migration was performed.

### Next actions

1. Continue read-only runtime monitoring until current catch-up scopes advance; resolve the two missing registered roots only after determining whether the projects should be restored or explicitly excluded from automatic indexing. Do not silently change their DB status/metadata.
2. Determine whether the canonical proof-runner trust profile and disposable `amai_test` + local Qdrant fixture can be enabled through the documented owner-authorized path. Do not bypass missing trust keys or run DB tests with ambient production credentials.
3. Add or design a disk-backed, restartable inventory manifest to eliminate full in-memory duplicate path/revision structures while preserving stable size/path order and cursor replay. Current 100k/64-MiB guard is a safe stopgap, not final architecture.
4. Measure realistic concurrent large-file memory against the 256-MiB reservation model and tune conservatively; inspect Qdrant client request buffering and PostgreSQL publication overlap.
5. Run isolated cleanup/hydration fault-injection and schema/query-plan tests; validate stale-vector cleanup, duplicate-ID behavior, marker replay and crash recovery.
6. Reconcile the dirty tree and obtain a clean, fingerprinted release candidate only after test/proof gates pass. Production DB mutation, service restart, migration or release still requires a separate explicit approval.

## Additional correctness defects found during the 17:56 MSK continuation

### Derived Edge Cache can remain stale after canonical publication

Direct source inspection confirms that `index_project_file_under_lock` commits the PostgreSQL document/chunks and completes the Qdrant path before calling `edge_cache::upsert_document(...)?`. If the Edge Cache upsert fails, the function returns an error after canonical publication. On the next indexing pass, the matching PostgreSQL `file_sha256` causes the source to be hash-skipped, so the Edge Cache upsert is not retried. The same source audit in `amai-workbench/notes/FINDINGS.md` independently flags this exact failure mode.

The Edge Cache operation itself is non-atomic: `cached_documents` and FTS rows are deleted/inserted separately, while the snippet sidecar is written between them. A sidecar or FTS failure can leave the SQLite tables inconsistent. `delete_document` likewise removes the two SQL rows before deleting the sidecar. This is derived-cache inconsistency, not proof of canonical PostgreSQL loss.

Required repair before calling indexing ideal:
- Persist a durable per-document Edge Cache repair intent before canonical publication, scoped by project UUID, namespace UUID, document UUID/path and cache identity; fsync file and queue directory.
- Replay under the same document advisory lock from the current canonical PostgreSQL document state (upsert if it exists; delete if it does not), then remove/fsync the intent only after successful read-back.
- Make the SQLite document + FTS update one transaction. Treat snippet sidecars as rebuildable derived data: publish atomically and ensure a sidecar failure cannot leave SQL tables half-updated or falsely acknowledge repair.
- Add fault injection at intent persistence, PG before/after commit, Qdrant staged-upsert/cleanup, SQLite transaction, sidecar publish, process cancellation and replay concurrency. Verify idempotence and exact canonical/cache read-back.

### Stale Qdrant points can reduce semantic recall despite safe PostgreSQL hydration

`search_namespace_points` filters Qdrant by project and namespace, then asks for exactly the requested `limit`. PostgreSQL hydration rejects stale point IDs, but the router does not replenish candidates when some of the returned top-K points fail hydration. Therefore stale unreferenced points can occupy top-K slots and cause fewer than `limit` valid results even though stale content is not returned.

Required repair before calling semantic indexing ideal:
- Prefer a generation-aware active-point filter that is updated atomically with canonical publication, or implement bounded adaptive overfetch/retry until enough hydrated hits are found or a documented ceiling is reached.
- Add an isolated Qdrant/PostgreSQL test with stale points ranked above live points and assert the requested number of valid hits is replenished, while preserving exact project/namespace/document/hash hydration and fail-closed ambiguity behavior.
- Measure stale-point ratio and cleanup lag; do not infer recall correctness from the absence of cross-scope leakage.

### Catch-up throughput is bounded by a global five-file budget

At 17:56 MSK the current manifests showed 6,348 pending changed paths: `amai/default` 44, `bug_bounty/continuity` 21, `chimera/continuity` 485, and `hermes-agent/default` 5,798. The current scheduler uses `batch_files=5` as a global budget across all eligible roots, with 60-second scheduling and round-robin project rotation. The large-file isolation rule intentionally consumes the whole pass for one large document. This is fair and bounded, but it makes initial catch-up slow; it must be capacity-planned and tuned from measured per-scope throughput, not silently treated as completion.

Do not change the live service configuration or restart the service in the middle of a large-file publication. Evaluate a conservative batch increase in a separate release candidate after measuring CPU, RSS, memory.events, cgroup throttling and per-file latency. Preserve round-robin fairness and the one-large-file isolation invariant.

### Owner-required missing roots remain a hard global-completion blocker

The owner-history constraint in `amai-workbench/notes/FINDINGS.md` explicitly requires all four named registrations to remain active; no deletion, unregister, deactivation, rebinding or hiding is permitted. The current two unavailable roots therefore cannot be silently excluded. The exact historical proof-restore project code is timestamp-generated and its source root is absent; the `audit_repro_20260709` public GitHub lookup previously returned 404 and no local source copy was found in the searched mounted user-data roots. A globally complete reconciliation remains impossible until the original source roots are recovered or the owner makes an explicit, evidence-based disposition. Empty placeholder repositories are forbidden because they would falsely imply full source coverage.

## Live continuation — 2026-11-05 18:09 MSK

- The six-test owner-authorized local route was rerun in this continuation: PASS, 6/6.
- The production service successfully published another large Avito web evidence file in `bug_bounty/continuity`: 1,433/1,433 chunks/vectors, ~539 seconds. Then `chimera/continuity` advanced five files / 44 chunks and `hermes-agent/default` advanced five files / 19 chunks.
- The `amai/default` queue then encountered a real concurrent-source mutation: `src/postgres/postgres_index_maintenance.rs` changed from snapshot size 21,343 / SHA `fe1e6507...` to observed size 20,991 / SHA `6f5c89de...`. The file mtime is 17:47:22 MSK; this continuation did not edit it. The indexer detected the mismatch, invalidated the stale manifest/cursor, retained the prior canonical index where possible, and marked the job degraded with `consecutive_failures=1`. This is a fail-closed result, not a successful batch.
- Automatic retry then resumed. At 18:09:13 MSK a new Avito file in `bug_bounty/continuity` was at 244/1,432 chunks; the retry job remained running. The service did not require a manual restart. The failure counter will only be considered recovered after a subsequent pass finishes successfully.
- Latest point sample: service PID 2756792, elapsed ~2h00m48s, RSS ~1.05 GiB, cgroup current ~2.83 GiB, peak ~3.63 GiB. These are live-process samples, not an extended soak proof.
- The active release remains `20261105-155258-eb4edb8d668b`, built 15:52:58 MSK from Git HEAD `bdc029e34`, test scope `owner-authorized-local-indexer-unit-only`. Current dirty source edits are not deployed. The runtime observations must not be represented as proof that every current worktree change is running in production.
- Current code-index correctness gaps added above (Edge Cache durable repair/atomicity and Qdrant stale-top-K recall) are source-inspection findings and are not fixed yet. No source code was changed in this continuation. No DB/Qdrant mutation, service restart, deployment, or registry mutation occurred.

## External-agent continuation checkpoint — 2026-11-05 18:21 MSK

### Runtime and catch-up

- The prior maintenance process (PID 2756792) received SIGINT/stop at 18:17:06 MSK while indexing; it completed the active bounded batch (`amai/default`, 5 files / 234 chunks / 234 vectors, 76,004 ms) and systemd reported it stopped at 18:18:13. A new process PID 3153626 started at 18:18:13. The initiator of that stop/restart is unknown; it was not initiated by this external-agent turn.
- New process is active/running. At 18:20:31 its RSS was ~1.16 GiB; cgroup current ~1.12 GiB and peak ~1.12 GiB. The new process's automatic-code-index job state reports `consecutive_failures=0`, `last_error=null`.
- New process is indexing another large Avito evidence JSON (`fresh_additem_title_exact_period.json`), 328/1,435 chunks at 18:20:31. Progress is continuous at roughly 3 chunks/s, with embedding requests around 12–13 KiB. This file is not yet complete; do not count it as published.
- The latest cursor snapshot at 18:20:31 showed 6,322 pending changed paths: `amai/default` 40, `bug_bounty/continuity` 19, `chimera/continuity` 475, `hermes-agent/default` 5,788. The two unavailable registered roots remain skipped. Last completed passes reported `scopes_failed=0`, `roots_skipped=2`, and budget exhaustion.
- The process was restarted after `config/code_index_maintenance.toml` had been changed to `batch_files=10` (SHA-256 `24c44257f4e0379bfa75660d6a0cbad9d85e00bd489d9a40996e9c2bf5952fef`). The new process therefore loads the new setting. **Not yet runtime-proven:** its current Avito file is intentionally a one-file large-file batch; verify the next ordinary scope batch reports up to 10 files before claiming the increased budget is active. Do not interrupt the active large-file batch.

### Additional validation in this continuation

- Seven more targeted pure tests passed: inventory-state migration, round-robin project rotation, bounded catch-up retry policy, cleanup-marker persistence/idempotent removal, concurrent weighted-memory admission, streaming SHA-256 parity, and large-file isolation from ordinary incremental batches.
- The schedule-bound test for `batch_files` passed after changing the config to 10. Together with the previously recorded 23 successful executions, the current targeted pure-test execution count is 31 successful runs. These are not DB/Qdrant integration or fault-injection tests.
- Scoped rustfmt check, `cargo check --offline --locked --tests --bin amai`, `git diff --check`, and the six-test isolated local indexer script passed in this continuation. No production PostgreSQL/Qdrant mutation, schema migration, or release deployment was performed.

### Remaining blockers (unchanged)

- Full catch-up is incomplete; pending changed paths remain above 6,000.
- Two owner-required active project roots remain absent on disk. Owner history requires all four registrations to remain active; do not deactivate, unregister, rebind, or create empty placeholder roots. Restoration remains subject to the project G1/network/filesystem authorization boundary.
- The in-memory snapshot still retains bounded full path/revision structures (100,000 files / 64 MiB metadata guard); it is not disk-backed.
- Whole-file parsing and document-sized embeddings/publication still coexist within the 64 MiB per-file and weighted aggregate admission policy; true streaming document publication is not implemented.
- Edge Cache repair after canonical publication failure and stale-Qdrant top-K recall replenishment remain source-inspection defects requiring scoped design, tests, and implementation.
- Disposable PostgreSQL `amai_test` plus local Qdrant are not configured; hydration and cleanup replay fault-injection tests remain unrun. Worktree is broadly dirty with unrelated concurrent changes; do not reset/clean/stash or make broad edits.

**Boundary:** this checkpoint records read-only production observation and owner-authorized local tests plus one scoped config edit. It does not claim ideal/complete indexing, full reconciliation, integration correctness, or production release.

## Runtime verification of larger incremental batches — 2026-11-05 18:28 MSK

- The new maintenance process PID 3153626, started at 18:18:13 MSK, completed the large Avito evidence file `fresh_additem_title_exact_period.json`: 1,435/1,435 chunks and vectors, 534,925 ms (~8m55s). The immediately following ordinary batches prove the new `batch_files=10` setting is active: `chimera/continuity` indexed 10 files / 102 chunks / 102 vectors in 24,924 ms; `hermes-agent/default` indexed 10 files / 74 chunks / 74 vectors in 14,255 ms. Both passes completed successfully with `scopes_failed=0`, `roots_skipped=2`, and budget exhaustion as expected while catch-up remains.
- At 18:28 MSK the cursor snapshot showed 6,301 pending changed paths: `amai/default` 40, `bug_bounty/continuity` 18, `chimera/continuity` 465, `hermes-agent/default` 5,778. The count fell from 6,322 at 18:20:31 to 6,301; the current cursor advanced, but this is still a large backlog and not a completion claim.
- Process RSS ~1.19 GiB; cgroup current ~1.15 GiB; cgroup peak ~1.16 GiB. The job state is `running`, `consecutive_failures=0`, `last_error=null`. This is a short post-restart sample, not a long-duration soak proof.
- The 10-file batch setting therefore has runtime confirmation. Large-file isolation still holds: the 1,435-chunk Avito document consumed its own batch and was published before the next 10-file ordinary batches.
- Read-only search of `/home/art/sysadmin-backup`, `/home/art/backups`, `/srv`, and mounted data found no matching source directories or archives for the two missing registered roots. Existing database dump files are not being treated as source repositories and were not opened/restored. Owner history still forbids unregistering/deactivating/hiding the registrations or creating empty placeholders. Their source recovery remains unresolved.
- Edge Cache source review was deepened: `edge_cache::upsert_document` deletes/reinserts `cached_documents` and FTS rows without a SQLite transaction, writes the snippet sidecar between those operations, and can return after canonical PostgreSQL publication. `get_cached_document_snippet_by_path` reads the sidecar before checking whether a canonical Edge Cache row exists. Thus SQL/FTS partial updates, stale sidecar precedence, and an unchanged-source hash skip preventing repair are concrete source-level correctness risks. No source edit was made; the next implementation needs transactional SQL, SQL-authoritative snippet reads, and a durable retry/outbox or equivalent reconciliation for canonical-postgres-to-edge-cache repair.
- No DB/Qdrant mutation, schema migration, source-code edit, release build or deployment was performed. The worktree remains broadly dirty; unrelated changes were preserved.

## Edge Cache atomicity repair — source patch and isolated proof — 2026-11-05 18:31 MSK

### Changes made

- `src/edge_cache.rs::upsert_document` now updates `cached_documents` and `cached_documents_fts` inside one SQLite transaction. A failure at any SQL step rolls back both tables. The snippet sidecar is written only after commit and is best-effort; a sidecar failure no longer turns a committed SQL update into a reported failed upsert.
- `src/edge_cache.rs::delete_document` now removes FTS and canonical cache rows in one SQLite transaction. Sidecar removal happens after commit and is best-effort.
- `get_cached_document_snippet_by_path` now checks for the canonical SQLite row first. It returns no result if the row is absent, regardless of a leftover sidecar. A sidecar is used only when its bytes exactly match the current canonical SQLite preview; stale, malformed or unreadable sidecars fall back to the SQLite preview.
- Added three pure SQLite regression tests: failed upsert rolls back both canonical and FTS tables; failed delete rolls back both tables and stale sidecars cannot resurrect a deleted document; sidecar write failure does not fail a committed SQL cache update.
- Extended `scripts/test_local_indexer_unit.sh` fixed allowlist to include the Edge Cache pure tests. The isolated local suite passed 9/9 (the original six indexer checks plus three new Edge Cache checks). `rustfmt --check`, `cargo check --offline --locked --tests --bin amai`, and scoped `git diff --check` passed. Three pre-existing warnings remain: one unused import and two dead-code warnings.

### Important remaining gap

This patch fixes SQLite/FTS partial writes and stale-sidecar precedence, but it does **not** yet guarantee repair when the canonical PostgreSQL document commit succeeds and the subsequent SQLite transaction itself fails. The indexer returns an error after the PG commit; the next unchanged-source hash pass can skip the file, so the Edge Cache row may remain stale indefinitely. A durable repair outbox/marker replay (or an equivalent explicit reconciliation that reads the canonical PostgreSQL document) is still required. Do not claim the PG-to-Edge-Cache consistency path is complete.

### Safety and rollout boundary

- These are dirty-worktree source edits only. The active production binary remains the previously built release; no release build or deployment occurred. The running service therefore does not yet execute this Edge Cache patch.
- No production SQLite, PostgreSQL, Qdrant, schema, service or project-registry mutation was performed. The test fixture uses a unique temporary SQLite file and is run through the environment-isolated local unit-test script.
- The worktree remains broadly dirty. Preserve all unrelated changes and do not reset, clean, stash or commit the full tree.

## Runtime follow-up — second large evidence file and memory stability — 2026-11-05 18:44 MSK

- `bug_bounty/continuity` completed the next Avito evidence file `fresh_additem_title_suffix_gated_test.json`: 1,433/1,433 chunks and vectors in 543,924 ms (~9m04s). The pass completed with 17 pending changed files, `roots_skipped=2`, `scopes_failed=0`, and budget exhaustion; catch-up continues.
- The remaining active manifests currently total 6,290 pending changed paths / ~170.9 MiB: `amai/default` 30, `bug_bounty/continuity` 17, `chimera/continuity` 465, `hermes-agent/default` 5,778. There are 27 remaining files at or above 512 KiB. These are current snapshot values, not a completion estimate.
- Service PID 3153626 remains active/running with `consecutive_failures=0`, `last_error=null`. Process RSS ~1.20 GiB; cgroup current ~1.28 GiB; cgroup peak ~1.30 GiB. `memory.events` has zero high/max/OOM/OOM-kill events; `cpu.stat` has zero throttled periods/usec. The durable Qdrant orphan cleanup queue contains zero JSON markers at this sample.
- The 10-file normal-batch setting remains runtime-confirmed by the 18:27:38 and 18:27:58 `chimera` and `hermes-agent` passes. The just-completed 1,433-chunk Avito file remained isolated in its own single-file pass.
- This does not resolve the missing two owner-required roots, full reconciliation, disk-backed snapshot, per-document true streaming, PostgreSQL-to-Edge-Cache durable repair, stale-Qdrant top-K recall replenishment, or isolated PostgreSQL/Qdrant fault-injection gaps. No production database/Qdrant mutation, migration, release or deployment occurred.

## Bounded semantic-retrieval overfetch and expanded regression suite — 2026-11-05 18:45 MSK

### Semantic retrieval change

- `semantic_chunks` now progressively increases the per-scope Qdrant candidate limit geometrically (requested limit, then ×2) only when a scope returned a full page but PostgreSQL hydration produced fewer than the requested number of current chunks.
- Additional growth is bounded at 16× the requested limit and at 512 extra candidates per scope; the caller's requested limit is always preserved. Search stops when enough current chunks hydrate, every scope returned a short page, or the cap is reached.
- Search and hydration timings are accumulated across rounds. If the cap is reached while pages are still full and the requested number of current chunks was not hydrated, the guard detail reports the bounded overfetch underfill. The lexical fallback carries the same diagnostic.
- Added a pure test for geometric growth, stop-on-short-page, ceiling behavior, and preserving large requested limits. This test is included in the environment-isolated local suite.

### Validation

- Expanded `scripts/test_local_indexer_unit.sh` now passes all 10 allowlisted test groups, including 3 Edge Cache transaction/sidecar tests and the semantic-overfetch policy test. `rustfmt --check`, `cargo check --offline --locked --tests --bin amai`, and scoped `git diff --check` passed. The build still reports pre-existing unused-import/dead-code warnings in unrelated modules; the new overfetch locals no longer generate warnings.
- These are pure local tests only. No live Qdrant stale-top-K integration test has been run, and neither the Edge Cache patch nor the semantic-overfetch patch has been built into/deployed to the active release.

### Runtime snapshot at 18:44 MSK

- The second large Avito evidence file `fresh_additem_title_suffix_gated_test.json` completed 1,433/1,433 chunks/vectors in 543,924 ms. `bug_bounty/continuity` has 17 changed files pending after that completion.
- Remaining pending snapshot: 6,290 changed paths / ~170.9 MiB, including 27 files at or above 512 KiB (`amai/default` 30; `bug_bounty/continuity` 17; `chimera/continuity` 465; `hermes-agent/default` 5,778).
- Active service PID 3153626; `consecutive_failures=0`, `last_error=null`; RSS ~1.20 GiB; cgroup current ~1.28 GiB, peak ~1.30 GiB; zero OOM/high/max events and zero CPU throttling. Durable Qdrant cleanup marker queue was empty.
- Two owner-required registered roots remain unavailable; full reconciliation remains uncertified. No PostgreSQL/Qdrant mutation, migration, service restart, build or deployment was performed in this checkpoint.

## Edge Cache source-revision self-repair — 2026-11-05 18:58 MSK

### Implementation

- `cached_documents` now has a nullable `file_sha256` column. `edge_cache::ensure` adds it safely to existing databases; legacy rows without a verified source hash are treated as needing repair when they are encountered in an incremental changed-path batch.
- `edge_cache::upsert_document` persists the source SHA-256 with the document content. `document_revision_matches` checks the exact project/namespace/path row and source hash.
- When PostgreSQL already has the current source hash and the path remains in the durable changed-path batch, the indexer now checks Edge Cache before skipping the file. A missing/stale cache row triggers a cache-only repair from the source file; the source is read under the process-wide weighted memory semaphore and its size/SHA-256 are rechecked against the snapshot before the SQLite upsert. No re-embedding or PostgreSQL document replacement is performed for this repair.
- The repair happens before the indexer returns success. Maintenance advances the persisted changed-path cursor only after `index_project_snapshot_batch_with_embedder_slot` succeeds; on repair failure the cursor is not advanced, so the same path is retried on the next pass. This gives a durable retry path for the critical PG-commit/Edge-Cache-failure window without a second marker queue.
- `skip_edge_cache_writes` is evaluated over both files requiring re-indexing and unchanged files requiring cache repair, preserving the existing explicit skip policy.

### Validation and limitations

- Added a pure indexer test covering missing-cache repair, no-op when the cache revision matches, and stale-cache repair from the current source revision.
- Added an Edge Cache legacy-schema migration test. The five Edge Cache pure tests pass in a standalone harness that includes the actual `src/edge_cache.rs`; the full 13-test allowlist (indexer memory/batch, Edge Cache, semantic overfetch, and source-revision repair) passed in an isolated copy of the worktree. That copy excluded production `state/`, used a temporary-only one-line syntax correction and removed only an unrelated incomplete MCP test module so the indexer test binary could compile. The original worktree still contains unrelated staged/concurrent MCP edits; do not modify them as part of this indexer task.
- `cargo check --offline --locked --bin amai` passed in the isolated source copy after the same temporary-only MCP syntax correction. `rustfmt --check` and scoped `git diff --check` pass on the original changed files. The ordinary original-worktree `cargo test` path is still blocked by unrelated MCP test-module edits; this is not represented as a green full-repository test run.
- This repair covers changed paths retained by the durable indexer cursor. It does not yet perform a full historical audit of every unchanged legacy Edge Cache row. A separate bounded full-cache reconciliation may still be needed to detect stale rows whose original cursor was already advanced before this repair mechanism existed.
- These source changes are not in the active release. No build/deploy, PostgreSQL/Qdrant mutation, or production Edge Cache mutation occurred.

## Full-snapshot Edge Cache drift detection and bounded source hashing — 2026-11-05 23:22 MSK

### Additional recovery gap closed

The previous Edge Cache repair was retried reliably when a document remained in the durable changed-path cursor. It did not audit historical unchanged paths whose PostgreSQL hash matched but whose Edge Cache row had become missing, legacy/null, or stale before that repair was introduced. The full snapshot builder now compares each bounded 128-file source-hash page against both PostgreSQL and the Edge Cache revision table. A cache mismatch adds the path to the durable changed-path queue even when PostgreSQL is already current. The existing snapshot-batch path then performs revision-verified cache-only repair without re-embedding or rewriting PostgreSQL/Qdrant. The check uses one SQLite connection and one prepared statement per page, rather than opening a connection for every file.

### Snapshot hash I/O bound

The snapshot walk rejects regular source files above the current 64 MiB in-memory analysis ceiling before hashing. The source hash function also checks the opened file metadata and enforces the same ceiling against the running byte count, covering growth between inventory and hash. This avoids spending unbounded I/O on a source that the current analyzer cannot process. It fails closed and preserves the existing index; it does not silently omit the file from the inventory. A sparse-file regression test was added for this guard.

### Validation

- The standalone Edge Cache harness includes the exact live Edge Cache module and passes all 6 pure tests, including the new batch revision test for current, stale, and missing cache rows.
- The fixed 7-filter local indexer test script passed in an isolated compatibility copy. That copy included the source-size guard, but it predates the latest snapshot/Edge Cache batch API change; it is not claimed as validation of the latest snapshot hash-batch signature or its PostgreSQL integration test.
- The new snapshot hash-batch regression is explicitly ignored unless connected to a disposable PostgreSQL database named amai_test; no such test DSN is configured. The sparse-file hash regression is present but not part of the fixed allowlist and remains unexecuted.
- Both edited Rust modules pass rustfmt check; scoped git diff check passes. The original working tree remains broadly dirty and has unrelated MCP compile/test drift; those files were not modified.
- No production PostgreSQL/Qdrant/Edge Cache mutation, schema migration, service restart, build or deployment was performed.

### Runtime at 23:22 MSK

- User-level amai-maintenance.service remains active, PID 3153626. The durable job state reports running, consecutive_failures=0, and last_error=null.
- The previously active 3,601-chunk Avito file and the 1,497-chunk remediation document have been passed. The current large evidence file item_edit_4029824858_valid_6s_mp4_reload_all_bodymatch_gated.json is at 3,776/4,760 chunks at 23:47:04 MSK; processing continues in the old deployed release. At 23:44 the service cgroup used about 3.57 GiB (peak 3.61 GiB), with memory.events high/max/OOM/OOM-kill counters all zero. Snapshot cursors then stood at bug_bounty/continuity 26/30, amai/continuity 80/88, chimera/continuity 205/530, hermes-agent/default 205/5,843 and amai/default 12/12.
- The source changes in this section remain undeployed. Full reconciliation is still not certified: two registered project roots are absent from disk, and disposable PostgreSQL/Qdrant fault-injection evidence remains unavailable.

## Maintenance manifest/cursor crash durability — 2026-11-05 23:31 MSK

The shared maintenance atomic JSON writer previously serialized the complete value into an in-memory Vec, wrote a temporary file and renamed it without fsync. Atomic rename prevents partial reads during normal operation but does not guarantee that the new manifest/cursor and directory entry survive sudden power loss. It now streams pretty JSON through a 64 KiB BufWriter, flushes and syncs the temporary file, atomically renames it, and syncs the parent directory. The temporary file is created with create_new and cleaned up on pre-rename failure. Streaming also avoids an additional whole-manifest serialization buffer. Added a pure filesystem regression test for write, replacement, JSON parseability and temporary-file cleanup.

Validation: the updated isolated compatibility-copy test script passed all 17 allowlisted pure tests, including the new maintenance atomic-state test, source-size hash test, snapshot metadata budget test, and current Edge Cache revision-batch test. The copy uses temporary-only compatibility corrections in unrelated MCP/CLI files. rustfmt, bash -n and scoped diff checks pass on the actual working tree. The PostgreSQL snapshot-batch integration test and Qdrant fault-injection tests remain unavailable without an authorized disposable fixture. No production state file, database, Qdrant, service or release was changed.

## Snapshot metadata budget accounts for consumer working set — 2026-11-05 23:34 MSK

The persistent snapshot builder previously estimated two path copies per source file. The batch consumer also clones all source-revision keys into keep_paths and, on the final batch, clones a second currently_indexable keep list before stale-document cleanup. The metadata estimate now reserves four path copies per path, plus 512 bytes for digest, BTreeMap node/key and manifest bookkeeping. A pure regression asserts the 100-byte path estimate is 912 bytes. The hard 64 MiB metadata and 100,000-file limits remain fail-closed. This remains an in-memory bounded snapshot, not a disk-backed inventory.

Validation: all 17 tests in the 10-filter isolated compatibility-copy suite pass; the new snapshot metadata budget regression is included. No disposable PostgreSQL/Qdrant fixture is available for the snapshot integration/fault-injection path. No production database, Qdrant, state file, service or release was changed.

## Bound maintenance-state reads against oversized/corrupt manifests — 2026-11-05 23:41 MSK

The durable writer was bounded and fsynced, but queue manifest/cursor loading still used whole-file fs::read without a size ceiling. A malformed or unexpectedly enlarged manifest could therefore allocate arbitrary memory before JSON parsing. Added a bounded state-file reader that rejects non-regular files and symlinks, checks opened-file metadata, and limits the read to max_bytes + 1, covering concurrent file growth too. Queue manifests are capped at 128 MiB; cursors, inventory state and job state are capped at 1 MiB. An oversized manifest is treated as non-reusable and rebuilt from a fresh source inventory; oversized cursors reset to a fresh cursor, and oversized inventory/job state falls back to defaults with a warning. The filesystem regression test now verifies ordinary bounded reads and rejection of a sparse oversized manifest before reading its contents.

Validation: the refreshed isolated compatibility-copy suite passes all 18 allowlisted tests across 11 filters, including the bounded state-read regression and the new 7,200-second maintenance schedule validation. The compatibility copy contains temporary-only fixes to unrelated MCP/CLI source drift. rustfmt, bash -n and scoped diff checks pass. No production state file, database, Qdrant, service or release was changed.

## Large-file pass exceeds configured automatic-index deadline — 2026-11-05 23:51 MSK

The live automatic_code_index_refresh job hit its configured 1,800-second deadline at 23:50:09 MSK while processing the 4,760-chunk Avito evidence file at 4,168/4,760. The persisted bug_bounty/continuity cursor remained at 26/30, with this same file at index 26. The worker marked the job degraded and retried after 60 seconds; the next run started at 23:51:09 with the same cursor. Because a large file is published as a complete document generation, cancellation before the file finishes discards the in-memory embedding work and repeats the same file from the beginning. This creates a deterministic timeout/retry loop for files that need more than 30 minutes.

Raised code_index_max_runtime_seconds in config/maintenance.toml from 1,800 to 7,200 seconds (two hours), leaving other job deadlines unchanged. The maintenance schedule validation test passes with the new value. Important: load_schedule is called once when the maintenance service starts, so the already-running PID 3153626 still has the old 1,800-second deadline. The config change will take effect only after the user-level amai-maintenance.service is restarted. I have not restarted it; that production restart requires separate authorization. Until restart, the current service will continue the 1,800-second retry loop. No DB/Qdrant or production index state was changed by this config edit. At 23:53:40 MSK the second attempt had restarted the same file from the beginning and reached only 348/4,760 chunks; the persisted cursor still remained 26/30.



## Maintenance runtime limit activated — 2026-11-06 00:21 MSK

The user authorized restarting only the user-level `amai-maintenance.service`. The old process (PID 3153626) handled SIGINT gracefully and continued its active large-file batch while systemd waited; at the old 1,800-second deadline it exited normally after reporting the expected timeout at 4,204/4,760 chunks. Systemd then stopped it and started PID 4023644 at 00:21:10 MSK. The new process is active/running. `load_schedule` is called during service startup (`src/maintenance.rs`), and the on-disk `config/maintenance.toml` now specifies `code_index_max_runtime_seconds = 7200`; the 7,200-second schedule test passed in the isolated local suite. The new process resumed the same persisted file/cursor at chunk 4/4,760 at 00:21:15, confirming retry continuity at the file level (the previous attempt's in-memory partial embeddings are not persisted). No other service was restarted; no DB/Qdrant mutation, release or deployment occurred. Continue monitoring the new attempt and verify it finishes the 4,760-chunk file under the two-hour deadline.

### Post-restart runtime check — 2026-11-06 00:24 MSK

The new PID 4023644 remains active. The retried Avito evidence file reached 464/4,760 chunks at 00:24:29 MSK. The new process cgroup used ~1.81 GiB with ~1.81 GiB peak; `memory.events` reports zero high/max/OOM/OOM-kill events and `cpu.stat` reports zero throttled periods. The persisted job state still displays the prior attempt's two failures and 1,800-second `last_error` while the new job is running; this is historical state and should clear only after a successful completion. The 7,200-second retry has not yet completed, so the deadline fix is active by process restart but not yet proven by a full large-file success. The persisted project cursor remains at bug_bounty/continuity index 26 until the document is atomically published.

### Continued large-file retry under the new deadline — 2026-11-06 00:30 MSK

PID 4023644 is still active/running and has advanced the same Avito file to 1,260/4,760 chunks at 00:30:53 MSK. The two-hour deadline has not been reached; the prior persisted `last_error` remains unchanged until this job completes. Cgroup memory is ~1.81 GiB current / 1.81 GiB peak, with no OOM or memory-pressure events. The file is progressing steadily and no repeated 30-minute timeout has occurred since the restart. Continue monitoring through atomic document publication and cursor advancement.

### Large-file retry remains healthy — 2026-11-06 00:34 MSK

The new process (PID 4023644) reached 1,684/4,760 chunks in the Avito evidence file at 00:34:05 MSK and remains active. Cgroup memory is stable at ~1.81 GiB current / 1.81 GiB peak; no OOM or memory-pressure events are present. The prior 1,800-second error remains only as the last completed failure while the new attempt is running. This is steady progress under the restarted service; atomic document publication and cursor advancement are still pending.

### Pending stale-generation invalidation check — 2026-11-06 00:35 MSK

Verified that the existing `amai/continuity` snapshot (`state/maintenance/code-index-queues/c02d529a71137399.manifest.json`, cursor 80/88) contains stale SHA-256 values for all three recently edited indexer modules: `src/indexer.rs`, `src/maintenance.rs`, and `src/edge_cache.rs`. The next changed path at index 81 is `src/indexer.rs`. The snapshot's immutable revision guard must reject this old generation and force a fresh inventory before it can be treated as complete; this behavior remains to be observed in the live worker after the current `bug_bounty/continuity` file completes. The missing registered roots remain absent, and no root metadata was changed.

### Current-inventory large-source bound — 2026-11-06 00:35 MSK

Inspected every persisted source-revision manifest currently on disk. The largest source file represented in these inventories is 11,701,953 bytes (`bug_bounty` Avito payment evidence); the active retry file itself is 3,665,922 bytes and 4,760 chunks. Other current inventory maxima are substantially smaller (Hermes ~1.31 MiB, Graphify ~1.99 MiB, Amai continuity ~0.91 MiB, Chimera ~0.28 MiB). Thus the 7,200-second deadline has substantial headroom for the known current backlog. This is an inventory observation, not a guarantee for future files up to the 64 MiB source ceiling; the maximum per-document chunk/vector guards remain in force.

### Midpoint progress under 7,200-second deadline — 2026-11-06 00:40 MSK

The new worker PID 4023644 reached 2,448/4,760 chunks (just over half) in the large Avito evidence file by 00:39:55 MSK. It remains active/running. Cgroup memory is ~1.81 GiB current / 1.85 GiB peak; no OOM or memory-pressure events were reported in the preceding check. The previous 1,800-second failure remains historical while this attempt runs. Continue through full publication and cursor advancement; no timeout has recurred.


### Runtime checkpoint 2026-11-06 00:46 MSK

PID 4023644 reached 3,536/4,760 chunks (~74%) on the retry file. Memory was ~1.81 GiB current / 1.85 GiB peak. The durable cursor remains at path 26 pending whole-document atomic publication. The previous 1,800-second error is historical while the job is running; no new timeout or OOM has occurred since the 00:21 restart.


### Large-file retry successfully published — 2026-11-06 00:55 MSK

The 4,760/4,760-chunk Avito evidence file completed under the restarted 7,200-second deadline. The automatic_code_index_refresh pass completed successfully at 00:55:38 MSK; the durable bug_bounty/continuity cursor advanced from path 26 to 27, `consecutive_failures` reset to 0, `last_error` became null, and `last_success_epoch_ms` advanced. The worker immediately continued into subsequent changed files (including Chimera). This is runtime proof that the previous deterministic 1,800-second timeout/retry loop is fixed for this current largest-chunk-count file. The pass reported scopes_scanned=4, changed_files=1, pending_changed_files=3, roots_skipped=2, scopes_failed=0, budget_exhausted=true; the two unavailable registered roots remain an explicit coverage gap, not a silent success.


### Stale Amai snapshot invalidation observed — 2026-11-06 00:56 MSK

When catch-up reached `amai/continuity` path `src/indexer.rs`, the immutable source-revision guard detected the old manifest (255,395 bytes / SHA-256 9c11f8...) versus the live file (260,444 bytes / SHA-256 69df16...). It refused publication, invalidated and removed the stale manifest/cursor, and retained the existing canonical index where possible. The maintenance pass correctly surfaced one failed scope and scheduled retry after 60 seconds; this is the designed fail-closed recovery path, not silent stale indexing. Next verify that the retry builds a fresh snapshot including the current `src/indexer.rs`, `src/maintenance.rs`, and `src/edge_cache.rs` revisions and resumes indexing.


### Second large Bug-Bounty file under the extended deadline — 2026-11-06 01:01 MSK

After the stale Amai snapshot was invalidated, the worker continued automatically. It is now processing the next Bug-Bounty evidence file (`create_order_replay_lifetime_cdek_rerun52.json`), 600/4,359 chunks at 01:01:51 MSK. PID 4023644 remains active; memory current/peak ~1.87/1.91 GiB. The durable Bug-Bounty cursor remains at path 27 until this file publishes. This second multi-thousand-chunk file is another live test of the 7,200-second deadline. The Amai continuity manifest was invalidated and has not yet been rebuilt; verify its fresh inventory after the current project queues advance.

### Second large-file publication and Amai snapshot rebuild verified — 2026-11-06 01:50 MSK

The second multi-thousand-chunk Bug-Bounty file (, 4,359 chunks) completed under the 7,200-second deadline:  cursor advanced from path 27 to 28 (30 changed paths total). The worker moved on to another large evidence file,  (5,078 chunks), observed at 456/5,078 chunks at 01:50:35 MSK. The maintenance job remains , , .

The previously invalidated  snapshot has now been rebuilt. Its fresh manifest contains 635 paths / 16 changed paths and cursor 10/16. Live SHA-256 checks match the manifest exactly for  (69df16...),  (f7392e...), and  (1f2f95...). Thus stale-generation recovery has progressed from invalidation to verified fresh snapshot and resumed catch-up. Chimera continuity remains at 225/530; Hermes default at 225/5,843. The two unavailable registered roots remain listed as skipped; full reconciliation is still not certifiable.

Correction to the 01:50 checkpoint: the completed file was create_order_replay_lifetime_cdek_rerun52.json (4,359 chunks); bug_bounty/continuity advanced 27 -> 28 of 30 changed paths. The active file is item_edit_4029824858_valid_6s_mp4_delete_then_reload_probe.json (5,078 chunks), observed at 456/5,078. automatic_code_index_refresh is running with consecutive_failures=0 and last_error=null. The rebuilt amai/continuity manifest is c02d529a71137399.manifest.json: 635 paths, 16 changed paths, cursor 10/16. Live SHA-256 values match for src/indexer.rs (69df16...), src/maintenance.rs (f7392e...), and src/edge_cache.rs (1f2f95...). Chimera continuity is 225/530; Hermes default is 225/5,843. Two unavailable registered roots remain an explicit coverage gap.

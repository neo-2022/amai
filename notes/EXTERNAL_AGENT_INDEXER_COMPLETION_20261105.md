# External-agent indexer continuation — 2026-11-05

## Scope and operating mode

The user directly instructed the external agent to finish the Amai indexer work and continue without requiring reminders or project attachment. This work is being performed directly against the existing DevSpace workspaces; no project bootstrap/switch or TaskCtl identity/ownership operation is part of this workflow.

- Code workspace: `ws_46a344845b` → `/home/art/agent-memory-index`
- Workbench workspace: `ws_6a91dd2b49` → `/home/art/amai-workbench`
- Active task context: `AMAI-20261023-ea659cd5`
- Existing remediation record: `docs/CODE_INDEXER_RELIABILITY_REMEDIATION_2026-11-04.md`
- Existing lifetime audit: `notes/L3_INDEXER_ANALYZE_FILE_LIFETIME_AUDIT_20261105.md`

Do not reset/clean/stash/commit the broad dirty worktree. Many unrelated files are modified by parallel work. Do not deploy from this tree as if it were a clean patch.

## Verified live indexer progress — 2026-11-05

Active service:
- `amai-maintenance.service` active/running, PID `2756792`.
- Current release pointer at observation: `/home/art/.local/share/amai/releases/20261105-155258-eb4edb8d668b`.
- Binary SHA-256: `60776902817609f546a093e3d8aeb37f29e4f9be6eb800ea90af756fc20a13db`.
- Release VERSION records fingerprint `eb4edb8d668b`, Git HEAD `bdc029e34`, test scope `owner-authorized-local-indexer-unit-only`.
- Current source-tree edits described below are newer than that release and are NOT deployed. The live production indexer is running the release above.
- Large active file:
  `evidence/avito-payments/20260326-delivery-helper-item-binding-candidate/artifacts/cross_account_ivan_current_replay_rerun60.json`
  (2,919,325 bytes, 65,799 lines, 3,643 chunks).
- At 2026-11-05 ~16:22 MSK, log progress reached 2,044 / 3,643 chunks; process elapsed 14m12s.
- cgroup memory.current ~3.097 GB, memory.peak ~3.099 GB; process RSS ~1.021 GB; CPU ~191%; CPU throttling counters were zero in the earlier sample.
- Job JSON: `status=running`, `consecutive_failures=0`, `last_error=null`, process_id 2756792. Durable cursor stays unchanged until this file's publication finishes.
- Earlier at 16:08 the old process was SIGKILLed by systemd after exceeding TimeoutStopSec; new process started automatically. Do not conflate that old stop timeout with failures of the new active run.
- The new process has not yet demonstrated full-file completion, durable cursor advancement, a successful full catch-up pass, or survival beyond the 1,800-second pass limit. Continue observing; do not call the indexing job solved yet.

## Production PostgreSQL hydration index — fixed and verified

Read-only catalog check initially found:
- PostgreSQL 16.14.
- `ami.code_documents` and `ami.code_chunks` present.
- 9,454 indexed documents.
- `ami.idx_ami_chunks_qdrant_hydration_scope` absent.

The index is required for exact Qdrant candidate → PostgreSQL hydration. A read-only EXPLAIN before installation was not recorded; after installation the plan below was captured.

Action performed:
- Checked `ami.code_chunks` relation size ~777 MB, no active transactions, no other active index builds, and ~492 GB filesystem free.
- Created the index using `CREATE INDEX CONCURRENTLY` with 5s lock_timeout and 15m statement_timeout:
  `(qdrant_point_id, project_id, namespace_id, document_id, qdrant_collection_alias) WHERE qdrant_point_id IS NOT NULL`.
- This was additive, concurrent, and did not require a table rewrite or long exclusive write lock.
- Verified catalog: `indisvalid=true`, `indisready=true`, index size 55 MB, exact expected definition.
- Read-only EXPLAIN now shows `Index Scan using idx_ami_chunks_qdrant_hydration_scope` with all five equality conditions in Index Cond.
- This production index installation is complete. No application data rows were changed.

## Source changes in this continuation

### `src/postgres/postgres_bootstrap_runtime.rs`

Added `ensure_code_index_hydration_index` before bootstrap's currentness fast path:
- Returns without action on a fresh DB before `ami.code_chunks` exists; fresh bootstrap SQL creates the index.
- Uses a dedicated PostgreSQL advisory lock to serialize upgrade attempts.
- Checks structural identity: target table, valid/ready, non-unique B-tree, exactly five key columns in the intended order, and exact non-null point-ID predicate.
- If a same-named invalid or mismatched lookup index exists, drops only that index with `DROP INDEX CONCURRENTLY`, then creates the correct index with `CREATE INDEX CONCURRENTLY`.
- Revalidates after creation. This avoids making an already-current database replay the entire bootstrap SQL script just to gain the lookup index.
- Added an ignored disposable-PostgreSQL integration test that refuses DSNs not ending in `/amai_test`, verifies first creation, idempotence, and repair of a wrong same-named index.
- The test ran against a temporary PostgreSQL 16 Docker container and passed.

### `src/qdrant.rs`

Removed unreachable deferred-stale-cursor handling from `prune_document_points_to_ids`.
- Verified Qdrant 1.17.0 using a temporary disposable container: first page with UUIDs 1,2 and limit=2 returns `next_page_offset=3`; next page at that offset returns UUID 3. Offset equal to the last returned ID re-includes that boundary point.
- Official Qdrant documentation describes ID-ordered scroll and continuation using the largest seen ID; the Qdrant Cloud bot on issue #10829 states the returned continuation is the next point ID and pages return IDs >= that offset. The issue remains needs-info and its reported optimizer-churn duplication is not reproduced by this probe.
- Current cleanup code uses the server continuation token, enforces strict cursor and point monotonicity across pages, validates the entire page before deleting its stale IDs, and fails closed (leaving the durable marker queued) on duplicate/regressing IDs. The old equality/deferred branch could never be reached because the page guard rejects continuation <= last point; it has been removed.
- This does not prove optimizer-churn behavior on the production collection. The isolated probe verifies basic 1.17.0 offset semantics only.

## Validation completed in this continuation

- `rustfmt --edition 2024 --check src/postgres/postgres_bootstrap_runtime.rs src/qdrant.rs`: PASS.
- `cargo check --locked --tests --bin amai`: PASS (four pre-existing warnings: one unused import, three dead-code warnings).
- `git diff --check -- src/qdrant.rs src/postgres/postgres_bootstrap_runtime.rs`: PASS.
- `scripts/test_local_indexer_unit.sh`: PASS; six allowlisted pure local indexer tests across four filters. Runs with env -i, offline Cargo, no DB/service credentials, temporary HOME and an 8 GiB cgroup cap.
- Qdrant scroll guard unit tests: 3 PASS.
- Ignored disposable PostgreSQL index-upgrade integration test: 1 PASS against temporary PostgreSQL 16; validates concurrent create, idempotence and repair of a mismatched same-named index.
- Disposable Qdrant 1.17.0 HTTP scroll contract probe: PASS; test container removed after the probe.
- No production PostgreSQL data rows changed. The production index DDL is the only DB schema mutation in this continuation.

## Additional integration coverage — 2026-11-05 ~16:30 MSK

Added two ignored integration tests that are opt-in and refuse non-isolated endpoints:

- `src/qdrant.rs::prune_scroll_removes_stale_points_across_multiple_pages`: ran against a disposable Qdrant 1.17.0 container. It creates 600 UUID points, keeps 20 authoritative IDs, prunes 580 stale points across three pages, and verifies exactly the live IDs remain. PASS.
- `src/indexer.rs::durable_cleanup_replay_survives_qdrant_failure_and_serializes_retries`: ran against disposable PostgreSQL 16 + Qdrant 1.17.0 containers, using a temporary DB named `amai_test`. It persists cleanup intents, simulates Qdrant unavailability, verifies markers survive, runs two concurrent replayers against the same document locks, verifies the current PostgreSQL point IDs remain, verifies deleted-document orphans are removed, and verifies malformed markers remain queued. PASS.

After these additions: `rustfmt --edition 2024 --check src/indexer.rs src/qdrant.rs src/postgres/postgres_bootstrap_runtime.rs` and `cargo check --locked --tests --bin amai` PASS (same four warnings). The Qdrant scroll guard unit tests and six local indexer allowlist tests also passed earlier in this continuation.

Latest production observation at ~16:29 MSK: active process PID 2756792, elapsed 20m04s, RSS ~1.022 GB, cgroup current ~3.098 GB and peak ~3.133 GB, large file at 2,920 / 3,643 chunks, job still running with zero consecutive failures. Completion/cursor advancement remain pending.

### Snapshot inventory memory reduction — source-only change

- Removed the duplicate `relative_paths: Vec<String>` from `CodeIndexSnapshot`; the revision map is now the canonical full inventory, and cleanup derives its keep-path list from map keys only at final reconciliation.
- Reworked `build_code_index_snapshot` to traverse the ignore-aware filesystem walker in deterministic path order instead of first materializing a complete `Vec<PathBuf>`; it hashes and compares source files against PostgreSQL in batches of 128 paths. This removes the simultaneous full filesystem path vector and full existing-hash map from snapshot construction.
- Changed-path priority remains size then path, preserving small-file-first catch-up behavior. Old serialized manifests containing the now-redundant `relative_paths` field remain readable because Serde ignores that unknown field; a regression test verifies this.
- Snapshot safety test passes after the change. This is a bounded improvement, NOT a disk-backed manifest: `source_revisions` and `changed_paths` are still whole-inventory in-memory collections and the persisted manifest is still whole JSON. Full disk-backed pagination remains open.
- Added a strict 64 MiB per-source-file admission ceiling in `ensure_supported_source_size`. The parser/analyzer still materializes a source file as a `Vec<u8>` and decoded `String`, so the former signed-32-bit maximum (nearly 2 GiB) was not a safe memory policy. Files above 64 MiB now fail closed with a clear per-file budget error rather than risking multi-gigabyte worker allocations. This is an explicit safe bound, not true streaming; a future streaming parser/chunker can raise it after end-to-end boundedness is proven. The guard runs before reading and also during incremental reads to catch growth after metadata inspection. Its updated unit test passes.
- Replaced the full stale-document result vector with stable keyset pagination (`relative_path > last_seen`, ordered by relative path, page size 128). Cleanup now fetches and deletes one page at a time instead of materializing every stale document row in a namespace. `cargo check --locked --tests --bin amai` passes; a disposable PostgreSQL 16 proof paged through 300 stale rows in five pages while excluding a live path. The snapshot's keep-path vector is still retained in memory, and the SQL exclusion array is still sent as one parameter; the full disk-backed inventory/anti-join design remains open.
- Added a hard inventory admission limit: at most 100,000 indexable source files and a conservative 64 MiB estimated snapshot-metadata budget (two path copies plus per-entry BTreeMap/manifest overhead). Snapshot creation fails closed before reconciliation if either cap is exceeded, preserving the existing index. Unit test covers both caps. This makes the currently in-memory manifest bounded even though it is not yet disk-backed.
- Added process-wide weighted memory admission shared by every in-process indexer invocation: a 256 MiB semaphore budget in 64 KiB units, reserving 4× source-file bytes before reading/analysis and retaining the permit through Qdrant/PostgreSQL publication. The existing 64 MiB per-file guard ensures one file cannot exceed the full reservation. Independent large documents now queue rather than multiplying the per-file working set. Unit tests verify weight calculation/capping and that a second large document blocks until the first releases its permit. This is a conservative admission envelope, not a measured hard RSS ceiling for native/client internals.
- Added a per-document embedding admission guard before tokenization/inference: at most 16,384 chunks and at most 64 MiB estimated raw float32 vector bytes (`chunk_count × configured dimension × 4`). Oversized documents fail closed before allocating the complete embedding result or staging Qdrant points. Unit tests cover chunk-count and vector-byte ceilings.
- Changed unbounded manual incremental `index_project` calls to use the same immutable bounded snapshot as maintenance and process it in five-file/isolated-large-file slices, aggregating all `IndexingStats` fields across batches. This removes the legacy full-namespace hash map and whole-repository file vector from the normal manual incremental path. A disposable PostgreSQL 16 integration test indexed 12 files over 5+5+2 batches and verified the combined file/chunk/language/document counts.
- Bounded all remaining manual file inventories: filesystem collection and explicit path lists now fail closed above 100,000 paths or the 64 MiB estimated metadata budget; the explicit paths file itself is rejected above the 64 MiB in-memory read limit. Manual incremental hash comparison now queries only selected paths, and `list_namespace_document_hashes_for_paths` sends at most 128 paths per SQL query.
- Fixed integration-test cleanup isolation: automatic stale-document tests and the staged-Qdrant failure test now redirect durable cleanup markers into their own temporary roots under a shared test-only environment lock. Verified those tests leave the live cleanup queue empty. Removed 12 previously leaked markers after checking each referenced test project ID was absent from the live PostgreSQL registry and every marker used the test-only `code_test_alias`.
- Owner/project history note (`amai-workbench/notes/FINDINGS.md`, 2026-10-30) explicitly says the four named project registrations must remain active and must not be deleted, unregistered, disabled, rebound or hidden. It also records that `audit_repro_20260709` has no verified public GitHub source and that the proof-restore code is a timestamp-generated temporary proof scope; exact root restoration remains unresolved. Therefore the two missing roots stay untouched and continue to block a truthful global full-reconciliation completion marker. Do not recreate empty placeholder repositories or alter their registry rows.

### Missing registered project roots — external blocker to a globally complete reconciliation

The live inventory state currently reports two active registered projects as unavailable:
- `audit_repro_20260709` → `/home/art/audit_repro_20260709`
- `proof_restore_pack_enrichment_1783879766553834021` → `/home/art/amai-proof-workspaces/restore-pack-enrichment.tG4TvF`

Both directories and the second parent directory are absent. A filesystem search under `/home/art` to depth 7 found no matching alternate directories. PostgreSQL read-only inspection shows both project rows still have `status=active` and `visibility_scope=project_shared`. No status or registry mutation was made. The scheduler correctly reports `roots_skipped=2`; its full-reconciliation completion marker must remain unset until those roots are restored or the owner explicitly decides the projects should be archived/deactivated. Do not mark the whole reconciliation complete while active roots are missing.

Latest runtime sample ~16:34 MSK: first 3,643-chunk file is complete and `bug_bounty/continuity` cursor advanced to 1/30; active second large file `evidence/avito-web/20260402-av-rce-s08-video-surface/fresh_additem_title_exact_trailing_space.json` at 140/1,430 chunks. Service PID 2756792, elapsed 26m59s, RSS ~1.070 GB, cgroup current ~3.714 GB and peak ~3.714 GB, failures=0. Other cursors: `amai/continuity` 281/281 complete; `amai/default` 10/87; `chimera/continuity` 5/530; `hermes-agent/default` 5/5843.

## Validation after snapshot and file-budget changes — 2026-11-05 ~16:50 MSK

- `rustfmt --edition 2024 --check` for indexer, maintenance, Qdrant and PostgreSQL bootstrap files: PASS.
- `cargo check --locked --tests --bin amai`: PASS (three unrelated warnings remain: unused MCP memory principal re-export and two unrelated dead-code warnings).
- Process-wide weighted memory admission tests: 2 PASS (permit scaling/cap and concurrent-document serialization); per-document embedding-budget test: 1 PASS; six-test local allowlist remains PASS.
- Full focused indexer suite after manual incremental batching: 52 PASS, 0 FAIL, 5 ignored (all ignored tests require explicit disposable endpoints); maintenance queue cursor/resume test: 1 PASS. All five opt-in integration tests have also been executed individually against disposable PostgreSQL/Qdrant endpoints and passed.
- Manual unbounded incremental integration tests: 3 PASS, including 12-file/three-batch statistics aggregation and no live cleanup-queue artifacts. New opt-in real-vector manual indexing integration: 1 PASS against disposable PostgreSQL 16 + Qdrant 1.17.0 with cached `jina_base_code`; seven files were embedded and published over 5+2 batches, with PostgreSQL point count matching the reported vector count.
- Scoped Qdrant hydration integration: 1 PASS; 300-path PostgreSQL hash-lookup paging integration: 1 PASS; durable cleanup replay fault-injection: 1 PASS; Qdrant multi-page prune integration: 1 PASS.
- Production PostgreSQL read-only re-audit: 0 duplicate `(project, namespace, collection, point_id)` groups; 0 point IDs mapped to multiple documents; 44,565 NULL point-ID rows remain (existing legacy/schema population, not classified as orphans). Hydration index is `indisvalid=true`, `indisready=true`; EXPLAIN selects `Index Scan using idx_ami_chunks_qdrant_hydration_scope` with all five scope keys in the index condition.
- Snapshot inventory hard-budget unit test: PASS; allowlisted local indexer unit suite: PASS (six tests).
- Isolated PostgreSQL 16 + Qdrant 1.17.0 indexer suite after weighted admission and per-document vector budget changes: 51 PASS, 3 ignored; maintenance queue resume test: 1 PASS.
- Stale-document keyset page query: disposable PostgreSQL 16 proof PASS, 300 stale rows traversed in five pages of 64 with a live keep-path excluded.
- Ignored snapshot hash-batch PostgreSQL integration test: PASS against a disposable PostgreSQL 16 database named `amai_test`.
- New scoped Qdrant-candidate hydration PostgreSQL integration test: PASS against disposable PostgreSQL 16. It proves identical point UUIDs hydrate independently across two project/namespace scopes; stale source SHA and missing DB pointer return no rows; hashless legacy candidate follows the existing pointer-only policy; duplicate rows for one exact scoped candidate fail closed.
- After adding the weighted semaphore and per-document vector caps, the isolated PostgreSQL 16 + Qdrant 1.17.0 focused indexer suite reports 51 PASS, 0 FAIL, 3 intentionally ignored; queue cursor/resume test reports 1 PASS. The new scoped-hydration test was separately executed with `--ignored` against disposable PostgreSQL 16 and passed.
- `scripts/test_local_indexer_unit.sh`: PASS (six allowlisted pure indexer tests).
- `cargo build --release --locked --bin amai`: PASS; release CLI `--help`, `index --help`, and `maintenance --help` smoke checks: PASS. The artifact in `target/release/amai` was built from the current dirty tree but was not installed or deployed.
- Per-file memory-budget test: PASS.
- Snapshot safety/legacy-manifest compatibility test: PASS.
- Qdrant scroll cursor unit tests: 3 PASS.
- Isolated indexer suite against disposable PostgreSQL 16 + Qdrant 1.17.0 with prepared `amai_test` fixtures: 47 PASS, 2 ignored. Maintenance queue cursor/resume test: 1 PASS. Qdrant suite: 7 PASS, 1 ignored.
- Disposable PostgreSQL/Qdrant cleanup replay integration test: PASS (see 16:30 section). Disposable Qdrant multi-page prune integration test: PASS.
- Full serial suite rerun against disposable PostgreSQL 16, Qdrant 1.17.0, NATS 2.11 and MinIO, with a distinct `ami_app` role and seeded fixtures: 1,862 PASS, 10 FAIL, 11 ignored (1,883 total). All remaining failures are in `continuity` startup-runtime state/gate tests (`src/continuity.rs`, `src/continuity/continuity_startup_runtime.rs`), outside the indexer scope. The prior app-role grant failure is resolved by the distinct app role; the prior indexer Qdrant cosine-vector assertion was corrected. Focused indexer suite passes 47/49 with only 2 intentionally ignored integration tests; queue resume test passes. Full suite is NOT claimed green because ten unrelated continuity tests remain failing.
- Production DB read-only audit: no duplicate non-null Qdrant point IDs mapped to multiple documents within a collection; zero duplicate `(project, namespace, collection, point_id)` groups. 44,565 code-chunk rows have NULL point IDs (not an orphan condition by itself; this is the existing schema/population state). Confirmed the hydration index exists. Namespace hash enumeration EXPLAIN uses a namespace-leading index (bitmap scan on the observed sample). No production rows modified.

Latest live sample ~16:50 MSK: service PID 2756792, elapsed 40m46s, RSS ~1.080 GB, cgroup current ~3.729 GB, cgroup peak ~3.750 GB, `consecutive_failures=0`. Second 1,430-chunk Avito RCE file at 752/1,432; first 1,430-chunk file had completed and the queue moved on. Cursors: `amai/default` 15/87; `bug_bounty/continuity` 2/30; `chimera/continuity` 10/530; `hermes-agent/default` 10/5,843; `amai/continuity` 281/281 complete. Catch-up continues. The service is still running the older fingerprinted release; current source changes are not deployed.

Latest live sample ~16:57 MSK: service PID 2756792, elapsed 54m15s, RSS ~1.080 GB, cgroup current ~3.738 GB, cgroup peak ~3.766 GB, `consecutive_failures=0`. A third 1,432-chunk Avito RCE file reached 1,324/1,432 chunks. Cursors had advanced to `amai/default` 20/87, `bug_bounty/continuity` 3/30, `chimera/continuity` 15/530 and `hermes-agent/default` 15/5,843; `amai/continuity` remained complete at 281/281. The scheduler logged a completed `amai/default` batch of 5 files / 62 chunks with 67 changed files pending, `roots_skipped=2`, `scopes_failed=0`, and continued catch-up. No failures; no pass timeout in this observation.

Latest live sample ~17:00 MSK: service PID 2756792, elapsed 57m02s, RSS ~1.079 GB, cgroup current ~3.681 GB, cgroup peak ~3.766 GB; CPU quota throttling counters remain zero and `memory.events` shows zero high/max/oom/oom_kill events. Job `consecutive_failures=0`. The third 1,432-chunk file completed and the fourth began; cursors advanced to `amai/default` 25/87, `bug_bounty/continuity` 4/30, `chimera/continuity` 20/530 and `hermes-agent/default` 20/5,843. The scheduler logged completed batches and continued catch-up with `roots_skipped=2`, `scopes_failed=0`. The only timeout in the last-hour journal is the earlier old-process stop timeout before PID 2756792 started.

Latest live sample ~17:53 MSK: service PID 2756792, elapsed 1h47m, RSS ~1.102 GB, cgroup current ~3.582 GB, cgroup peak ~3.893 GB, no CPU throttling and zero `memory.events` high/max/oom/oom_kill. Job state `status=ok`, `consecutive_failures=0`. A 1,432-chunk Avito web file completed in 546,034 ms (~9m06s), published, and the `bug_bounty/continuity` cursor advanced to 9/30. `chimera/continuity` advanced to 45/530. `amai/default` remains 10/59, `hermes-agent/default` 40/5,843; `amai/continuity` is complete at 281/281. Catch-up continues automatically with `roots_skipped=2`, `scopes_failed=0`. A single source-revision retry earlier was caused by this handoff note being edited during its own snapshot; the snapshot was invalidated and rebuilt, after which the job returned to `consecutive_failures=0`. The live service still runs release fingerprint `eb4edb8d668b`; the source changes in this note are not deployed.

## Remaining work — still open

1. Keep monitoring the active 3,643-chunk file until it finishes; confirm document publication, cursor advancement, no repeat/timeout, and subsequent catch-up pass progress.
2. Continue observing service RSS/cgroup peak, CPU, throttling, failure counters, and whether the full pass remains under the 1,800-second limit. A ~3.1 GB cgroup sample is promising but not a complete load proof.
3. Snapshot builder still holds all source revisions and changed paths in memory and persists a whole JSON manifest, but it is hard-bounded at 100,000 files and a conservative 64 MiB metadata estimate. Filesystem traversal is incremental and path/hash comparison is paged at 128. Full disk-backed manifest pagination is still an optional scalability improvement beyond the enforced safe ceiling.
4. Per-file ingestion still materializes the complete file as `Vec<u8>` then `String`; the in-memory path now fails closed above 64 MiB. Per-document chunks and all embedding vectors are retained until publication, with a 16,384-chunk / 64 MiB float32-vector ceiling. A process-wide weighted admission budget now limits the aggregate source-derived working set to a 256 MiB reservation envelope at 4× source bytes, but native/client buffers and allocator overhead are not measured by that envelope. A true streaming/document publication design remains open.
5. Automatic snapshot and manual selected-path hash comparison are paged at 128 paths; stale-document enumeration is keyset-paged at 128 rows. Manual unbounded incremental indexing now uses the immutable snapshot and five-file/isolated-large-file batches; other manual inventories are hard-capped at 100,000 paths / 64 MiB estimated metadata. Per-document Qdrant point-ID enumeration and symbol/chunk writes remain materialized per document, but per-file size, chunk-count and vector-byte caps now bound their maximum scope.
6. Durable Qdrant cleanup-intent queue has isolated fault-injection coverage for Qdrant outage after intent persistence, concurrent replayers under the same document lock, current-pointer preservation, deleted-document orphan cleanup and malformed markers. Still open: process interruption at every persistence/commit boundary, PostgreSQL unknown-commit behavior, and optimizer/scroll failure matrix.
7. Scoped candidate hydration now has SQL-backed coverage for stale hash, hashless legacy pointer-only behavior, missing pointer, duplicate rows, same point ID across distinct project/namespace scopes, and actual query behavior. The zero-row cases are asserted. Hashless legacy acceptance remains the existing pointer-only policy; do not silently invent a migration window.
8. Hydration-index source helper is compile-checked and integration-tested against disposable PostgreSQL. Production index is installed and verified. The new source helper is not yet deployed because the worktree is broadly dirty and the current release is a fingerprinted snapshot; do not deploy from the dirty tree without clean patch extraction and the release gate.
9. Qdrant optimizer-churn duplication reported against 1.17.0 issue #10829 is not reproduced. Current client code detects duplicate/regressing IDs and fails closed, preserving cleanup markers. A true fault-injection/optimizer-churn test remains open.
10. Full canonical integration/proof suite remains unavailable: canonical manifest has zero enabled entrypoints and trusted-key setup was not present in prior audit. Do not bypass signature/trust controls. Full suite is not claimed.
11. The unrelated `amai-observe /healthz` down status (critical=1, unknown=3, intermittent stale snapshot) remains undiagnosed; do not conflate it with indexer health.
12. The active production maintenance service still runs fingerprint `eb4edb8d668b`. The current worktree contains broad unrelated dirty changes, so a clean indexer-only release patch must be extracted and validated before deployment. Do not deploy the whole dirty tree.

## Immediate resume action

Read this note, the remediation document, and the lifetime audit. Then check the active service/job state and latest progress for the 3,643-chunk file. Continue until full-file publication and queue cursor advancement are proven; then address the remaining source and fault-injection work in isolated, non-production test lanes. Keep the worktree dirty state intact and do not deploy the current source tree as a whole.

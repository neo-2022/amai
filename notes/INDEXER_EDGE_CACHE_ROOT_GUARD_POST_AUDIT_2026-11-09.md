# IDX-S2 — post-implementation audit: registered-root guard for Edge Cache repair

Дата: 2026-11-09 20:25 MSK  
Связанный pre-audit: `notes/INDEXER_EDGE_CACHE_ROOT_GUARD_AUDIT_2026-11-09.md`.  
Активная задача: `IDX-S2-01`; bounded slice `IDX-S2-CACHE-ROOT-GUARD-01`.  
Итог: source implementation complete; acceptance remains PARTIAL/BLOCKED on runtime tests.

## Implemented

- Production unchanged-source cache repair now uses `repair_edge_cache_document_if_revision_mismatch_under_registered_root()`.
- The source is read and SHA/size-checked before deciding whether Edge Cache needs repair. A matching cache revision still does not skip source-revision validation.
- When a cache write is needed, the helper opens a PostgreSQL transaction and acquires the existing `lock_project_repo_root_for_index_mutation()` (`SELECT ... FOR SHARE`) against the exact registered root.
- While holding the root-row lock, it re-hashes the source, revalidates the current Amai/Git path selection, rechecks the policy digest, writes the derived SQLite Edge Cache entry, and commits the guard transaction.
- If the root moved first, old-root repair fails before writing. If the repair acquired the row lock first, the project-root update waits until the one-document cache write completes.
- Source disappearance/symlink swap after preparation is classified as recoverable `SourceRevisionChanged`; path-policy drift is `SourcePathPolicyChanged`; current path no longer selected is `SourceInventoryChanged`. Existing maintenance classification treats these as recoverable generation drift, not infrastructure failure.
- The memory permit remains held while prepared content is retained and written.
- No schema, grant, Qdrant mutation, credential, service, release, or production-data change.

## Regression coverage added

The existing ignored PG/Qdrant lifecycle test `manual_full_incremental_index_batches_and_publishes_real_vectors` now also:
1. Deletes the relocated fixture's Edge Cache row and proves an old-root repair fails on the registered-root guard without recreating the row.
2. Repairs the same document under the current registered root and proves the expected cache revision is restored.
3. Changes `.amai-indexerignore` after selection, proves the old policy digest is rejected as `SourcePathPolicyChanged` without a cache write, restores the policy, and proves repair recovers.

This is source/test coverage only. The ignored service test has not been run.

## Post-implementation role audit

| Review perspective | Result | Evidence / remaining gap |
|---|---|---|
| System architecture | PASS at source level | Cache repair now obeys the same registered-root guard as publication and stale deletion; PostgreSQL remains canonical, Edge Cache remains derived. |
| Data / correctness | PASS at source level | SHA is checked before preparation and again under the root lock; current path selection/policy is checked before write; no Qdrant/PG canonical pointer is changed by cache repair. |
| Security / isolation | PASS at source level | Reuses root-confined no-follow source reading and current policy walker; no new DB grants, schema or filesystem permissions. |
| Adversarial QA | REVIEW | Added old-root, current-root recovery and policy-drift cases; must run the ignored PG/Qdrant lifecycle test when the authorized proof gate opens. |
| SRE / recovery | REVIEW | Typed source-drift errors flow to existing bounded fast retry; transaction drop releases the row lock on every error. Need live isolated proof for root-update ordering and failure behavior. |
| Performance / resources | REVIEW | Only mismatched/missing cache entries take the row lock; those repairs perform a second streaming SHA pass while holding one project-row lock. No comparable latency/throughput baseline yet. |
| Maintainability | PASS for source shape/static formatting | One production wrapper reuses the existing preparation helper; no duplicated root-lock SQL or new config knob. |
| Independent acceptance | BLOCKED | Resource Governor denies heavy and infrastructure admission; no Cargo test/build or service-backed proof was run. |

## Checks actually run

- `rustfmt --edition 2024 --check src/indexer.rs src/postgres/postgres_index_maintenance.rs src/maintenance.rs` — PASS.
- `bash -n scripts/test_local_indexer_unit.sh` — PASS.
- `git diff --check` — PASS.
- `./scripts/maintainability_gate.sh --json` — PASS before the final small source adjustment; rerun after the status/documentation checkpoint.
- `./scripts/agent_preflight.sh --json` — PASS; the machine-readable preflight confirms required startup documents and stage/proof laws are present.
- Not run: Cargo unit tests, cargo check/build, ignored PG/Qdrant lifecycle test, production DB/Qdrant probes, release, service restart. These are not admitted by the current Governor/proof authorization state.

## Live maintenance boundary at 20:19 MSK

- `amai-maintenance.service` remains active, PID `3140807`; it was not stopped or restarted.
- The current automatic refresh pass is running with `consecutive_failures=0`; `last_error` still records an earlier recoverable source revision/inventory drift and fast retry.
- Observer: 6 watched roots, 1 dirty root.
- The inventory artifact's last completed full scan is 15:41 MSK (11 registered, 8 available, 3 unavailable); the latest current skip list has 5 missing roots. Do not present the old full-scan counts as current. A fresh completed full reconciliation is needed to refresh those counters.
- The large `docs/IMPLEMENTATION_STATUS.md` is being embedded in bounded chunks; at 20:19 it had reached 785/1685 in the currently active scope. Do not edit that file mid-pass; update it after the active indexing scope(s) finish and then run `implementation_status_sync_guard.sh --json`.
- Resource Governor remains observe-only/throttled: heavy and infrastructure admission false, I/O admission true; CPU/RAM budgets unknown, infrastructure probes not connected, CUDA EP unavailable.

## Next

1. Recheck maintenance job and observer state; let the current bounded indexing pass finish without stopping the service.
2. Update `docs/IMPLEMENTATION_STATUS.md` only after the large self-indexing pass is no longer processing it; refresh maintainability gate and status sync guard.
3. Keep Stage 2 PARTIAL. Run the fixed local allowlist only after heavy admission opens; run the ignored PG/Qdrant lifecycle proof only under the canonical authorized proof manifest.
4. Continue source audit for inventory/final revalidation, stale-generation replay, and idempotent recovery; do not change the deferred `DefaultHasher` persistent-key format in this slice.

## Follow-on Stage 2 source audit (20:24 MSK)

- Queue recovery: `code_index_queue_manifest_is_reusable()` checks artifact version, reconciliation generation, root/project/namespace identity and delegates to `validate_code_index_snapshot()`, which checks policy digest and snapshot path/revision safety. Invalid/missing cursor state is reset to index 0 for the current manifest; a non-reusable manifest builds a fresh snapshot before cursor publication. Source-level result: PASS; no lost-cursor defect found in this path.
- Final inventory: `revalidate_snapshot_live_inventory()` walks the current policy-selected tree, rejects new/changed revisions relative to the immutable snapshot, and returns the current keep-set used by stale cleanup. Per-document stale cleanup rechecks policy, no-follow file liveness, registered root under `FOR SHARE`, and source liveness again after durable marker creation and Edge Cache deletion. Source-level result: PASS; filesystem/DB cannot be made one atomic transaction, so observer/full reconciliation remains the documented convergence boundary.
- Cleanup replay: marker shape/alias/physical collection are validated; marker scope is checked again inside a read-only PostgreSQL transaction after ACCESS SHARE locks and full-visibility/RLS checks. A missing document is accepted only when all document-identity fields are absent; live point IDs are then empty and the old document's orphan points can be pruned. Replay holds the per-document advisory lock through Qdrant pruning and marker removal, so a concurrent indexer cannot publish/clear the same document generation. If marker removal fails after prune, replay is idempotent. Source-level result: PASS; no new replay defect found.
- Qdrant point ownership: SQL bootstrap declares the global partial unique index `uq_ami_code_chunks_qdrant_point_id_global` on non-NULL `qdrant_point_id`; runtime bootstrap builds/validates it concurrently before retiring the weaker alias-scoped index. This invariant belongs to the previously accepted Stage 1 scope; no duplicate-row gap was found in this source review.
- Follow-on role review: Architecture PASS at source level; Data/Storage PASS at source level; Security PASS at source level (pinned marker directory, bounded no-follow reads, RLS visibility checks, global unique index); Adversarial QA REVIEW until lifecycle fixtures execute; SRE REVIEW until replay/cleanup fault injection runs; Performance REVIEW until comparable baseline; Maintainability PASS for the reviewed control flow; Independent Acceptance BLOCKED.
- Edge Cache implementation was also re-audited against the earlier remediation finding: `upsert_document()` wraps cached_documents + FTS delete/insert in one SQLite transaction; snippet sidecar update is best-effort only after commit; reads require a canonical SQLite row and accept sidecar only when it exactly matches the canonical preview; delete is transactional and orphan sidecars are ignored. Existing fault-injection tests cover SQL/FTS rollback, delete rollback, stale sidecar non-authority, and sidecar write failure fallback. Source/test design PASS; these tests have not been run in this session because Governor admission is closed.
- This is source review only, not runtime proof. The Governor still blocks Cargo/service-backed testing. Stage 2 remains PARTIAL.

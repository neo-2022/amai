# Indexer runtime recovery — 2026-11-06

## Incident and recovery

At 15:31 MSK the maintenance process lost its PostgreSQL connection (`SQLSTATE E57P01`, administrator command). After the host/user-manager restart, `amai-maintenance.service` could not start because it `Requires=amai-stack.service`, and the stack unit entered failed state.

The actual stack startup blocker was a compile error in the dedicated `amai-bootstrap` binary: `src/postgres/postgres_memory_runtime.rs` references `crate::memory_card_decay` and `crate::memory_ranking`, while `src/bin/amai-bootstrap.rs` did not declare those modules. The corresponding modules already existed and were declared in `src/main.rs` as part of another workstream. Added only the two missing `#[path = "../..."] mod ...;` declarations to `src/bin/amai-bootstrap.rs`; preserved all other dirty/untracked files.

Validation and service recovery:
- `PATH=/home/art/.cargo/bin:$PATH cargo check --bin amai-bootstrap` — passed.
- `amai-stack.service` started successfully at 17:14:08 and completed successfully at 17:14:25 MSK.
- Existing `ami-postgres`, `ami-qdrant`, `ami-nats`, `ami-minio` containers were already running; compose reported each as Running.
- `amai-maintenance.service` restarted successfully at 17:14:45 MSK and remained active at last check.
- No production deployment/release was performed. No manual DB or Qdrant mutations were performed outside normal indexing.

## Index state after recovery

At 17:16:49 MSK, a Hermes incremental batch completed:
- `hermes-agent/default`: cursor advanced from 525 to 535 of 5,843 changed paths; 5,308 remained at that point.
- Batch progress log: 9/9 files, 46 chunks, 46 vectors; scope failures 0.
- `amai/continuity`: 16/16 complete.
- `bug_bounty/continuity`: 30/30 complete.
- `chimera/continuity`: 530/530 complete.
- Other previously checked queue cursors remained complete.

The next Hermes pass had already resumed by 17:17:11; last observed file `apps/desktop/electron/windows-user-env.ts` reached 29/29 chunks. Cursor advancement for this subsequent batch had not yet been captured.

Health at 17:17:12 MSK: maintenance service active, memory current approximately 1.12 GB, peak approximately 3.26 GB, OOMKills=0.

## Outstanding reconciliation gaps

The latest full-reconcile pass reported `roots_skipped=3`, `scopes_failed=0`, `budget_exhausted=true` (normal bounded-pass yield, not a scope failure). Unavailable roots reported by the worker:
- `agent_regart`: `/home/art/agent-RegArt`
- `audit_repro_20260709`: `/home/art/audit_repro_20260709`
- `proof_restore_pack_enrichment_1783879766553834021`: `/home/art/amai-proof-workspaces/restore-pack-enrichment.tG4TvF`

Do not create empty placeholder roots or change project metadata to suppress these skips. `last_full_reconciliation_epoch_ms` remains null, so full reconciliation is not yet certified. Continue from the existing queue manifests/cursors and resolve the missing-root ownership/restoration question separately.

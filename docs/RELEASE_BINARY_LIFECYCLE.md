# Managed Release Binary Lifecycle

## Purpose

## Live release record — 2026-11-09 02:23 MSK

```text
release=20261109-022311-03370269eb72
fingerprint=03370269eb72
git_head=50ef0d7cb012921f4440a651682d08869f03c1b1
source_sha256=76db65c02b59b73471d7dcfeff8876f26bddd7bc7db360bacd59e4756450e648
binary_sha256=cba6fb787b669104032aed2a58880bb2ab75d4efe8d269bdfc5029f24fbd4600
observe_pid=831091
maintenance_pid=841497
test_scope=owner-authorized-local-indexer-unit-plus-qdrant-point-id-and-api-key-isolated-integration
canonical_full_system_proof_manifest=empty
qdrant_auth=authenticated_HTTP_200; unauthenticated_HTTP_401
postgres_writer=live_PID_tagged_session_and_least_privilege_verifier_PASS
maintenance_post_release=5 successful index passes; scopes_failed=0; dirty_roots=0
rollback=not_invoked; previous immutable release retained
```

The guarded release passed its deliberately limited indexer proof scope. Local indexer unit tests, Qdrant HTTP/API-key checks, isolated Qdrant point-ID integrity and three-peer fault/recovery/load proof, release contract, maintenance shutdown/idle-window fixtures, and MCP `tools/list` 17/17 passed. The canonical full-system proof manifest remains empty; no full-system or Stage 1 completion claim is made.

Post-cutover live checks confirm both daemons execute the exact candidate binary and SHA-256. The maintenance PID `841497` exposes the dedicated least-privilege PostgreSQL writer session; the deployed-writer verifier passes. Qdrant authenticated/unauthenticated responses are HTTP 200/401, and the private-network/loopback boundary passes. Existing credentials were preserved.

The new binary's live idle-pass shutdown was exercised: the process exited normally, worker and observer states became `stopped`, dirty roots were zero, and the quiescence verifier passed. The observer shutdown timestamp was 42,905 ms newer than the final index pass. Maintenance restarted on the same release and completed five post-release index intervals without a failed job or `tuple concurrently updated` in the sampled logs. This does not yet prove bounded cancellation during an in-flight deliberately slow large-file publication.

Observe serves `/`, `/api/dashboard`, `/metrics` and `/api/snapshot` with HTTP 200. `/healthz` remains HTTP 503 because parser coverage is critical at 0.0 and three accuracy proofs are stale/unknown. Resource Governor telemetry is live in observe-only mode; provider state is partial, NVML detects the GPU, CUDA inference is unavailable, and heavy-task/infrastructure admission remains closed. Stage 1 remains `IN_PROGRESS`; the limited release enables the next team's scoped work but does not close the stage.

## Previous live release record — 2026-11-09 01:03 MSK (superseded by 02:23 MSK release)

```text
release=20261109-010123-4cabcd32cd48
fingerprint=4cabcd32cd48
git_head=50ef0d7cb012921f4440a651682d08869f03c1b1
source_sha256=4c5c6a54b157de6bb9a7336d72d17b925de85903ff5ca447d676937b01b3a6bf
binary_sha256=955c611e9a2cf3caa26680f7d5415411799a014799657f64250f6278c70fd4d5
observe_pid=623816
maintenance_pid=624705
test_scope=owner-authorized-local-indexer-unit-plus-qdrant-point-id-and-api-key-isolated-integration
canonical_full_system_proof_manifest=empty
qdrant_auth=authenticated_HTTP_200; unauthenticated_HTTP_401
postgres_writer=live_PID_tagged_session_and_least_privilege_verifier_PASS
rollback=not_invoked; both daemons match current immutable release
```

The release resolved the prior split between observe and maintenance binaries. The limited isolated proof bundle passed, including local indexer tests, PostgreSQL/Qdrant point-ID integrity, three-peer quorum/partition/recovery, Qdrant API-key proof, shutdown/recovery fixtures, and MCP tools/list 17/17. The live writer session `amai-indexer-writer:624705` is visible on a no-change pass. Both daemon executable paths and SHA-256 values match `current` and the candidate `VERSION`.

Follow-up observation through 2026-11-09 01:21:46 MSK: the 60-second code-index job completed repeatedly from 01:03 through 01:20; no `tuple concurrently updated`, panic, or failed-job event was found in sampled maintenance logs. Automatic memory extraction completed at 01:07, 01:12 and 01:17. Six current-PID jobs are `ok` with zero consecutive failures. The next scheduled consolidation cycle is still required.

At the 01:03 checkpoint, the rollout was deliberately limited and the canonical full-system proof manifest remained empty. Observe was not health-green: `/healthz` and `/metrics` returned HTTP 503 due parser coverage 0.0 from a historical `bug_bounty` JSON-only snapshot dated 2026-10-29 and three accuracy checks with evidence older than seven days. A refresh attempt using `config/red_team_retrieval_isolation.toml` failed closed before retrieval because its fixture projects `project_alpha` and `project_beta` were absent from the live project registry; no observability proof was persisted. Do not replace fixture projects with production projects without a new designed dataset, and do not lower thresholds or hand-edit snapshots. At that checkpoint Stage 1 remained `IN_PROGRESS` and second-team handoff was not yet accepted; the 02:23 limited release above supersedes that handoff status only for bounded scoped work, not for Stage 1 acceptance or full-system readiness.

This document defines how Amai runtime binaries are updated and how a planned release is distinguished from a crash, an incomplete restart, or an unsafe deployment. It applies to the local Amai runtime, especially the observe and maintenance daemons that share the stable release pointer.

A planned binary update is normal maintenance. It is not, by itself, a service failure or evidence of data corruption. It must still be recorded and verified; an unverified process restart is not considered a completed release.

## Production-readiness findings from the 2026-11-08 live release exercise

The following are observed release-path defects and required remediation items, not accepted operating behavior. They remain release blockers until fixed and independently verified.

1. **Graceful maintenance stop can be operationally unbounded in practice.** During the 2026-11-08 exercise, `systemctl --user stop amai-maintenance.service` entered `deactivating/stop-sigterm` and remained there for more than nine minutes while the legacy process continued CPU-bound work. At the 19:56 MSK observation the process had run for about 22m43s, used about 91.8% CPU, and had very large cumulative read/syscall counters; the exact cause of the in-flight CPU loop was not yet proven. A configured `TimeoutStopSec` of 7,500 seconds only prevents premature SIGKILL; it does not provide a usable operator progress signal or prove that a safe checkpoint will be reached promptly. Required fix: bounded work units/checkpoints, cancellation checkpoints between units, explicit shutdown/drain progress and phase/age telemetry, a documented maximum drain time, and a fail-closed timeout/rollback policy that never kills an active publication transaction.
2. **Shutdown admission/drain does not yet provide a sufficiently observable resume boundary for this live workload.** The indexer job remained `running` while the process was draining, and one observer root remained dirty. A release must preserve the immutable snapshot, cursor, manifest, pending changed paths and observer dirty-root state across a planned pause; it must distinguish a clean completed pass from a checkpointed partial pass. Required fix: durable, versioned checkpoint state and explicit `paused_at_checkpoint`/`resumable` semantics; resume tests must prove no skipped or duplicated publication, including files changed while paused. Do not weaken the current `dirty_roots=0` release gate until an equivalent durable dirty-event handoff is implemented and proven.
3. **Legacy configuration compatibility failed during restart.** The old active binary rejected the current `config/maintenance.toml` because `client_limit_trend_analysis_interval_seconds` (and its runtime bound) were not present. A temporary, in-memory-only compatibility overlay allowed a subsequent old-binary startup, and the original config was restored byte-for-byte. This is recovery evidence, not an acceptable production procedure. Required fix: explicit config schema/version, backward-compatible serde defaults or a versioned migration path, a candidate/previous-binary config compatibility preflight before stopping services, and a rollback test that starts the previous binary against the exact post-release config without hand-editing it.
4. **Release and operator verification interfaces need stricter contracts.** `scripts/verify_maintenance_quiesced.sh` does not implement an `--allow-pending-work` mode; passing that argument does not relax its checks. Its current contract requires stopped worker, no running jobs, successful terminal job states, and zero dirty roots. Required fix: reject unknown CLI arguments, document exact supported modes, and if checkpointed pause is implemented, add a separately named verifier with explicit invariants rather than silently relaxing the existing quiescence verifier.
5. **The current cutover is too tightly coupled to full catch-up completion.** The current verifier requires all current-worker jobs `status=ok` and observer `dirty_roots=0`; it cannot yet prove safe release while a durable catch-up queue is pending. Required fix: make release gate accept either (a) full quiescence or (b) a formally proven checkpointed pause with durable queue/observer handoff, with separate evidence and rollback paths. The release must never infer completion from an empty/old cursor alone.
6. **Startup failure diagnostics and automatic rollback need a rehearsed compatibility path.** A previous binary that cannot parse the new configuration must not be started optimistically. Before pointer activation, validate both candidate and rollback binary against the exact runtime config; after activation, verify PID, executable inode/path, SHA-256, config schema, worker state and MCP health. If any check fails, restore the prior pointer/config and verify the previous release is actually running before declaring rollback complete.
7. **The configured SIGINT graceful-stop path did not stop the live legacy process.** During the 2026-11-08 exercise, systemd entered `deactivating/stop-sigterm` after the stop request at 19:47:40. Repeated SIGINT delivery (including an explicit `systemctl kill --signal=SIGINT`) did not transition `worker.json` to `stopping`, did not emit the application's SIGINT drain log, and did not stop periodic scheduling. A later explicit SIGTERM ended PID 3842497; systemd recorded `ExecMainCode=2`, `ExecMainStatus=15`, which is signal termination, not proof of graceful shutdown. The worker, observer and active index-job state files consequently remained marked `running`; the existing quiescence verifier correctly rejected them. Source comparison identified a concrete version gap: the active immutable release was built from Git HEAD `50ef0d7`, whose `src/maintenance.rs` has no SIGINT/SIGTERM graceful signal listener, while the current candidate source has both listeners. Thus the live process was executing a binary that lacked the newer shutdown implementation. Required fix: build and test the current signal-aware source; reproduce SIGINT delivery in a disposable systemd harness using the exact candidate and rollback binaries; prove both SIGINT and SIGTERM enter the same graceful drain path; record signal receipt and phase progress; and make systemd stop completion fail closed unless the process exits normally with durable `worker=stopped`, observer shutdown timestamp and terminal job states. Do not repair stale state by hand or treat systemd `Result=success` as proof of graceful shutdown.
8. **The current source has a signal listener, but the indexer join is not yet bounded by a proven short cancellation boundary.** The candidate catches SIGINT/SIGTERM, marks worker `stopping`, stops admission, sets `code_index_shutdown`, and then joins the dedicated indexer thread. That thread checks its shutdown flag only before a pass and after the entire `refresh_registered_code_indexes` future returns; the pass itself is wrapped by `code_index_max_runtime_seconds=7200`. Thus a signal-aware binary can still wait for a long in-flight pass. A successful signal log alone is insufficient. Required fix: propagate cooperative shutdown into traversal, embedding, and backend publication; stop only at a documented safe batch/transaction boundary; persist a resumable cursor before acknowledging stop; and test shutdown latency under deliberately slow embedding plus PostgreSQL/Qdrant fault injection.

### Acceptance tests required before calling the release path production-ready

- A large-tree catch-up pause test that requests shutdown during CPU-bound traversal, reaches a bounded checkpoint, records exact snapshot/cursor/manifest and dirty-root state, and resumes without missing or duplicating any document/vector.
- Fault injection at each shutdown phase (before traversal, during traversal, during embedding, before/after PostgreSQL commit, during Qdrant publication, during observer reconciliation) proving no transaction is interrupted and no queue/lock is leaked.
- A shutdown progress report with current phase, current scope/path, batch size, completed/remaining work, checkpoint age, cancellation responsiveness, and elapsed/estimated remaining time; estimates must be evidence-based and may be unavailable rather than fabricated.
- A disposable systemd integration test against the exact candidate and rollback binaries proving SIGINT and SIGTERM are caught, graceful drain starts, no new periodic work is scheduled, in-flight publication reaches a safe boundary, final state files are durable, and the unit exits with a normal status; inject a deliberately unhandled signal path and verify the release gate rejects it.
- A cancellation-latency test that requests stop during a deliberately slow code-index pass and proves the worker reaches a durable safe cursor/transaction boundary within a declared bound far below the 7,200-second job timeout.
- A supported stale-worker recovery operation for the case where the PID is conclusively dead but durable worker/job JSON remains `running`: verify PID/process identity, lock absence, cursor/manifest integrity, and source-root re-discovery; atomically record an explicit interrupted terminal job state plus recovery audit; never rewrite state by hand or assume an interrupted in-memory dirty-root set was persisted.
- Exact-config compatibility matrix for current and previous immutable binaries, including unknown/missing fields, defaults, schema migration and rollback.
- CLI contract tests proving unsupported verifier flags fail nonzero and supported full-quiescence/checkpoint-pause modes each enforce their own invariants.
- Rehearsed cutover and rollback with both daemons, verifying exact executable SHA, service state, MCP tools, PostgreSQL writer identity, Qdrant auth/private-network state, and resumed indexer cursor.
- Post-cutover observation of CPU, RSS, read syscalls/bytes, Edge Cache query plan, indexer batch latency and queue age; no performance improvement is claimed from a schema/query-plan change alone.

Until these items pass on the exact release source tree, the graceful-shutdown design is only partially validated for this large live workload; a configured timeout or a successful unit test is not sufficient evidence of production readiness.

## Immutable release layout

- Each release is stored in its own immutable directory: ~/.local/share/amai/releases/<timestamp>-<fingerprint>/amai.
- ~/.local/share/amai/current is the single stable deployment pointer.
- A release is activated by atomically replacing the current symlink. Never overwrite a binary in an existing release directory or copy a new binary over a running executable.
- A running Linux process continues executing the inode it loaded at process start. Changing the symlink does not update that process. Both amai-observe and amai-maintenance must be restarted and then checked by PID, executable path, and SHA-256.
- Previous release directories are retained for rollback.

## Required evidence for a release

A candidate is deployable only when all of the following refer to the same source tree:

1. git_head and a full source_sha256 are recorded.
2. The required compile/test gates pass on that tree.
3. Isolated PostgreSQL/Qdrant point-ID integrity, concurrency, failure, cancellation, recovery, cluster-consistency, and least-privilege proofs pass. Proof services use disposable containers and must not mutate production PostgreSQL or Qdrant.
4. The isolated Qdrant API-key client proof passes against a disposable authenticated Qdrant instance.
5. Before the current pointer changes, the live Qdrant runtime gate confirms that the protected .env key matches the running container, unauthenticated requests receive HTTP 401, authenticated requests receive HTTP 200, and Qdrant remains private/loopback-bound.
6. The proof manifest records the same git_head and source_sha256 as the release.
7. The release directory VERSION records the source hash, binary SHA-256, API-key proof artifact, point-ID proof artifact, proof source hash, proof Git HEAD, test scope, and build time.
8. The candidate passes the MCP initialize / tools/list probe.
9. The maintenance/indexer is at a verified safe boundary. The release process must acquire the deployment-exclusion lock and confirm the job is idle; it must never interrupt an active batch or a PostgreSQL/Qdrant publication transaction.
10. After activation, both daemons must run the exact new release, pass health checks, and pass scripts/verify_qdrant_point_id_writer_deployment.sh.

A binary that was built before later source changes is stale, even if it contains the expected strings or markers. Marker presence is only a static prerequisite; it does not replace the isolated behavioral proofs.

## PostgreSQL writer contract

The indexing process must use the dedicated writer identity:
- AMI_REQUIRE_INDEXER_POSTGRES_DSN=1;
- AMI_INDEXER_DB_USER=ami_indexer;
- a non-empty AMI_INDEXER_POSTGRES_DSN whose username/database identity matches the declared writer identity;
- the ami_indexer role must remain non-superuser, without role/database creation privileges or unexpected role memberships;
- table, column, and default privileges must be least-privilege and explicitly checked.

A successful connection using an administrative or application DSN does not prove the dedicated writer contract. The isolated proof must show the actual writer operations succeed under the dedicated role and forbidden privilege escalation paths fail.

### Automatic provisioning and lifecycle ownership

Provisioning is an Amai-managed operation, not a manual operator checklist. During the approved bootstrap/reconciliation lifecycle, Amai must use its already-provisioned administrative/bootstrap identity to create or reconcile the dedicated `ami_indexer` role, generate or securely obtain its password, apply the exact least-privilege grants, materialize the matching writer DSN and strict-mode settings in the protected runtime secret store, and then verify the effective identity and privileges through a fresh writer connection. The application writer must never provision itself by silently elevating its own connection. Existing `ensure_configured_indexer_writer_role` / `ensure_indexer_writer_role` code reconciles the role when the configured admin bootstrap path runs; it does not by itself prove that secret generation, protected DSN materialization, service environment refresh, or the entire lifecycle is automated end to end. Those orchestration steps must be implemented and proven before claiming full automation.

The same automation must be idempotent, rotation-aware, auditable without logging secret values, and fail closed on partial provisioning. Bootstrap/admin credentials and the runtime writer credential remain distinct. No person should have to manually create the role or copy credentials between services during normal Amai operation.

## Qdrant authentication contract

The runtime and the Qdrant server must enforce the same API key. Merely having AMI_QDRANT_API_KEY in .env is insufficient.

Required state:
- AMI_REQUIRE_QDRANT_API_KEY=1 for the Amai runtime;
- a non-empty API key of at least 32 bytes;
- the running Qdrant container must receive the same key through QDRANT__SERVICE__API_KEY;
- the authenticated Compose overlay must keep Qdrant on its private network;
- if Prometheus monitoring is enabled, its Qdrant scrape must use the generated read-only key file.

Qualification commands:
- AMI_REQUIRE_QDRANT_API_KEY=1 ./scripts/render_monitoring_config.sh;
- ./scripts/check_qdrant_authenticated_compose.sh;
- ./scripts/proof_qdrant_api_key.sh.

Production activation is a coordinated cutover, not a standalone container toggle. Before enabling server-side authentication, stop/restart all Amai Qdrant clients as one controlled operation so an old binary without API-key support is never left running against an authenticated server. Verify that unauthenticated requests are rejected and authenticated requests succeed. Preserve the existing state/qdrant persistent volume.

Rollback must restore a compatible pair: if reverting to a binary that does not support Qdrant authentication, first restore the prior Qdrant server auth mode, then restart that old binary. Never roll back only the Amai executable while leaving Qdrant authentication enabled.

### Automatic Qdrant credential provisioning and coordinated activation

Qdrant credential lifecycle must also be owned by Amai's deployment/bootstrap orchestration. Amai must generate a cryptographically random high-entropy key when none exists, store it only in a protected secret location (owner-only permissions; never in tracked config, command-line arguments, logs, proof artifacts, or dashboard output), and distribute the same secret to the Qdrant server, all Amai clients, REST/observe consumers, and the optional Prometheus read-only scrape configuration. It must render and validate the authenticated Compose/network configuration, verify authenticated and unauthenticated behavior against an isolated disposable Qdrant first, and only then schedule a coordinated production cutover at a safe maintenance boundary.

Credential creation, persistence, rendering, container restart/recreation, client restart, health verification, and rollback must be one idempotent, recoverable orchestration workflow. Rotation must account for cached client identity and all consumers. A partial failure must leave the existing compatible production state intact or perform a verified rollback; it must not leave Qdrant requiring a key while any live Amai client lacks it. No manual secret generation, `.env` editing, Compose invocation, or per-service credential copying is part of the intended normal operating procedure.

**Implementation status (2026-11-08):** Amai-owned initial credential provisioning and guarded release activation are implemented in `scripts/ensure_runtime_credentials.sh` and `scripts/amai_release.sh`. The provisioner creates 256-bit hexadecimal PostgreSQL writer/Qdrant secrets only when values are blank or template placeholders. It preserves existing non-placeholder PostgreSQL passwords (including legacy values that are not 64-hex) and existing Qdrant keys of at least 32 bytes; a shorter non-placeholder Qdrant key fails closed and requires explicit coordinated rotation. When it generates a writer password, it aligns the writer DSN with that password, writes `.env` atomically with mode 0600, and remains idempotent. Routine bootstrap/monitoring must not silently rotate an existing PostgreSQL password; any such rotation requires a coordinated DB-role/DSN change and rollback. It enables Qdrant strict mode automatically only for a fresh install or a current release whose binary SHA and PASS API-key proof provenance match; an older/unproven active binary keeps strict mode deferred. The guarded release explicitly opts into strict mode only after acquiring the maintenance/indexer exclusion.

The release cutover now drains maintenance before stopping it: `maintenance serve` handles SIGINT and SIGTERM, stops scheduling new periodic work, lets each in-flight memory-extract/consolidation/quarantine/retention/cleanup job finish its current bounded operation, joins those tasks, and joins the filesystem observer and code-index worker. The release derives `TimeoutStopSec` dynamically from every top-level `*_max_runtime_seconds` bound in `config/maintenance.toml` (excluding startup-only work) plus 300 seconds, so newly added periodic jobs are included automatically, then verifies the worker/observer states and every current-worker job JSON show a successful terminal state before proceeding. The post-stop verifier explicitly requires `automatic_code_index_refresh` even if an older worker inventory omits it, requires every current-worker job to be PID-bound and `status=ok`, rejects any `running`/`degraded`/`error` state, and requires the stopped observer to report `dirty_roots=0` with a timestamp no earlier than the completed code-index pass. The observe HTTP server also handles SIGINT/SIGTERM through Axum graceful shutdown, stopping new requests and draining in-flight requests; its service receives a 300-second stop bound. Release verifies that observe is inactive, not in systemd `failed` state, and has `MainPID=0`; maintenance verification likewise rejects a failed service result, a still-live maintenance PID, a non-stopped worker, an observer marker not proven to belong to the dead maintenance PID, nonzero stopped `dirty_roots`, observer state older than the completed code-index pass, missing/unbound/unsuccessful current-worker job state, or any job JSON still marked `running`. The legacy binary does not persist an observer-stopped marker; its stale `running` observer state is accepted only when its PID exactly matches the now-dead maintenance process. Because the active legacy binary does not honor the new deployment lock, immediately before stop the release also requires `verify_maintenance_release_idle_window.sh`: fresh worker/observer heartbeats (observer poll must postdate the last completed code-index pass), zero dirty roots, no full reconciliation due inside 30 seconds, and every current-worker periodic/code-index job successful with its next due time outside the 30-second stop window. It then sends SIGINT (the legacy handler joins the code-index thread) and verifies all jobs are quiescent; an interrupted detached job leaves `running` state and blocks Qdrant auth cutover. Only after both legacy daemons have stopped cleanly does the cutover back up `.env`, prepare/render/check the protected config, activate the authenticated Compose overlay, verify live authenticated/unauthenticated behavior and private-network isolation, run candidate bootstrap to reconcile the dedicated PostgreSQL writer role, then switch the immutable release pointer and restart/verify both daemons. The dedicated writer connection tags its PostgreSQL session as `amai-indexer-writer:<maintenance PID>`; `scripts/verify_postgres_indexer_writer_runtime.sh` confirms that the protected writer DSN authenticates as the declared role/database, checks role flags/memberships/ownership, exact table SELECT/INSERT/DELETE surface, the explicit column UPDATE allowlist, zero sequence write privileges, global/schema default ACLs, schema/database CREATE boundaries read-only, and observes that exact PID-tagged session in `pg_stat_activity`. Failure restores the exact prior `.env`, restores the *previously observed* Qdrant auth mode, and—if candidate bootstrap had begun—re-runs candidate bootstrap with the restored prior writer DSN/password followed by `verify_postgres_indexer_writer_runtime.sh --identity-only` before any service restart. The protected `.env` backup is deleted only after rollback verification; if restoration fails it is retained for manual recovery and both daemons remain stopped. Observe/maintenance are restarted only if they were active before cutover; previously inactive services remain inactive. Existing non-placeholder PostgreSQL writer credentials are preserved, so the normal release path does not silently rotate the live DB password. An inconsistent pre-existing server/.env auth pair blocks before mutation. Bootstrap/stack startup and MCP/maintenance launchers load the canonical protected credentials rather than inherited stale credential variables; legacy current binaries defer auth instead of being stranded.

The focused Qdrant API-key proof runner now supplies intentionally unreachable disposable PostgreSQL DSNs required by `AppConfig::from_env`, after clearing all production PostgreSQL credentials; the test itself performs no PostgreSQL connection. The latest source/runner-bound artifact is `target/qdrant-api-key-proof/20261108T090042648247239/` (source SHA-256 `5c94cc49b10548f1073b8a9e320917f33116bf535f83ad3bd8d284182e5da630`): authenticated gRPC, REST, Bearer metrics and unauthenticated rejection all PASS. The manifest records the proof-runner SHA, Rust/Cargo versions and immutable Qdrant image ID/digest. Release now recomputes this exact API-client source subset hash and rejects a proof that merely shares Git HEAD but was run against older uncommitted source.

This is implemented code with fixture/static and isolated proof, not yet a completed production cutover. Initial credential provisioning is idempotent; a separately exercised live credential-rotation/recovery cycle remains an explicit acceptance item. Do not claim production Qdrant auth or the Stage 1 deployment gate is complete until the current-tree full proof, guarded cutover, deployed-binary verifier, PostgreSQL writer identity and post-cutover runtime checks all pass.

### Cross-role design and implementation review — 2026-11-08

The credential lifecycle was reviewed as eight independent analytical perspectives by the external indexer executor (these are review lenses, not claims of eight human participants):

| Perspective | Review conclusion and implemented safeguard |
|---|---|
| Architecture | One Amai-owned provisioning path; `.env` is the protected canonical runtime secret file, and immutable release `VERSION` binds the current binary to its API-key proof before ordinary bootstrap may enable strict auth. |
| PostgreSQL/data | Admin/bootstrap identity remains separate from `ami_indexer`; generated password and writer DSN are aligned atomically, existing non-placeholder writer passwords are preserved, then schema bootstrap reconciles exact grants. The deployed-writer verifier checks exact table and column grants, sequence/default ACLs and identity without printing credentials. Runtime strict mode has no admin fallback. |
| Qdrant/storage | The same key is applied to Qdrant server, Amai gRPC/REST clients and Prometheus Bearer scrape. Auth Compose overlay is applied only in the guarded transition. |
| Security | 256-bit secrets, mode-0600 `.env` and Prometheus secret file, symlink/owner checks, atomic replace + fsync, no secret values in logs/artifacts, stale inherited credential variables cleared by service launchers; isolated Qdrant auth proof uses only a disposable random key and intentionally unreachable PostgreSQL DSNs after clearing production identities. |
| SRE/recovery | Release acquires its deployment-exclusion lock. The legacy active binary does not honor that new lock, so the guarded path additionally waits for the code-index state to be idle, sends SIGINT (legacy handler joins the code-index thread), then verifies every periodic job is no longer `running`; if an old detached job was interrupted, its stale `running` state blocks Qdrant auth cutover and triggers rollback/retry. The new binary drains admitted periodic jobs and observer explicitly. The release computes `TimeoutStopSec` from every configured job runtime plus margin. Observe uses Axum graceful HTTP shutdown. The previous `.env` and actual Qdrant auth state are captured; if candidate bootstrap begins, rollback also re-applies the previous PostgreSQL writer DSN/password/role contract through candidate bootstrap and verifies it in identity-only mode before any daemon can restart. Only services active before cutover are restarted; a failed rollback retains the protected `.env` backup and leaves both daemons stopped. An inconsistent initial server/`.env` pair blocks before mutation. |
| Adversarial QA | Fixture proof covers fresh generation, DSN/password alignment, idempotence, symlink rejection, legacy binary deferral, explicit guarded override and matching binary/proof provenance. Isolated Qdrant 1.17 proof covers gRPC, REST, Bearer metrics and unauthenticated rejection; its manifest binds the runner and immutable image digest. Static cutover proof checks operation ordering and rollback branches. Legacy shutdown fixture accepts a stale observer marker only when its PID equals the stopped worker and rejects a mismatched PID. |
| Performance | Provisioning and credential validation are deployment/startup operations; no per-batch indexing hot path was added. |
| Maintainability/acceptance | Bootstrap, stack startup, maintenance and MCP launchers use the canonical secret source. Production acceptance remains pending; fixture/static proofs do not substitute for the live release verifier or an independent rotation/recovery drill. |

Cross-role resolution: never turn on server-side Qdrant authentication while an old client remains active; never update PostgreSQL role password without keeping its DSN in sync and a tested reverse path; never stop maintenance until it can drain all active periodic jobs; never accept an inactive-but-failed service as a successful drain; never restart either daemon until previous binary, `.env`, Qdrant auth and PostgreSQL writer identity are verified. If rollback verification fails, retain the protected backup and leave both daemons stopped rather than reconnecting with uncertain credentials.

### Maintenance/observe graceful-shutdown implementation audit — 2026-11-08

This is the post-implementation review of the shutdown boundary, performed by the external executor through eight independent analytical perspectives (not eight human participants):

| Perspective | Post-implementation finding | Result |
|---|---|---|
| Architecture | SIGINT/SIGTERM closes admission before joining workers; periodic work is drained before the code-index worker and observer are joined; observe uses Axum graceful shutdown. Release keeps the indexer deployment lock across the stop/cutover boundary. | PASS within reviewed scope |
| Data/storage | A run permit remains held through `finish_job_state`; shutdown waits until every admitted periodic run has persisted its terminal state. The code-index worker is independently required to finish with `status=ok`; observer shutdown state must be newer than that pass and report zero dirty roots. | PASS; focused Tokio drain test 1/1 |
| Adversarial QA | The admission mutex closes the start-vs-stop race; active-run count plus `Notify` handles the last-completer wakeup; the regression test blocks an in-flight job and proves the drain waits and does not schedule a second run. Quiescence fixtures reject `running`/`degraded` jobs, a failed systemd unit, symlinked state, nonzero dirty roots, observer state older than the completed code-index pass and a mismatched legacy observer PID; they accept the legacy stale `running` observer marker only when its PID equals the dead maintenance process. Idle-window fixture rejects dirty roots, in-flight periodic jobs, imminent full reconciliation, a code-index pass due inside the safety margin and symlinked state. Timeout fixture proves a future-added `*_max_runtime_seconds` key is included automatically. | PASS for source/fixture evidence |
| Security | Shutdown adds no shell execution, privilege escalation, process killing or cgroup mutation. Quiescence verifier uses `lstat`, owner/type/size checks and rejects symlinked or malformed worker/observer/job state. Drop-ins are written under a mode-0700 user config directory with mode-0644 unit fragments; no credentials enter logs. | PASS |
| SRE/recovery | Maintenance timeout is derived dynamically from every configured code-index/periodic runtime +300s (7,500s at this config); observe gets 300s. Release applies the timeout helper when either service is enabled or active, including manually started disabled observe, and configures only services that exist in that state. Because the legacy daemon does not honor the new lock, a fresh idle-window proof (observer fresh, dirty roots zero, no full reconciliation or periodic/code-index job due within 30s) precedes SIGINT. Release verifies inactive/non-failed maintenance, stopped worker, observer stopped or legacy-stale with matching dead PID, zero dirty roots, observer timestamp after the code-index pass, all current-worker jobs PID-bound and `status=ok`, no running/error jobs, inactive/non-failed observe and `MainPID=0` before credential transition. | PASS for guarded ordering; live cutover pending |
| Performance | No hot-path indexing work is added. Shutdown wait is bounded by configured job/runtime contracts; no claim is made that 7,500s is an observed shutdown latency. | PASS; actual stop duration not benchmarked |
| Maintainability | Runtime bounds come from `config/maintenance.toml`; systemd drop-ins are generated idempotently by one script; proof and operator/release docs are synchronized. | PASS |
| Independent acceptance | `cargo check --all-targets --offline --locked` PASS; resource provider tests 10/10, dashboard observe-only card test 1/1, Tokio shutdown drain test 1/1; idle-window, shutdown and Qdrant cutover contract proofs PASS; touched-file rustfmt and `git diff --check` PASS. Repository-wide `cargo fmt --all -- --check` remains blocked by unrelated/concurrent formatting drift. | PASS for local source/build/test scope; live guarded release remains blocked by active maintenance |

**Corrective review item closed:** an inactive systemd service alone was insufficient evidence because a process can exit non-zero during shutdown. The verifier now explicitly rejects `systemctl is-failed`; the observe cutover also requires `MainPID=0`. Fixtures assert the failed-service, in-flight-job and symlinked-state negative paths. State reads reject non-regular, foreign-owned, oversized or malformed JSON.

**Deployed-writer verifier follow-up — pre/post review:** before editing `scripts/verify_postgres_indexer_writer_runtime.sh`, the eight-perspective review found that its read-only SQL checked role flags, memberships, ownership and CREATE boundaries but did not assert the exact runtime table/column/sequence/default-ACL surface. The correction now mirrors `connect_indexer_writer_if_configured`'s table-level contract, rejects extra UPDATE grants and write-capable default ACLs, requires the complete explicit column UPDATE allowlist, and confirms zero sequence write privileges. The post-change source/contract audit passes and the release proof asserts the key catalog checks; actual PostgreSQL execution remains pending the disposable full proof and guarded deployment. No production service, systemd drop-in, database, Qdrant container, credential or release pointer was changed by these implementations.

## Planned update versus failure

A normal release may cause the expected systemd stop/start sequence and new process IDs. Record:
- release timestamp and fingerprint;
- previous and new release directories;
- previous and new binary SHA-256 values;
- source Git HEAD and source SHA-256;
- proof artifact and test scope;
- old and new observe/maintenance PIDs;
- service health and deployed-writer verifier result;
- whether Qdrant authentication was newly enabled or was already active.

Classify the event as planned release update only after both services are confirmed on the new binary and all release gates pass. If an old PID remains, a new PID fails health, the verifier fails, or the release pointer and process executable disagree, classify the deployment as incomplete/rolled back and investigate. Do not describe an incomplete cutover as a successful planned update.

## Current inspection checkpoint — 2026-11-08

This checkpoint records the state before the next coordinated release; it is not a release-success record.

- The running daemons still execute release 20261107-122935-3452818cff8c, binary SHA-256 a683665e5412fc9304c1a1339ae8c63150370d01e776b9673720756eb70ca9b9.
- target/release/amai had a different SHA-256, but it was built at 01:31 and predates later source changes. It is not accepted as the current-tree release candidate.
- The maintenance daemon was actively catching up changed files using local ONNX code embeddings. It must reach an idle/safe state before the release cutover.
- The active daemons still execute release `20261107-122935-3452818cff8c`, binary SHA-256 `a683665e5412fc9304c1a1339ae8c63150370d01e776b9673720756eb70ca9b9`; this is the legacy runtime and has not been switched.
- The active maintenance process's inherited `AMI_QDRANT_API_KEY` differs from the protected `.env`; the PostgreSQL writer DSN/password and strict-mode flags match. The launchers now clear inherited security-critical credential variables and reload the canonical `.env` before creating clients.
- Read-only inspection found `.env` Qdrant key material is already 64 hexadecimal characters, but `AMI_REQUIRE_QDRANT_API_KEY=0`; the live Qdrant container has no server-side key. The key value and fingerprints are intentionally omitted. The earlier note calling the `.env` key a placeholder was incorrect and is superseded by this checkpoint.
- `AMI_INDEXER_DB_PASSWORD` in `.env` is a present non-placeholder legacy value (21 characters; the value is intentionally not disclosed), and the running maintenance process uses the same value. The provisioner now preserves this password and its matching writer DSN; no live PostgreSQL credential was changed. Fresh installations with a template placeholder still receive a generated 256-bit password.
- `bash scripts/verify_qdrant_unauthenticated_runtime.sh` PASS at the latest read-only check: Qdrant currently has no server API key, unauthenticated REST returns HTTP 200, Qdrant is isolated on `agent-memory-index_qdrant_private`, and REST/gRPC host ports are loopback-only. This confirms the rollback baseline; it does not mean authentication is enabled.
- Local fixture proofs for automatic credential generation/idempotence/legacy-binary deferral/guarded override, preservation of an existing non-placeholder PostgreSQL password and matching DSN, fail-closed handling of a short existing Qdrant key, stack bootstrap selection, and release cutover ordering/rollback contract pass. They do not mutate the production `.env`, Qdrant, PostgreSQL, containers or services.
- `scripts/amai_release.sh` no longer requires live auth before the release that introduces auth. It verifies the previous server/.env pair, excludes and stops maintenance, provisions credentials, activates and verifies Qdrant auth, runs candidate PostgreSQL bootstrap, then switches/restarts/verifies. On failure it restores the prior auth mode and only restarts maintenance after rollback verification.
- Stage 1 remains blocked pending the current-tree full isolated proof, safe production cutover, live dedicated-writer identity, post-cutover daemon provenance and current exact-set/alias reconciliation.

## Release record template

For each completed release append a record with:

    release_timestamp=
    release_fingerprint=
    previous_release=
    previous_binary_sha256=
    new_release=
    new_binary_sha256=
    git_head=
    source_sha256=
    proof_artifact=
    proof_git_head=
    proof_source_sha256=
    test_scope=
    observe_old_pid=
    observe_new_pid=
    maintenance_old_pid=
    maintenance_new_pid=
    qdrant_auth_before=
    qdrant_auth_after=
    health_checks=
    deployed_writer_verifier=
    rollback=
    classification=planned_release_update

Never record classification=planned_release_update until the new running processes and all gates have been verified.

## PostgreSQL writer credential rollback audit — 2026-11-08

A post-implementation eight-perspective review found that the first coordinated rollback draft restored `.env` and Qdrant auth but did not reverse a PostgreSQL writer password change if candidate `bootstrap stack` succeeded and a later release gate failed. That could leave the restored DSN out of sync with the database role. The same review found unconditional observe restart, potential startup of a service that had been inactive before cutover, insufficient proof that the `.env` backup was complete, and deletion of the backup after an unverified rollback.

The release state machine now sets `POSTGRES_WRITER_TRANSITION_STARTED` before candidate bootstrap. On rollback it restores the previous immutable release pointer and byte-verified mode-0600 `.env` backup, restores the previously observed Qdrant auth mode, and—when the previous `.env` contains a dedicated writer DSN/user/password—runs candidate bootstrap with those restored values followed by `verify_postgres_indexer_writer_runtime.sh --identity-only`. Only after those steps pass may it restart services that were active before cutover. Previously inactive services remain inactive. If any pointer, backup, Qdrant, PostgreSQL or service restoration step fails, it retains the protected backup and leaves both daemons stopped. The release now also refuses to begin without an executable previous immutable release and refuses to cut over from an already-failed service.

The identity-only verifier reuses the same direct writer-DSN identity and read-only role/ACL checks as the live verifier but does not require a maintenance PID; live post-release acceptance still requires the exact PID-tagged `pg_stat_activity` session. This separates rollback credential restoration from proof that a newly deployed daemon has adopted the writer.

Post-implementation audit perspectives: architecture — PASS, cross-store credential transition is explicit and reversible; PostgreSQL/data — PASS for restoring prior DSN/role contract through the same bootstrap code plus independent identity-only check; Qdrant/storage — PASS, previous server auth is restored before candidate DB bootstrap; security — PASS, no secret in argv/logs and backup retained on failure; SRE/recovery — PASS for fail-closed service restoration and prior active-state preservation; adversarial QA — PASS for static order assertions and failure guards; performance — no runtime hot-path impact; maintainability — docs, Skill, tracker and proof contract synchronized. The review perspectives are analytical roles performed by the external executor, not claims of separate human reviewers.

`bash -n`, `proof_release_qdrant_auth_cutover_contract.sh`, `proof_runtime_credentials.sh` and `git diff --check` PASS. No production `.env`, PostgreSQL role/password, Qdrant key/container, service state or release pointer was changed.

## Stale maintenance recovery and exact-binary cutover guard — 2026-11-08

The live 2026-11-08 release exercise ended the legacy maintenance PID by SIGTERM, leaving durable state files marked `running`. Hand-editing those files or relabeling the interrupted pass as `ok` is prohibited. A narrowly scoped, fail-closed recovery path is now implemented:

- `scripts/maintenance_stale_recovery.py --preflight` is read-only. It requires systemd to report the same stopped invocation as inactive/dead, `MainPID=0`, `ExecMainCode=2`, `ExecMainStatus=15`, `Result=success`, and a matching persisted `ExecMainPID`; it rejects a live/reused PID or any other same-user Amai maintenance process.
- Recovery requires the code-index deployment lock and release lock to be free; all required job state files must belong to the old worker and every non-index periodic job must have a successful terminal state with valid timestamps.
- All 16 current queue manifest/cursor pairs were validated read-only: schema versions, matching snapshot IDs, safe relative changed paths, in-range cursor positions, and `complete=true` at the end of each snapshot. Orphan manifests/cursors, incomplete cursors, malformed state, and any Qdrant orphan-cleanup marker block recovery.
- The recovery operation writes a mode-0600, invocation-bound audit journal with a prepared/completed phase, queue and state hashes, old systemd invocation/PID identity, and the exact startup rediscovery source fingerprint. It atomically changes only the stale worker, observer, and code-index job state records to `interrupted`; it does not claim a graceful stop or successful indexing pass.
- The observer's existing `dirty_roots=1` is preserved, not cleared. The current startup contract guarantees rediscovery: if full reconciliation is due, the new worker scans all valid roots; otherwise the fresh observer marks every initial watched root dirty. The audit is bound to the exact `src/maintenance.rs` hash so this guarantee cannot silently drift before cutover.
- `verify_maintenance_quiesced.sh` remains strict by default and rejects unsupported arguments. Only the release script may opt into `--allow-recovered-interruption`, which requires the completed recovery audit, unchanged queue manifests/cursors, unchanged dirty-root count, dead old PID, and all other periodic jobs terminal.
- The release script recognizes only this audited interrupted state, acquires the normal deployment lock, then follows the existing coordinated Qdrant/PostgreSQL/binary transition. After restart it now verifies that observe and maintenance `/proc/<pid>/exe` resolve to the exact immutable candidate and that their live executable SHA-256 equals the candidate `VERSION`; the new code-index job must be owned by the new maintenance PID and start after the recovery timestamp.

The recovery fixture proof covers successful/idempotent recovery, incomplete cursor rejection, live PID rejection, held deployment-lock rejection, strict-mode rejection, and explicit recovered-mode acceptance. `proof_maintenance_stale_recovery.sh`, `proof_maintenance_shutdown_contract.sh`, and `proof_release_qdrant_auth_cutover_contract.sh` PASS after implementation. These are fixture/static proofs; the production recovery and cutover have not yet been executed.

Cross-role post-implementation audit (analytical review perspectives, not separate human reviewers): architecture — PASS for explicit interrupted-state transition and gated release; data/storage — PASS for cursor/manifest integrity and mandatory full-root rediscovery, with the in-flight pass itself still classified interrupted; security — PASS for owned regular files, no-follow reads/locks, exact PID/invocation binding and mode-0600 audit; SRE — PASS for fail-closed stale-process recovery and exact executable/SHA checks, production cutover pending; adversarial QA — PASS for fixture negative cases and unsupported CLI rejection; performance — no hot-path work added, startup root fingerprint/reconciliation cost remains to be measured; maintainability — PASS for standalone recovery operation, journal, proofs and synchronized docs; independent acceptance — fixture/static scope PASS, live operational adoption pending.

Remaining limitation: the candidate's code-index worker still checks shutdown only outside the in-flight refresh pass; a graceful stop can therefore wait up to the configured 7,200-second code-index runtime bound. Do not claim low-latency cancellation. Safe cooperative cancellation at transaction/publication boundaries and exact-binary signal/fault-injection rehearsal remain required. The canonical full-system proof manifest is still empty; this release scope must remain labeled as limited local indexer unit plus isolated Qdrant proofs.

Next release action: run the owner-authorized pipeline against the now-updated scripts/source, apply the audited recovery only after its live preflight passes, and require the exact candidate executable SHA for both daemons plus the live PostgreSQL writer and Qdrant checks before declaring the binary update complete.

## Qdrant startup-readiness retry and rollback restoration — 2026-11-08

The second guarded cutover attempt reached the authenticated Qdrant activation step, recreated the Qdrant container, and then received a transient TCP connection reset from the API before the server was ready. The release correctly stopped before current-pointer switch and before candidate PostgreSQL bootstrap. Its rollback restored the protected pre-cutover .env byte-for-byte and recreated Qdrant in the previous unauthenticated mode, but its one-shot readiness check raced container startup.

Live restoration evidence: .env SHA-256 equals the protected backup SHA-256 90c9edd32f6f271006e91c196f707f9f19d0062d8eb932790e5fcf343329174b; AMI_REQUIRE_QDRANT_API_KEY=0; running Qdrant container has no server API-key environment entry; Qdrant v1.17.0 recovered memory_cards_v1 and code_chunks_v1 collections from the existing state/qdrant persistent mount; unauthenticated runtime verifier PASS; Qdrant private-network membership and loopback-only ports PASS; HTTP /, /healthz and /readyz return 200 on the configured loopback endpoint. The old observe service was restored and verified HTTP 200 with the old immutable binary SHA. Current pointer remains the old release; maintenance remains stopped pending a successful release.

Added scripts/qdrant_http_probe.py, a bounded readiness helper used by both authenticated and unauthenticated runtime verifiers. It retries only transient transport failures and HTTP 502/503/504 for up to 45 seconds; authentication responses such as 401/403 and other application statuses are returned immediately and remain hard failures. Added scripts/proof_qdrant_http_probe.sh with local HTTP fixtures proving connection-reset recovery, transient-503 recovery, and immediate 401 rejection. The release pipeline runs this proof before the credential transition.

Post-change audit perspectives: architecture — PASS, readiness is an explicit gate before binary/credential adoption; storage/data — PASS, persistent Qdrant collections recovered and were not deleted/reinitialized; security — PASS, previous .env and unauthenticated/private runtime are byte/config verified; SRE — PASS for bounded retry and verified old observe restoration, next live cutover pending; adversarial QA — PASS for reset/503/401 behavior; performance — startup wait is bounded at 45 seconds and has no steady-state query-path impact; maintainability — PASS, shared helper avoids duplicated retry semantics; independent acceptance — fixture and live rollback-state verification PASS, new authenticated cutover pending.

The failed candidate fingerprint bc88d7105cbf is not deployable because the readiness helper and proof were added after its build. Rebuild against the new exact source/script tree. Do not remove the retained mode-0600 pre-cutover backup until a later successful release has completed and the rollback state is no longer needed.

## Evidence-trigger privilege boundary and graceful degraded-job recovery — 2026-11-08

The deployed candidate was running but code-index publication was operationally degraded. The first production error was permission denied for table evidence_nodes; after the first role-owner correction, the next live failure was permission denied for table task_evidence_edge_events. The writer identity itself remained intentionally denied direct graph-table access. The missing privilege belonged to the trigger execution boundary, not to the indexer writer.

The durable fix is implemented in the source tree:
- amai_evidence_trigger_owner is a dedicated NOLOGIN/NOINHERIT role with no memberships, no elevated attributes, no schema/database CREATE, no sequence access, no unexpected ownership/default ACLs, and exact graph SELECT/INSERT privileges plus four column-level UPDATE privileges.
- ami.auto_capture_canonical_evidence() and ami.auto_audit_deleted_evidence_source() are SECURITY DEFINER, owned by that role, with fixed search_path=pg_catalog, ami. PUBLIC EXECUTE is revoked from both; existing triggers are exercised after the revoke.
- The owner role now receives SELECT as well as INSERT on ami.task_evidence_edge_events. The isolated create/update/delete path demonstrated that INSERT-only was insufficient for the complete trigger chain.
- Bootstrap ownership transfer and privilege reconciliation run inside the same schema-bootstrap transaction. If role provisioning fails, the DDL and ownership transfer roll back together. A current schema still invokes the reconciliation helper to repair ACL drift.
- scripts/verify_postgres_indexer_writer_runtime.sh checks the dedicated evidence-trigger owner contract in both live and identity-only modes; it also verifies that the writer role retains no direct graph-table access.
- The disposable PostgreSQL/Qdrant integration proof passed the full dedicated-writer create/update/delete path, immutable evidence revision count, direct graph-access denial and deliberate privilege-drift repair. The point-ID proof was run with the three-peer cluster proof explicitly skipped in this focused repair pass; that is not a full release PASS. Cargo check, rustfmt, shell syntax, static release contract and git diff --check passed.

The prior release-idle gate could not accept a clean maintenance stop while the index job remained degraded, even though the job was terminal, all persisted queue cursors were complete and the observer had a dirty root that must be rediscovered. A safe recovery extension now supports a verified graceful stop with a successful or known-degraded code-index job and narrowly allowlisted degraded periodic jobs, as well as the previously supported signal-terminated stale worker:
- A clean systemd exit (ExecMainCode=1, ExecMainStatus=0, Result=success) is accepted only when worker and observer state are both stopped, the code-index job is degraded with a recorded failure count/error, all required periodic jobs are successful, and the observer timestamp postdates the last code-index attempt.
- The recovery still requires the exact systemd invocation/PID match, absent old PID and no other same-user maintenance worker, free indexer/release locks, 16/16 complete and matching queue manifest/cursor pairs, an empty Qdrant cleanup-marker queue, and the exact source-root rediscovery contract.
- The audit records the original degraded error and previous state hashes. It changes only worker/observer/index-job records to interrupted, preserves the dirty-root count, and requires startup rediscovery. It never marks the failed job ok.
- Terminal job-state files left by an older worker but absent from the current worker's job inventory are tolerated only if they are well-formed and not running; required current-worker jobs remain PID-bound and successful.
- The fixture proof covers both signal-interrupted recovery and graceful-stop/degraded recovery, including preservation of the original task_evidence_edge_events error and an unregistered stale terminal job file.

Live recovery was executed after a normal systemd stop at 21:56:52 MSK: old maintenance PID 11383 exited normally (ExecMainCode=1, ExecMainStatus=0, Result=success); the recovery audit is state/maintenance/recovery/stale-maintenance-047bcb3ce5554b22a358b472f3d617aa.json. All 16/16 queue pairs passed; dirty_roots=1 was preserved; five periodic jobs were successful; no Qdrant cleanup markers remained. maintenance_stale_recovery.py --verify and verify_maintenance_quiesced.sh --allow-recovered-interruption PASS. Strict quiescence verification continues to reject this recovered state by design.

Production PostgreSQL has not yet been migrated with the new trigger-owner grants; the currently deployed binary remains operationally degraded until the exact candidate bootstrap runs. The next step is the owner-authorized guarded release pipeline, followed by read-only role verification, exact executable SHA verification for both daemons, a successful new-PID code-index pass, PostgreSQL/Qdrant consistency checks, and a deployed writer proof. The second team must not resume before those live checks pass.

### Follow-up — concurrent trigger-owner reconciliation race

The first repaired production boot showed that the trigger-owner role helper was called by several periodic jobs concurrently through the bootstrap cache path. PostgreSQL reported tuple concurrently updated during concurrent role/function DDL. The code-index pass itself completed with scopes_failed=0, but memory-consolidation and memory-extraction jobs failed at startup; import-packet resolution intermittently retried and later succeeded. This is a separate concurrency defect from the missing edge-event SELECT privilege.

The source fix now serializes evidence-trigger owner reconciliation with both:
- a process-wide Tokio mutex, preventing same-process maintenance tasks from concurrently issuing role/function DDL even when they use different PostgreSQL clients;
- a transaction-scoped PostgreSQL advisory lock, serializing other processes and ensuring the lock releases automatically on commit/rollback.

The non-transactional helper is now a transaction wrapper; schema bootstrap already inside its DDL transaction calls the in-transaction helper directly. Both paths use the same mutex and advisory lock. The isolated dedicated-writer integration test now launches four concurrent schema-bootstrap calls after the schema cache is warm and requires all of them to succeed; this exercises the exact cache-path race. Cargo check and rustfmt pass after the change; the isolated PG/Qdrant point-ID proof with cluster proof skipped passed with the concurrency test included.

A separate safe recovery extension now recognizes only periodic jobs whose terminal degraded error contains both the exact evidence-trigger provisioning context and PostgreSQL's tuple concurrently updated text. It records those exact jobs in recovered_jobs, preserves their original errors in the audit, changes only those jobs to interrupted, and leaves a successful code-index job marked ok. The release script reads the audit's recovered-job allowlist and expects the code-index job's actual audited status (ok or interrupted). verify_maintenance_quiesced.sh and maintenance_stale_recovery.py --verify check each required job against the audit; arbitrary degraded jobs remain a hard blocker. The graceful-recovery fixture uses an ok code-index job plus one degraded periodic job from the known concurrency race, and verifies that only the periodic job is marked interrupted.

This follow-up source change has not yet been deployed. The currently running candidate still contains the unsynchronized helper. It must continue catch-up until the code-index pass reaches a terminal successful state; then use the audited graceful recovery to preserve only the known degraded periodic job, run the guarded release pipeline, and verify that all maintenance jobs succeed on the new PID. The second team remains blocked until that live post-cutover proof.

Post-change analytical audit: architecture PASS for separate writer/trigger-owner trust boundaries and atomic bootstrap ownership transfer; data/storage PASS for isolated publication/revision/delete proof and preserved production queues; adversarial QA PASS for graceful-degraded and signal-recovery fixtures plus PUBLIC-execute and privilege-drift assertions; security PASS for NOLOGIN owner, fixed search_path, PUBLIC revoke and exact ACL verifier; SRE PASS for clean-stop recovery audit and root rediscovery, with production cutover still pending; performance REVIEW because this fix adds no intended hot-path work but production throughput must be measured after recovery; maintainability PASS for documented owner role and reproducible proof; independent acceptance BLOCKED until the guarded production cutover and live indexing pass succeed.

## Qdrant cluster proof dynamic host ports — 2026-11-08 23:30 MSK

The full release proof passed all isolated PostgreSQL/Qdrant point-ID and load tests but one run failed before starting the three-peer cluster because Docker could not bind the fixture's fixed host port 56342. The cluster harness now requests Docker-assigned ephemeral ports, bound exclusively to 127.0.0.1, and records the actual REST/gRPC bindings in the cluster manifest. The Rust integration-test endpoint guard accepts only explicit loopback URLs in the OS ephemeral range and still requires the dedicated disposable collection prefix.

The corrected standalone cluster proof passed all phases: three-peer convergence, a successful write with two of three replicas, fail-closed behavior with one of three replicas, and recovery cleanup. The earlier failed full proof is not accepted as release evidence; the complete pipeline must rerun from the exact current source tree.

The stale-maintenance recovery contract distinguishes the Qdrant replay cursor from pending cleanup markers. A valid owned mode-0600 .replay-cursor-v1 file is retained and its hash recorded in the recovery audit; actual JSON cleanup markers, symlinks, foreign-owned files and unknown queue entries still block recovery. The recovery fixture verifies cursor preservation, rejects a real pending marker and rejects a symlinked cursor.

The current observe and maintenance services were restored on the previous binary after a guarded release attempt. Both are active; maintenance is continuing indexing with scopes_failed=0 and a small remaining changed-file backlog. The new trigger-owner mutex/advisory-lock fix remains undeployed. Do not hand off to the second team until the next full release succeeds, both service executable SHA values match the new candidate, live PostgreSQL writer/trigger-owner ACLs pass, a new-PID indexing pass succeeds, and repeated maintenance intervals show no tuple concurrently updated errors.

### Live follow-up at 2026-11-08 22:50 MSK — release still gated by active catch-up

- A guarded release attempt at 22:30 completed the full isolated Qdrant point-ID proof, including three-peer quorum/partition/recovery and the 10,000-operation profile, and built a candidate from the then-current tree. The cutover did not occur: the release idle gate correctly refused because maintenance PID 96995 still owned the automatic-code-index-refresh job and lock. No live service was restarted by that attempt.
- A prior attempt at 22:28 was rejected because the proof helper had created an untracked Python bytecode cache between proof fingerprint and build. This is fixed by setting PYTHONDONTWRITEBYTECODE=1 in both the release runner and point-ID proof entrypoint. The failed 22:28 candidate is not deployed; do not reuse its proof manifest.
- The currently deployed release remains 20261108-220539-c64bae638fa4, binary SHA-256 7968bd23e4c19a0d65786edca1ead0a5773d2dae05f2cea6411a967c31cd6dcb. Both services are active on it; it does not contain the concurrent trigger-owner mutex/advisory-lock fix. Production journal still records occasional tuple concurrently updated in trigger-owner reconciliation. No production role grants were applied manually.
- Current maintenance PID 96995 is actively making forward progress in a code-index catch-up pass, not hung: recent journal shows embedding batches progressing through the changed files, with the latest observed file src/maintenance.rs at 124/618 chunks; the previous code-index pass had scopes_failed=0 and pending_changed_files=11. The current job state remains running, consecutive_failures=0, last_error=null; observer watches 8 roots and dirty_roots=0. Do not stop it while the index lock is held. Release idle gate is correctly BLOCKED until the pass is terminal successful, observer has post-pass confirmation, all periodic jobs are idle/successful or exactly audit-allowlisted, and lock is free.
- The expanded graceful-recovery fixture was attempted while PID 96995 was live and correctly refused with “another live Amai maintenance worker exists”; it must be rerun after the verified stop. Static release-contract proof, shell syntax, rustfmt for the two changed PostgreSQL modules, and git diff --check pass after the latest release-script/bytecode-cache changes. Whole-tree cargo fmt remains non-clean due unrelated existing formatting drift.
- Next: continue observing the live catch-up until terminal success; verify the index lock is free and observer timestamp follows the pass; confirm the only degraded periodic jobs are the exact allowlisted tuple-concurrently-updated cases; perform the guarded graceful stop and recovery; rerun recovery fixture and full point-ID proof from the final exact source tree; release candidate; verify both daemons' executable SHA, trigger-owner and writer ACLs, no concurrent tuple errors across repeated maintenance intervals, successful index pass and Qdrant/PostgreSQL consistency. Second-team handoff remains BLOCKED until all of these pass.

### Concurrent trigger-owner reconciliation — 2026-11-08 22:24 MSK

A production race remained after the initial isolated trigger-owner proof: several maintenance jobs can call schema bootstrap on separate PostgreSQL connections. The observed failure was PostgreSQL `tuple concurrently updated` while reconciling the shared `amai_evidence_trigger_owner` role. A process-local async mutex alone would not protect against another Amai process, so reconciliation now uses both a process-local Tokio mutex and a transaction-scoped PostgreSQL advisory lock with a stable dedicated key. The standalone reconciliation path owns a bounded transaction (30s statement timeout, 10s lock timeout); the full schema-bootstrap transaction uses the in-transaction helper to avoid nested BEGIN/COMMIT. All role, grant, function-owner and PUBLIC-execute changes remain atomic.

The disposable PostgreSQL/Qdrant integration test exercises four concurrent `bootstrap_schema` calls on four independent PostgreSQL clients after the first bootstrap. It passed with the combined mutex/advisory-lock implementation, followed by the least-privilege writer create/update/delete evidence path, append-only revision assertion, and ACL drift repair. Full `scripts/proof_qdrant_point_id_integrity.sh` PASS including the three-peer Qdrant cluster proof: 2/3 quorum write succeeds, 1/3 no-quorum write fails closed, and recovery prunes partial no-quorum writes. Same-ID concurrency, durable cleanup, point-ID integrity and 10,000-operation load profiles passed. Cargo check (bin amai + tests), rustfmt check for the two modified Rust modules, shell syntax and `git diff --check` pass. Whole-repository `cargo fmt --check` remains non-clean because of unrelated pre-existing formatting drift across other files; those files were not reformatted or modified.

The deployed 22:05 candidate does not contain this newest serialization change. Its logs still show occasional `tuple concurrently updated` errors in import/quarantine and memory extraction jobs, while code-index passes themselves complete with `scopes_failed=0` and continue catch-up under budget limits. The new source is not yet live. The next action is a fresh guarded release from the exact current source tree, followed by the live repeated concurrent maintenance-job check. Do not resume the second team until those errors stop and all acceptance gates pass.

## Checkpointed catch-up release and observer-settle guard — 2026-11-08 23:14 MSK

The release runner now waits for the current code-index pass to release its deployment-exclusion lock after the pass has committed its cursor/job state. It does not require all changed roots to be drained; pending roots and queue cursors remain durable and are rediscovered by the next maintenance worker. The release then verifies the worker identity and checkpoint contract before graceful stop/recovery.

A first complete proof/build attempt passed the isolated PostgreSQL/Qdrant point-ID suite, four-client concurrent bootstrap race test, writer least-privilege evidence capture, durable replay/fault tests, 10,000-operation synthetic profile, three-peer Qdrant quorum/partition/recovery proof, local indexer unit filters, Qdrant readiness tests, release build and MCP tools/list probe. The immutable candidate created by that attempt is stale because a later shell-script change altered the release source fingerprint; it was not deployed and must not be reused.

The first checkpointed stop attempt then failed closed because the filesystem observer had not yet recorded a heartbeat newer than the just-completed code-index pass. This was an observer scheduling race, not a cursor/data failure. The release script now retries only that exact observer-settle condition for up to 45 seconds after acquiring the indexer lock; any other idle-window failure remains a hard stop. The static release contract and dedicated fixtures cover this behavior.

Post-change verification: release cutover contract PASS; strict/checkpointed idle-window proof PASS; stale-recovery fixture PASS for signal recovery, known degraded periodic-job recovery, checkpointed dirty-root preservation, and live PID/held-lock/incomplete-cursor rejection; shell syntax and `git diff --check` PASS.

The live production daemons remain on the previous immutable binary until a fresh complete release succeeds. The concurrent evidence-trigger owner mutex/advisory-lock fix has passed the isolated multi-client PostgreSQL proof but is not yet deployed. A new release must rebuild from the final exact source tree, complete the guarded PostgreSQL/Qdrant transition, verify both daemon executable SHA values and live writer/trigger-owner ACLs, then prove a successful new-PID code-index pass and absence of repeated `tuple concurrently updated` failures. The second team remains blocked until those live acceptance checks pass.

## Dedicated writer live-provenance session — 2026-11-09

A guarded release reached the candidate and started both daemons on the same immutable binary, but the live writer verifier could not find `amai-indexer-writer:<maintenance-pid>` in `pg_stat_activity`. Direct read-only checks confirmed that the `ami_indexer` DSN, role identity, exact writer ACLs, evidence-trigger owner contract and Qdrant authentication were valid. The cause was a verifier/runtime lifecycle mismatch: `connect_indexer_writer_if_configured()` was called only inside `index_project_with_batch_limit()`. When an incremental pass had no changed files, that function was not entered, so a healthy no-change maintenance pass legitimately had no live writer session for the release verifier to observe.

The maintenance worker now opens the same validated, least-privilege, PID-tagged writer connection once after acquiring maintenance leadership and retains its `Client` for the worker lifetime. This performs identity/ACL validation at startup, keeps the exact `amai-indexer-writer:<pid>` session observable even during no-change passes, and does not write application data. Actual code-index operations continue to open/use the dedicated writer through the existing per-batch path; PostgreSQL remains the source of truth. If strict writer configuration is absent or invalid, maintenance startup fails closed before writing the running worker state.

The static release contract now asserts the retained startup session and the rollback diagnostics. Rollback logging also records which restoration stage failed (release pointer/.env, Qdrant auth, PostgreSQL writer, observe, or maintenance) instead of incorrectly attributing every incomplete rollback to Qdrant authentication.

If rollback is incomplete and a maintenance process is still executing a binary different from the restored `current` pointer, the release runner now requests a graceful systemd stop and verifies inactivity. A daemon on a mismatched release is not allowed to continue indexing indefinitely; the committed queue/cursor remains the recovery source for the next start.

This is a source-level correction, not yet production acceptance. Required evidence: exact-tree `cargo check`, local indexer unit suite, full isolated Qdrant point-ID/PG writer/fault/load/three-peer proof, release-contract and shutdown/recovery fixtures; then a guarded release. Live acceptance requires both daemon executable paths and SHA-256 values to match `current`, the new maintenance PID to expose the dedicated writer session even on a no-change pass, writer/trigger-owner ACL checks to pass, Qdrant auth to pass, a successful new-PID index pass, and repeated maintenance intervals without `tuple concurrently updated`. Do not hand off the second team before all checks pass.

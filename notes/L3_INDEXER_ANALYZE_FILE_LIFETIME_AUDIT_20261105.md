# Architect L3 audit — downstream AnalyzedFile lifetime and per-document working set

Date: 2026-11-05
Task: AMAI-20261023-ea659cd5 (L3)
Scope: read-only inspection of one file, `src/indexer.rs`, from the sole production `analyze_file` callsite through embedding preparation and per-document publication. This note is additive evidence, not implementation or proof authorization.

## Source identity and read ledger

Raw source identity before and after the audit:

- `src/indexer.rs`: 5,292 lines / 202,615 bytes
- SHA-256: `1b17a661412642e3dd9fa58be046f143f3e65407c6709e53976c4f8794a861fa`
- Git status: `M` (pre-existing dirty source; no edits made by this audit)

Bounded reads:

- `:430–:600`: `AnalyzedFile`, `ChunkBlueprint`, `CodeEmbedderSlot`, direct `embed_chunks` implementation (declarations begin :437, :459, :482, :492).
- `:830–:890`: `IndexProjectLockedFileCtx`.
- `:1260–:1450`: production file loop, `analyze_file` caller at :1315, embedding and move into the advisory-lock closure.
- `:1575–:1785`, `:1760–:1930`, `:1925–:2045`: `index_project_file_under_lock` and direct document/Qdrant/PG/edge-cache ownership transitions (function starts :1587).
- `:3020–:3320`, `:3290–:3440`: chunk budgeting, embedding batch, vector-point and chunk-record helpers (function starts :3029, :3191, :3295, :3356).
- Locator-only searches: `MAX_FALLBACK_CHUNK_BYTES` at :34; no `analyzed.clone()` or `chunk_blueprints.clone()` call found in this source file.

No other product file, test body, SQL/DB, build, benchmark, runtime or service was inspected or executed.

## FACT

1. `AnalyzedFile` owns the complete source `content: String`, symbols and `chunk_blueprints: Vec<ChunkBlueprint>`. Each `ChunkBlueprint` independently owns a `content: String` and metadata. The types derive `Clone`, but the audited production caller does not clone the entire `AnalyzedFile` or the chunk-blueprint vector.

2. The production `for file in files_to_index` loop awaits `analyze_file(...)`, then `embedder_slot.embed_chunks(..., &mut analyzed)`. It moves the returned `AnalyzedFile` and `Option<Vec<Vec<f32>>>` into `IndexProjectLockedFileCtx`, then moves that context into the single-shot advisory-lock closure. This loop awaits each locked-file operation before advancing to the next file. This is a finding about this one callsite, not all independent invocations or processes.

3. `MAX_FALLBACK_CHUNK_BYTES` is 64 KiB. Embedding batches are limited by 64 chunks and 64 KiB of chunk text. `embed_chunk_vectors` clones the current batch's chunk strings into a temporary `texts` vector, awaits that native inference before the next batch, appends returned vectors to a per-document `Vec<Vec<f32>>`, and yields between batches. The returned vector collection grows across all chunks in the document.

4. `enforce_embedding_token_budget` re-materializes the blueprint collection through byte-bounded and token-bounded vectors. The limits are 480 tokens per chunk and 32-token overlap. For oversized chunks, and again in token splitting, the code clones a `ChunkBlueprint` and replaces the cloned full string with `part.to_owned()`. Because `ChunkBlueprint` derives `Clone`, this path can transiently overlap the original chunk, a full cloned chunk string and the new part string. This is a source-level allocation observation, not a measured allocator peak.

5. `vector_points_from_embeddings` consumes the complete per-document vector collection into a `Vec<VectorPoint>`. It zips vectors with chunk blueprints and creates point metadata; the inspected mapper does not copy chunk text into Qdrant payload. The resulting points are transferred to `qdrant::upsert_document_points_staged`; the caller receives point IDs only. The Qdrant function's internal buffers/copies were not inspected and remain UNKNOWN.

6. After Qdrant staging returns, `into_chunk_records` consumes the blueprint vector and moves each chunk's `content` and metadata into `ChunkRecord`; this conversion does not clone the chunk strings. The complete source `String` is moved from `ctx.analyzed.content` into `DocumentRecord.content` using `std::mem::take`, rather than cloned. `DocumentRecord` retains that text through PostgreSQL replacement and the subsequent edge-cache upsert.

7. While `DocumentRecord` is alive, `ctx.analyzed` still owns the other derived values. The caller clones `metrics`, `structure`, `imports`, `exports`, `diagnostics` and `metadata` into `DocumentRecord`; symbols remain in `ctx.analyzed` and are passed by reference to the PostgreSQL replacement helper. The context and record therefore retain overlapping derived representations until the locked-file function returns, although the full source text itself was moved rather than duplicated at that step.

## DERIVED

- The 64 KiB / 64-chunk embedding batch caps only the temporary text vector passed to one inference call. It does not cap the complete `AnalyzedFile`, all chunk strings, the full per-document embeddings result or the later complete `Vec<VectorPoint>` / `Vec<ChunkRecord>`.
- The audited caller avoids a second whole-file `AnalyzedFile` clone by moving the owner into the advisory-lock closure. It also moves chunk strings into records and the source text into `DocumentRecord`; these are positive copy-reduction properties.
- The per-document working set changes by phase: source plus chunk strings and analysis before embedding; source/chunks plus the growing full embedding collection during embedding; point vectors and metadata during staged Qdrant submission; then source in `DocumentRecord`, chunk strings in `ChunkRecord` and cloned derived JSON during PostgreSQL publication and edge-cache update. The caller's ownership transitions do not establish a numeric peak or the lower-level clients' internal buffers.
- Sequential processing in this one loop limits its own simultaneous file contexts to one at a time. It is not a process-wide admission mechanism; independent calls, workers or processes may still overlap.

## UNKNOWN / not claimed

Parser/tree-sitter/fallback allocations and exact threshold; other `AnalyzedFile` consumers outside this file; Qdrant client request serialization/copy/transport buffers; PostgreSQL driver/server buffers; edge-cache serializer copies; concurrent invocations/processes; file/chunk/vector distributions; `Vec` capacity growth and allocator retention; CPU, peak RSS/cgroup usage and deployed/runtime behavior. No memory measurement was performed. No OOM, production breach or end-to-end resource bound is asserted.

## Next design/proof requirement (not authorization)

Preserve the observed ownership moves, but evaluate constructing bounded chunk parts without cloning an oversized parent string; define per-file limits for source bytes, chunk count/bytes and vector bytes; add a shared aggregate in-flight byte admission budget across concurrent indexer invocations; and measure source/chunk/document data plus vector/request buffers in an authorized isolated single-large-file and concurrent-large-file profile. Any implementation, tests or benchmark require the existing G1/Continuity/isolated-proof gates to be cleared first.

## Follow-up implementation note — reduce ONNX inference concurrency and batch pressure (2026-11-05)

This section supersedes the earlier 64-chunk batch-size observation for the current working tree; the preceding audit remains valid as a record of the source state at audit time.

- Runtime inspection found the active maintenance process using the 2026-10-24 binary, with 14,953,456 KiB RSS and 14,929,620 KiB anonymous private dirty memory. The process affinity exposes 24 CPUs, while its cgroup CPU quota is 300% (three CPU equivalents). A local Rust probe returned 24 in the host shell and 3 in a transient user scope with the same 300% CPUQuota; the service cgroup reports the same cpu.max ratio. This confirms quota-aware behavior in an equivalent scope; the exact value inside PID 9153 was not sampled, but a 24-thread request is not supported by the available evidence.
- The deployed model is jina_base_code. FastEmbed 5.13.0 sets ONNX intra-op threads from Rust available_parallelism(). A quota-equivalent Rust probe returns 3 threads; the new default of 2 leaves one CPU equivalent for other maintenance work. The former 64-KiB batch-byte ceiling could admit about 20 chunks at the live 3.2-KiB chunk limit; the current source now caps each inference at 4 chunks and 16 KiB. Attribution of all resident memory to ONNX remains unproven.
- The current source now configures all Amai TextEmbedding creation paths with AMI_EMBEDDING_INTRA_THREADS (default 2, validated range 1–8). A local FastEmbed source patch exposes the explicit thread setting.
- The current source also reduces the maximum embedding batch to 4 chunks and 16 KiB of text. A pure batch-range helper and unit tests cover chunk-count and byte boundaries.
- The two oversized-chunk split paths no longer clone a complete parent ChunkBlueprint string before replacing it with a bounded slice. They construct a new part from scalar metadata and clone only the chunk metadata; an existing regression test now asserts metadata preservation.
- cargo check --locked --tests --bin amai, rustfmt and scoped diff checks passed. A temporary local Jina v2 base-code probe completed 8 embeddings in 3,918 ms under a 4-GiB memory cap with 2 intra-op threads; this is only a synthetic batch smoke, not a full indexing/RSS proof. The temporary probe source was removed. Six targeted pure unit tests passed through the owner-authorized scripts/test_local_indexer_unit.sh route (fixed allowlist, env -i, /tmp working directory, Cargo offline, no DB/service credentials, 8-GiB memory cap). The full test suite was not run; the canonical proof runner remains empty and unavailable for integration/service-backed tests.
- A limited owner-authorized release (fingerprint eb4edb8d668b) is active. amai-observe is running on it and its root endpoint returns HTTP 200; /healthz still reports down (critical=1, unknown=3, intermittent stale snapshot), a separate unresolved observe-health issue. Old maintenance PID 9153 exceeded TimeoutStopSec and was killed by systemd; new maintenance PID 2756792 started from the new release. Its worker, filesystem-observer and index-job state all match PID 2756792, report running/fresh, and show zero consecutive failures. The actual active bug_bounty/continuity file is 2,919,325 bytes / 65,799 lines / 3,643 chunks; the new worker has reached 544/3,643 chunks in about four minutes with RSS about 1.02 GiB (old process high-water was about 18 GiB). The durable queue cursor remains 0 until full-file publication, so completion is still pending. Per-document and process-wide aggregate-memory gaps remain unresolved.


No source/config change, test/build/DB/SQL/runtime/benchmark/proof/service/network operation or gate transition occurred.

## Follow-up implementation — Edge Cache revision integrity and semantic stale-candidate replenishment (2026-11-05 22:39 MSK)

### Edge Cache source-revision integrity

- `cached_documents` now stores nullable `file_sha256`. `edge_cache::ensure` performs an additive migration for existing databases; legacy rows remain readable, but a null hash is not accepted as a verified source revision.
- `edge_cache::upsert_document` persists the source SHA-256 with the document and FTS/sidecar transaction. `document_revision_matches` checks the stored source revision for the project/namespace/path tuple.
- Incremental indexing now retains unchanged-source candidates whose PostgreSQL hash already matches, so it can repair an absent or stale Edge Cache record without rerunning embedding or replacing PostgreSQL/Qdrant content. Repair is skipped for explicit no-cache modes and respects the existing Edge Cache write policy.
- The repair helper reads the source under the process-wide weighted memory permit, verifies both byte length and SHA-256 against the immutable snapshot revision, and only then checks whether the cache already matches or upserts the verified content. A changed source returns `SourceRevisionChanged`; it cannot overwrite the last committed cache revision. A source file deleted between the initial snapshot hash and repair read is also translated into `SourceRevisionChanged` (observed revision `missing`), so maintenance invalidates/rebuilds the stale snapshot instead of counting an ordinary job failure.
- A new regression test caught and fixed an ordering defect: checking the cache hash before rereading the source allowed a file changed after the snapshot to bypass revision validation when the cache still matched the snapshot hash. Source verification now happens first. The test covers initial repair, no-op on matching cache, repair of stale cache content, and fail-closed behavior after the source changes.

### Semantic Qdrant overfetch

- Semantic retrieval progressively expands the Qdrant candidate page geometrically when full pages contain stale/unhydratable candidates and PostgreSQL hydration returns fewer than requested. Additional candidates are bounded to 16× requested limit or 512 extra candidates per scope, preserving the caller's original limit. A short page stops expansion; a capped full page with underfill is surfaced in the guard detail.

### Validation and limits

- All 13 allowlisted pure test cases passed in an isolated copy of the working tree. The run used temporary-only compatibility corrections for unrelated `src/mcp.rs`/`src/cli.rs` API drift; no such corrections were applied to the actual dirty working tree. Standalone harnesses also passed all 6 Edge Cache/cache-repair tests and the semantic-overfetch regression test. `rustfmt --check` and scoped `git diff --check` pass on the actual edited source.
- Full DB/Qdrant fault-injection tests remain unavailable: no authorized disposable `amai_test` PostgreSQL DSN or local Qdrant test fixture is configured. No production DB/Qdrant mutation, migration, service restart, build or deployment was performed.
- The active production maintenance process remains on the previously deployed release, PID 3153626. At 23:03 MSK it had completed the 3,601-chunk Avito file and was processing `src/postgres/postgres_search_runtime.rs` at 104/162 chunks. The user-level `amai-maintenance.service` is active (the system-level unit name is not installed); the job state is running with zero consecutive failures and no last error. RSS is ~1.32 GiB; cgroup current ~3.57 GiB, peak ~3.59 GiB; no OOM events were observed.
- Current pending queue snapshot remains 6,006 changed paths: `amai/continuity` 18, `bug_bounty/continuity` 5, `chimera/continuity` 335, `hermes-agent/default` 5,648. Two registered project roots remain absent from disk (`audit_repro_20260709` and `proof_restore_pack_enrichment_1783879766553834021`), so full reconciliation cannot be certified until their ownership/status is resolved. The queue's changed-path counts are snapshot counts, not live database reconciliation totals.
- The remediation checkpoint document itself is already processed in `amai/default` but is still pending at index 79 in `amai/continuity` (cursor 70). Do not edit that document again until the continuity cursor passes it or a fresh snapshot is established.

## Follow-up: reject oversized sources before snapshot hashing (2026-11-05 23:03 MSK)

A further full-reconciliation failure mode was found in `build_code_index_snapshot`: it hashed every detected source file before the per-file analysis path enforced `MAX_INDEXED_SOURCE_BYTES` (64 MiB). A very large but otherwise indexable file could therefore consume unbounded snapshot I/O and only fail later during analysis, leaving the persisted full-reconciliation cursor unable to complete on that path. The snapshot builder now inspects the regular-file metadata and calls the same `ensure_supported_source_size` guard before hashing. Oversized input now fails the snapshot early, preserving the existing index and avoiding a full read/hash of a file the current in-memory parser cannot process. This is deliberately fail-closed; it does not silently omit the file and trigger stale-document deletion.

Validation: `rustfmt --edition 2024 --check src/indexer.rs` and scoped `git diff --check` pass. The fixed local unit-test script was attempted against the live worktree but compilation is blocked by an unrelated pre-existing syntax error in dirty `src/mcp.rs` (unclosed `json!({` at line 6069). A previously prepared isolated compatibility copy was refreshed with the changed indexer sources, but its cargo test command exceeded the 300-second tool timeout; no test-pass claim is made for this follow-up change. No production DB/Qdrant mutation, deployment, or service restart was performed.

A second race was closed in the same path: `hash_file_sha256` now checks the opened file's metadata size and enforces the 64 MiB ceiling against the running byte count. This prevents a file that grows after the snapshot walk's metadata check from causing a large/unbounded hash read. Added a pure async regression test using a sparse oversized file, which must be rejected from metadata before reading its contents. Formatting and scoped whitespace checks pass; execution of this new regression test is still blocked by the working-tree compile issue / isolated build timeout noted above.

## Follow-up: include Edge Cache revision drift in persistent snapshots (2026-11-05 23:08 MSK)

Reviewing the PostgreSQL/Qdrant publication failure path exposed a recovery hole: after PostgreSQL commits a new document revision, an Edge Cache upsert failure returns an error but leaves the canonical PostgreSQL document committed. The persistent snapshot builder previously compared source hashes only with PostgreSQL. On the next maintenance pass it therefore considered that source unchanged and never sent it through the existing cache-repair branch. The manual incremental path did repair unchanged PostgreSQL documents, but the automatic persistent-snapshot path did not.

The snapshot hash batch now checks the corresponding Edge Cache source revision on the same bounded page (one SQLite connection and one prepared statement per page). A missing, legacy/null, or mismatched Edge Cache hash now places that path in the persisted changed-path queue even when PostgreSQL already matches. The precomputed batch then detects the matching PostgreSQL hash and takes the existing revision-verified Edge Cache repair path, without re-embedding or rewriting PostgreSQL/Qdrant. Added a pure Edge Cache batch test for current, stale, and missing rows, and extended the disposable-PostgreSQL snapshot hash test to seed a matching Edge Cache row for the unchanged path. This closes the historical cache-drift gap without forcing every source file through analysis on every maintenance cycle. The canonical remediation checkpoint was updated after its previous snapshot cursor passed the document; the new document revision is expected to be observed as a dirty-root update.

Validation so far: both touched Rust files pass rustfmt and scoped whitespace checks. The standalone Edge Cache harness compiles the exact live `src/edge_cache.rs` module and passes all 6 tests, including the new batched current/stale/missing/legacy-null revision regression. The fixed local test script now has 11 filters and completed successfully in the isolated compatibility copy after refreshing the latest indexer.rs, edge_cache.rs, maintenance.rs, and script sources; all 18 allowlisted tests passed, including the sparse oversized-source hash guard, four-copy snapshot metadata budget, and fsync/atomic-state replacement test. The isolated copy retains temporary-only compatibility corrections in unrelated MCP/CLI files. The updated snapshot hash-batch test remains ignored because it requires a disposable PostgreSQL `amai_test` database; no such test DSN is configured. No production database or Qdrant was touched, and the change has not been deployed.

## Follow-up: fsync maintenance queue state and stream JSON serialization (2026-11-05 23:24 MSK)

A durability weakness was found in maintenance.atomic_json_write: it serialized the complete manifest/cursor into a Vec, wrote the temporary file, and renamed it without syncing either the file or its parent directory. Atomic rename prevents readers from observing a partial file during normal operation, but does not by itself guarantee the new cursor/manifest survives a sudden power loss. The helper now streams pretty JSON through a 64 KiB BufWriter, flushes and syncs the temporary file, atomically renames it, then syncs the parent directory. Temporary files are created with create_new and removed on pre-rename failure. This also removes the full serialized-JSON Vec allocation for large snapshot manifests. Added a pure filesystem regression test covering initial write, replacement, parseability, and absence of leftover temp files; added that test to the fixed local unit-test allowlist.

Validation: rustfmt checks for indexer.rs, edge_cache.rs, and maintenance.rs pass; bash -n passes for the local test script; scoped diff whitespace checks pass. The atomic-write regression passed in the isolated compatibility-copy suite, as did the other 16 allowlisted tests. The original dirty worktree still has unrelated MCP compile breakage, so the suite was not run directly against it. No production state file, database, Qdrant, or service was mutated or restarted.

## Follow-up: account for the real snapshot path working set (2026-11-05 23:34 MSK)

A review of the persisted-snapshot consumer found that the 64 MiB metadata estimate counted only two path-string copies (revision map and changed-path list). During the final batch, the consumer also materializes keep_paths from every source_revisions key and a second currently_indexable keep list for stale-document cleanup. The estimate now reserves four path copies per source path, plus 512 bytes for digest, BTreeMap node/key and manifest bookkeeping. The helper is unit-tested at a 100-byte path (912 bytes estimated), and the hard snapshot metadata/file caps remain fail-closed. The updated 11-filter isolated test script passes all 18 tests, including validation of the increased two-hour indexing deadline. This is still a bounded in-memory manifest, not a disk-backed inventory; the 64 MiB/100,000-file caps remain explicit ceilings.

## Runtime checkpoint (2026-11-05 23:38 MSK)

The user-level amai-maintenance.service remains active (PID 3153626); the durable job state reports running, zero consecutive failures and no last error. The current isolated large Avito evidence file item_edit_4029824858_valid_6s_mp4_reload_all_bodymatch_gated.json reached 2,260/4,760 chunks at 23:37:44 MSK. Service cgroup memory current was about 3.57 GiB, peak about 3.61 GiB; memory.events high/max/OOM/OOM-kill counters were all zero. Current persisted snapshot cursors (changed-path counts, not live DB reconciliation totals): bug_bounty/continuity 26/30; amai/continuity 80/88; chimera/continuity 205/530; hermes-agent/default 205/5,843; amai/default 12/12. The next Amai continuity paths include src/indexer.rs at index 81; its source revision changed after this generation was created, so the old binary should invalidate the stale generation when it reaches that path and the following pass should rebuild the snapshot from current sources. Two registered project roots remain unavailable, so full reconciliation cannot yet be certified.

## Runtime deadline activated — 2026-11-06 00:21 MSK

The user authorized restarting only `amai-maintenance.service`. The old process completed its graceful SIGINT shutdown at the old 1,800-second job deadline (4,204/4,760 chunks; incomplete file generation was not published), then systemd started PID 4023644 at 00:21:10 MSK. The service is active/running. `load_schedule` runs at maintenance startup, so the new process reads the updated `config/maintenance.toml` value `code_index_max_runtime_seconds = 7200`; the isolated schedule-validation test covers this value. At 00:21:15 the new attempt had restarted the same persisted file at 4/4,760 chunks. Verify completion and absence of timeout before treating the retry-loop fix as runtime-proven. Only this one user-level service was restarted; no DB/Qdrant mutation, release or deployment occurred.

Post-restart check at 00:24:29 MSK: PID 4023644 active; the retried 4,760-chunk Avito file reached 464 chunks. Cgroup memory current/peak ~1.81 GiB; all memory high/max/OOM/OOM-kill counters remain zero and CPU throttling is zero. The durable job record still shows the previous two failures/1,800-second error during the new running attempt; do not interpret that stale last_error as a new failure. The file-level cursor remains 26 until the complete document generation publishes. The two-hour deadline fix is running but still awaits a full large-file completion proof.

At 00:30:53 MSK the new maintenance PID 4023644 had advanced the 4,760-chunk Avito file to 1,260 chunks. It remained active; cgroup memory ~1.81 GiB current/peak, no OOM or memory-pressure events. The 7,200-second runtime window remains active; full-file completion/cursor advancement is still pending.

At 00:34:05 MSK the new service PID 4023644 reached 1,684/4,760 chunks on the same Avito file; memory remained ~1.81 GiB current/peak and the service stayed active. No OOM/memory-pressure events. Full-file commit and cursor advancement remain pending.

At 00:35 MSK, confirmed the persisted `amai/continuity` manifest (cursor 80/88) has stale SHA-256 revisions for `src/indexer.rs`, `src/maintenance.rs`, and `src/edge_cache.rs`; its next changed path is `src/indexer.rs` at index 81. Live invalidation/rebuild after the current bug_bounty queue is still a required runtime check.

Current-inventory sizing check (00:35 MSK): the largest source revision in all persisted manifests is 11,701,953 bytes; the active retry file is 3,665,922 bytes/4,760 chunks. The other current project maxima are ≤1.99 MiB. The 7,200-second deadline has substantial headroom for the current inventory, though this does not guarantee every future source up to the 64 MiB ceiling.

At 00:39:55 MSK, PID 4023644 reached 2,448/4,760 chunks (slightly over halfway) in the isolated Avito file. Cgroup memory ~1.81 GiB current / 1.85 GiB peak; service active. Previous timeout remains historical until success; no new timeout has occurred.


00:46:21 MSK checkpoint: PID 4023644 reached 3,536/4,760 chunks (~74%). Memory ~1.81 GiB current / 1.85 GiB peak. Cursor remains path 26 pending atomic publication; prior 1,800-second error is historical. No new timeout/OOM since restart.


00:55:38 MSK: the 4,760/4,760-chunk Avito evidence file completed. The index refresh pass completed successfully, cursor advanced 26 -> 27, consecutive_failures reset to 0 and last_error cleared. Worker immediately continued indexing further changed files. The 7,200-second deadline is runtime-proven for this file. Pass still reports roots_skipped=2 (the two missing registered roots) and budget_exhausted=true; full inventory reconciliation is not yet complete.


00:56 MSK: the Amai continuity cursor reached `src/indexer.rs`; immutable revision verification rejected stale manifest bytes/hash (255,395 / 9c11f8...) against live source (260,444 / 69df16...). Stale manifest and cursor were invalidated, existing canonical index retained where possible, and retry scheduled after 60s. This is fail-closed behavior; verify fresh snapshot rebuild on retry.


01:01:51 MSK: after invalidating the stale Amai continuity snapshot, the worker continued and is processing the next Bug-Bounty evidence file at 600/4,359 chunks. Memory ~1.87/1.91 GiB. Cursor remains 27 pending publication. This second large file is a further runtime test of the 7,200-second limit; Amai continuity snapshot rebuild remains pending.

01:50 MSK runtime checkpoint: second large Bug-Bounty document (, 4,359 chunks) published; cursor advanced 27 -> 28. Next 5,078-chunk Avito file running at 456/5,078. Refresh job has zero consecutive failures and no last_error. Fresh  manifest rebuilt after stale-snapshot invalidation: 635 paths, 16 changed paths, cursor 10/16; live SHA-256 for indexer.rs, maintenance.rs, edge_cache.rs all match. Chimera continuity 225/530; Hermes default 225/5,843. Missing registered roots remain explicit skipped coverage.

Correction to the 01:50 checkpoint: the completed file was create_order_replay_lifetime_cdek_rerun52.json (4,359 chunks); bug_bounty/continuity advanced 27 -> 28 of 30 changed paths. The active file is item_edit_4029824858_valid_6s_mp4_delete_then_reload_probe.json (5,078 chunks), observed at 456/5,078. automatic_code_index_refresh is running with consecutive_failures=0 and last_error=null. The rebuilt amai/continuity manifest is c02d529a71137399.manifest.json: 635 paths, 16 changed paths, cursor 10/16. Live SHA-256 values match for src/indexer.rs (69df16...), src/maintenance.rs (f7392e...), and src/edge_cache.rs (1f2f95...). Chimera continuity is 225/530; Hermes default is 225/5,843. Two unavailable registered roots remain an explicit coverage gap.

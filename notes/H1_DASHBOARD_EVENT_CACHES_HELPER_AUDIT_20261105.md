# H1 — dashboard event cache helper audit

Дата: 2026-11-05  
Task: `AMAI-20261023-bfdfb68c` (P0, lane L3)  
Assignment: one-file read-only audit of `src/token_budget/dashboard_event_caches.rs`, limited to cache load/store/invalidation helper definitions directly supporting `dashboard_event_cache_runtime.rs`.  
Source: `src/token_budget/dashboard_event_caches.rs`

## 1. Scope and preflight

The same-session TaskCtl preflight succeeded for H1 execution session `1536c7d9-a122-43b1-9f77-b99c34c5f637`:

- `taskctl.sh heartbeat` returned `HEARTBEAT_OK`.
- `taskctl.sh show AMAI-20261023-bfdfb68c` confirmed the same P0 task, status `in_progress`, owner account `assistant_93484fb647a86136a5c9c93a0822f050`, and current executor session equal to H1's session.
- Full `locks.sh` census showed an already active READ lease for the exact target, owned by the same H1 account/session, purpose: bounded one-file audit of cache load/store/invalidation helper definitions. No duplicate lease was acquired.
- No conflicting lease existed for the target.

## 2. Source identity

| Check | Before | After |
|---|---:|---:|
| Lines | 529 | 529 |
| Bytes | 21,184 | 21,184 |
| SHA-256 | `0bb355b3e5d6ee6bb756a6d3dd984de5be7c5fa4581e67adac92ace066443ca2` | `0bb355b3e5d6ee6bb756a6d3dd984de5be7c5fa4581e67adac92ace066443ca2` |
| Git status | ` M` | ` M` |

The source remained byte-identical; the pre-existing modified worktree state was preserved.

## 3. Read ledger

A locator-only `rg -n` scan was run against the target file to locate function declarations and cache/load/store/invalidation terms. It returned symbol locations only; no test body was read or analyzed from that output.

The following three body ranges were then read from the target file:

| Read | Exact requested line range | Purpose |
|---:|---:|---|
| 1 | `:104–:183` | Cache path helpers; token-event cache load; token-event invalidation load; current-session cache load |
| 2 | `:184–:267` | Live-turn retrieval cache load/store; live-turn retrieval invalidation load/store |
| 3 | `:268–:358` | Token-event cache write wrappers; raw-event writer; current-session writer; token-event invalidation writer |

No source file other than `src/token_budget/dashboard_event_caches.rs` was opened. In particular, `dashboard_event_cache_runtime.rs` was not opened, because the assignment expressly prohibited caller/runtime reads. No test body was opened; test declarations were only visible as line locators from the locator-only scan.

**Import-provenance limit:** because the runtime/importing file was not opened, this audit does not claim that each helper listed below was independently verified as present in that file's import list. The findings describe the direct cache helper definitions located in the assigned helper file. The mapping of individual helper names to the runtime's exact import set remains UNKNOWN under this read boundary.

## 4. FACT — path helper definitions

The file defines these private path helpers, each joining `repo_root` with a corresponding relative-path constant:

- `dashboard_token_events_shared_cache_path`
- `dashboard_token_events_invalidation_shared_cache_path`
- `dashboard_current_session_events_shared_cache_path`
- `dashboard_live_turn_retrieval_shared_cache_path`
- `dashboard_live_turn_retrieval_invalidation_shared_cache_path`

The constant values and their configuration provenance were not read and are UNKNOWN in this audit.

## 5. FACT — token-event shared-cache load

`load_shared_dashboard_token_events(repo_root)`:

1. Resolves the cache path with `dashboard_token_events_shared_cache_path`.
2. Opens the file; open failure returns `None`.
3. Wraps the file in `std::io::BufReader` and deserializes `PersistedDashboardTokenEventsCache` through `serde_json::from_reader`; deserialization failure returns `None`.
4. Accepts either `DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_VERSION` or `DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_LEGACY_VERSION`; any other version returns `None`.
5. Compares canonicalized persisted `repo_root` with canonicalized requested `repo_root`; mismatch returns `None`.
6. Returns `DashboardTokenEventsCache` with canonical requested root, persisted signature/snapshot kinds/summary, `raw_events: Some(Arc::new(persisted.raw_events))`, and `raw_events_weak: None`.

The helper constructs an owned `Arc` around the deserialized raw-event vector. This is a direct body fact, not an aggregate process-memory bound.

## 6. FACT — token-event invalidation marker load

`load_shared_dashboard_token_events_invalidation(repo_root)`:

1. Resolves the invalidation path.
2. Reads the entire file into a byte vector using `fs::read`.
3. Deserializes with `serde_json::from_slice`.
4. Requires exact equality with `DASHBOARD_TOKEN_EVENTS_INVALIDATION_SHARED_CACHE_VERSION`.
5. Requires canonical persisted/requested repo-root equality.
6. Returns `latest_recorded_at_epoch_ms`; any failed file read, parse, version, or root check returns `None`.

Unlike the token-event payload loader, this marker loader uses whole-file `fs::read` plus `from_slice`, rather than a `BufReader`.

## 7. FACT — current-session cache load

`load_shared_dashboard_current_session_events(repo_root, signature, session_gap_ms)`:

1. Resolves the current-session cache path.
2. Opens the file and wraps it in `BufReader`.
3. Deserializes `PersistedDashboardCurrentSessionEventsCache` with `serde_json::from_reader`.
4. Requires exact current-session cache-version equality.
5. Requires canonical persisted/requested repo-root equality.
6. Returns `persisted.events` only when both the signature and `session_gap_ms` match; otherwise returns `None`.

The source comment states the reason for streaming JSON from disk: avoid having raw serialized bytes coexist with the parsed event vector during restoration. This is the stated intent in source; no runtime memory measurement was performed.

## 8. FACT — live-turn retrieval cache load/store helpers

`load_shared_dashboard_live_turn_retrieval_cache(repo_root)`:

- Resolves the live-turn retrieval path.
- Reads the entire file into `Vec<u8>` using `fs::read`.
- Parses with `serde_json::from_slice`.
- Requires exact current cache-version equality and canonical repo-root equality.
- Returns a new `DashboardLiveTurnRetrievalCache` carrying the persisted thread ID, lower/upper bounds, invalidation epoch, context-pack IDs, and retrieval count.

`write_shared_dashboard_live_turn_retrieval_cache(entry)`:

- Creates the parent directory when present.
- Builds a persisted representation from the entry.
- Clones `thread_id` and `context_pack_ids` into the persisted value.
- Serializes the complete persisted value into a byte vector with `serde_json::to_vec`.
- Writes the byte vector with `fs::write`; errors are contextualized.
- This body does not call the atomic-file replacement helper used by the token-event and current-session payload writers.

## 9. FACT — live-turn retrieval invalidation helpers

`load_shared_dashboard_live_turn_retrieval_invalidation(repo_root)` reads the entire marker file with `fs::read`, parses via `from_slice`, validates exact version and canonical repo root, and returns `latest_recorded_at_epoch_ms`; failures return `None`.

`write_shared_dashboard_live_turn_retrieval_invalidation(repo_root, latest_recorded_at_epoch_ms)` canonicalizes the repo root, creates the parent directory when present, serializes the marker with `serde_json::to_vec`, and writes it with `fs::write`. No atomic replacement helper is visible in this function body.

## 10. FACT — token-event payload writers

`write_shared_dashboard_token_events(entry)`:

- Requires `entry.raw_events` to be resident as an `Arc`-backed value; otherwise returns the explicit error `token-event cache payload is not resident in memory`.
- Delegates to `write_shared_dashboard_token_events_with_raw_events(entry, raw_events.as_slice())`.

`write_shared_dashboard_token_events_with_raw_events(entry, raw_events)`:

- Resolves the path from `entry.repo_root`.
- Builds a persisted reference containing cache version, repo root, signature, snapshot kinds, summary and the supplied raw-event slice.
- Uses `crate::atomic_file::replace_with_writer` with mode `0o600` and `Some(&entry.repo_root)`.
- Serializes directly to a `BufWriter` via `serde_json::to_writer`, flushes the writer, and adds serialization/flush/atomic-write context.
- The function body does not first create a complete serialized JSON `Vec<u8>`.

## 11. FACT — current-session payload writer

`write_shared_dashboard_current_session_events(entry)`:

1. Resolves the current-session cache path and creates its parent directory when present.
2. Obtains the events vector by cloning the strong `entry.events` Arc when present, otherwise attempting `Weak::upgrade` on `entry.events_weak`.
3. Returns the explicit error `current-session cache event vector is no longer available` if neither path yields an Arc.
4. Builds a persisted reference with cache version, repo root, signature, session gap and the event slice.
5. Uses `crate::atomic_file::replace_with_writer` with mode `0o600` and `Some(&entry.repo_root)`.
6. Serializes with `serde_json::to_writer` through `BufWriter`, flushes, and adds contextual errors.

The body does not first materialize the full serialized JSON as a `Vec<u8>`; it does clone/upgrade an Arc handle to the event vector.

## 12. FACT — token-event invalidation writer

`write_shared_dashboard_token_events_invalidation(repo_root, latest_recorded_at_epoch_ms)`:

- Canonicalizes the repo root.
- Resolves the token-event invalidation path.
- Creates the parent directory when present.
- Constructs the persisted marker with current invalidation cache version, canonical root string and timestamp.
- Serializes with `serde_json::to_vec` and writes with `fs::write`.
- Unlike the token-event payload writer, this function body does not call `replace_with_writer`.

## 13. DERIVED — direct implementation implications

These are bounded deductions from the inspected helper bodies, not measurements:

1. Token-event and current-session payload cache writes use the shared atomic-file replacement abstraction; the inspected live-turn retrieval cache and both inspected invalidation-marker writes use `fs::write` directly.
2. Token-event payload load and current-session payload load parse from a buffered reader; invalidation-marker loads and live-turn retrieval cache load materialize file bytes with `fs::read` before parsing.
3. The token-event writer has a convenience path requiring resident strong raw-event ownership and a second path accepting a borrowed event slice.
4. The current-session writer can recover the event vector through either a strong Arc or a Weak upgrade; it fails if neither yields a live Arc.
5. The live-turn retrieval writer clones the context-pack ID collection and serializes the resulting persisted structure to a byte vector before writing.
6. The inspected bodies establish different serialization/write strategies, but do not establish their actual peak memory, atomicity guarantees beyond the called helper's name/contract, crash durability, filesystem semantics or concurrent-writer behavior.

## 14. UNKNOWN / NOT ESTABLISHED

- Exact import list and exact subset of these helper definitions imported by `dashboard_event_cache_runtime.rs`; that file was not opened by instruction.
- Definitions/values of cache version and relative-path constants, persisted struct layouts beyond fields visibly accessed/constructed, and `atomic_file::replace_with_writer` implementation/guarantees.
- Callers, caller-held references, cache eviction/retention, invalidation scheduling, lock/coordination policy, cross-process behavior and whether these files are shared by multiple processes.
- Whether `fs::write` or the atomic replacement helper provides any stronger crash-durability guarantee (for example fsync of file or directory).
- Actual file sizes, event counts, memory/RSS, allocator behavior, serialization latency, load latency, contention and production behavior.
- Whether any helper listed in §§8–9 is used by the exact runtime import list.
- Any test execution, test pass, build result, proof result or release readiness.

## 15. Exclusions and execution boundary

- No callers or runtime/importing source file was read.
- No other source file, schema, DB, SQL, catalog, EXPLAIN, fixture, test body, build, benchmark, proof, CLI, process, service, network or runtime was accessed or executed.
- No source edit was made.
- Existing dirty source state was preserved.
- Test declarations were not opened or used as evidence.

**Result:** direct cache load/store/invalidation helper bodies in the assigned file were inspected and documented with exact read ranges. The audit identifies buffered-reader versus whole-file byte-vector deserialization, Arc/Weak ownership recovery, atomic-file-helper versus direct `fs::write` paths, and full-value serialization to byte vectors in the live-turn retrieval helpers. It does not establish the exact runtime import set or any production memory/performance property. Source pre/post identity is unchanged. P0 remains IN_PROGRESS; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl remains sole authority.

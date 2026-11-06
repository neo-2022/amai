# H2 / ODD05 — scoped snapshot query delegated helper audit (Attempt C)

- Parent: `AMAI-20261023-09b6f62f` / P1 / L1
- Date: 2026-11-03
- Architect scope: `eef487e4-da22-4ff2-8403-87cbfa4d7e7b`
- Disposition: bounded semantic audit of the single delegated query-helper definition, performed as a fresh Attempt C with one standalone source read call per line and inspection between calls.
- This note complements, and does not replace, the accepted Attempt B wrapper-body audit. The delegated helper STOP disclosure from Attempt B remains unchanged.

## 1. Provenance and prior attempts

| Attempt | Artifact | Disposition | Exact identity / significance |
|---|---|---|---|
| A | `H2_ODD05_WORKING_STATE_SCOPED_SNAPSHOT_QUERY_STOP_AUDIT_20261103.md` | STOP-only disclosure | Historical STOP for the wrapper target; it provides no query semantics. |
| B | `H2_ODD05_SCOPED_SNAPSHOT_QUERY_DELEGATE_AUDIT_20261103.md` | STOP-DISCLOSURE ONLY DOCUMENT PASS | 86 lines / 4,549 bytes; SHA-256 `bf61ce4a3ed396e7bcfc679ea64dfde1ef6cad58034726f5b0c96a21e01ed0fa`. Records the separate prior Attempt B boundary spill and grouped-read procedure only; no helper semantics. |
| C | This note: `H2_ODD05_SCOPED_SNAPSHOT_QUERY_DELEGATE_ATTEMPT_C_AUDIT_20261103.md` | New bounded semantic audit | Fresh one-read-at-a-time provenance for the same helper definition, within the exact authorized :1213–:1248 range. |

Attempt B is retained as a STOP-only disclosure and is not treated as semantic evidence. Attempt C is a separate read sequence with its own source-integrity and request ledger.

## 2. Target and source integrity

- Repository: product repo, workspace `ws_4fcb2597f3`, `/home/art/agent-memory-index`
- Source: `src/postgres/postgres_observability.rs`
- Target definition: `query_observability_snapshots_by_kind_for_scope_index_only`
- Exact start anchor: :1213
- Matching outer close: :1248
- Maximum permitted range: :1213–:1248 (36 unique lines)

Pre-read identity matched the architect-confirmed baseline:
- 2,453 lines / 89,464 bytes
- SHA-256: `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286`
- Git status: `MM`

A read-only lease census showed no active lease on the target source. Exactly one READ lease was acquired for `src/postgres/postgres_observability.rs`.

Post-read identity matched exactly:
- 2,453 lines / 89,464 bytes
- SHA-256: `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286`
- Git status: `MM`

The source READ lease was released after the post-read integrity check. No source write occurred.

## 3. Attempt C exact one-read-at-a-time ledger

Each offset below was requested by a separate standalone `read(limit=1)` tool invocation. The returned line was inspected before the next invocation was issued. No loop, preplanned block, batch, parallel request, backtracking, or multi-read orchestration was used.

| Sequential request | Offset | Directly observed role |
|---:|---:|---|
| 1 | 1213 | Function signature begins |
| 2 | 1214 | `client: &Client` parameter |
| 3 | 1215 | `snapshot_kind: &str` parameter |
| 4 | 1216 | `project_code: &str` parameter |
| 5 | 1217 | `namespace_code: &str` parameter |
| 6 | 1218 | `limit: i64` parameter |
| 7 | 1219 | Return type and body begin |
| 8 | 1220 | Query result assignment begins |
| 9 | 1221 | `.query(` call begins |
| 10 | 1222 | Raw SQL literal begins |
| 11 | 1223 | SELECT clause begins |
| 12 | 1224 | Selected column: `snapshot_id` |
| 13 | 1225 | Selected column: `snapshot_kind` |
| 14 | 1226 | Selected column: `payload` |
| 15 | 1227 | Selected expression aliases created-at epoch milliseconds |
| 16 | 1228 | FROM table clause |
| 17 | 1229 | First WHERE predicate |
| 18 | 1230 | Second WHERE predicate |
| 19 | 1231 | Third WHERE predicate |
| 20 | 1232 | First ORDER BY expression and descending direction |
| 21 | 1233 | Secondary ORDER BY expression and descending direction |
| 22 | 1234 | LIMIT clause |
| 23 | 1235 | Raw SQL literal closes |
| 24 | 1236 | Bind argument slice |
| 25 | 1237 | Query argument list closes |
| 26 | 1238 | Await and error propagation |
| 27 | 1239 | Result conversion begins |
| 28 | 1240 | Into-iterator conversion |
| 29 | 1241 | Mapping to `ObservabilitySnapshotRecord` begins |
| 30 | 1242 | Row index 0 mapping |
| 31 | 1243 | Row index 1 mapping |
| 32 | 1244 | Row index 2 mapping |
| 33 | 1245 | Row index 3 mapping |
| 34 | 1246 | Mapping closure closes |
| 35 | 1247 | Collection into returned vector |
| 36 | 1248 | Matching outer function close; STOP |

At :1248 the matching outer close was returned and inspected. Reading stopped immediately. No request for :1249 or any later offset was made. Attempt B spill locations :1249–:1252 remain excluded and were not reopened or characterized during Attempt C.

## 4. FACT — directly visible in this helper body

### Signature and return shape

The helper is an async function with parameters:
- `client: &Client`
- `snapshot_kind: &str`
- `project_code: &str`
- `namespace_code: &str`
- `limit: i64`

Its declared return type is `Result<Vec<ObservabilitySnapshotRecord>>`.

### SQL query and bind mapping

The function calls `client.query` with a raw SQL string. The inspected SQL body directly establishes:

- Selected columns/expressions:
  1. `snapshot_id`
  2. `snapshot_kind`
  3. `payload`
  4. `(EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms`
- Source relation: `ami.observability_snapshots`
- WHERE predicates:
  - `snapshot_kind = $1`
  - `scope_project_code = $2`
  - `scope_namespace_code = $3`
- Ordering:
  - First key: `COALESCE(captured_at_epoch_ms, (EXTRACT(EPOCH FROM created_at) * 1000)::bigint) DESC`
  - Second key: `created_at DESC`
- Limit clause: `LIMIT $4`
- Bind slice, in positional order: `[&snapshot_kind, &project_code, &namespace_code, &limit]`

No additional WHERE predicate is present in this inspected SQL text. In particular, no `agent_scope` predicate is visible in this function's SQL.

### Execution, row mapping, and error path

1. The helper awaits `client.query(...).await?`.
2. The `?` propagates an error from the awaited query operation. This helper body adds no separate contextual error wrapper.
3. On success, it consumes `rows` using `into_iter()`.
4. It maps each row into `ObservabilitySnapshotRecord` using:
   - `snapshot_id: row.get(0)`
   - `snapshot_kind: row.get(1)`
   - `payload: row.get(2)`
   - `created_at_epoch_ms: row.get(3)`
5. It collects the mapped records and returns them as `Ok(Vec<ObservabilitySnapshotRecord>)`.

The function therefore visibly consumes a returned row collection, maps it into a second collection of `ObservabilitySnapshotRecord`, and returns a vector. No streaming cursor or incremental consumer is visible in this function body.

## 5. DERIVED — limited consequences of visible SQL/code

- The SQL applies equality predicates to snapshot kind, project scope code, and namespace scope code using bind positions $1, $2, and $3 respectively.
- The helper applies a SQL `LIMIT` using the fourth bind, which is the `i64` limit parameter.
- The preceding accepted Attempt B wrapper note establishes that its `Option<i64>` input is converted to `i64::MAX` for `None`, while `Some(n)` is passed as `n`. This helper receives only `i64`; it contains no `Option` handling. Accordingly, the wrapper's `i64::MAX` value reaches this helper as the fourth SQL bind for a `None` wrapper input.
- The helper body does not clamp or specially rewrite the limit before binding it. It passes the parameter as `&limit`.
- Query ordering is descending first by the coalesced capture-time/fallback-created-time epoch-millisecond expression, and then by `created_at DESC`.
- The first ORDER BY key uses `captured_at_epoch_ms` when that expression is non-NULL; otherwise the SQL expression falls back to created-at epoch milliseconds.
- No additional unique tie-break key is visible after `created_at DESC`. If rows tie on both visible ordering keys, this function body does not establish a further deterministic order.
- The selected output epoch field is computed from `created_at`; the `captured_at_epoch_ms` value is used in ordering but is not itself one of the selected output columns.
- The mapping and `collect()` show construction of a vector of records from the query's returned rows. This is not evidence about actual database row counts or production-time behavior.

## 6. UNKNOWN — outside this exact function body

The following are not established by this function and were not inspected or executed:

- Actual database rows, row counts, returned payloads, or production values.
- Whether the database executes the statement successfully in any particular runtime.
- Query planner choice, index usage, or whether the function name's `index_only` wording corresponds to an actual index-only scan.
- Database grants, ACL, RLS policies, principal identity, caller authorization, or scope authorization.
- Freshness, revision/currentness, validity, expiry, or trustworthiness of returned snapshots.
- Actual timestamp data quality, timezone consistency, or the semantics of `captured_at_epoch_ms` values stored in the table.
- Driver-level decoding semantics for `row.get`, SQL NULL conversion, type mapping, or decode-error behavior.
- Any schema constraints, indexes, triggers, row policies, or database definitions outside this function body.
- Runtime latency, memory consumption, concurrency, deployed behavior, or workload-dependent behavior.
- Whether any consumer uses the returned vector as-is, applies further filters, or interprets the first result as newest.
- Any further lower-level helper behavior; no lower helper was opened.

No claim is made about RLS, grants, principals, ACL, actual currentness, runtime rows, query-plan/index behavior, or database execution. The visible order is a SQL ordering rule, not proof that a returned record is valid/current or semantically newest in the application.

## 7. Boundaries relative to earlier evidence

- Attempt A remains its historical wrapper STOP-only disclosure; no semantics from it are used here.
- Attempt B remains the accepted STOP-DISCLOSURE ONLY note with SHA-256 `bf61ce4a3ed396e7bcfc679ea64dfde1ef6cad58034726f5b0c96a21e01ed0fa`. It records its own prior boundary/procedure event and is unchanged.
- The accepted Attempt B wrapper-body audit remains a separate note; it establishes the wrapper's forwarding of the limit and arguments, not this helper's SQL. Attempt C supplies this helper's exact body facts within its own one-read-at-a-time provenance.
- No source beyond the one named helper was inspected. No wrapper, invocation site, caller, sibling helper, schema/type, consumer, matrix, crossbrief, or previous note was reopened or edited during Attempt C.

## 8. Authority and execution boundary

- Parent P1 remains `IN_PROGRESS`.
- ODD01–08, ODD05/G12 remain **OPEN / NOT AUTHORIZED / NOT RUN**.
- D7/T0–T3 remain **OPEN / NOT AUTHORIZED / NOT RUN**.
- Option A/B remains **OPEN / NOT DECIDED**.
- `truth_claim=false`; `authoritative=false`; graph remains **shadow-only**; ExecCtl remains the **sole authority**.
- No SQL/DB execution, tests, fixtures, build, proof, benchmark, CLI, runtime, service, startup, health, or network operation occurred.
- This note does not close ODD05/G12/P1, authorize implementation, change the P1 matrix/crossbrief, or promote graph authority.

## 9. Creation and verification record

- Architect Attempt C scope: `eef487e4-da22-4ff2-8403-87cbfa4d7e7b`.
- Source pre/post whole-file identity matched exactly as recorded above.
- Exactly 36 separate one-line READ invocations were made, with inspection between calls; matching close :1248 was the final read.
- The source READ lease was released before acquiring the output WRITE lease.
- The new output target was confirmed absent and without active lease before writing.
- Exactly one WRITE lease was acquired for this new Attempt C note.
- Full note readback, final line/byte count, SHA-256, WRITE-lease release, and post-release lease census are recorded in the delivery checkpoint.

# H2 / ODD05 — scoped working-state snapshot-list query body audit (Attempt B)

- Parent: `AMAI-20261023-09b6f62f` / P1 / L1
- Date: 2026-11-03
- Architect scope: `ce14c792-2a9f-4b42-97e0-ab938091c3db`
- Disposition: bounded source-body audit of one exact wrapper definition. This note reports only the 24 authorized source lines and makes no claim about the delegated query implementation or runtime database behavior.
- Attempt A remains separately documented as a STOP-only historical disclosure in `H2_ODD05_WORKING_STATE_SCOPED_SNAPSHOT_QUERY_STOP_AUDIT_20261103.md`; that note was not changed or used as semantic evidence here.

## 1. Target and source identity

- Repository: product repo, workspace `ws_4fcb2597f3`, `/home/art/agent-memory-index`
- Source: `src/postgres/postgres_observability.rs`
- Exact target: `list_observability_snapshots_by_kind_for_scope_index_only`
- Known signature anchor: line 1188
- Matching outer close: line 1211
- Architect-confirmed pre-read whole-file baseline:
  - 2,453 lines / 89,464 bytes
  - SHA-256: `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286`
  - Git status: `MM`

Pre-read verification matched the baseline exactly. The read-only lease census showed no active lease on the target source file. One READ lease was acquired on this source file only.

Post-read verification matched exactly:
- 2,453 lines / 89,464 bytes
- SHA-256: `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286`
- Git status: `MM`

The source READ lease was released after the post-read integrity check. No source write occurred.

## 2. Exact Attempt B read ledger

Exactly 24 separate, sequential `read(limit=1)` requests were made, one per offset, in this order:

`1188, 1189, 1190, 1191, 1192, 1193, 1194, 1195, 1196, 1197, 1198, 1199, 1200, 1201, 1202, 1203, 1204, 1205, 1206, 1207, 1208, 1209, 1210, 1211`

| Offset | Directly observed line content / role |
|---:|---|
| 1188 | Function signature begins: `pub async fn list_observability_snapshots_by_kind_for_scope_index_only(` |
| 1189 | Parameter: `client: &Client` |
| 1190 | Parameter: `snapshot_kind: &str` |
| 1191 | Parameter: `project_code: &str` |
| 1192 | Parameter: `namespace_code: &str` |
| 1193 | Parameter: `limit: Option<i64>` |
| 1194 | Return type and body start: `Result<Vec<ObservabilitySnapshotRecord>>` |
| 1195 | `let limit = limit.unwrap_or(i64::MAX);` |
| 1196 | Begins delegated call to `query_observability_snapshots_by_kind_for_scope_index_only(` |
| 1197 | First delegated argument: `client` |
| 1198 | Second delegated argument: `snapshot_kind` |
| 1199 | Third delegated argument: `project_code` |
| 1200 | Fourth delegated argument: `namespace_code` |
| 1201 | Fifth delegated argument: `limit` |
| 1202 | Closes the delegated argument list |
| 1203 | Awaits delegated call: `.await` |
| 1204 | Begins error-context attachment: `.with_context(|| {` |
| 1205 | Begins `format!(` |
| 1206 | Error text template: `failed to list scoped observability snapshots (index-only api) for {}::{}::{}` |
| 1207 | Format arguments: `snapshot_kind, project_code, namespace_code` |
| 1208 | Closes `format!` |
| 1209 | Closes context closure and propagates error with `?` |
| 1210 | Returns `Ok(rows)` |
| 1211 | Matching outer closing brace `}`; STOP boundary |

Line 1188 matched the architect-supplied target signature. Line 1211 was the matching function close. Reading stopped immediately at line 1211. No line after 1211 was read. No batched/range reads, backtracking, global search, helper/caller/callsite inspection, or surrounding-function inspection occurred.

## 3. FACT — directly visible in the inspected wrapper

1. The wrapper is an async function returning `Result<Vec<ObservabilitySnapshotRecord>>`.
2. Its explicit parameters are:
   - `client: &Client`
   - `snapshot_kind: &str`
   - `project_code: &str`
   - `namespace_code: &str`
   - `limit: Option<i64>`
3. It converts the optional limit with `limit.unwrap_or(i64::MAX)`. Thus, at this wrapper boundary, `None` becomes `i64::MAX`, while `Some(n)` yields the supplied `n`.
4. It passes `client`, `snapshot_kind`, `project_code`, `namespace_code`, and the resulting `limit` to the delegated function `query_observability_snapshots_by_kind_for_scope_index_only`.
5. It awaits that delegated call.
6. It attaches contextual error text containing the snapshot kind, project code, and namespace code, then propagates an error through `?`.
7. On success, it returns `Ok(rows)` directly.
8. No SQL statement, query builder expression, ordering clause, predicate, column list, row decoding, row mapping, or local collection transformation is visible in this wrapper body.

## 4. DERIVED — narrow wrapper-level consequences only

- The wrapper substitutes `i64::MAX` when its caller supplies `None`; it forwards a caller-supplied `Some(n)` value unchanged as the delegated helper's limit argument.
- The wrapper itself does not establish whether `i64::MAX` is treated by the delegated helper as effectively unbounded, clamped, or otherwise interpreted.
- Snapshot-kind, project-code, and namespace-code values are forwarded to the delegated helper. The wrapper's own body does not show the SQL predicates or prove that/how these values are used to filter rows.
- Successful delegated output is passed through as `rows` inside `Ok`; this wrapper contains no visible row mapping or ordering transformation.
- Any query ordering, limit enforcement, result shape, or record selection would have to be established within the delegated implementation or another explicitly authorized layer; none is established by this wrapper audit.

## 5. UNKNOWN — delegated or outside this exact scope

The delegated helper `query_observability_snapshots_by_kind_for_scope_index_only` was not opened. Therefore all of the following remain UNKNOWN:

- SQL text or query-builder composition.
- Exact kind, project, namespace, scope, or other SQL predicates.
- Bind parameter positions, types, and values at the SQL layer.
- Whether the limit is implemented as SQL `LIMIT`, another cap, or any other mechanism.
- How `None`-as-`i64::MAX` and `Some(n)` are actually handled by the delegated implementation, including clamping or special cases.
- Any `ORDER BY`, sort direction, tie-breaker, deterministic ordering, or recency guarantee.
- Selected SQL columns, row shape, row decoding, and construction of `ObservabilitySnapshotRecord`.
- Error behavior inside the helper and database/driver error conversion.
- Runtime database row counts, actual returned values, freshness, revision/currentness, payload validity, concurrency behavior, or deployed behavior.
- ACL/RLS/grants, database principal identity, caller authorization, project/namespace authorization, or row-level authorization.

No inference is made about the helper's internal SQL, ordering, row materialization, or payload semantics. In particular, this wrapper does not prove that the first row of any resulting vector is newest.

## 6. Relation to Attempt A and downstream boundaries

- Attempt A is the separately accepted STOP-only disclosure note. Its query-body findings remain NONE; no semantic result from Attempt A is imported into this audit.
- Attempt B establishes only this wrapper body. It does not resolve the delegated query helper.
- No selector, classifier, timestamp helper, row mapper, caller, consumer, or runtime behavior was inspected in this attempt.
- No end-to-end provenance claim is made from database query through record construction, selector, classifier, row mapper, and consumer.
- No changes were made to the P1 evidence-chain gap register, prior STOP disclosure, accepted matrix, crossbrief, or any other note.

## 7. Authority and execution boundary

- Parent P1 remains `IN_PROGRESS`.
- ODD01–08, ODD05/G12 remain **OPEN / NOT AUTHORIZED / NOT RUN**.
- D7/T0–T3 remain **OPEN / NOT AUTHORIZED / NOT RUN**.
- Option A/B remains **OPEN / NOT DECIDED**.
- `truth_claim=false`; `authoritative=false`; graph remains **shadow-only**; ExecCtl remains the **sole authority**.
- No SQL/DB execution, tests, fixtures, build, proof, benchmark, CLI, runtime, service, startup, health, or network operation occurred.
- This bounded wrapper audit does not authorize further source reads or implementation.

## 8. Creation and verification

- Architect-authorized Attempt B scope: `ce14c792-2a9f-4b42-97e0-ab938091c3db`.
- Architect-authorized single WRITE-lease retry after the initial platform block: `dc1b3bdf-9203-4bf9-a8cd-3b1e0768405f`.
- Output target was confirmed absent before the WRITE lease was acquired.
- Exactly one WRITE lease was acquired for this new note; no source or input-note lease was acquired during note creation.
- The source READ lease was already released before this WRITE lease was acquired.
- Full note readback, final line/byte count, final SHA-256, WRITE-lease release, and post-release lease census are recorded in the delivery checkpoint.

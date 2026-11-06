# H1 — Attempt A provenance and Attempt B inner raw-events loader body audit

Дата: 2026-11-03  
Task: AMAI-20261023-bfdfb68c (P0, L3)  
Architect assignment: AMAI-20261103-H1-INNER-LOADER-RETRY-ATTEMPT-B  
Source: src/token_budget/token_budget_runtime_support.rs  
Target: load_raw_events_with_row_count, definition beginning at line 286  
Output scope: this note only

## 1. Attempt provenance and evidence authority

### Attempt A — ABANDONED / UNVERIFIED

The architect explicitly reclassified the first attempt as ABANDONED / UNVERIFIED because no usable source-read ledger, matching checkpoint or accepted note had been delivered. Attempt A has no accepted body findings and no usable line ledger. No statement from its former report is reused as source evidence in this note.

Before Attempt B, the designated output path already contained an untracked 163-line / 14,915-byte note with SHA-256:

7bc8cd9e7c70396093a6cf59d25ab2ee96196bc3e7f485e80e71d429db6fe78a

That pre-existing content is treated as the abandoned Attempt A artifact only; its assertions and claimed ledger are not accepted, imported or relied upon. The output file has been replaced with this provenance record and the independently observed Attempt B ledger below. No other file was altered.

### Attempt B — authorized fresh attempt

Attempt B was separately authorized by the architect within the same P0 parent task and L3 lane. The architect supplied the unique-definition discovery and current source baseline. H1 did not repeat symbol searches. The architect explicitly prohibited reading the invocation at line 281, any callsite, parser/helper bodies, the PostgreSQL implementation, or any other source file.

## 2. Task session, pre-read census, source baseline and READ lease

The same account TaskCtl session was confirmed active for the existing task AMAI-20261023-bfdfb68c:

- TaskCtl session: 1536c7d9-a122-43b1-9f77-b99c34c5f637
- Account agent: assistant_93484fb647a86136a5c9c93a0822f050
- Lane: L3
- Task status: IN_PROGRESS

A fresh read-only workbench locks census was completed. No conflicting lease on the target source file was present. Two active leases on architect-owned workbench files and several expired leases on unrelated paths were left untouched.

Fresh pre-read source verification:

| Check | Pre-read result |
|---|---:|
| Lines | 3,725 |
| Bytes | 130,238 |
| SHA-256 | 3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104 |
| Git status | M |

The values match the architect-supplied baseline exactly. One READ-purpose lease was then acquired on agent-memory-index/src/token_budget/token_budget_runtime_support.rs. A start status was sent to the architect before the first source read.

## 3. Attempt B — exact sequential source-read ledger

Every source read below was a separate read request with limit=1. Each next offset was selected only after receiving the actual preceding line. No batch, parallel read, range preview or precomputed offset list was used.

| Order | Offset | Actual returned source line |
|---:|---:|---|
| 1 | 286 | async fn load_raw_events_with_row_count( |
| 2 | 287 | db: &Client, |
| 3 | 288 | snapshot_kinds: &[&str], |
| 4 | 289 | limit: Option<i64>, |
| 5 | 290 | ) -> Result<(Vec<TokenBudgetEvent>, usize)> { |
| 6 | 291 | let query_started = std::time::Instant::now(); |
| 7 | 292 | dashboard_token_events_profile( |
| 8 | 293 | "raw_rows_query", |
| 9 | 294 | "started", |
| 10 | 295 | None, |
| 11 | 296 | &format!( |
| 12 | 297 | "snapshot_kinds={} limit={} mode=stream", |
| 13 | 298 | snapshot_kinds.len(), |
| 14 | 299 | limit.map_or_else(|| "none".to_string(), |value| value.to_string()) |
| 15 | 300 | ), |
| 16 | 301 | ); |
| 17 | 302 | dashboard_token_events_profile("raw_rows_parse", "started", None, "mode=stream"); |
| 18 | 303 | let mut events = Vec::new(); |
| 19 | 304 | let mut parse_elapsed = std::time::Duration::ZERO; |
| 20 | 305 | let row_count = |
| 21 | 306 | postgres::visit_observability_snapshots_by_kinds(db, snapshot_kinds, limit, |row| { |
| 22 | 307 | let parse_started = std::time::Instant::now(); |
| 23 | 308 | let parsed_event = parse_snapshot_event(&row); |
| 24 | 309 | parse_elapsed += parse_started.elapsed(); |
| 25 | 310 | if let Some(event) = parsed_event? { |
| 26 | 311 | events.push(event); |
| 27 | 312 | } |
| 28 | 313 | Ok(()) |
| 29 | 314 | }) |
| 30 | 315 | .await?; |
| 31 | 316 | let total_elapsed = query_started.elapsed(); |
| 32 | 317 | let query_elapsed = total_elapsed.saturating_sub(parse_elapsed); |
| 33 | 318 | dashboard_token_events_profile( |
| 34 | 319 | "raw_rows_query", |
| 35 | 320 | "completed", |
| 36 | 321 | Some(query_elapsed.as_millis()), |
| 37 | 322 | &format!("rows={row_count} mode=stream"), |
| 38 | 323 | ); |
| 39 | 324 | dashboard_token_events_profile( |
| 40 | 325 | "raw_rows_parse", |
| 41 | 326 | "completed", |
| 42 | 327 | Some(parse_elapsed.as_millis()), |
| 43 | 328 | &format!("rows={row_count} events={} mode=stream", events.len()), |
| 44 | 329 | ); |
| 45 | 330 | Ok((events, row_count)) |
| 46 | 331 | } |

The actual request at offset 331 returned the function's outer closing brace. Reading stopped immediately. Offset 332 was not requested. The architect-reported invocation at line 281 was not read. No backward read was required because the architect had already supplied the unique definition location.

Total: 46 separate one-line read calls, 46 unique offsets, exact sequential range 286–331, no spill.

## 4. FACT — signature, inputs and return type

The complete signature returned by the sequential reads is:

    async fn load_raw_events_with_row_count(
        db: &Client,
        snapshot_kinds: &[&str],
        limit: Option<i64>,
    ) -> Result<(Vec<TokenBudgetEvent>, usize)> {

Direct facts:

- The function receives a PostgreSQL Client reference, a slice of snapshot-kind string slices, and an optional signed 64-bit limit.
- Its result is a pair containing an owned Vec<TokenBudgetEvent> and a usize row count.
- No local transformation of snapshot_kinds is visible before it is passed to the visitor call.
- The optional limit is forwarded unchanged to the visitor call. Within this function it is only formatted for the start-profile detail: None becomes the display string "none"; Some(value) becomes the decimal representation of that value. This formatting does not change the argument passed to the visitor.

## 5. FACT — visitor callback and parsed-event materialization

The function calls:

    postgres::visit_observability_snapshots_by_kinds(
        db,
        snapshot_kinds,
        limit,
        |row| { ... }
    ).await?

Within the callback:

1. A per-row parse start time is captured with Instant::now().
2. parse_snapshot_event(&row) is called. The parser implementation is outside this task's read scope and was not inspected.
3. The elapsed duration for that parser call is added to parse_elapsed.
4. parsed_event? propagates a parser error from the callback.
5. If parsing returns Some(event), the event is moved into the local events Vec with events.push(event).
6. If parsing returns None, no event is pushed.
7. If the parser result is successful, the callback returns Ok(()).

The loader therefore does not create a separate history-sized Vec of raw PostgreSQL snapshot rows in this body. It does create and retain an owned Vec<TokenBudgetEvent> containing each successfully parsed Some(event) supplied to the callback until the function returns.

The visitor result is assigned to row_count and awaited with ?. The visitor implementation determines what that count represents; this body does not independently increment it.

## 6. FACT — profiling and elapsed-time accounting

The body visibly performs the following instrumentation calls:

- Start event raw_rows_query / started, with a detail string containing snapshot_kinds.len(), the display form of limit, and mode=stream.
- Start event raw_rows_parse / started, with mode=stream.
- Capture query_started before those start-profile calls.
- Measure each parse_snapshot_event invocation separately and accumulate its elapsed duration in parse_elapsed.
- After the visitor call succeeds, calculate total_elapsed as query_started.elapsed().
- Calculate query_elapsed as total_elapsed.saturating_sub(parse_elapsed).
- Completion event raw_rows_query / completed, with query_elapsed in milliseconds and detail rows={row_count} mode=stream.
- Completion event raw_rows_parse / completed, with parse_elapsed in milliseconds and detail rows={row_count} events={events.len()} mode=stream.

The body uses row_count and events.len() as separate measurements. It does not assert that they are equal.

## 7. FACT — collection boundary and conditional behavior

- events is initialized as Vec::new().
- The only visible insertion is events.push(event) within if let Some(event) = parsed_event?.
- There is no explicit maximum element count, truncate, fixed capacity or local size-based stop condition for events in this body.
- The number of retained TokenBudgetEvent values therefore follows the number of callback rows that successfully parse to Some(event).
- The function returns the Vec together with the separately supplied visitor row_count.
- The callback returns Ok(()) for both successful Some(event) and successful None outcomes; parser errors propagate with ?.

This is a direct source-body materialization boundary. It does not quantify the number or byte size of events seen in production.

## 8. UNKNOWN / NOT ESTABLISHED BY THIS BODY

- SQL text, WHERE predicates, ordering, database LIMIT and concrete filtering semantics are delegated to postgres::visit_observability_snapshots_by_kinds. That implementation was not opened for Attempt B.
- The effective meaning of limit=None is delegated to the visitor implementation; this loader passes the Option<i64> unchanged.
- The implementation, output shape, validation and error details of parse_snapshot_event were not inspected.
- The exact definition of row_count, including when the visitor increments it relative to callback invocation, is not established by this body.
- Internal behavior of dashboard_token_events_profile is not established; only arguments visible at its callsites are recorded.
- PostgreSQL driver/server/network buffering, actual result buffering, payload byte distribution, production row counts, invocation frequency, allocator behavior, RSS, peak heap, cache behavior, latency and total process-memory bounds are unknown.
- This function does not establish behavior of other dashboard/report paths or other consumers.

## 9. Scope exclusions and actions not performed

- No discovery search was repeated.
- The architect-reported invocation at line 281 was not read.
- No parser body, visitor implementation, helper-of-helper, caller, other source file, import or type definition was read.
- No source file was modified.
- No database operation, SQL execution, catalog query, EXPLAIN, test, fixture, build, proof, benchmark, CLI, runtime, process, service, network, startup, health or host-control action was performed.
- No proof matrix or other note was modified.

## 10. Source integrity, lease chronology and result

| Check | Before Attempt B reads | After Attempt B reads |
|---|---:|---:|
| Lines | 3,725 | 3,725 |
| Bytes | 130,238 | 130,238 |
| SHA-256 | 3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104 | 3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104 |
| Git status | M | M |

The whole-file identity and Git state match exactly before and after the read. The source READ lease was released before the WRITE lease on this note was acquired.

**Result:** Attempt B completed a bounded sequential read of the exact load_raw_events_with_row_count definition. The body directly proves that successfully parsed events are retained in an owned Vec<TokenBudgetEvent>, while raw snapshot row acquisition and the row count are delegated to the visitor API. Profiling separates measured parse duration from the residual query elapsed duration. This is static source evidence only. It is not a runtime, production-memory, latency, PostgreSQL buffering or end-to-end bounded-memory proof.

Attempt A remains ABANDONED / UNVERIFIED and contributes no accepted source findings.

P0 remains IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; truth_claim=false; authoritative=false; ExecCtl remains the sole control/restore authority.

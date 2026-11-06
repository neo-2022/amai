# Bounded source audit — load_raw_events outer wrapper

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Assignment correlation: `AMAI-20261103-H1-RAW-EVENTS-OUTER-WRAPPER-BOUND-AUDIT`  
Source: `src/token_budget/token_budget_runtime_support.rs`  
Target definition: `:276` (architect-provided anchor; discovery search was not repeated)

## 1. Scope

Проверено только тело внешней функции `load_raw_events`, начиная с `:276` и заканчивая её matching outer close на `:284`.

Не читались:
- соседний loader `load_raw_events_with_row_count` начиная с `:286`;
- любые callsites вне текущей outer function; ни один такой callsite не открывался.
- sibling `load_raw_events_with_summary` (`:333`) и его invocation (`:642`);
- parser, caller-selected values, другие helper/callee, imports, types и любые другие исходники.

Поиск не выполнялся повторно. Использован только architect-provided discovery: invocation loader на `:281` и target outer definition anchor `:276`.

## 2. Pre-read lease and source identity

Перед чтением выполнен read-only workbench lease census; активной аренды на целевой source-файл не было. После проверки baseline получена одна READ-purpose lease на `agent-memory-index/src/token_budget/token_budget_runtime_support.rs`.

| Check | Before reads | After reads |
|---|---:|---:|
| Lines | 3,725 | 3,725 |
| Bytes | 130,238 | 130,238 |
| SHA-256 | `3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104` | `3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104` |
| Git status | `M` | `M` |

Pre/post whole-file identity is exact. The pre-existing modification to the source file was preserved; no source write occurred.

## 3. Exact sequential one-line read ledger

Every row below was returned by an individual `read(limit=1)` request. Each next offset was chosen only after the previous response arrived.

| Order | Offset | Returned line |
|---:|---:|---|
| 1 | 276 | `async fn load_raw_events(` |
| 2 | 277 | `db: &Client,` |
| 3 | 278 | `snapshot_kinds: &[&str],` |
| 4 | 279 | `limit: Option<i64>,` |
| 5 | 280 | `) -> Result<Vec<TokenBudgetEvent>> {` |
| 6 | 281 | `Ok(load_raw_events_with_row_count(db, snapshot_kinds, limit)` |
| 7 | 282 | `.await?` |
| 8 | 283 | `.0)` |
| 9 | 284 | `}` |

The request at `:284` returned the outer function's closing brace. Reading stopped immediately; offset `:285` was not requested. Total: **9 separate one-line reads / 9 unique lines / no spill**.

## 4. FACT — signature and inputs

The exact signature is:

```rust
async fn load_raw_events(
    db: &Client,
    snapshot_kinds: &[&str],
    limit: Option<i64>,
) -> Result<Vec<TokenBudgetEvent>>
```

- The function receives a PostgreSQL `Client` reference, a `snapshot_kinds` string slice and `limit: Option<i64>`.
- It creates no kind list and applies no local kind filtering or normalization.
- It forwards `db`, `snapshot_kinds` and `limit` unchanged, in that order, to `load_raw_events_with_row_count`.
- In particular, this wrapper does not replace, unwrap, clamp or otherwise transform `None`; the original `Option<i64>` is passed through unchanged.
- The actual kind values supplied by callers are outside this function body and remain UNKNOWN.

## 5. FACT — loader result, ownership and row-count handling

The body is exactly:

```rust
Ok(load_raw_events_with_row_count(db, snapshot_kinds, limit)
    .await?
    .0)
```

Consequences directly established by this body:

1. It awaits `load_raw_events_with_row_count`.
2. `?` propagates an error from that awaited operation; the wrapper does not intercept, remap or suppress the error.
3. On success, `.0` selects the first field of the returned tuple.
4. The function's return type is `Result<Vec<TokenBudgetEvent>>`; the selected first field is returned as the event vector wrapped in `Ok`.
5. The second tuple field (the row count) is not returned, stored, logged, transformed or otherwise used by this wrapper. It is discarded by selecting only `.0`.

No local `Vec`, additional collection, copy, clone, filter, sort, merge, aggregation, summary, fingerprint, cache operation or further allocation is visible in this wrapper body. It forwards the returned vector rather than constructing a second local vector.

## 6. FACT / UNKNOWN boundary

| Topic | Finding |
|---|---|
| `snapshot_kinds` | FACT: forwarded unchanged. Actual caller-selected values: UNKNOWN. |
| `limit` / `None` | FACT: `Option<i64>` forwarded unchanged; this wrapper does not normalize `None`. Downstream normalization belongs to the called loader/helper and is not established by this wrapper body. |
| Returned events | FACT: returns tuple field `.0` as `Vec<TokenBudgetEvent>`. No additional transformation is visible. |
| Returned row count | FACT: tuple field `.1` is discarded by this wrapper. |
| Errors | FACT: `.await?` propagates the called loader's error. No local error handling or conversion. |
| Allocation | FACT: no local allocation/collection is visible. The called loader's internal allocation behavior is outside this wrapper's source body; the separately accepted loader audit §11 documents its own event Vec. |
| Parser/deserialization/timestamp mapping | UNKNOWN here; parser body was not opened. |
| Caller frequency, production counts/payload sizes, runtime, database/driver buffering, cache behavior, RSS/heap and end-to-end process-memory bound | UNKNOWN; none is established by this wrapper. |

## 7. Prohibited actions not performed

No source search, range read, batch or parallel read was used. No offset after the matching close `:284` was requested. No source edit, other source read, parser/helper/caller read, database, SQL execution, catalog, EXPLAIN, test, build, proof, benchmark, CLI, runtime, process, service, network, startup, health or host-control action occurred.

The source READ lease was released after post-read fingerprint verification and before the separate WRITE lease for this new note was acquired. The existing accepted visitor/loader note and proof matrix were not modified.

## 8. Result

The outer `load_raw_events` wrapper is a pass-through adapter. It forwards the DB client, kind slice and optional limit unchanged to `load_raw_events_with_row_count`, awaits the result, propagates errors with `?`, selects and returns only the event vector from tuple field `.0`, and discards tuple field `.1` (the row count). No additional local event vector or transformation is visible.

This is static evidence about this nine-line wrapper only. It does not establish actual caller-supplied kinds, caller frequency, production rows/payload sizes, parser semantics, DB/driver/network buffering, runtime behavior, RSS, an end-to-end memory bound, measured performance or release readiness. P0 remains IN_PROGRESS; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl remains sole authority.

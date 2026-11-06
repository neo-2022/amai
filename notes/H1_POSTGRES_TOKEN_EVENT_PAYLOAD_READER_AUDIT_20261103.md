# Bounded body audit — list_observability_snapshots_by_kinds

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261103-H1-P0-FULL-PAYLOAD-READER-EXACT-DEFINITION-AUDIT`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Scope и результат

Проверено только определение `list_observability_snapshots_by_kinds` в `src/postgres/postgres_observability.rs`, найденное единственным разрешённым literal search на строке `:738`.

**BOUNDARY-SUCCESS:** определение прочитано отдельными однострочными запросами `read(limit=1)` на offsets `:738–:751`; matching outer close — `:751`. Выполнено 14 уникальных source reads, spill отсутствует. Ни одна caller/invocation, helper body или другая source-функция в этой попытке не открывалась.

## 2. Pre-read discovery, lease и source integrity

### Единственный literal search

Выполнена ровно одна команда в целевом файле:

```text
rg -n -F 'list_observability_snapshots_by_kinds(' src/postgres/postgres_observability.rs
```

Точный полный вывод:

```text
738:pub async fn list_observability_snapshots_by_kinds(
```

Классификация: один hit; это definition signature `pub async fn`. Других результатов этот единственный поиск не вернул. Поиск не повторялся и не расширялся на другие файлы.

### Lease chronology

- До поиска выполнен свежий read-only `locks.sh` census; активной lease на целевом source-файле не было.
- До source reads проверен whole-file baseline.
- Получена одна READ lease только на `src/postgres/postgres_observability.rs`.
- После 14 однострочных reads проверен post-read fingerprint.
- READ lease исходника освобождена **до** получения WRITE lease на этот note.
- WRITE lease получена только на `notes/H1_POSTGRES_TOKEN_EVENT_PAYLOAD_READER_AUDIT_20261103.md`.

### Whole-file source fingerprint

| Проверка | До чтения | После чтения |
|---|---:|---:|
| Строки | 2 453 | 2 453 |
| Байты | 89 464 | 89 464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

Source pre/post identity совпадает полностью. Существующие staged и unstaged изменения сохранены; source write не выполнялся.

## 3. Exact line-by-line read sequence

Каждый offset был прочитан отдельным native `read` request с `limit=1`. Групповых/range/context/preview reads не было.

| Порядок | Offset | Прочитанная строка |
|---:|---:|---|
| 1 | 738 | `pub async fn list_observability_snapshots_by_kinds(` |
| 2 | 739 | `client: &Client,` |
| 3 | 740 | `kinds: &[&str],` |
| 4 | 741 | `limit: Option<i64>,` |
| 5 | 742 | `) -> Result<Vec<ObservabilitySnapshotRecord>> {` |
| 6 | 743 | `let mut records = Vec::new();` |
| 7 | 744 | `visit_observability_snapshots_by_kinds(client, kinds, limit, |record| {` |
| 8 | 745 | `records.push(record);` |
| 9 | 746 | `Ok(())` |
| 10 | 747 | `})` |
| 11 | 748 | `.await` |
| 12 | 749 | `.context("failed to list observability snapshots by kinds")?;` |
| 13 | 750 | `Ok(records)` |
| 14 | 751 | `}` |

Итого: **14 отдельных read requests / 14 уникальных строк**. Строка `:751` — matching outer close; offset `:752` не запрашивался.

## 4. FACT

### 4.1 Signature и типы

Непосредственно в definition установлено:

```rust
pub async fn list_observability_snapshots_by_kinds(
    client: &Client,
    kinds: &[&str],
    limit: Option<i64>,
) -> Result<Vec<ObservabilitySnapshotRecord>>
```

### 4.2 Поведение wrapper

В пределах прочитанного тела функция:

1. Создаёт локальную owning collection `records = Vec::new()`.
2. Передаёт `client`, `kinds` и `limit` без видимой локальной трансформации в `visit_observability_snapshots_by_kinds`.
3. Передаёт callback, который добавляет каждый полученный `ObservabilitySnapshotRecord` в `records` через `records.push(record)`, затем возвращает `Ok(())`.
4. Ожидает helper через `.await`.
5. Добавляет контекст ошибки `failed to list observability snapshots by kinds` и распространяет ошибку через `?`.
6. При успехе возвращает `Ok(records)`.

**Accepted FACT:** этот wrapper материализует все records, переданные ему callback, в своей клиентской `Vec<ObservabilitySnapshotRecord>` до возврата. Его API возвращает owning `Vec`, а не stream/visitor-интерфейс.

## 5. DERIVED

- Количество элементов в локальной `records` равно числу callback-вызовов, которые helper фактически выполнил до успешного завершения либо ошибки.
- Wrapper удерживает добавленные records в локальном Vec до возврата результата.
- Даже если нижележащий helper получает DB rows по одному, данный wrapper поверх callback полностью материализует переданные ему records в результирующий Vec.
- Это вывод о materialization в этом конкретном wrapper; он не утверждает, что сам DB driver или helper материализует или не материализует PostgreSQL result stream.

## 6. UNKNOWN / NOT ESTABLISHED IN THIS BODY

Следующие свойства не определяются телом wrapper и не исследовались в этой scope:

- точный набор поддерживаемых `kinds` и фактическая filter semantics;
- поведение `limit=None` в helper, включая нормализацию/значение effective limit;
- SQL `WHERE`, `ORDER BY`, database-side `LIMIT` и прочие query predicates;
- использует ли DB/helper row streaming, portal/cursor или другую стратегию получения результата;
- PostgreSQL server/driver/network buffering;
- любые helper-owned collections, parsing, summary или fingerprint work вне тела wrapper;
- production row counts, payload sizes, RSS, peak heap, deployed/runtime behavior или end-to-end bounded-memory guarantee.

В wrapper нет SQL statement, predicate/order/limit construction, локальной интерпретации `None`/конкретных kinds, summary aggregation либо fingerprint calculation. Аргументы передаются helper без видимой трансформации; их фактическая семантика здесь остаётся UNKNOWN.

## 7. Не выполненные действия и границы

- Не выполнялись другие search-команды.
- Не читались callers/invocations, visitor helper body, summary functions, imports/types, tests или другие source files.
- Не выполнялись DB/SQL/catalog/EXPLAIN, tests, build, proof, benchmark, CLI, runtime/process/service/network/startup/health/host-control действия.
- Не изменялись исходники, proof matrix, implementation-order note или другие документы.
- Не делались production row-count, RSS, причинные или end-to-end memory claims.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

---

## 8. Fresh architect-directed revalidation — STOP-only disclosure

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Assignment message: `6253de75-b723-4220-bdc6-926f6c85cc15`  
Correlation: `AMAI-20261103-H1-P0-POSTGRES-PAYLOAD-READER-REVALIDATION-ARCHITECT-SEARCH-COMPLETED`

**This section records a separate fresh revalidation attempt. It does not rewrite, supersede, or retroactively revalidate historical §§1–7.** The historical §§1–7 describe an earlier 14-line attempt and must not be treated as the result of this fresh attempt.

### 8.1 Architect-provided discovery

The architect performed the exact discovery search before issuing this assignment:

```text
rg -n -F 'list_observability_snapshots_by_kinds(' src/postgres/postgres_observability.rs
```

The architect reported exactly one result:

```text
postgres_observability.rs:738: pub async fn list_observability_snapshots_by_kinds(
```

**FACT:** one unique definition was reported in the target file; the unique-definition precondition was satisfied by the architect. H1 did not repeat or broaden the search.

### 8.2 Fresh source integrity and lease chronology

The independently supplied pre-read baseline was rechecked before source reads:

| Check | Before reads | After reads |
|---|---:|---:|
| Lines | 2,453 | 2,453 |
| Bytes | 89,464 | 89,464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

**FACT:** both whole-file fingerprints are identical; the pre-existing staged and unstaged state remains `MM`. No source write was performed.

- A single READ-purpose lease was acquired for `agent-memory-index/src/postgres/postgres_observability.rs`.
- The source was read through individual `read(limit=1)` requests.
- The READ lease was released before acquiring a separate WRITE lease on this note.
- The existing note was present before this append: 131 lines / 8,521 bytes / SHA-256 `852cab4d05255e41e4810030cb7efe6b6fa801efbe4e6e963b36d6046f286d91`; it was preserved and this section was appended.

### 8.3 Exact one-line read sequence and STOP condition

**FACT:** 20 individual one-line read requests were issued, in this exact offset sequence:

`738, 739, 740, 741, 742, 743, 744, 745, 746, 747, 748, 749, 750, 751, 752, 753, 754, 755, 756, 757`

The matching outer close was observed at offset `:751`. The same read batch continued with six requests at offsets `:752–:757`, crossing the authorized function boundary into adjacent source.

**STOP condition triggered:** the assignment explicitly requires STOP-only disclosure on any read spill. Therefore:
- no semantic analysis or findings are asserted for this revalidation;
- no contents from offsets `:752–:757` are reproduced, classified, or used;
- the earlier historical analysis in §§4–6 is not imported as a fresh result;
- contextual proof-matrix §10.18 was not consulted after STOP;
- no further source reads, searches, caller/helper reads, or attempts to complete the body were made.

### 8.4 FACT / DERIVED / UNKNOWN

- **FACT:** architect-reported discovery returned one unique definition at line 738; search was not repeated.
- **FACT:** 20 one-line requests were issued at offsets 738–757; the target function's closing line was identified at 751; the batch then crossed the boundary.
- **FACT:** source SHA-256, line count, byte count and `MM` Git status matched exactly before and after the reads.
- **FACT:** source READ lease was released before the note WRITE lease.
- **DERIVED:** none. The STOP condition prevents a semantic conclusion from this revalidation attempt.
- **UNKNOWN / NOT REVALIDATED:** accepted kinds and filter semantics; `limit=None` behavior; SQL predicates, ordering and database-side limit; PostgreSQL cursor/portal/driver behavior; payload streaming versus client-side materialization in the current implementation; output ownership/type and summary/fingerprint work in this current function body. No current semantic or memory-bound claim is made.

### 8.5 Prohibited actions not performed

No caller/invocation or adjacent helper body was intentionally inspected; no further source read/search was made after the spill; no DB, SQL, catalog, EXPLAIN, benchmark, build, test, proof, CLI, runtime, service, process, network, startup, health or host-control action was performed. No source file or historical proof matrix was modified.

**Revalidation result: STOP — boundary spill.** The fresh audit is not a semantic PASS and must not be cited as confirming the reader's current filtering, query, streaming, ownership or memory behavior. The existing §§1–7 remain historical evidence only. P0 remains IN_PROGRESS; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl remains sole authority.

---

## 9. Fresh sequential revalidation — exact wrapper body

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Assignment message: `2739a75a-b64c-4bb2-b9ac-a206071f2298`  
Prior review: STOP-only §8 DOCUMENT PASS `5e14f148-c75a-4564-8c0e-5a4ef90d510d`

This is a distinct fresh attempt using the architect's corrected procedure. Historical §8 remains unchanged and records the earlier spill. This §9 records only the new one-request-at-a-time read.

### 9.1 Discovery and pre-read controls

The architect-provided exact search from assignment `6253de75-b723-4220-bdc6-926f6c85cc15` remains the sole discovery search; H1 did not repeat it. Its one unique result identifies the target definition at `:738`.

Pre-read source verification:

- Lines: **2,453**
- Bytes: **89,464**
- SHA-256: `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286`
- Git status: `MM`

A single READ-purpose lease was acquired on `agent-memory-index/src/postgres/postgres_observability.rs` before the first line read.

### 9.2 Exact sequential read ledger

Each row below represents a separate tool call. The next offset was requested only after the previous call returned exactly one source line. No offsets were preplanned or queued as a batch.

| Order | Offset | Returned line |
|---:|---:|---|
| 1 | 738 | `pub async fn list_observability_snapshots_by_kinds(` |
| 2 | 739 | `client: &Client,` |
| 3 | 740 | `kinds: &[&str],` |
| 4 | 741 | `limit: Option<i64>,` |
| 5 | 742 | `) -> Result<Vec<ObservabilitySnapshotRecord>> {` |
| 6 | 743 | `let mut records = Vec::new();` |
| 7 | 744 | `visit_observability_snapshots_by_kinds(client, kinds, limit, |record| {` |
| 8 | 745 | `records.push(record);` |
| 9 | 746 | `Ok(())` |
| 10 | 747 | `})` |
| 11 | 748 | `.await` |
| 12 | 749 | `.context("failed to list observability snapshots by kinds")?;` |
| 13 | 750 | `Ok(records)` |
| 14 | 751 | `}` |

**Boundary:** the separate request at offset `:751` returned the function's closing brace. Reading stopped immediately. Offset `:752` and all subsequent offsets were not requested. Total: **14 separate read calls / 14 unique lines / no spill**.

### 9.3 FACT — exact body behavior

The complete target signature is:

```rust
pub async fn list_observability_snapshots_by_kinds(
    client: &Client,
    kinds: &[&str],
    limit: Option<i64>,
) -> Result<Vec<ObservabilitySnapshotRecord>>
```

The body performs these exact operations:

1. Creates an owning local `Vec<ObservabilitySnapshotRecord>` using `Vec::new()`.
2. Calls `visit_observability_snapshots_by_kinds(client, kinds, limit, callback)`.
3. Passes `client`, `kinds`, and `limit` directly to that helper without a visible local transformation.
4. The callback accepts one `record`, moves it into `records` with `records.push(record)`, and returns `Ok(())`.
5. Awaits the helper, attaches error context `failed to list observability snapshots by kinds`, and propagates failure with `?`.
6. Returns `Ok(records)`.

### 9.4 Required reader questions — FACT / UNKNOWN boundaries

| Question | Result supported by this body |
|---|---|
| Input kinds and filtering | **FACT:** input is `&[&str]`; the slice is forwarded unchanged. **UNKNOWN:** accepted kind values, validation, exact SQL filtering and whether the helper adds other predicates. No local filtering exists in this wrapper. |
| Optional limit, especially `None` | **FACT:** input type is `Option<i64>`; value is forwarded unchanged. **UNKNOWN:** meaning of `None`, defaulting, clamping, negative-value handling and actual database limit are helper behavior and are not established by this body. |
| SQL predicates, ordering and limit | **FACT:** no SQL statement or predicate/order/limit construction occurs in this wrapper. **UNKNOWN:** all corresponding SQL behavior inside the helper. |
| Streaming vs materialization | **FACT:** the wrapper uses a callback interface, but retains every callback-delivered record in a local `Vec<ObservabilitySnapshotRecord>` until return. The wrapper therefore materializes the callback result set client-side; it is not a streaming return API. **UNKNOWN:** whether the helper fetches database rows with `query_raw`/`try_next`, a cursor/portal, a full query result or another mechanism. A callback alone does not prove PostgreSQL cursor streaming. |
| Output ownership/type | **FACT:** return type is `Result<Vec<ObservabilitySnapshotRecord>>`; on success the caller receives an owned Vec. Each record is moved into that Vec by the callback. |
| Summary/fingerprint work | **FACT:** no summary aggregation, count/latest calculation or fingerprint/hash operation is visible in this function body. **UNKNOWN:** whether the helper does any such work internally; its body was outside the authorized read scope. |

**Memory conclusion limited to this wrapper:** it retains a client-side Vec proportional to the number and size of records delivered by the helper. This establishes a history-sized collection boundary in this wrapper, but does not establish actual row count, payload-size distribution, peak RSS, database buffering, production invocation frequency or a total process-memory bound.

### 9.5 Contextual §10.18 — kept separate from this body

The accepted workbench proof matrix section `notes/BOUNDED_TOKEN_EVENT_MEMORY_PROOF_MATRIX_20261029.md` §10.18 was read as the sole contextual input (workbench lines 763–819). It records a separate distinction: metadata fingerprinting can stream metadata with O(K) client summary state, while the described full-payload load path streams database rows but still retains the parsed full-history `Vec<TokenBudgetEvent>`; it also documents a bounded current-session recent-payload attempt and possible full-history fallback.

That context does **not** establish the internals of `visit_observability_snapshots_by_kinds`, which this task did not authorize reading. The current function's local `Vec<ObservabilitySnapshotRecord>` is a direct body fact; DB cursor behavior and helper-level summary/fingerprint work remain UNKNOWN. No claim is made that the wrapper is the same call path as the separately named `visit_token_event_snapshots_with_summary` or `load_raw_events_with_summary`.

### 9.6 Post-read integrity and release

Post-read source verification:

- Lines: **2,453**
- Bytes: **89,464**
- SHA-256: `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286`
- Git status: `MM`

Pre/post whole-file identity is exact. Existing staged and unstaged source changes were preserved; no source write occurred. The READ lease was released before the separate WRITE lease for this note.

No caller, invocation, helper body, adjacent function, other source, database, SQL, catalog, EXPLAIN, test, build, benchmark, proof, CLI, runtime, process, service, network, startup, health or host-control action was performed.

**Result:** the sequential body revalidation completed within the exact function boundary. This is a source-body audit only. It is not a runtime or measured memory proof, does not validate helper-level database behavior, does not authorize Phase 1 and does not change any P0 gate. P0 remains IN_PROGRESS; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl remains sole authority.

---

## 10. Fresh sequential audit — visitor helper body

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Assignment: `AMAI-20261103-H1-VISITOR-HELPER-SINGLE-DEFINITION-BOUNDED-AUDIT`  
Source: `src/postgres/postgres_observability.rs`  
Target definition: `:755` (architect-provided unique definition; discovery search was not repeated)

### 10.1 Pre-read controls and lease

A read-only workbench lease census was performed before reading. The exact pre-read source fingerprint matched the architect-supplied baseline:

| Check | Before reads |
|---|---:|
| Lines | 2,453 |
| Bytes | 89,464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` |

One READ-purpose lease was acquired on `agent-memory-index/src/postgres/postgres_observability.rs`. The architect's supplied discovery results were used as-is; no search was repeated. The reported invocation at :744 and runtime invocation at `:306` in another file were not read.

### 10.2 Exact one-line read ledger

Every source read was a separate request with `limit=1`. The next offset was chosen only after receiving the preceding line. No batch, parallel read, range preview or precomputed offset list was used.

| Order | Offset | Returned line |
|---:|---:|---|
| 1 | 755 | `pub async fn visit_observability_snapshots_by_kinds<F>(` |
| 2 | 756 | `client: &Client,` |
| 3 | 757 | `kinds: &[&str],` |
| 4 | 758 | `limit: Option<i64>,` |
| 5 | 759 | `mut visitor: F,` |
| 6 | 760 | `) -> Result<usize>` |
| 7 | 761 | `where` |
| 8 | 762 | `F: FnMut(ObservabilitySnapshotRecord) -> Result<()>,` |
| 9 | 763 | `{` |
| 10 | 764 | `if kinds.is_empty() {` |
| 11 | 765 | `return Ok(0);` |
| 12 | 766 | `}` |
| 13 | 767 | `let limit = limit.unwrap_or(i64::MAX);` |
| 14 | 768 | `let params: [&(dyn tokio_postgres::types::ToSql + Sync); 2] = [&kinds, &limit];` |
| 15 | 769 | `let rows = client` |
| 16 | 770 | `.query_raw(` |
| 17 | 771 | `r#"` |
| 18 | 772 | `SELECT` |
| 19 | 773 | `snapshot_id,` |
| 20 | 774 | `snapshot_kind,` |
| 21 | 775 | `payload,` |
| 22 | 776 | `(EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms` |
| 23 | 777 | `FROM ami.observability_snapshots` |
| 24 | 778 | `WHERE snapshot_kind = ANY($1::text[])` |
| 25 | 779 | `ORDER BY created_at DESC` |
| 26 | 780 | `LIMIT $2` |
| 27 | 781 | `"#,` |
| 28 | 782 | `params,` |
| 29 | 783 | `)` |
| 30 | 784 | `.await` |
| 31 | 785 | `.context("failed to start streaming observability snapshots by kinds")?;` |
| 32 | 786 | `futures_util::pin_mut!(rows);` |
| 33 | 787 | `let mut row_count = 0_usize;` |
| 34 | 788 | `let mut visitor_error = None;` |
| 35 | 789 | `while let Some(row) = rows` |
| 36 | 790 | `.try_next()` |
| 37 | 791 | `.await` |
| 38 | 792 | `.context("failed while streaming observability snapshots by kinds")?` |
| 39 | 793 | `{` |
| 40 | 794 | `row_count += 1;` |
| 41 | 795 | `// Drain the response even if parsing/caller logic fails, so the connection does not` |
| 42 | 796 | `// get abandoned with an unread result stream.` |
| 43 | 797 | `if visitor_error.is_none() {` |
| 44 | 798 | `visitor_error = visitor(ObservabilitySnapshotRecord {` |
| 45 | 799 | `snapshot_id: row.get(0),` |
| 46 | 800 | `snapshot_kind: row.get(1),` |
| 47 | 801 | `payload: row.get(2),` |
| 48 | 802 | `created_at_epoch_ms: row.get(3),` |
| 49 | 803 | `})` |
| 50 | 804 | `.err();` |
| 51 | 805 | `}` |
| 52 | 806 | `}` |
| 53 | 807 | `if let Some(error) = visitor_error {` |
| 54 | 808 | `return Err(error).context("failed to process a streamed observability snapshot");` |
| 55 | 809 | `}` |
| 56 | 810 | `Ok(row_count)` |
| 57 | 811 | `}` |

The actual request at offset `:811` returned the outer function's closing brace. Reading stopped immediately. Offset `:812` was not requested. Total: **57 separate one-line reads / 57 unique lines / no spill**.

### 10.3 FACT — function signature, inputs and early return

The exact signature is:

```rust
pub async fn visit_observability_snapshots_by_kinds<F>(
    client: &Client,
    kinds: &[&str],
    limit: Option<i64>,
    mut visitor: F,
) -> Result<usize>
where
    F: FnMut(ObservabilitySnapshotRecord) -> Result<()>,
```

- The callback receives an `ObservabilitySnapshotRecord` by value and returns `Result<()>`.
- If `kinds.is_empty()`, the function returns `Ok(0)` before preparing or executing a query.
- For non-empty kinds, `limit.unwrap_or(i64::MAX)` converts `None` to `i64::MAX`. A `Some(i64)` is retained as supplied; this body shows no local clamp, default other than `i64::MAX`, or negative-value validation.
- The query binds exactly two parameters: `kinds` as `$1`, and the resolved `i64` limit as `$2`.

### 10.4 FACT — SQL and query ordering

The SQL text in this function is:

```sql
SELECT
    snapshot_id,
    snapshot_kind,
    payload,
    (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms
FROM ami.observability_snapshots
WHERE snapshot_kind = ANY($1::text[])
ORDER BY created_at DESC
LIMIT $2
```

Direct body facts:

- The only visible `WHERE` predicate is `snapshot_kind = ANY($1::text[])`.
- Rows are ordered by `created_at DESC`.
- The SQL applies `LIMIT $2`, with the second parameter resolved as described in §10.3.
- No further predicate, offset, tie-break ordering column, join, aggregation or grouping appears in this SQL body.
- Selected row fields are `snapshot_id`, `snapshot_kind`, `payload`, and `created_at_epoch_ms` computed from `created_at`.

### 10.5 FACT — row acquisition, extraction and callback behavior

- The client invokes `query_raw`, awaits query startup, and attaches error context `failed to start streaming observability snapshots by kinds`.
- The returned `rows` stream is pinned with `futures_util::pin_mut!(rows)`.
- Rows are consumed incrementally with `while let Some(row) = rows.try_next().await`; stream errors receive context `failed while streaming observability snapshots by kinds` and propagate through `?`.
- `row_count` is incremented once for each row yielded by the stream, before callback handling.
- While no callback error has been recorded, four columns are extracted by index into an `ObservabilitySnapshotRecord`: index 0 `snapshot_id`; index 1 `snapshot_kind`; index 2 `payload`; index 3 `created_at_epoch_ms`.
- The record is passed by value to `visitor`; the returned callback result is converted to `Option<Error>` with `.err()` and stored in `visitor_error`.
- After the first callback error, `visitor_error.is_none()` is false, so the callback is not invoked for later rows. The loop nevertheless continues consuming the row stream. The source comment states the intent: drain the response so the connection is not left with an unread result stream.
- After the stream ends, a saved callback error is returned with context `failed to process a streamed observability snapshot`. If there is no saved callback error, the function returns `Ok(row_count)`.
- Since `row_count` is incremented before callback invocation, it continues counting rows drained after the first callback error; in that case the final result is the saved error, not the count.

### 10.6 FACT — collection ownership and summary boundary

- This helper declares no `Vec`, map, payload accumulator, summary structure, fingerprint hasher or other history-sized client collection in its body.
- Its explicit local state includes the pinned row stream, a `usize` row counter and an optional callback error. Each yielded row is converted to one record and handed to the callback while the stream is consumed.
- There is no payload parsing/deserialization, summary aggregation or fingerprint computation visible in this function.
- **This is not the same memory behavior as wrapper §9.** The wrapper `list_observability_snapshots_by_kinds` separately creates and owns a `Vec<ObservabilitySnapshotRecord>`, pushes each callback-delivered record into it, and returns the full Vec. Thus the helper itself does not retain a history-sized Vec, while the already-audited wrapper does retain all records delivered through this helper on that wrapper path.

### 10.7 UNKNOWN / NOT ESTABLISHED BY THIS BODY

- Whether the PostgreSQL driver/server/network internally buffers rows or uses a server-side cursor/portal; `query_raw` plus `try_next` establishes the client API's incremental row-consumption pattern, not all lower-layer buffering behavior.
- The concrete Rust types/byte sizes of each selected payload field beyond the record field assignments visible here.
- Whether callers retain, clone, transform or further aggregate records beyond the separately audited wrapper behavior in §9.
- Production row counts, payload sizes, invocation frequency, cache-miss frequency, allocator behavior, RSS, peak heap, latency and any total process-memory bound.
- Runtime behavior, database execution plans, index usage and actual server-side work.

No helper-of-helper, caller, invocation, adjacent function, import/type definition or other source file was opened. No claims are made about any child helper: this body has no delegated query/parser/summary helper call.

### 10.8 Source integrity, lease release and prohibited actions

Post-read whole-file source verification:

| Check | Before reads | After reads |
|---|---:|---:|
| Lines | 2,453 | 2,453 |
| Bytes | 89,464 | 89,464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

The whole-file identity is unchanged; all pre-existing staged and unstaged bytes were preserved. The source READ lease was released before the separate WRITE lease on this note was acquired.

No source edits, other product-source reads, database, SQL execution, catalog, EXPLAIN, tests, build, proof, benchmark, CLI, runtime, process, service, network, startup, health or host-control activity occurred.

**Result:** the visitor helper's exact body is source-confirmed. It uses `query_raw` and `try_next` to consume rows incrementally, applies the visible kind predicate/order/limit, converts `None` to `i64::MAX`, forwards each record to the callback. After the first callback error, the helper stops invoking the callback but continues consuming the stream; if the stream completes successfully it then returns the stored callback error, while a subsequent `try_next` stream error propagates immediately through `?`. The helper itself does not retain a history-sized Vec; the wrapper from §9 does. This is static source evidence only, not a claim about driver/server buffering, production RSS, end-to-end bounded memory, measured performance or release readiness. P0 remains IN_PROGRESS; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl remains sole authority.

---

## 11. Fresh sequential audit — raw token-event row-count loader

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Assignment correlation: `AMAI-20261103-H1-P0-RAW-EVENTS-ROW-COUNT-LOADER-AUDIT`  
Source: `src/token_budget/token_budget_runtime_support.rs`  
Target definition: `:286` (architect-provided unique definition; discovery search was not repeated)

### 11.1 Pre-read controls and lease

A fresh read-only workbench lease census was performed before reading. The exact pre-read source fingerprint matched the architect-supplied baseline:

| Check | Before reads |
|---|---:|
| Lines | 3,725 |
| Bytes | 130,238 |
| SHA-256 | `3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104` |
| Git status | `M` |

One READ-purpose lease was acquired on `agent-memory-index/src/token_budget/token_budget_runtime_support.rs`. The architect's one-time discovery output was used as-is. H1 did not repeat the search, open the invocation at :281, read the adjacent `load_raw_events` definition at :276, open `load_raw_events_with_summary` at :333, or inspect its invocation at :642.

### 11.2 Exact one-line read ledger

Every source read was a separate `read(limit=1)` request. The next offset was chosen only after receiving the preceding line. No batch, parallel read, range preview or precomputed offset list was used.

| Order | Offset | Returned line |
|---:|---:|---|
| 1 | 286 | `async fn load_raw_events_with_row_count(` |
| 2 | 287 | `db: &Client,` |
| 3 | 288 | `snapshot_kinds: &[&str],` |
| 4 | 289 | `limit: Option<i64>,` |
| 5 | 290 | `) -> Result<(Vec<TokenBudgetEvent>, usize)> {` |
| 6 | 291 | `let query_started = std::time::Instant::now();` |
| 7 | 292 | `dashboard_token_events_profile(` |
| 8 | 293 | `"raw_rows_query",` |
| 9 | 294 | `"started",` |
| 10 | 295 | `None,` |
| 11 | 296 | `&format!(` |
| 12 | 297 | `"snapshot_kinds={} limit={} mode=stream",` |
| 13 | 298 | `snapshot_kinds.len(),` |
| 14 | 299 | `limit.map_or_else(|| "none".to_string(), |value| value.to_string())` |
| 15 | 300 | `),` |
| 16 | 301 | `);` |
| 17 | 302 | `dashboard_token_events_profile("raw_rows_parse", "started", None, "mode=stream");` |
| 18 | 303 | `let mut events = Vec::new();` |
| 19 | 304 | `let mut parse_elapsed = std::time::Duration::ZERO;` |
| 20 | 305 | `let row_count =` |
| 21 | 306 | `postgres::visit_observability_snapshots_by_kinds(db, snapshot_kinds, limit, |row| {` |
| 22 | 307 | `let parse_started = std::time::Instant::now();` |
| 23 | 308 | `let parsed_event = parse_snapshot_event(&row);` |
| 24 | 309 | `parse_elapsed += parse_started.elapsed();` |
| 25 | 310 | `if let Some(event) = parsed_event? {` |
| 26 | 311 | `events.push(event);` |
| 27 | 312 | `}` |
| 28 | 313 | `Ok(())` |
| 29 | 314 | `})` |
| 30 | 315 | `.await?;` |
| 31 | 316 | `let total_elapsed = query_started.elapsed();` |
| 32 | 317 | `let query_elapsed = total_elapsed.saturating_sub(parse_elapsed);` |
| 33 | 318 | `dashboard_token_events_profile(` |
| 34 | 319 | `"raw_rows_query",` |
| 35 | 320 | `"completed",` |
| 36 | 321 | `Some(query_elapsed.as_millis()),` |
| 37 | 322 | `&format!("rows={row_count} mode=stream"),` |
| 38 | 323 | `);` |
| 39 | 324 | `dashboard_token_events_profile(` |
| 40 | 325 | `"raw_rows_parse",` |
| 41 | 326 | `"completed",` |
| 42 | 327 | `Some(parse_elapsed.as_millis()),` |
| 43 | 328 | `&format!("rows={row_count} events={} mode=stream", events.len()),` |
| 44 | 329 | `);` |
| 45 | 330 | `Ok((events, row_count))` |
| 46 | 331 | `}` |

The separate request at offset `:331` returned the outer function's closing brace. Reading stopped immediately; offset `:332` was not requested. Total: **46 separate one-line reads / 46 unique lines / no spill**.

### 11.3 FACT — signature, kind inputs and limit propagation

The exact signature is:

```rust
async fn load_raw_events_with_row_count(
    db: &Client,
    snapshot_kinds: &[&str],
    limit: Option<i64>,
) -> Result<(Vec<TokenBudgetEvent>, usize)>
```

- This function receives the selected kinds as an input slice `snapshot_kinds: &[&str]`; it does not construct, filter or normalize a concrete kind set in the body.
- The exact kind values are **UNKNOWN** here because the only invocation at :281 was explicitly out of scope.
- It passes `db`, `snapshot_kinds` and `limit` directly, in that order, to `postgres::visit_observability_snapshots_by_kinds`. No limit transformation or new `Option` value is constructed in this loader.
- In particular, `None` is supplied to the visitor unchanged by this function. The already-audited visitor helper (§10) itself converts `None` to `i64::MAX` before binding its SQL limit parameter; that conversion occurs downstream, not in this loader.

### 11.4 FACT — callback conversion, event collection and row counts

- The visitor callback receives `row` and calls `parse_snapshot_event(&row)`; the row is passed by reference to the parser.
- The callback measures elapsed time around that parser call and adds the duration to `parse_elapsed`.
- `parsed_event?` propagates a parser error from the callback. When parsing succeeds with `Some(event)`, that `TokenBudgetEvent` is pushed into the local `events` vector. When parsing succeeds with `None`, no event is pushed.
- The callback returns `Ok(())` after the conditional.
- The visitor's returned `usize` is stored as `row_count`. The loader returns both the accumulated parsed events and this row count as `Ok((events, row_count))`.
- Therefore `row_count` and `events.len()` are distinct quantities in this body: the former counts visitor rows; the latter counts only events yielded as `Some(event)` and retained in the vector.
- This function explicitly accumulates a `Vec<TokenBudgetEvent>` and returns ownership of that vector. There is no local row-count-only/no-payload return path in this body.

### 11.5 FACT — timing and profile outputs

- The function captures `query_started` before the initial profile records and visitor call.
- Before visiting rows, it emits `raw_rows_query / started` with details containing the number of supplied kind values, the textual input limit (`none` for `None`, otherwise the numeric value) and `mode=stream`.
- It also emits `raw_rows_parse / started` with `mode=stream`.
- After a successful visitor completion, `total_elapsed` is measured from `query_started`; `query_elapsed` is calculated as `total_elapsed.saturating_sub(parse_elapsed)`.
- The completion profile for `raw_rows_query` reports `query_elapsed.as_millis()` and `rows={row_count} mode=stream`.
- The completion profile for `raw_rows_parse` reports `parse_elapsed.as_millis()` and both `rows={row_count}` and `events={events.len()}`.
- The variable named `query_elapsed` is exactly total function elapsed minus accumulated parser elapsed in this body. It is not proven here to be pure PostgreSQL server execution time or network time.

### 11.6 Error propagation and child-boundary limits

- A parser error propagated by `parsed_event?` becomes a callback error returned to the visitor helper. The already-audited helper (§10) stops invoking subsequent callbacks after the first callback error, continues consuming rows, and returns the stored callback error only if the stream completes successfully; a subsequent stream error propagates immediately through `try_next?`.
- The loader propagates any visitor error through `.await?`. In that case, the success-path `total_elapsed` calculation, completion profile calls, and `Ok((events, row_count))` are not reached.
- The parser implementation `parse_snapshot_event` is not inspected by this assignment. Its payload deserialization details, accepted JSON shape, validation/defaulting behavior, timestamp conversion and error taxonomy are **UNKNOWN**.
- This body does not calculate a per-kind summary, content fingerprint or cache signature. It calculates aggregate elapsed-time measurements and records row/event counts for the profile calls described above.
- The separate `load_raw_events_with_summary` child/function and all other callers were outside this scope and were not opened; no behavior of those paths is inferred.

### 11.7 Memory boundary and UNKNOWN

- **FACT:** this loader creates an owning `Vec<TokenBudgetEvent>` and pushes every event for which `parse_snapshot_event(&row)` returns `Some(event)`; the function returns that vector. No row-count limit, capacity cap, truncation, eviction or incremental consumer is visible in this function body.
- **FACT:** the visitor helper streams the row interface into this callback (§10); the loader nevertheless retains parsed events in its own full-result Vec. The helper's lack of a history-sized `Vec<ObservabilitySnapshotRecord>` therefore does not make this loader's parsed-event collection bounded.
- **UNKNOWN:** actual number and size of returned events, payload-size distribution, allocator behavior, peak RSS/heap, driver/server/network buffering, caller frequency, cache merge/serialization behavior, runtime memory and any end-to-end process-memory bound.
- No inference is made from the function name, profile label or a single source-level Vec about actual production row counts or measured memory.

### 11.8 Source integrity, lease release and prohibited actions

Post-read whole-file source verification:

| Check | Before reads | After reads |
|---|---:|---:|
| Lines | 3,725 | 3,725 |
| Bytes | 130,238 | 130,238 |
| SHA-256 | `3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104` | `3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104` |
| Git status | `M` | `M` |

The whole-file identity is unchanged; the pre-existing source modification was preserved. The source READ lease was released before the separate WRITE lease on this note was acquired.

No source edits, other source reads, database, SQL execution, catalog, EXPLAIN, tests, build, proof, benchmark, CLI, runtime, process, service, network, startup, health or host-control activity occurred. No proof matrix, crosswalk or other note was modified.

**Result:** this exact loader body passes the bounded static source audit. It forwards the supplied kind slice and optional limit unchanged to the PostgreSQL visitor; accumulates every successfully parsed `Some(TokenBudgetEvent)` in a full owned Vec; separately returns the visitor row count; and records query/parse timing profiles. Parser internals, exact caller-selected kinds, payload/timestamp mapping, production counts/RSS, buffering and end-to-end memory remain outside the evidence boundary. This is not a runtime or measured memory proof and does not promote any P0 gate. P0 remains IN_PROGRESS; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl remains sole authority.

# PostgreSQL visitor helper — bounded body audit

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261103-H1-P0-VISITOR-HELPER-BODY-READ-AT-755`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Результат и scope

Проверено только уникальное определение `visit_observability_snapshots_by_kinds` в `src/postgres/postgres_observability.rs`, начиная с сигнатуры `:755` и заканчивая внешней закрывающей строкой `:811`.

**BOUNDARY-SUCCESS:** выполнено 57 отдельных запросов `read(limit=1)`, по одному на каждую строку `:755–:811`. Spill отсутствует. Запрещённые диапазоны не открывались: invocation `:744`, wrapper `:738–:751`, helper `:942`, spill `:1104–:1105`, а также invocation в `src/token_budget/token_budget_runtime_support.rs:306`.

Repository-wide discovery provenance находится отдельно в mailbox: один поиск дал три совпадения, из них единственное определение — `:755`. В рамках этого body-read scope повторный поиск не выполнялся.

## 2. Baseline и post-read integrity исходника

Путь: `src/postgres/postgres_observability.rs`

| Проверка | До чтения | После чтения |
|---|---:|---:|
| Строки | 2 453 | 2 453 |
| Байты | 89 464 | 89 464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

Baseline полностью совпал с заданным архитектором. Post-read fingerprint и Git status совпали byte-for-byte. Существующие staged и unstaged изменения сохранены; исходник не редактировался.

## 3. Lease protocol

- Fresh read-only census выполнен до чтения.
- В census обнаружена одна активная READ lease на целевой файл, принадлежащая тому же H1 account/session и с причиной, соответствующей этому body-read scope (`READ: exact visitor helper definition body audit beginning at :755`). Чужих активных leases на целевой файл не было. Дублирующая READ lease не создавалась.
- После завершения 57 чтений и проверки fingerprint существующая H1 READ lease освобождена.
- Новый WRITE lease получен только на этот audit note.

## 4. Точная последовательность однострочных чтений

Каждая строка ниже была запрошена отдельным вызовом `mcp__DevSpace_VPS__read` с точным `offset` и `limit=1`. Range-, batch-, preview- и context-read не выполнялись.

| Порядок | Offset | Фактически возвращённая строка |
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

Итого: **57 отдельных read requests / 57 уникальных строк**. Внешняя закрывающая строка — `:811`; последним чтением была именно она. Spill отсутствует.

## 5. FACT

### 5.1 Signature и callback contract

Непосредственно подтверждённая сигнатура:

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

- `client` передаётся как `&Client`.
- `kinds` — срез строковых ссылок `&[&str]`.
- `limit` — `Option<i64>`.
- Visitor получает `ObservabilitySnapshotRecord` **по значению** и возвращает `Result<()>`.
- Функция возвращает `Result<usize>`, где локальный счётчик увеличивается для каждой успешно извлечённой строки.

### 5.2 Kinds и optional limit

- При `kinds.is_empty()` функция немедленно возвращает `Ok(0)`; запрос в PostgreSQL не запускается, visitor не вызывается.
- `None` преобразуется в `i64::MAX` через `limit.unwrap_or(i64::MAX)`.
- `Some(value)` передаётся без видимой локальной нормализации.
- Оба значения параметров передаются в SQL как `ToSql + Sync`: `&kinds` и `&limit`.

### 5.3 SQL

Функция запускает следующий запрос через `client.query_raw`:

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

Факты, видимые в теле:
- единственный SQL predicate — `snapshot_kind = ANY($1::text[])`;
- сортировка — `created_at DESC`;
- database-side `LIMIT $2`;
- `$1` — kinds array, `$2` — effective limit;
- timestamp преобразуется из `created_at` в epoch milliseconds и приводится к `bigint`.

### 5.4 Row delivery и materialization

- Результат `query_raw` закрепляется через `futures_util::pin_mut!(rows)`.
- Строки извлекаются итеративно в цикле `while let Some(row) = rows.try_next().await ...`.
- Для каждой извлечённой строки создаётся один `ObservabilitySnapshotRecord` из четырёх полей `row.get(0..3)`.
- Visitor вызывается непосредственно в цикле; запись передаётся ему по значению.
- В теле helper нет явного payload-record `Vec`, коллекции строк, summary buffer или fingerprint buffer.
- Helper возвращает только `row_count`; он не возвращает собранные payload records.

Следовательно, в границах этого тела подтверждён **итеративный async row-stream consumption с callback delivery**, а не накопление полного набора payload records в локальную Rust-коллекцию helper-а.

### 5.5 Error и drain semantics

- Ошибка при запуске `query_raw` получает контекст `failed to start streaming observability snapshots by kinds` и распространяется через `?`.
- Ошибка получения следующей строки получает контекст `failed while streaming observability snapshots by kinds` и распространяется через `?`.
- После извлечения строки сначала увеличивается `row_count`.
- Visitor вызывается только пока `visitor_error.is_none()`.
- Результат visitor сохраняется через `.err()`: после первой ошибки последующие visitor-вызовы прекращаются.
- Несмотря на ошибку visitor, цикл продолжает извлекать оставшиеся строки, чтобы не оставить response stream непрочитанным.
- После завершения цикла первая ошибка visitor возвращается с контекстом `failed to process a streamed observability snapshot`.
- Если ошибок нет, возвращается `Ok(row_count)`.

## 6. DERIVED

- При пустом `kinds` нет SQL round trip из этой функции: ветка возвращает до создания параметров и запроса.
- `None` — не SQL `NULL` и не отсутствие LIMIT в видимом запросе; оно заменяется конечным значением `i64::MAX`, после чего всегда применяется `LIMIT $2`.
- Функция не удерживает все разобранные records в собственной Rust-коллекции: record создаётся для текущей строки и передаётся visitor-у.
- После первой ошибки visitor функция намеренно продолжает дренирование row stream, но не передаёт последующие записи visitor-у; счётчик при этом продолжает расти для извлечённых строк.
- Это доказательство относится только к реализации visitor helper. Отдельно принятый wrapper audit подтверждает, что вызывающая wrapper-функция собирает callback records в собственный `Vec<ObservabilitySnapshotRecord>`; два свойства не следует смешивать.

## 7. UNKNOWN / NOT ESTABLISHED

По одному этому телу нельзя установить:

- внутренний prefetch/буферный размер `tokio_postgres`, PostgreSQL wire protocol или сетевого слоя;
- гарантирует ли `query_raw` отсутствие любого драйверного/network buffering;
- peak heap, RSS, production row counts, payload size или deployed/runtime behavior;
- реальную cardinality kinds и физический query plan;
- наличие каких-либо дополнительных summary/fingerprint вычислений вне этой функции;
- поведение cancellation/shutdown или connection-pool effects за пределами явно показанных error paths;
- bounded-memory свойство всего end-to-end reader path.

В теле helper явно не создаются Rust-коллекции payload records и не выполняется summary/fingerprint calculation. Это не является доказательством отсутствия внутренних буферов драйвера или всей системы.

## 8. Границы и выполненные действия

- Выполнено ровно 57 отдельных чтений `:755–:811`, каждое `limit=1`.
- Не открывались invocation `:744`, wrapper `:738–:751`, helper `:942`, spill `:1104–:1105` и вызов в другом исходном файле.
- Не выполнялись поиск, чтение иных source files, DB/SQL, tests/build, proof/benchmark, CLI, runtime/process/service/network/startup/health или host-control операции.
- Исходник не редактировался; pre/post fingerprint совпадает.
- READ lease исходника освобождена до получения WRITE lease на этот note.
- Предыдущие принятые wrapper-body и STOP-only notes не изменялись.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

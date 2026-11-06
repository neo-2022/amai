# PostgreSQL visitor helper — bounded body audit

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261103-H1-VISITOR-HELPER-GENERIC-DEFINITION-755`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Scope и результат

Проверена только generic definition `visit_observability_snapshots_by_kinds<F>` в `src/postgres/postgres_observability.rs`, начиная с известной сигнатуры на `:755` и заканчивая matching outer close на `:811`.

**BOUNDARY-SUCCESS:** выполнено 57 отдельных однострочных чтений с `limit=1`, offsets `:755–:811` включительно. Spill отсутствует. Не выполнялись поиск, повторное чтение invocation/wrapper `:738–:751`, чтение caller-аудита `token_budget_runtime_support.rs:286–:331` или чтение любых других source definitions/helpers/types/imports.

## 2. Source baseline и post-read integrity

Путь: `src/postgres/postgres_observability.rs`

| Проверка | До чтения | После чтения |
|---|---:|---:|
| Строки | 2 453 | 2 453 |
| Байты | 89 464 | 89 464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

Pre-read baseline был независимо подтверждён архитектором и локально повторно измерен до чтения. Post-read fingerprint совпадает byte-for-byte. Git status остался `MM`; существующие staged и unstaged изменения сохранены, source write не выполнялся.

## 3. Lease и read protocol

1. Свежий read-only `locks.sh` census выполнен до source read; активной lease на target source file не было.
2. Получена одна READ lease только на `src/postgres/postgres_observability.rs`.
3. Выполнены 57 отдельных вызовов `read(limit=1)`; offsets перечислены в следующем разделе.
4. После чтения выполнен полный source `wc -l -c` / SHA-256 / Git status; fingerprint совпал с pre-read baseline.
5. Source READ lease освобождена.
6. Только после release source lease получена WRITE lease на `notes/H1_POSTGRES_TOKEN_EVENT_VISITOR_HELPER_BODY_AUDIT_20261103.md`.

## 4. Точная последовательность source reads

Каждый offset был прочитан отдельным запросом `mcp__DevSpace_VPS__read` с `limit=1`. Ни range-, batch-, context-, preview- или search-запросов не было.

Offsets в фактическом порядке:

```text
755, 756, 757, 758, 759, 760, 761, 762, 763, 764,
765, 766, 767, 768, 769, 770, 771, 772, 773, 774,
775, 776, 777, 778, 779, 780, 781, 782, 783, 784,
785, 786, 787, 788, 789, 790, 791, 792, 793, 794,
795, 796, 797, 798, 799, 800, 801, 802, 803, 804,
805, 806, 807, 808, 809, 810, 811
```

Итого: **57 уникальных offsets / 57 отдельных read calls**. Signature начинается на `:755`; matching outer function close прочитан на `:811`. Ни одна строка за этой границей не запрашивалась.

## 5. FACT

### 5.1 Signature, contract и callback

Фактически прочитанная сигнатура:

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

Helper принимает:
- PostgreSQL `&Client`;
- slice видов snapshot `&[&str]`;
- `Option<i64>` limit;
- синхронный mutable callback, принимающий owning `ObservabilitySnapshotRecord` и возвращающий `Result<()>`.

Возвращаемое значение при успехе — `Result<usize>`, то есть число обработанных/прочитанных строк согласно внутреннему счётчику, а не payload collection.

### 5.2 Empty kinds и limit

- При `kinds.is_empty()` helper немедленно возвращает `Ok(0)`; query не запускается.
- Иначе `limit` нормализуется через `limit.unwrap_or(i64::MAX)`.
- `None` поэтому не удаляет SQL LIMIT и не становится отдельной веткой без ограничения: в SQL bind передаётся `i64::MAX`.
- `Some(value)` передаётся без видимой в этой функции трансформации.
- Видимой проверки отрицательного значения/дополнительного clamp для `Some(i64)` нет.
- В массив SQL-параметров передаются `kinds` и нормализованный `limit`.

### 5.3 SQL и порядок

Функция вызывает `client.query_raw(...)` с SQL, выбирающим:

- `snapshot_id`;
- `snapshot_kind`;
- `payload`;
- `(EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms`.

Источник: `ami.observability_snapshots`.

Predicate:

```sql
WHERE snapshot_kind = ANY($1::text[])
```

Ordering и database-side limit:

```sql
ORDER BY created_at DESC
LIMIT $2
```

Следовательно, `kinds` передаётся как массив text и применяется через `ANY`; `limit` применяется в самом SQL, после сортировки. Дополнительного secondary ordering key в прочитанном SQL нет.

### 5.4 Row iteration, callback и accumulation

- Результат `query_raw` закрепляется через `futures_util::pin_mut!(rows)`.
- Строки извлекаются по одной в цикле `while let Some(row) = rows.try_next().await ...`.
- Для каждой успешно извлечённой строки `row_count` увеличивается на единицу.
- Пока callback ещё не вернул ошибку, helper создаёт `ObservabilitySnapshotRecord` из row columns 0–3 через `row.get(0..3)` и вызывает `visitor(record)`.
- Результат callback error преобразуется в `Option` через `.err()` и сохраняется в `visitor_error`.
- После первой ошибки callback больше не вызывается для последующих строк; однако цикл продолжает читать строки до завершения результата, чтобы не оставлять connection с непрочитанным response stream.
- После завершения row stream сохранённая visitor error возвращается как `Err(error)` с контекстом `failed to process a streamed observability snapshot`; иначе возвращается `Ok(row_count)`.

### 5.5 Error paths

- Ошибка запуска `query_raw` получает контекст `failed to start streaming observability snapshots by kinds`.
- Ошибка во время `try_next` получает контекст `failed while streaming observability snapshots by kinds` и распространяется через `?`.
- Ошибка visitor сохраняется; helper продолжает drain stream, затем возвращает её с отдельным контекстом.
- В случае ошибки visitor helper не возвращает row_count; успешный `Ok(row_count)` возможен только при успешном завершении stream и отсутствии сохранённой visitor error.

## 6. DERIVED

- Внутри этого helper нет локального `Vec<Row>` или payload `Vec`: тело не собирает все rows/payloads в одну локальную коллекцию, а обрабатывает их по одному через `try_next`.
- На уровне этого helper подтверждена row-by-row обработка результата, полученного через `Client::query_raw`; явно создаваемого portal/cursor object в теле нет.
- Поэтому этот helper не выполняет full-result client-side materialization перед callback. Это отличается от downstream caller, где отдельно принятый audit доказал накопление переданных записей в `Vec<TokenBudgetEvent>`.
- Downstream caller-side `Vec<TokenBudgetEvent>` всё ещё означает материализацию итогового набора payload events на уровне caller, даже если этот helper отдаёт записи callback-у по одной.
- После первого callback error row stream продолжает drain; счётчик продолжает увеличиваться на каждую успешно полученную строку, но при этом helper всё равно завершится `Err`, а не вернёт накопленный count.

## 7. UNKNOWN / NOT ESTABLISHED

В пределах только этого тела не устанавливаются:
- внутренние buffering guarantees драйвера PostgreSQL/`query_raw` и сетевой слой;
- фактическое число rows в production;
- memory/RSS, пиковое потребление памяти или deployed behavior;
- product-wide или end-to-end bounded-memory guarantee;
- точная runtime-последовательность сетевой доставки rows;
- любые дополнительные преобразования/парсинг/summary/fingerprint внутри visitor callback (он находится за границей этого helper и не открывался).

В теле helper нет явного payload parsing, summary aggregation или fingerprint calculation. Сам helper извлекает payload из row и передаёт его дальше в `ObservabilitySnapshotRecord`; фактическая обработка payload находится за пределами данного аудита.

## 8. Границы доказательств

- Прочитан только generic helper body `:755–:811` в одном source file.
- Не читались wrapper/callers, включая ранее принятые caller ranges.
- Не читались другие helpers, schema/types/imports, SQL files, tests или historical proof matrix.
- Не выполнялись DB/SQL/catalog/EXPLAIN, tests/build, proof/benchmark, CLI, runtime/process/service/network/startup/health или host-control действия.
- Не изменялись source или ранее принятые notes.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

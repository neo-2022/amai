# PostgreSQL token-event reader — exact-boundary revalidation

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261103-H1-POSTGRES-TOKEN-EVENT-READER-REVALIDATION-EXACT-14-LINES`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Scope и итог

Выполнена отдельная повторная проверка только тела `list_observability_snapshots_by_kinds` в `src/postgres/postgres_observability.rs`, строго по строкам `:738–:751`.

Предыдущий STOP-only артефакт `notes/H1_POSTGRES_TOKEN_EVENT_PAYLOAD_READER_AUDIT_20261102.md` остаётся отдельной исторической попыткой и не изменялся. Эта revalidation не повторяет поиск, не использует и не анализирует прежние spill-строки и не расширяет прежнюю последовательность чтений.

**BOUNDARY-SUCCESS:** выполнены ровно 14 отдельных native `read(limit=1)` запросов, по одному для каждого offset от 738 до 751 включительно. Каждый ответ вернул только одну запрошенную строку. Строки `:737` и `:752` не запрашивались.

## 2. Baseline и post-read integrity исходника

Путь: `src/postgres/postgres_observability.rs`

| Проверка | До чтения | После чтения |
|---|---:|---:|
| Строки | 2 453 | 2 453 |
| Байты | 89 464 | 89 464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

Оба snapshot полностью совпадают с baseline архитектора. Существующие staged и unstaged изменения сохранены byte-for-byte. Source write не выполнялся.

## 3. Lease protocol

1. Свежий read-only census через `tools/locks.sh` не показал активной аренды на целевом исходнике.
2. Получена одна READ lease на `src/postgres/postgres_observability.rs`.
3. Прочитаны ровно 14 разрешённых строк.
4. Выполнен post-read whole-file fingerprint/Git check; результат совпал с baseline.
5. READ lease исходника освобождена.
6. После проверки отсутствия целевого output note получена одна WRITE lease только на этот новый note.
7. Полный readback и `wc -l -c`/SHA-256 выполнены.
8. WRITE lease нового note освобождена; заключительный read-only census проверяет отсутствие обеих целевых аренд.

## 4. Точная последовательность чтений

Каждая строка запрошена отдельным вызовом `mcp__DevSpace_VPS__read` с точным offset и `limit=1`. Диапазонные/пакетные/context/preview чтения не выполнялись.

| Порядок | Offset | Возвращённая строка |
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

Итого: **14 отдельных запросов / 14 уникальных строк**. Matching outer close — `:751`; это последняя прочитанная строка. Spill отсутствует.

## 5. FACT

### 5.1 Signature и типы

Непосредственно в разрешённых строках объявлено:

```rust
pub async fn list_observability_snapshots_by_kinds(
    client: &Client,
    kinds: &[&str],
    limit: Option<i64>,
) -> Result<Vec<ObservabilitySnapshotRecord>>
```

Подтверждены:
- `client: &Client`;
- `kinds: &[&str]`;
- `limit: Option<i64>`;
- return type: `Result<Vec<ObservabilitySnapshotRecord>>`.

### 5.2 Локальная обработка

- Функция создаёт локальный контейнер `let mut records = Vec::new()`.
- `client`, `kinds` и `limit` передаются в `visit_observability_snapshots_by_kinds` без видимой локальной трансформации.
- Переданный callback принимает `record` и добавляет его через `records.push(record)`; затем возвращает `Ok(())`.
- Вызов helper ожидается через `.await`.
- Ошибка helper снабжается контекстом `failed to list observability snapshots by kinds` и распространяется через `?`.
- При успехе функция возвращает `Ok(records)`.

### 5.3 Materialization versus streaming-return

Эта функция **возвращает owning client-side `Vec<ObservabilitySnapshotRecord>`**, предварительно добавляя в него каждую запись, переданную callback. Следовательно, wrapper materializes callback-provided records в вектор до возврата; он не возвращает row stream или callback интерфейс вызывающему коду.

Это утверждение относится только к локальному wrapper и его явно видимой коллекции. Оно не устанавливает, как helper получает строки из PostgreSQL.

## 6. DERIVED

- Все записи, переданные callback, удерживаются локальным `records` до успешного `Ok(records)`.
- Сам wrapper не задаёт видимого дополнительного локального лимита/truncation поверх значения, переданного helper-у.
- Передача callback и `.await` не доказывают PostgreSQL cursor streaming; она показывает только интерфейс взаимодействия wrapper с helper.
- Client-side payload materialization в `Vec` подтверждена независимо от того, каким способом helper извлекает строки.

## 7. UNKNOWN / NOT ESTABLISHED

В пределах этих 14 строк не устанавливаются:

- фактическая семантика фильтра `kinds`;
- различия поведения `limit = None` и `Some(n)`;
- SQL predicates, ordering и точка применения database-side limit;
- query API и тип промежуточного результата внутри helper;
- использует ли helper PostgreSQL cursor/row streaming либо сначала materializes query result;
- выполняется ли summary/fingerprint computation внутри helper;
- driver buffering, фактическое production число строк, payload size, memory/RSS или deployed/runtime behavior.

В теле wrapper нет SQL-конструкции, predicate/order/limit building, явной обработки `None`/`Some` или visible summary/fingerprint calculation. Аргументы `kinds` и `limit` только передаются helper-у; их смысл здесь не интерпретируется.

## 8. Границы доказательств и неизменённые артефакты

- Не читались helper, callers/callsites и любые другие source offsets.
- Не выполнялся новый literal search.
- Не открывались предыдущие spill-строки.
- Предыдущий STOP-only note не изменялся и не используется как доказательство body-семантики в этой попытке.
- Не выполнялись DB/SQL/EXPLAIN/catalog, tests, build, proof, benchmark, CLI, runtime/process/service/network/startup/health/host-control действия.
- Исторические production counts, memory/RSS и global bounded-memory conclusions не выводятся.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

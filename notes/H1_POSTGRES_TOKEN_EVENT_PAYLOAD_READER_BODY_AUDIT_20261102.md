# PostgreSQL token-event payload reader — bounded body audit

Дата: 2026-11-02  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261102-H1-P0-POSTGRES-READER-EXACT-BOUNDARY-RETRY`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Scope и результат

Проверена только функция `list_observability_snapshots_by_kinds` в `src/postgres/postgres_observability.rs`, по разрешённым строкам `:738–:751`. Это отдельная повторная попытка после ранее принятого STOP-only audit note. Предыдущая попытка, её note и её spill provenance не объединяются с этой попыткой и не изменяются.

**BOUNDARY-SUCCESS:** все 14 разрешённых строк были прочитаны отдельными запросами `read(limit=1)`; граница функции `:751` соблюдена. Ни `:737`, ни `:752` не читались. Новый search не выполнялся.

## 2. Baseline и post-read integrity исходника

Путь: `src/postgres/postgres_observability.rs`

| Проверка | До чтения | После чтения |
|---|---:|---:|
| Строки | 2 453 | 2 453 |
| Байты | 89 464 | 89 464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

Pre-read значения совпали с baseline, переданным архитектором в точном повторном поручении. Post-read fingerprint и Git status совпали byte-for-byte. Существующие staged и unstaged изменения сохранены; source write не выполнялся.

## 3. Lease и read protocol

- Выполнен свежий read-only lease census до чтения исходника; активной lease на целевом source-файле не было.
- Получена одна READ lease на `src/postgres/postgres_observability.rs`.
- После 14 разрешённых чтений выполнена проверка post-read fingerprint.
- READ lease исходника освобождена **до** получения WRITE lease на этот новый note.
- WRITE lease получена только на `notes/H1_POSTGRES_TOKEN_EVENT_PAYLOAD_READER_BODY_AUDIT_20261102.md`.

## 4. Точная последовательность чтений

Каждая строка ниже была запрошена отдельным вызовом `mcp__DevSpace_VPS__read` с `offset` равным указанному номеру строки и `limit=1`. Групповых, range-, preview- или context-read запросов не было.

| Порядок | Offset | Фактически возвращённая строка |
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

Итого: **14 отдельных read requests / 14 уникальных строк / 14 строковых результатов**. Внешняя закрывающая строка функции — `:751`; она была последним разрешённым чтением. Spill отсутствует. Следующие строки не запрашивались.

## 5. FACT

### 5.1 Signature и входные параметры

Функция объявлена как:

```rust
pub async fn list_observability_snapshots_by_kinds(
    client: &Client,
    kinds: &[&str],
    limit: Option<i64>,
) -> Result<Vec<ObservabilitySnapshotRecord>>
```

Непосредственно подтверждены следующие типы:
- `client: &Client`;
- `kinds: &[&str]`;
- `limit: Option<i64>`;
- возвращаемый тип: `Result<Vec<ObservabilitySnapshotRecord>>`.

### 5.2 Поведение wrapper

Внутри функции:
1. Создаётся локальный owning container `let mut records = Vec::new()`.
2. Вызывается и ожидается `visit_observability_snapshots_by_kinds(client, kinds, limit, callback)`.
3. Callback принимает каждый переданный ему `record` и выполняет `records.push(record)`, после чего возвращает `Ok(())`.
4. Ошибка awaited helper получает контекст `failed to list observability snapshots by kinds` и распространяется оператором `?`.
5. При успешном завершении возвращается `Ok(records)`.

Следовательно, эта функция **материализует полученные payload records в клиентский `Vec<ObservabilitySnapshotRecord>`** до возврата результата. Это не streaming-return API: наружу возвращается owning `Vec`, а не visitor/stream.

## 6. DERIVED

- Все записи, которые helper передаст callback, удерживаются в локальном `records` до возврата функции.
- Размер результирующего вектора зависит от количества элементов, переданных helper; сама эта функция не задаёт дополнительного локального cap или truncation.
- Сам факт передачи callback не доказывает, что helper читает PostgreSQL cursor потоком; он доказывает только способ передачи записей из helper в wrapper.
- Даже при потоковом чтении строк helper-ом wrapper накапливает переданные payload records в `Vec`. Поэтому DB cursor streaming и client-side payload materialization — разные свойства; второе подтверждено, первое остаётся неизвестным.

## 7. UNKNOWN / NOT ESTABLISHED

Эти свойства не видны в разрешённом теле и не исследовались, так как helper/caller и любые другие строки запрещены scope:

- фактический input filter для `kinds`, SQL predicates и их семантика;
- точная семантика `limit: Option<i64>`, особенно `None`;
- SQL ordering и место применения database-side limit;
- читает ли helper строки PostgreSQL cursor streaming-механизмом или материализует их до callback;
- выполняет ли helper дополнительную payload/summary/fingerprint работу;
- фактическое число строк в production, размер payload, memory/RSS и deployed/runtime behavior.

В теле wrapper нет прямого SQL, явного predicate/order/limit construction или summary/fingerprint calculation. Аргументы `kinds` и `limit` передаются helper-у без локальной трансформации; их фактическая семантика здесь не устанавливается.

## 8. Границы доказательств

- Не читались тело `visit_observability_snapshots_by_kinds`, callers/invocations и другие product source files.
- Не читались historical §10.18 matrix или `token_budget_runtime_support.rs` в рамках этой повторной попытки.
- Не выполнялись DB/SQL, tests, build, proof, benchmark, CLI, runtime/process/service/network/startup/health или host-control действия.
- Не делались выводы об actual production row counts, memory/RSS, deployed behavior или product-wide memory bound.
- Принятый STOP-only note предыдущей попытки не изменялся и не объединялся с этим body audit.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

# Token-budget raw-events direct visitor caller — bounded body audit

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Assignment: `8f7f9423-3e7c-4f43-a60c-77eb15d05dad`  
Correlation: `AMAI-20261103-H1-P0-RAW-EVENTS-DIRECT-VISITOR-CALLER-AUDIT`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Scope и результат

Аудирована только содержащая прямой visitor-вызов функция в `src/token_budget/token_budget_runtime_support.rs`, anchor `:306`.

Установлена уникальная enclosing function:

- имя: `load_raw_events_with_row_count`;
- signature начинается на `:286`;
- внешний закрывающий brace: `:331`;
- размер аудита: **46 уникальных source lines**, каждая запрошена отдельным вызовом `read(limit=1)`;
- spill отсутствует.

Это отдельный caller path: функция непосредственно вызывает `postgres::visit_observability_snapshots_by_kinds(...)` и преобразует callback rows в `TokenBudgetEvent`, собирая их в собственный `Vec`. Это не тот wrapper path `postgres_observability.rs::list_observability_snapshots_by_kinds`, где ранее отдельно подтверждена материализация `ObservabilitySnapshotRecord` в другой Vec. Эти две функции и их результаты не объединяются.

## 2. Исходный файл и fingerprint

Путь: `src/token_budget/token_budget_runtime_support.rs`

### 2.1 Pre-read baseline

Pre-read whole-file fingerprint был независимо измерен главным архитектором непосредственно перед передачей scope и доставлен H1 отдельным сообщением:

- 3 725 lines;
- 130 238 bytes;
- SHA-256 `3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104`;
- Git status ` M`.

H1 фиксирует эти значения как **architect-observed pre-read baseline**, а не утверждает, что заблокированная ранее shell-команда pre-read baseline была выполнена самим H1.

### 2.2 Post-read verification

После завершения всех 46 source reads H1 локально выполнил:

```text
wc -l -c src/token_budget/token_budget_runtime_support.rs
sha256sum src/token_budget/token_budget_runtime_support.rs
git status --short -- src/token_budget/token_budget_runtime_support.rs
```

Точный результат:

```text
  3725 130238 src/token_budget/token_budget_runtime_support.rs
3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104  src/token_budget/token_budget_runtime_support.rs
 M src/token_budget/token_budget_runtime_support.rs
```

Итог: post-read совпадает с независимо переданным архитектором baseline по строкам, байтам, SHA-256 и Git status. Исходный dirty state ` M` сохранён; source write не выполнялся.

## 3. READ lease

Свежий read-only lease census был выполнен до source reads. Он показывал активную READ lease на целевой файл под H1 account/session `b5ce3d4e-bcaf-461b-bf5a-5a9c753de369`, с reason, соответствующим данному enclosing-function scope. Чужих активных leases на целевой source path в том census не было.

После post-read fingerprint H1 выполнил освобождение только READ lease целевого source-файла. Следующий read-only `locks.sh` census больше не показывал lease на `src/token_budget/token_budget_runtime_support.rs`.

## 4. Точная последовательность source reads

До старта boundary walk локальная история этого H1 connection была сверена с архитектором: **0 source reads**, offsets отсутствовали, последний offset отсутствовал. Архитектор подтвердил Option A: первый разрешённый source offset — `:306`.

Каждая строка ниже получена отдельным вызовом DevSpace `read` с `limit=1`. Никаких grouped/range/context/preview reads, повторов, search, grep или rg не было.

Порядок вызовов:

1. anchor `:306`;
2. backward boundary walk: `:305, :304, :303, :302, :301, :300, :299, :298, :297, :296, :295, :294, :293, :292, :291, :290, :289, :288, :287, :286`;
3. forward boundary walk: `:307, :308, :309, :310, :311, :312, :313, :314, :315, :316, :317, :318, :319, :320, :321, :322, :323, :324, :325, :326, :327, :328, :329, :330, :331`.

Подсчёт: 1 anchor + 20 backward reads + 25 forward reads = **46 unique one-line reads**. Строки `:286–:331` раскрыты полностью, но фактический порядок обращений зафиксирован отдельно выше. Внешнее закрытие функции — `:331`; следующая строка не запрашивалась. Spill отсутствует. Максимум 46 из разрешённых 180 unique lines.

## 5. FACT — function signature и непосредственно видимое тело

### 5.1 Signature

Функция начинается на `:286`:

```rust
async fn load_raw_events_with_row_count(
    db: &Client,
    snapshot_kinds: &[&str],
    limit: Option<i64>,
) -> Result<(Vec<TokenBudgetEvent>, usize)>
```

Прямо подтверждённые параметры и типы:
- `db: &Client`;
- `snapshot_kinds: &[&str]`;
- `limit: Option<i64>`;
- return: `Result<(Vec<TokenBudgetEvent>, usize)>`.

### 5.2 Local containers и direct visitor callback

Функция непосредственно создаёт:
- `let mut events = Vec::new();`;
- `let mut parse_elapsed = std::time::Duration::ZERO;`.

Затем задаёт `row_count` результатом прямого awaited вызова:

```rust
postgres::visit_observability_snapshots_by_kinds(
    db,
    snapshot_kinds,
    limit,
    |row| {
        let parse_started = std::time::Instant::now();
        let parsed_event = parse_snapshot_event(&row);
        parse_elapsed += parse_started.elapsed();
        if let Some(event) = parsed_event? {
            events.push(event);
        }
        Ok(())
    },
)
.await?;
```

Из непосредственно прочитанного тела установлено:
1. `db`, `snapshot_kinds` и `limit` передаются visitor helper без локальной трансформации.
2. Для каждой callback row локально вызывается `parse_snapshot_event(&row)`.
3. Измеряется elapsed parsing time.
4. Результат parser разворачивается через `?`: parser error прерывает callback и распространяется наружу через awaited visitor `.await?`.
5. Если parser возвращает `Some(event)`, событие добавляется в локальный `events` через `events.push(event)`.
6. Если parser возвращает `None`, событие в `events` не добавляется.
7. При успешном callback возвращается `Ok(())`.
8. Итог visitor call присваивается `row_count`.
9. После visitor call функция вычисляет `total_elapsed = query_started.elapsed()` и `query_elapsed = total_elapsed.saturating_sub(parse_elapsed)`.
10. Профилируются query/parse durations и counts; profile labels включают `raw_rows_query`, `raw_rows_parse`, `completed`, а payload labels включают `rows={row_count}`, `events={events.len()}`, `mode=stream`.
11. Функция возвращает `Ok((events, row_count))`.

## 6. DERIVED

- Эта caller-функция материализует распознанные callback events в локальный owning `Vec<TokenBudgetEvent>` до возврата результата. Это не потоковый return API.
- `row_count` передаётся отдельно от `events.len()`; следовательно, функция сохраняет два разных счётчика: количество строк, о котором сообщает visitor, и количество event values, оставшихся после parser-ветки `Some(event)`.
- По телу видна возможность того, что не каждая callback row превращается в event: ветка `None` пропускает push.
- `mode=stream` — наблюдаемый telemetry label. Сам по себе этот label не доказывает PostgreSQL cursor streaming.
- Название `visit_observability_snapshots_by_kinds` и callback API показывают форму вызова, но не устанавливают внутренний механизм чтения/материализации helper-а.

## 7. UNKNOWN / NOT ESTABLISHED

За границей этого поручения остались helper internals и вызывающий код. Поэтому не устанавливаются:

- SQL predicates и точная семантика `snapshot_kinds`;
- фактическая семантика `Option<i64>`, включая `None`, и место применения database-side limit;
- SQL ordering;
- PostgreSQL cursor streaming против полной materialization внутри visitor helper;
- helper-internal payload collection, summaries или fingerprint calculations;
- фактические production row counts, payload sizes, memory/RSS или deployed/runtime behavior;
- caller/report linkage и фактические argument values;
- product-wide bounded-memory guarantee.

Не читались helper definition, другие invocations/callers, соседние функции, type/import definitions, SQL/schema, tests или другие product source files. Не запускались DB/SQL, tests, build, proof, benchmark, CLI, runtime/process/service/network/startup/health или host-control операции.

## 8. WRITE lease и output artifact

Назначенный output: `notes/H1_TOKEN_BUDGET_RAW_EVENTS_VISITOR_CALLER_AUDIT_20261103.md`.

После освобождения source READ lease post-release census показывал активную WRITE lease на этот точный output path под H1 account/session `b5ce3d4e-bcaf-461b-bf5a-5a9c753de369`, с reason, соответствующим данной задаче. Попытка readback файла в тот момент вернула `ENOENT`; note ещё не существовал. Запись этого документа выполнена по активной H1-account WRITE lease. Исходный source file не изменён.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

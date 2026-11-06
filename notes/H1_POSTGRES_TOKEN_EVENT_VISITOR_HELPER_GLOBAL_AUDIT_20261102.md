# STOP-only global discovery — PostgreSQL token-event visitor helper

Дата: 2026-11-02  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261102-H1-P0-VISITOR-HELPER-GLOBAL-DEFINITION-DISCOVERY`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Результат

**STOP-only. Глобальное определение helper-функции не найдено единственным разрешённым поиском; source body не читалось.**

В рамках отдельного нового поручения архитектор разрешил ровно один repository-wide literal search по каталогу `src`. Полный вывод содержит два совпадения, оба являются invocation sites. Definition signature среди результатов нет. Условие «ровно одно однозначное определение» не выполнено, поэтому дальнейший discovery и source reads остановлены.

Это global-discovery provenance. Её нельзя объединять с предыдущим file-local поиском, где тот же текстовый символ встречался один раз в `postgres_observability.rs:744`.

## 2. Immutable provenance предыдущего file-local STOP

Предыдущая отдельная заметка остаётся неизменной и уже получила архитекторский DOCUMENT PASS:

- Файл: `notes/H1_POSTGRES_TOKEN_EVENT_VISITOR_HELPER_AUDIT_20261102.md`
- Fingerprint: 108 lines / 6,730 bytes
- SHA-256: `dacd0f9e0cc7490ad1adbe9a9c17dbdfd671185ae480aeec040196e747ec31cb`
- Architect review: `2793579c-4af6-4407-b9d1-0e6251d4fa8c` — DOCUMENT PASS.

Тот prior attempt выполнял один search только в `src/postgres/postgres_observability.rs` и получил один invocation `:744`, definition hits = 0. Этот факт сохраняется только как provenance прежней попытки. Он не является строкой второго global search result, не объединяется с глобальным выводом и не изменяется этим документом.

## 3. Единственный global literal search

Перед поиском выполнен свежий read-only lease census через `~/amai-workbench/tools/locks.sh`. В его выводе не было активных аренд на source-файлах, которые затем появились в search output.

Выполнена ровно одна команда из корня product repository:

```text
rg -n -F 'visit_observability_snapshots_by_kinds(' src
```

Полный точный вывод:

```text
src/postgres/postgres_observability.rs:744:    visit_observability_snapshots_by_kinds(client, kinds, limit, |record| {
src/token_budget/token_budget_runtime_support.rs:306:        postgres::visit_observability_snapshots_by_kinds(db, snapshot_kinds, limit, |row| {
```

Повторных поисков, связанных search по другим helper names, поиска по другим директориям или дополнительных pattern queries не было.

## 4. Классификация всех hits

| Search hit | Классификация | Основание |
|---|---|---|
| `src/postgres/postgres_observability.rs:744` | invocation | Вывод начинается с indent и выражения вызова `visit_observability_snapshots_by_kinds(client, ...)`, за которым следует callback closure. |
| `src/token_budget/token_budget_runtime_support.rs:306` | invocation | Вывод содержит qualified call `postgres::visit_observability_snapshots_by_kinds(db, ...)`, за которым следует callback closure. |

Итого:
- Всего search hits: **2**.
- Definition hits: **0**.
- Invocation hits: **2**.
- Other hits: **0**.
- Уникальное определение: **не найдено**.

Классификация ограничена точной формой двух строк search output; соответствующие callsites не открывались и не анализировались.

## 5. Discovery/read/lease sequence

1. Выполнен один свежий read-only lease census.
2. Выполнен один repository-wide literal search, указанный в §3.
3. Все два результата классифицированы по форме возвращённых строк как invocation.
4. Definition count оказался равен нулю; применено условие STOP-only.
5. Source line reads после search: **0**.
6. Ни один source file не выбран для body audit; READ lease на source не получалась.
7. Получена одна WRITE lease только на этот новый output note.
8. Note записан, полностью перечитан и проверен через `wc -l -c` и SHA-256.
9. WRITE lease этого note освобождена; отдельная post-release census подтверждает отсутствие активной lease на этом note или source-файлах из search output.

В этой попытке нет selected-source pre/post fingerprint: уникальное определение не найдено, поэтому source file для чтения и baseline selection отсутствует. Исторический fingerprint `postgres_observability.rs` из предшествующего file-local STOP остаётся только внутри immutable provenance §2 и не переиспользуется как fingerprint глобальной попытки.

## 6. FACT / DERIVED / UNKNOWN

### FACT

- Выполнен один repository-wide literal search по `src`.
- Полный вывод содержит две строки: `postgres_observability.rs:744` и `token_budget_runtime_support.rs:306`.
- Обе строки имеют форму invocation; definition hits = 0.
- Source line reads = 0; source READ lease не получалась.
- Предыдущий file-local STOP note и его DOCUMENT PASS сохранены отдельно и неизменны.
- Для создания этого note использована отдельная WRITE lease; после release выполнен census без активной аренды на этом note и source search targets.

### DERIVED

- По этому глобальному поиску нельзя выбрать единственное тело helper для bounded audit.
- Поручение выполнило предусмотренное STOP-only условие.
- Ни один из двух callsites не даёт оснований делать выводы о helper implementation или о том, где она определена.

### UNKNOWN / NOT ASSESSED

Не устанавливаются:
- точное местонахождение и число определений за пределами результатов единственного search;
- helper function signature/body;
- `kinds` filter semantics;
- `Option<i64>` limit semantics, включая `None`;
- SQL predicates/order/limit и место их применения;
- PostgreSQL cursor streaming против helper-side payload materialization;
- callback/return ownership, error handling;
- payload/summary/fingerprint work;
- production row count, memory/RSS или deployed/runtime behavior.

Никакие предположения о модуле, импорте, re-export или похожих именах не делались.

## 7. Границы

- Не открывались ни один из двух invocation sites и ни один source body.
- Не выполнялся второй search или search по связанным символам.
- Не читались другие source files, types/imports, callers, SQL/DB/catalog/EXPLAIN.
- Не запускались tests, build, proof, benchmark, CLI, runtime/process/service/network/startup/health или host-control действия.
- Source files не редактировались.
- Предыдущие accepted wrapper body audit и file-local STOP note не изменялись.

Gates остаются без изменений: P0 IN_PROGRESS; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl — единственная control/restore authority.

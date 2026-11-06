# PostgreSQL visitor helper discovery — STOP-only disclosure

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261103-H1-P0-POSTGRES-VISITOR-HELPER-BODY-AUDIT`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Результат

**STOP-only: в целевом файле найден invocation, definition не найдено.**

Назначенный scope разрешал продолжить body-аудит только при обнаружении ровно одного определения `visit_observability_snapshots_by_kinds` в `src/postgres/postgres_observability.rs`. Единственный разрешённый literal search вернул один invocation и ноль definition hits. Поэтому место определения не выбиралось по догадке; никакое тело функции не читалось, выводы о её поведении не делаются.

## 2. Lease census и baseline

До поиска выполнен свежий read-only lease census через `~/amai-workbench/tools/locks.sh`.

- Активной lease на `src/postgres/postgres_observability.rs` в census не было.
- Активной lease на новом output note `notes/H1_POSTGRES_TOKEN_EVENT_VISITOR_HELPER_AUDIT_20261103.md` в census не было.
- Иные показанные записи с истёкшим TTL не рассматривались как активные leases.

Baseline, независимо повторно подтверждённый архитектором непосредственно перед scope, и локальный post-search fingerprint:

| Проверка | Pre-scope baseline | После единственного search |
|---|---:|---:|
| Файл | `src/postgres/postgres_observability.rs` | тот же |
| Строки | 2 453 | 2 453 |
| Байты | 89 464 | 89 464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

Pre/post fingerprint и Git status совпадают. Staged и unstaged изменения исходника сохранены byte-for-byte.

## 3. Единственный разрешённый literal search

Выполнена ровно одна команда из product repository root и только для указанного файла:

```text
rg -n -F 'visit_observability_snapshots_by_kinds(' src/postgres/postgres_observability.rs
```

Точный полный stdout:

```text
744:    visit_observability_snapshots_by_kinds(client, kinds, limit, |record| {
```

Классификация полного набора hits:
- Definition hits: **0**.
- Invocation hits: **1** — строка `:744`.
- Other hits: **0**.

Это invocation в уже отдельно исследованном wrapper, а не определение helper. Других совпадений команда не вернула. Поиск не повторялся и не расширялся на другие файлы/символы.

## 4. Чтения исходника и leases

- Source line reads: **0**.
- Source offsets: `[]`.
- Последний прочитанный source offset: отсутствует.
- READ lease на исходник: **не запрашивалась и не получалась**, поскольку условие unique definition не выполнено.
- Ни один caller, wrapper, helper body, тип, import или соседняя функция не открывались в рамках этого scope.
- После post-search fingerprint единственная WRITE lease была получена только для этого нового STOP-only note.
- Эта note WRITE lease должна быть освобождена после полного readback и проверки fingerprint; итоговый post-release census фиксируется отдельно в checkpoint/review handoff.

## 5. FACT / DERIVED / UNKNOWN

### FACT

- Свежий pre-search lease census не показывал активной lease на целевом source-файле.
- Единственный literal search в точном целевом файле вернул только `:744` invocation.
- Definition hits = 0; invocation hits = 1; other hits = 0.
- Источник остался неизменным: 2 453 / 89 464 / SHA `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` / Git `MM`.
- Source line reads = 0; source READ lease отсутствует.

### DERIVED

- Условие продолжения body-аудита (ровно одно definition в заданном файле) не выполнено.
- Функция `visit_observability_snapshots_by_kinds` не определена в этом файле по результату единственного назначенного literal search; единственный hit в файле — её invocation на `:744`.
- Нельзя выводить поведение helper-а по invocation/callback shape или по ранее принятому wrapper audit.

### UNKNOWN / NOT ASSESSED

Без определения не установлены:
- существует ли definition в другом source file;
- использует ли helper `query`, `query_raw`, cursor/portal или другой механизм;
- predicates/filter/order и семантика `kinds`;
- `Option<i64>` limit semantics, включая `None`;
- DB-level streaming против внутренней materialization до callback;
- callback invocation, row_count и ownership details внутри helper;
- payload parsing, fingerprint или summary work;
- production row counts, RSS, deployed behavior или bounded-memory guarantee.

## 6. Отдельная историческая provenance

Предыдущая принятая file-local STOP-only note `notes/H1_POSTGRES_TOKEN_EVENT_VISITOR_HELPER_AUDIT_20261102.md` остаётся неизменной. Она является отдельным историческим артефактом и не объединяется с этим search result или текущим provenance. Настоящий документ фиксирует только один текущий search, выполненный по поручению от 2026-11-03.

Ранее принятый direct-caller audit `notes/H1_TOKEN_BUDGET_RAW_EVENTS_VISITOR_CALLER_AUDIT_20261103.md` также остаётся отдельным; его вывод о caller-side `Vec<TokenBudgetEvent>` не доказывает внутреннее поведение данного helper-а.

## 7. Ограничения

Не выполнялись:
- другие поиски, включая repository-wide поиск;
- чтения source lines;
- DB/SQL/catalog/EXPLAIN;
- tests/build/proof/benchmark;
- CLI, runtime/process/service/network/startup/health или host-control действия;
- изменения source, старых notes, матрицы proof или workbench docs.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

# STOP-only audit disclosure — PostgreSQL token-event visitor helper

Дата: 2026-11-02  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261102-H1-P0-POSTGRES-TOKEN-EVENT-VISITOR-HELPER-AUDIT`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Результат

**STOP-only. Тело helper-функции не исследовалось; body conclusions отсутствуют.**

Поручение разрешало продолжать body-аудит только при обнаружении ровно одного определения `visit_observability_snapshots_by_kinds` в целевом файле. Единственный разрешённый literal search вернул один результат — invocation на строке `:744`; определения среди результатов нет. По прямому условию поручения discovery остановлен. Нельзя выводить местонахождение определения по имени вызова, предыдущему wrapper audit или предположению о модуле; поиск в других файлах запрещён.

## 2. Target и baseline

Единственный разрешённый source path:

`src/postgres/postgres_observability.rs`

| Проверка | До search | После search |
|---|---:|---:|
| Строки | 2 453 | 2 453 |
| Байты | 89 464 | 89 464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

Обе проверки совпали с точным baseline архитектора. Существующие staged и unstaged изменения сохранены; исходник не редактировался.

## 3. Lease census и решение о READ lease

До поиска выполнен свежий read-only census через `~/amai-workbench/tools/locks.sh`. Активной аренды на `src/postgres/postgres_observability.rs` не было.

READ lease **не получалась**: условие продолжения — ровно одно обнаруженное определение — не выполнено. Ни одного source line-read для helper definition не выполнялось.

После остановки discovery выполнена повторная whole-file проверка: fingerprint и Git status совпали с pre-search baseline. Перед созданием этого note получена отдельная WRITE lease только на этот новый документ.

## 4. Единственный literal search

Выполнена ровно одна команда только в указанном файле:

```text
rg -n -F 'visit_observability_snapshots_by_kinds(' src/postgres/postgres_observability.rs
```

Полный точный вывод:

```text
744:    visit_observability_snapshots_by_kinds(client, kinds, limit, |record| {
```

Классификация единственного результата:
- строка `:744` является invocation внутри callback-передачи аргументов;
- найденное совпадение не является definition signature;
- число найденных definition hits: **0**;
- число invocation hits в output: **1**.

По правилу scope при нуле определений body inspection не начинается.

## 5. Read sequence

- Source line reads после search: **0**.
- Definition signature: не обнаружена.
- Definition body: не читалось.
- Outer close: не устанавливался.
- Чтения helper/caller из других файлов: не выполнялись.
- Дополнительные search-команды: не выполнялись.

Точное ограничение остановки — отсутствие definition hit в единственном разрешённом поиске. Никаких body conclusions не сделано.

## 6. FACT / DERIVED / UNKNOWN

### FACT

- Pre-search baseline: 2 453 lines / 89 464 bytes / SHA-256 `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286`, Git `MM`.
- Fresh lease census не показывал active lease на source-файле.
- Единственный разрешённый literal search вернул ровно один output line: invocation `:744`.
- В output нет definition signature; definition hits = 0.
- Source line reads = 0; source write = 0.
- Post-search whole-file fingerprint/Git status совпали с baseline.

### DERIVED

- Условие допуска к body inspection не выполнено.
- Результат этой попытки ограничен discovery/provenance disclosure.
- Этот STOP-only note не подтверждает и не опровергает семантику helper и не расширяет предыдущий wrapper body audit.

### UNKNOWN / NOT ASSESSED

Из-за отсутствия найденного определения остаются неизвестными:
- `kinds` filter semantics;
- `Option<i64>` limit semantics, включая `None`;
- SQL predicates, ordering и место применения limit;
- PostgreSQL cursor streaming против materialization helper-ом;
- callback/return ownership и error handling helper-а;
- helper-local payload, summary или fingerprint work;
- production row count, memory/RSS и deployed/runtime behavior.

Не делались предположения о том, где может находиться определение.

## 7. Границы выполненной работы

- Один source file; одна literal search команда.
- Другие source files, helper definitions в иных модулях, callers, DB/SQL/catalog/EXPLAIN не читались.
- Не выполнялись tests, build, proof, benchmark, CLI, runtime/process/service/network/startup/health или host-control действия.
- Предыдущие принятые wrapper body note и STOP-only note не изменялись.
- Historical proof matrix и любые другие документы не читались и не менялись.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

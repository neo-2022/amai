# STOP-only disclosure — recent-payload metadata visitor revalidation

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261103-H1-P0-RECENT-PAYLOAD-METADATA-VISITOR-REVALIDATION`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Результат

**STOP-only. Содержательные выводы о функции не заявляются.**

Назначенная функция была начата с разрешённого anchor `:942` и её внешняя закрывающая строка достигнута на `:1103`. Однако при последовательной обработке последней группы однострочных запросов были также прочитаны offsets `:1104` и `:1105`, то есть строки после установленного внешнего закрытия. Это нарушило прямой запрет поручения читать следующий offset после закрытия функции. После обнаружения пересечения дальнейшие source reads прекращены.

Ввиду STOP-on-spill условие этого аудита не допускает содержательных выводов из прочитанного тела. В частности, этот документ не утверждает ничего о recent payload CTE, finite cap, SQL joins/order, fingerprint semantics, row counts, summary, visitor materialization или snapshot consistency. Все эти вопросы остаются **UNKNOWN / NOT ASSESSED** для данного артефакта. Случайное раскрытие соседних строк не анализировалось и не используется.

## 2. Baseline и целевой файл

Путь: `src/postgres/postgres_observability.rs`

| Проверка | До чтения | После чтения |
|---|---:|---:|
| Строки | 2 453 | 2 453 |
| Байты | 89 464 | 89 464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

Pre-read baseline полностью совпал с ожидаемым значением архитектора. Post-read fingerprint и Git status остались идентичными. Source write не выполнялся; staged и unstaged состояние не изменено.

## 3. Lease chronology

1. До source reads выполнен свежий read-only `locks.sh` census; активной lease на целевом исходнике не было.
2. Whole-file `wc -l -c`, SHA-256 и Git status проверены до чтения.
3. Получена одна READ lease только на `src/postgres/postgres_observability.rs`.
4. Выполнены однострочные source reads.
5. После spill чтение прекращено; whole-file post-read fingerprint проверен и совпал с baseline.
6. READ lease целевого исходника освобождена.
7. Post-release census подтвердил отсутствие lease на исходнике и на назначенном output note.
8. Получена отдельная WRITE lease только на этот STOP-only note.

## 4. Точная последовательность запросов

Каждый запрос выполнялся отдельным вызовом native `read` с одним точным `offset` и `limit=1`. Ни один запрос не использовал range, preview, context или multi-line лимит.

- Первый запрошенный offset: `:942`.
- Последующие offsets запрашивались последовательно, по одному: `:943`, `:944`, …, `:1105`.
- Всего: **164 уникальных однострочных read requests**.
- До и включая установленную закрывающую строку `:1103`: **162** однострочных запроса.
- После внешнего закрытия функции: **2 запрещённых дополнительных offsets** — `:1104` и `:1105`.
- Spill обнаружен сразу после завершения этой последовательности; дальнейшие source reads не выполнялись.
- Offset `:941` не запрашивался.

Исторический anchor функции был предоставлен в assignment как `:942`; в текущей попытке не выполнялся поиск. Этот STOP-only артефакт не утверждает независимую уникальность definition и не классифицирует другие определения/вызовы.

## 5. FACT / DERIVED / UNKNOWN

### FACT

- До чтения source fingerprint был равен ожидаемому baseline: 2 453 / 89 464 / SHA `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286`, Git `MM`.
- READ lease была получена после свежего census.
- Все 164 native source read requests использовали `limit=1` и последовательные уникальные offsets `:942–:1105`.
- Внешняя закрывающая строка целевой функции была достигнута на `:1103`.
- Два запроса `:1104` и `:1105` оказались за этой границей.
- После чтения исходник сохранил прежние line count, byte count, SHA-256 и Git status.
- READ lease освобождена до получения WRITE lease на этот note.
- Post-release census не показывал активной lease на исходнике или на этом note.

### DERIVED

- Поручение нарушено чтением двух offsets после matching outer close.
- По STOP-on-spill правилу результат текущей попытки ограничен disclosure процесса и provenance; содержательные выводы из тела недопустимы.

### UNKNOWN / NOT ASSESSED

Для этой попытки не устанавливаются:
- signature и input/output contract функции;
- форма и содержимое SQL/CTE, recent payload cap и его фактическое значение;
- metadata predicates, ordering, fingerprint computation и их семантика;
- relationship между metadata stream и bounded payload subset;
- query snapshot/consistency гарантия;
- row visitor, collection ownership/materialization и summary/count semantics;
- реальное число строк, execution plan/index use, PostgreSQL server/driver/network buffering;
- production RSS, peak heap, deployed behavior или bounded-memory гарантия.

Случайно раскрытые строки за границей не цитируются, не интерпретируются и не включаются в доказательную базу.

## 6. Не выполненные действия

Не выполнялись поиск/grep, чтение callers, summary function, row reader, helper, imports/types/tests или других source files; чтение строки `:941`; DB/SQL/catalog/EXPLAIN; tests/build/proof/benchmark; CLI, runtime, process, service, network, startup, health или host-control. Не изменялись source files, proof matrix, implementation-order note или другие документы.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

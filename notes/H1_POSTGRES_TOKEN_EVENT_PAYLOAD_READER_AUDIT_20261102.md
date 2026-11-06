# STOP-only audit disclosure — PostgreSQL token-event payload reader

Дата: 2026-11-02  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261102-H1-P0-POSTGRES-PAYLOAD-READER-REVALIDATION`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Результат

**STOP-only. Содержательные выводы о теле функции не сделаны.**

Целевая функция была однозначно найдена, однако последняя пакетная операция однострочного чтения пересекла её установленную внешнюю границу: после закрывающей строки функции была раскрыта часть следующего элемента. Поручение прямо требует при любом spill прекратить body-аудит и оставить только STOP-only disclosure. Поэтому никакие факты о фильтрах, SQL, лимите, materialization/streaming, владении данными либо вычислениях внутри функции здесь не утверждаются.

## 2. Предварительный lease census

До чтения исходника выполнена read-only проверка `~/amai-workbench/tools/locks.sh`.

- Активной аренды на `src/postgres/postgres_observability.rs` не было.
- В выводе присутствовали активные leases архитектора только на `notes/ARCHITECT_INBOX.md` и `notes/CHECKPOINT.md`; они не пересекались с целевым исходником.
- Read-only `architect_turn_start.sh` подтвердил действующую TaskCtl-сессию H1 `b5ce3d4e-bcaf-461b-bf5a-5a9c753de369`, account owner `assistant_93484fb647a86136a5c9c93a0822f050`, lane `L3`, текущую задачу `AMAI-20261023-bfdfb68c` и ноль активных file leases на момент этой проверки.

После этого получена ровно одна READ lease на целевой исходник сроком 20 минут. После проверки неизменности файла READ lease освобождена до получения WRITE lease на этот новый note.

## 3. Baseline и post-read integrity исходника

Путь: `src/postgres/postgres_observability.rs`

| Проверка | До чтения | После чтения |
|---|---:|---:|
| Строки | 2 453 | 2 453 |
| Байты | 89 464 | 89 464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

Fingerprint совпал с pre-assignment fingerprint архитектора. Существующие staged и unstaged изменения сохранены; исходник не редактировался.

## 4. Единственный literal search

Выполнена ровно одна команда и только для указанного файла:

```text
rg -n -F 'list_observability_snapshots_by_kinds(' src/postgres/postgres_observability.rs
```

Точный вывод:

```text
738:pub async fn list_observability_snapshots_by_kinds(
```

Решение по обнаружению: один literal-match; он начинается с объявления `pub async fn`, поэтому это одна обнаруженная definition signature. Других совпадений этим единственным поиском не возвращено. Поиск не выполнялся по другим файлам.

## 5. Фактическая последовательность однострочных чтений

Каждый вызов `read` использовал `limit=1`.

| Порядок | Линии | Число уникальных чтений | Результат |
|---|---:|---:|---|
| 1 | 738 | 1 | Строка совпадения/начало definition signature |
| 2 | 739–748 | 10 | Последовательные однострочные чтения |
| 3 | 749 | 1 | Последовательное однострочное чтение |
| 4 | 750–759 | 10 | Пакетная последовательность пересекла внешнюю границу функции |

Итого: **22 уникальные строки**, без повторного чтения строк.

Фактическая граница целевой функции обнаружена на строке **751**. Последняя пакетная операция, начатая с 750 и завершённая на 759, прочитала строки **752–759** уже за этой границей. Эти раскрытые строки следующего элемента не анализировались, не цитируются и не используются для выводов. После обнаружения spill дальнейшие чтения исходника остановлены.

Обратных чтений до более ранней строки не выполнялось: literal-match на строке 738 уже является началом единственной обнаруженной definition signature. Прямые чтения шли от строки 739 до 759; разрешённая граница тела — до 751 включительно.

## 6. FACT / DERIVED / UNKNOWN

### FACT

- Pre-read fingerprint и Git status соответствовали заданному архитектором baseline.
- Единственный literal-search вернул ровно строку 738 с началом definition signature.
- Было выполнено 22 уникальных однострочных чтения.
- Внешняя закрывающая строка целевой функции — 751.
- Операция чтения раскрыла строки 752–759 после этой границы.
- Post-read fingerprint и Git status байт-в-байт совпали с pre-read snapshot.
- Исходник не изменялся.

### DERIVED

- Условие поручения «при spill — STOP-only disclosure; без body conclusions» сработало.
- Этот артефакт фиксирует только границы и provenance попытки аудита; он не является повторной валидацией исторического вывода §10.18.

### UNKNOWN / NOT ASSESSED

Ввиду обязательного STOP-only результата не устанавливаются и не утверждаются:

- точный input filter или семантика передаваемого `kinds`;
- значение `Option<i64>`, в том числе поведение при `None`;
- SQL predicates, ordering и limit semantics;
- streaming PostgreSQL rows против client-side materialization;
- наличие/размер payload-bearing `Vec` и его ownership semantics;
- summary/fingerprint work;
- фактическое количество production rows, memory/RSS либо runtime-поведение;
- поведение вспомогательной функции или внешних callers.

Никакие выводы из частично прочитанного тела не сохраняются в этом документе.

## 7. Ограничения и выполненные действия

- Прочитан только целевой исходный файл; поиск ограничен этим файлом.
- Вспомогательные функции и invocation/caller sites не исследовались.
- Другие product source files, tests, DB/SQL/catalog/EXPLAIN, benchmark, build, proof, runtime/service/network/startup/health и host-control не читались и не запускались.
- Source write не выполнялся.
- READ lease на исходник освобождена до получения WRITE lease на этот документ.
- WRITE lease применяется только к этому новому note.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

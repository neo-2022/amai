# STOP-only disclosure — token-budget caller audit

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, L3)  
Correlation: `AMAI-20261103-H1-P0-TOKEN-BUDGET-CALLER-MATERIALIZATION-AUDIT`  
Исполнитель: H1 account `assistant_93484fb647a86136a5c9c93a0822f050`

## 1. Результат

**STOP-only. Содержательные выводы о caller-функции не делаются.**

Назначенный invocation anchor находился на строке `:306`. В ходе однострочного чтения enclosing function была достигнута её внешняя закрывающая строка `:331`. Однако последняя пакетная последовательность чтений продолжилась до `:336`, то есть раскрыла пять строк за установленной границей. Условие поручения требует при spill остановить body audit и оформить только STOP disclosure. Поэтому сведения из тела caller-функции не приводятся, не суммируются и не используются для выводов. Текст раскрытых строк после границы также не цитируется и не анализируется.

## 2. Pre-read baseline и post-read integrity

Путь: `src/token_budget/token_budget_runtime_support.rs`

| Проверка | До чтения | После чтения |
|---|---:|---:|
| Строки | 3 725 | 3 725 |
| Байты | 130 238 | 130 238 |
| SHA-256 | `3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104` | `3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104` |
| Git status | ` M` | ` M` |

Pre-read baseline совпал с ожидаемым историческим fingerprint. Post-read SHA/размер/статус совпали с pre-read значениями. Файл не редактировался; существующее unstaged изменение сохранено.

## 3. Lease chronology

- Перед чтением выполнен свежий `./tools/locks.sh list`; активной lease на `src/token_budget/token_budget_runtime_support.rs` не было.
- Получена одна READ lease на указанный source-файл под активной H1 account/session.
- После spill чтение исходника немедленно прекращено.
- Выполнены post-read `wc -l -c`, SHA-256 и Git status; они совпали с baseline.
- READ lease освобождена штатным account-bound `release.sh`.
- Последующий `locks.sh list` не показывал активной lease на caller source.
- Только после освобождения source READ lease получена WRITE lease на этот новый STOP-only note.

## 4. Точная последовательность однострочных чтений

Каждый пункт — отдельный вызов `read` с `limit=1`; никаких диапазонов не запрашивалось. Тело enclosing function предположительно занимает строки `:286–:331`; это boundary observation, а не разрешение использовать body contents для findings после обнаруженного spill.

Backward discovery от invocation anchor:
`306, 305, 304, 303, 302, 301, 300, 299, 298, 297, 296, 295, 294, 293, 292, 291, 290, 289, 288, 287, 286`.

Forward continuation:
`307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318, 319, 320, 321, 322, 323, 324, 325, 326, 327, 328, 329, 330, 331, 332, 333, 334, 335, 336`.

Итого: **51 distinct one-line read requests**. Установленная внешняя закрывающая строка enclosing function — `:331`. Пять offsets `:332–:336` вышли за эту границу. Их содержимое не переносится в этот disclosure. После обнаружения spill дополнительных source reads не выполнялось.

## 5. FACT / DERIVED / UNKNOWN

### FACT

- Известный anchor invocation: `:306`.
- Обратные однострочные чтения были выполнены от `:306` до `:286`.
- Прямые однострочные чтения были выполнены от `:307` до `:336`.
- Установленная внешняя закрывающая строка enclosing function — `:331`.
- Последняя последовательность чтений раскрыла пять offsets за внешней границей: `:332–:336`.
- Всего выполнен 51 distinct `read(limit=1)` запрос.
- Post-read whole-file fingerprint и Git status совпали с pre-read baseline.
- Source file не редактировался.
- Source READ lease освобождена до получения WRITE lease для этого note.

### DERIVED

- Сработало обязательное условие STOP-on-spill.
- Этот документ подтверждает только процедуру, read boundary и сохранность исходного файла; он не является caller implementation audit.

### UNKNOWN / NOT ASSESSED

Из-за обязательного STOP-only результата здесь не устанавливаются и не утверждаются:

- фактические аргументы `kinds`, `limit` и callback;
- передаётся ли `None` либо явная граница;
- что callback делает с полученными records;
- накапливаются ли записи в `Vec`, агрегируются инкрементально или обрабатываются иначе;
- размер/время жизни materialized collections;
- propagation результата/ошибок и cache integration;
- end-to-end memory behavior, production row count, peak heap или RSS.

Никакие body findings из частично прочитанной функции в этот документ не включаются.

## 6. Scope boundary

- Не выполнялись дополнительные searches.
- Не выполнялись чтения других source files, соседних function bodies, DB/SQL/catalog/EXPLAIN, tests/build, proof/benchmark, CLI, runtime/process/service/network/startup/health или host-control действия.
- Source write не выполнялся.
- Предыдущие принятые helper и reader audit notes не изменялись.
- Этот STOP-only note не закрывает caller/materialization audit.

P0 остаётся IN_PROGRESS. G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственной control/restore authority.

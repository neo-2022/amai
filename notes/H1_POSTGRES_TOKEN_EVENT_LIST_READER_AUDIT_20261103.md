# Аудит тела PostgreSQL list-reader — `list_observability_snapshots_by_kinds`

Дата: 2026-11-03  
Task: `AMAI-20261023-bfdfb68c` (P0, lane L3)  
Исполнитель: H1  
Источник: `src/postgres/postgres_observability.rs`  
Единственное проверяемое определение: `:738`–`:751`

## 1. Область и результат

Проверено только тело определения `list_observability_snapshots_by_kinds`, начиная с предоставленной архитектором строки `:738`. Поиск символа не повторялся. Вызовы функции, вызываемый visitor helper, sibling-функции и любые другие исходники не читались.

Чтение выполнено строго последовательно: каждый offset запрашивался отдельным `read(limit=1)`; следующий offset выбирался только после получения и проверки предыдущей строки. На фактически полученной внешней закрывающей скобке `:751` чтение немедленно прекращено. Offset `:752` не запрашивался.

**Итог:** функция является owning wrapper. Она принимает `client`, `kinds` и `limit`, передаёт их visitor helper без видимого преобразования, складывает каждый callback-record в собственный `Vec<ObservabilitySnapshotRecord>`, ожидает helper и возвращает весь Vec. SQL, filtering, ordering, database limit и фактическое значение `None` в этом теле не определяются.

## 2. Контроль исходника и аренды

Архитектором задан исходный baseline:

| Проверка | До чтения | После чтения |
|---|---:|---:|
| Строки | 2 453 | 2 453 |
| Байты | 89 464 | 89 464 |
| SHA-256 | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` | `a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286` |
| Git status | `MM` | `MM` |

Совпадение pre/post подтверждено фактическими командами. Существующие staged и unstaged изменения сохранены побайтно; исходник не изменялся.

Перед чтением выполнен read-only census аренд. Получена одна READ-аренда только на `agent-memory-index/src/postgres/postgres_observability.rs`. После post-read проверки READ-аренда освобождена. WRITE-аренда заметки получена только после освобождения исходной READ-аренды.

## 3. Точный последовательный ledger чтения

Каждая строка таблицы соответствует отдельному вызову `read(limit=1)`. Batch, range read, parallel read, backtracking и preplanned offset-list не использовались.

| № | Offset | Фактически возвращённая строка |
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

Всего: **14 отдельных read-вызовов / 14 уникальных строк / 0 spill**. На offset `:751` получена внешняя закрывающая скобка; последующий offset не запрашивался.

## 4. FACT — параметры и форма результата

Точная сигнатура:

~~~rust
pub async fn list_observability_snapshots_by_kinds(
    client: &Client,
    kinds: &[&str],
    limit: Option<i64>,
) -> Result<Vec<ObservabilitySnapshotRecord>>
~~~

Непосредственно установлено:

- `client`: ссылка `&Client`.
- `kinds`: срез строковых ссылок `&[&str]`.
- `limit`: `Option<i64>`.
- Возвращаемая форма: `Result<Vec<ObservabilitySnapshotRecord>>`.
- В сигнатуре отсутствуют отдельные аргументы project ID, tenant ID, schema, namespace или relation/table name.
- В теле отсутствуют локальная проверка или нормализация `kinds`, локальная валидация `limit`, преобразование `None`, вычисление cap/default и конструирование SQL.
- Все три входа передаются в `visit_observability_snapshots_by_kinds(client, kinds, limit, callback)`; в видимом wrapper их значения не преобразуются.

Этот body не устанавливает, какие именно значения `kinds` разрешены, как клиент `Client` сконфигурирован или какие project/tenant ограничения может обеспечивать нижележащий слой.

## 5. FACT — материализация и callback

Тело выполняет следующие операции:

1. Создаёт локальный owning collection `let mut records = Vec::new()`.
2. Вызывает `visit_observability_snapshots_by_kinds`, передавая исходные `client`, `kinds`, `limit`.
3. Передаёт callback, принимающий `record`.
4. Callback перемещает каждый переданный record в `records` через `records.push(record)`.
5. Callback возвращает `Ok(())`.
6. После успешного завершения helper функция возвращает `Ok(records)`.

**FACT:** wrapper удерживает в своём собственном Vec все records, которые helper передал callback до успешного завершения. Это не streaming return API: наружу возвращается owning Vec.

**DERIVED:** объём памяти данного wrapper растёт пропорционально количеству и совокупному размеру callback-delivered records. В теле нет локального верхнего предела размера Vec, отдельного cap или раннего прекращения накопления по памяти. Фактические row count и payload sizes не измерялись.

## 6. FACT — отсутствие SQL и граница делегирования

В этом теле нет SQL statement, `WHERE`, `ORDER BY`, `LIMIT`, списка selected columns, project predicate, schema/namespace selection, aggregation или database-side pagination logic.

SQL/query/filter/order и фактическая обработка `Option<i64>` делегированы в `visit_observability_snapshots_by_kinds`. Тело проверяемого wrapper не раскрывает эти правила; они не должны приписываться этому определению.

Конкретная семантика `limit=None`, наличие downstream default/cap, разрешённые значения kinds и порядок SQL-строк здесь **не установлены**.

## 7. FACT — ошибка и возврат

- Helper вызывается с `.await`.
- К ошибке helper добавляется контекст `failed to list observability snapshots by kinds`.
- Оператор `?` немедленно распространяет ошибку наружу; в этом случае `Ok(records)` не возвращается.
- Callback wrapper возвращает только `Ok(())`; собственная callback-ошибка в этом замыкании не создаётся.
- При успешном результате helper wrapper возвращает `Ok(records)`.

Этот раздел описывает только error propagation wrapper. Внутренняя последовательность ошибок query/row-stream внутри helper не выводится из данного тела.

## 8. DERIVED — граница памяти wrapper

Видимый wrapper сам создаёт и владеет `Vec<ObservabilitySnapshotRecord>` и добавляет в него каждый callback-delivered record. Следовательно, даже если нижележащий helper передаёт записи по одной, данный wrapper агрегирует переданные записи в одну клиентскую коллекцию до возврата.

Это статический вывод о конкретной функции. Он не является измерением RSS/peak heap и не устанавливает поведение других callers или иных путей чтения.

## 9. UNKNOWN / НЕ УСТАНОВЛЕНО ЭТИМ ТЕЛОМ

- Допустимые значения и полная filter semantics входного `kinds`.
- Фактическая семантика `limit=None`, downstream default, clamp/cap и обработка отрицательного `Some(i64)`.
- SQL predicates, порядок, выбранные database columns и database-side LIMIT.
- Project/tenant/schema/namespace scoping, если оно обеспечивается клиентом или нижележащим слоем.
- PostgreSQL cursor/portal/driver/network buffering, row counts, payload sizes и server-side execution.
- RLS, grants, ACL, SQL NULL и драйверная семантика.
- Production call frequency, RSS, peak allocation, cache behavior, latency и суммарная memory bound процесса.
- Любые end-to-end/runtime свойства и фактическая ограниченность памяти полного report pipeline.

Ни один из этих пунктов не проверялся через чтение helper/caller/type/schema, SQL/DB, runtime или измерения. Не делается вывод о текущности или security scope.

## 10. Запрещённые действия и итог

Не читались helper/callers/callsites, sibling definitions, imports, types, schema или другие product source files. Не повторялся поиск символа. Не выполнялись DB/SQL/catalog/EXPLAIN, tests, build, proof, benchmark, CLI, runtime, process, service, network, startup, health или host-control действия. Source write отсутствует.

**Результат:** тело `list_observability_snapshots_by_kinds` подтверждает wrapper-level накопление всех переданных helper записей в owning `Vec<ObservabilitySnapshotRecord>`. Сам wrapper не задаёт SQL, filtering, ordering или limit policy; эти свойства остаются за его границей. Отчёт не является доказательством фактического поведения PostgreSQL, RSS, production bounded memory, latency или release readiness.

P0 остаётся IN_PROGRESS; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Continuity required-return OPEN/BLOCKED; G11 NOT RUN; `truth_claim=false`; `authoritative=false`; ExecCtl остаётся единственным control/restore authority.

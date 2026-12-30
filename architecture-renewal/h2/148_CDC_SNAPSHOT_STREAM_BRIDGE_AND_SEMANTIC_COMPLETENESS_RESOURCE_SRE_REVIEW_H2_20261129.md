# CDC Snapshot–Stream Bridge и смысловая полнота событий: независимое исследование H2

**TaskCtl:** AMAI-20261129-f953b5cc  
**Контролирующая задача:** AMAI-20261111-8091f46a  
**Роль:** H2 — согласованность данных, concurrency, resource accounting, SRE и recovery  
**Дата исследования:** 2026-11-29  
**Класс документа:** независимый публично-источниковый cross-research; DESIGN PROPOSAL ONLY  
**Область результата:** один новый исследовательский документ; без аудита локального Amai, изменений продукта или runtime-проверок.

---

## 0. Итог для архитектора

**Главный вывод.** Корректная передача от согласованного снимка БД к потоку WAL может дать непрерывное представление *зафиксированных строковых изменений в точно определённой области захвата*. Она сама по себе не доказывает, что приложение создало каждое семантически обязательное доменное событие, что все писатели соблюдают outbox-протокол, что изменения схемы и публикации учтены, или что downstream-получатель надёжно применил внешний эффект.

Поэтому доказательство следует разделить как минимум на независимые области:

1. идентичность и поколение источника;
2. согласованность snapshot и точка handoff;
3. непрерывность и полнота потока в объявленной области публикации;
4. смысловая полнота генерации доменных событий;
5. долговечность эффекта в целевом хранилище;
6. долговечность checkpoint/позиции потребителя;
7. видимость результата запросам;
8. причинное закрытие и полнота наблюдаемой проекции;
9. отдельное доказательство гиперсвойств — например, отсутствия утечки между ACL-доменами.

Эти свойства не взаимозаменяемы и не должны агрегироваться в один булев флаг «CDC complete».

**Критический предел совместимости.** На дату исследования Debezium 3.7.1.Final перечисляет для PostgreSQL протестированные версии 14–18, а его release notes указывают Kafka Connect и broker 4.3.1 как build/test baseline. Поэтому связка Debezium 3.7.1 + PostgreSQL 19 + Kafka 4.4 остаётся **UNQUALIFIED / UNKNOWN** по официальной матрице: это не доказательство несовместимости, но и не основание объявлять комбинацию поддержанной или проверенной. Отдельно PostgreSQL 19 документирует публикацию stored generated columns, тогда как документация Debezium 3.7 для pgoutput указывает, что generated-column values не захватываются. Для этой пары поведение нельзя предполагать; нужен отдельный квалификационный тест после допуска такого теста владельцем.

**Архитектурное предложение H2.** Ввести версионируемый CDC Snapshot–Stream Bridge Evidence Contract (SSBEC), где snapshot_id, consistent_point, exported snapshot identity/lifetime, source incarnation/timeline, slot generation, schema/publication/replica-identity digest, chunk frontiers, transaction-end markers, connector generation, retention floor, sink effect receipt и sink checkpoint receipt хранятся отдельно. Любая потеря lineage, конфликты курсоров, gap в WAL, изменение publication/schema без зарегистрированного перехода или неполный writer inventory должны давать UNKNOWN / INCOMPLETE / CONFLICT / FENCED, а не «best effort complete».

**Статус:** SOURCE FACT и H2 INFERENCE отделены от PROPOSAL. Нет утверждения, что описанный механизм существует в Amai; никакая СУБД, CDC-библиотека, брокер или поставщик не выбирается.

---

## 1. Метод, границы и язык доказательств

### 1.1. Объект исследования

Исследуется только общий correctness boundary между:

- снимком состояния PostgreSQL;
- последующим logical decoding stream;
- возможной сериализацией/доставкой через Kafka Connect и Kafka;
- подтверждением эффекта внешним sink-получателем.

Это не исследование фактической конфигурации Amai, не локальный аудит, не чтение артефактов других ролей и не проверка runtime.

### 1.2. Обязательные версии и первоисточники

- Debezium 3.7; release pin — 3.7.1.Final от 2026-11-06. Для connector behavior использована версия документации 3.7.
- PostgreSQL 19; официальная документация PostgreSQL 19, опубликованная после релиза 2026-11-19.
- Apache Kafka 4.4; официальный documentation/API namespace 4.4.0, релиз от 2026-10-22.

Дата доступа ко всем URL ниже: 2026-11-29.

Официальные страницы для проверки версии:
- Debezium 3.7 release series: https://debezium.io/releases/3.7/
- Debezium 3.7 release notes: https://debezium.io/releases/3.7/release-notes.html
- Debezium 3.7 PostgreSQL connector: https://debezium.io/documentation/reference/3.7/connectors/postgresql.html
- Debezium 3.7 Outbox Event Router: https://debezium.io/documentation/reference/3.7/transformations/outbox-event-router.html
- PostgreSQL 19 logical decoding concepts: https://www.postgresql.org/docs/19/logicaldecoding-explanation.html
- PostgreSQL 19 replication protocol: https://www.postgresql.org/docs/19/protocol-replication.html
- PostgreSQL 19 pg_replication_slots: https://www.postgresql.org/docs/19/view-pg-replication-slots.html
- PostgreSQL 19 CREATE PUBLICATION: https://www.postgresql.org/docs/19/sql-createpublication.html
- PostgreSQL 19 system information functions: https://www.postgresql.org/docs/19/functions-info.html
- Kafka 4.4 Connect User Guide: https://kafka.apache.org/44/kafka-connect/user-guide/
- Kafka 4.4 Producer API: https://kafka.apache.org/44/javadoc/org/apache/kafka/clients/producer/KafkaProducer.html
- Kafka 4.4 Producer configuration: https://kafka.apache.org/44/configuration/producer-configs/

### 1.3. Классификация утверждений

- **SOURCE FACT** — прямо следует из указанной версии официальной документации.
- **H2 INFERENCE** — вывод из нескольких source facts; не следует выдавать за гарантию реализации.
- **PROPOSAL** — предлагаемый тип, инвариант, состояние или процедура; не является существующим свойством Amai.
- **OWNER-UNKNOWN** — зависит от решений владельца, фактического writer inventory, security model или deployment details, которые в этом task недоступны.
- **NOT TESTED** — не запускались тесты, интеграция, runtime, fault injection, benchmark или build.
- **DESIGN ONLY / NOT RUN** — все adversarial schedules ниже описаны как будущие сценарии проверки; они не исполнялись.

### 1.4. Жёсткие ограничения соблюдены

В рамках этого исследования:
- не читались, не искались, не хэшировались и не stat-ились локальные Amai source/workbench файлы;
- не читались отчёты H1/H3, H2/147, H2/144 или закрытые mailbox attachments;
- не брались READ/WRITE leases на источники или существующие workbench артефакты;
- не запускались БД, Kafka, Debezium, Connect, VM, host, device или service;
- не выполнялись тесты, proof runs, сборки, benchmarks или runtime experiments;
- не менялись исходники, схемы, конфигурации, сервисы или deployment;
- никакой компонент не выбран для Amai.

Единственный разрешённый выход этого задания — новый файл настоящего отчёта.

---

## 2. Совместимость и точность pinning

### 2.1. Что документировано

**SOURCE FACT:** Debezium 3.7.1.Final — последний стабильный patch в серии на 2026-11-29. Таблица tested versions для PostgreSQL 3.7 перечисляет 14, 15, 16, 17 и 18; указаны plug-ins decoderbufs и pgoutput и PostgreSQL JDBC driver 42.7.13. PostgreSQL 19 в этой таблице не заявлен.

**SOURCE FACT:** Debezium 3.7.1.Final был построен с Kafka Connect 4.3.1 и протестирован с Kafka broker 4.3.1. Release notes не утверждают, что 4.4 несовместим; они только задают конкретный tested baseline.

**SOURCE FACT:** PostgreSQL 19 released 2026-11-19. Kafka 4.4.0 released 2026-10-22.

### 2.2. Матрица квалификации

| Комбинация / заявление | Статус по первоисточникам | Что допустимо утверждать |
|---|---|---|
| Debezium 3.7.1.Final + PostgreSQL 18 | TESTED VERSION LISTED | Версия перечислена в Tested versions; это не доказывает конкретную конфигурацию/нагрузку |
| Debezium 3.7.1.Final + PostgreSQL 19 | UNQUALIFIED | PostgreSQL 19 отсутствует в tested list; neither compatible nor incompatible proven |
| Debezium 3.7.1.Final + Kafka Connect/broker 4.3.1 | BUILD/TEST BASELINE | Это опубликованный release baseline |
| Debezium 3.7.1.Final + Kafka 4.4 | UNQUALIFIED BY RELEASE NOTE | Не приписывать tested status; нужна отдельная версия-совместимость и интеграционная проверка |
| PostgreSQL 19 + Kafka 4.4 сами по себе | DOCUMENTED PRODUCTS | Отдельные официальные версии не образуют автоматически квалифицированный end-to-end stack |

### 2.3. Риск generated columns

**SOURCE FACT:** PostgreSQL 19 CREATE PUBLICATION определяет параметр publish_generated_columns со значениями none/stored. Для UPDATE/DELETE generated columns, входящие в REPLICA IDENTITY, должны быть явно опубликованы через column list либо publish_generated_columns.

**SOURCE FACT:** Debezium 3.7 PostgreSQL connector documentation одновременно говорит, что pgoutput не захватывает значения generated columns. Документация Debezium 3.7 Tested versions ограничена PostgreSQL 18.

**H2 INFERENCE:** Нельзя соединить новую возможность PostgreSQL 19 с более старой протестированной матрицей Debezium и предположить, что connector передаст generated-column values корректно. Это version gap и документарное расхождение, которое должно оставаться UNKNOWN до согласованного теста на exact patch/plugin/config.

---

## 3. Initial consistent snapshot → streaming: точная граница

### 3.1. Модель Debezium initial snapshot

**SOURCE FACT:** WAL не обязан хранить всю историю таблиц с момента их создания. Поэтому Debezium PostgreSQL при первом запуске выполняет initial consistent snapshot. Документированный default workflow:

1. начинает транзакцию с уровнем из snapshot.isolation.mode;
2. читает текущую позицию transaction log;
3. сканирует таблицы и схемы, создавая READ events;
4. завершает транзакцию;
5. фиксирует successful snapshot в connector offsets;
6. после успешного snapshot продолжает streaming с позиции, считанной на шаге 2.

Если connector падает, ребалансируется или останавливается после начала шага 1 и до окончания шага 5, после restart начинается новый initial snapshot. После завершённого snapshot streaming продолжает с позиции шага 2; если остановка происходит уже при streaming, connector продолжает с сохранённой позиции при условии, что offset/slot state совместимы и нужный WAL доступен.

Это описание default Debezium workflow, а не обещание, что все кастомные snapshot.mode, isolation settings или сторонние sink orchestration ведут себя идентично.

### 3.2. Нативная модель PostgreSQL replication slot + exported snapshot

**SOURCE FACT:** PostgreSQL logical replication protocol позволяет создать logical slot с SNAPSHOT export/use/nothing. Для экспортируемого варианта сервер возвращает:
- slot_name;
- consistent_point — earliest WAL location, с которой может стартовать stream на этом slot;
- snapshot_name — идентификатор экспортированного snapshot.

Экспортированный snapshot имеет ограниченный срок жизни: он валиден до следующей команды на том же replication connection либо до закрытия connection. Если несколько reader sessions импортируют его, порядок операций и lifetime должны быть управляемыми.

**H2 INFERENCE:** Для собственной реализации snapshot-to-stream handoff безопасно рассматривать пару (exported snapshot identity, consistent_point), а не только одну LSN. Сначала reader transaction импортирует тот же snapshot и завершает чтение под этой snapshot identity; stream consumer начинает декодирование не раньше matching consistent_point. Snapshot identity должна сопровождаться доказательством, что reader действительно использовал именно её. Одного текстового LSN в отчёте недостаточно.

### 3.3. Что не доказывает один LSN

LSN — позиция в WAL конкретной истории конкретного кластера. Сам по себе он не описывает:
- system identifier кластера;
- timeline/ветку после recovery;
- database OID;
- incarnation/generation replication slot;
- используемый output plugin и его options;
- publication/filter/column set;
- schema/replica-identity state;
- snapshot token и lifetime;
- transaction-end completeness;
- checkpoint/receipt внешнего sink.

**PROPOSAL:** LSN всегда хранить внутри составного SourcePosition, а не как глобальный cursor.

### 3.4. Recovery и duplicate behavior

**SOURCE FACT:** PostgreSQL logical slot crash-safe, но его позиция сохраняется на checkpoint. После аварии slot может вернуться к более раннему LSN и выдать часть recent changes повторно. Клиент обязан безопасно обрабатывать повторную доставку.

**SOURCE FACT:** Debezium предупреждает о повторной выдаче событий после crash, если worker не успел закрепить offset; downstream должен быть готов к дубликатам. Повторная строковая проекция может быть идемпотентной, но это не означает, что повторный доменный эффект (платёж, уведомление, счётчик, external API call) будет безопасен.

**PROPOSAL:** Replay key должен быть составным и детерминированным: source incarnation + slot generation + transaction identity + event ordinal/source position + logical event key. Уникальность агрегатного доменного события должна иметь отдельный domain_event_id и enforceable uniqueness у receiver. Нельзя считать timestamp или простой LSN дедупликационным ключом вне lineage.

### 3.5. Offset persistence — отдельная операция

Handoff содержит два независимых progress vectors:
- **source cursor** — что connector прочитал/обработал и может безопасно перечитать;
- **sink cursor** — что целевой sink действительно применил и durable-acknowledged.

Если connector фиксирует source offset до того, как event effect стал durable, crash создаёт потерю. Если sink применяет effect, а offset фиксируется после, crash между этими точками создаёт replay. Это классическая невозможность «атомарно дважды записать в разные системы» без общей транзакции, idempotency/reconciliation или 2PC.

**H2 INFERENCE:** Практически полезное обещание — не «ни одного дубля», а at-least-once delivery + exactly-once effect semantics на конкретной границе при enforceable idempotency/transaction receipt. Гарантию нужно называть по boundary, а не по всей цепочке.

---

## 4. Incremental/chunked snapshots и collision handling

### 4.1. Что делает Debezium

**SOURCE FACT:** Incremental snapshot разбивает таблицы на chunk ranges по ключу, читает порциями и запускает streaming параллельно с snapshot. Debezium использует watermarks для отслеживания прогресса; default chunk size в документации 1024 rows.

Во время snapshot обычные INSERT/UPDATE/DELETE продолжают попадать в WAL и streaming path. Поэтому late-arriving READ может конфликтовать с более ранним streamed UPDATE/DELETE для того же primary key.

**SOURCE FACT:** Debezium описывает snapshot window на время обработки конкретного table chunk. Пока window открыто, connector буферизует события и разрешает конфликты по совпадающему ключу; устаревший READ может быть отброшен в пользу streamed change. Цель — корректный логический порядок в результирующем event stream.

### 4.2. Watermark — progress marker, не закрытие всей базы

Incremental snapshot watermarks имеют границы применимости:
- chunk/table scoped, а не автоматически whole-database;
- подтверждают продвижение snapshot algorithm в своей области, а не исчерпывающий domain event inventory;
- зависят от ключа chunking и стабильности schema;
- не означают, что все таблицы добавлены в capture list;
- не показывают, что DDL и publication mutations зарегистрированы;
- не дают proof, что downstream уже применил chunk effects.

Debezium не поддерживает schema changes while a PostgreSQL incremental snapshot is running. Поэтому migration/DDL barrier должен либо остановить/дождаться chunk operation, либо явно перевести результат в UNKNOWN/RECONCILIATION_REQUIRED.

### 4.3. Restart и изменение ключа

**H2 INFERENCE:** Продолжение incremental snapshot должно опираться на сохранённые per-table/chunk cursors с тем же contract version, schema digest и key definition. Если PK меняется, строка переносится через boundary, table partition layout меняется или connector generation изменяется в середине chunk, старый cursor может больше не задавать ту же partitioning relation.

**PROPOSAL:** На каждую chunk receipt записывать:
- table identity (database OID + schema/table stable identity);
- primary-key definition digest;
- schema/publication/replica-identity digest;
- lower/upper key boundary с типизированным comparison semantics;
- chunk ordinal and generation;
- snapshot window open/close source positions;
- READ count, duplicate-collision count, replacement UPDATE/DELETE count;
- durable sink effect receipt and checkpoint receipt separately.

Пустой chunk обязан иметь explicit empty receipt, иначе «нет сообщений» неразличимо с «chunk пропущен».

### 4.4. Watermark/closure distinctions

| Marker | Что может означать | Чего не доказывает |
|---|---|---|
| Chunk lower/upper PK boundary | Предел конкретного snapshot chunk | Полноту другой таблицы/диапазона |
| Snapshot window closed | Collision-resolution window для chunk закрыт | Durable sink effect |
| Table snapshot ended | Connector закончил объявленный snapshot table | Полный source-wide schema/data inventory |
| Incremental snapshot signal completed | Сигнал/операция обработаны connector | Вечную полноту потока после текущего cursor |
| Source LSN advanced | Connector/slot достиг позиции в истории источника | Query visibility или внешний эффект |
| Sink checkpoint advanced | Consumer утверждает обработанную позицию | Смысловую полноту domain events, если writer contract неполон |

---

## 5. Смысловая полнота: transactional outbox и все писатели

### 5.1. CDC row completeness и semantic event completeness — разные утверждения

CDC connector наблюдает DML-события в объявленной capture area. Он не знает, какой бизнес-смысл приложение обязано было выразить. Возможны ситуации:
- application writer поменял доменную таблицу, но не создал event;
- другой writer создал event, но не поменял domain state;
- batch job, admin SQL, migration, import, trigger, stored procedure или repair tool обошли ожидаемый outbox path;
- outbox table исключена publication/filter/table.include.list;
- event записан в другую схему/table, не захваченную connector;
- DDL поменял смысл колонки, но DDL не виден в logical change stream;
- connector преобразовал/отфильтровал сообщение после capture;
- domain transaction commit состоялся, но outbox transaction отсутствует.

Заявление «все настроенные CDC records захвачены» поэтому строго слабее «все требуемые доменные события были созданы».

### 5.2. Outbox как atomic write boundary

**SOURCE FACT:** Outbox pattern предназначен для устранения dual-write несогласованности между внутренним состоянием сервиса и сообщениями для других сервисов: доменное изменение и запись outbox должны коммититься в одной транзакции БД, а CDC читает outbox асинхронно. Debezium 3.7 Event Router требует настроить connector на capture outbox table и применить outbox.EventRouter SMT; в конфигурации с этим SMT connector должен захватывать только outbox table.

**H2 INFERENCE:** Outbox гарантирует атомарное сосуществование mutation и outbox row только тогда, когда все writer paths используют общий транзакционный контракт и реально завершают его в той же DB transaction. Outbox не исправляет обходные записи и не доказывает, что бизнес-правило потребовало именно этот event.

### 5.3. Предлагаемые семантические инварианты

**PROPOSAL — Semantic Event Generation Contract:**

1. У каждого доменного write API указан ожидаемый набор event types (включая легитимный empty set).
2. Domain mutation и outbox event rows атомарны в одной DB transaction.
3. Outbox event имеет immutable domain_event_id, aggregate_id, aggregate_version/sequence, event_type, schema_version, payload hash, occurred_at, correlation_id, causation_id и writer identity.
4. У каждого write path есть зарегистрированная идентичность: service principal, stored procedure, trigger, migration job, admin path, import/repair job. Неучтённый writer делает completeness UNKNOWN.
5. Outbox uniqueness: domain_event_id unique; sequence policy по aggregate явная; конфликт — CONFLICT, не overwrite.
6. Publication coverage включает именно outbox table, нужные операции и требуемые columns; table/column/row filters имеют versioned digest.
7. SMT/serializer/schema registry changes имеют собственный deployment generation и mapping digest.
8. Outbox retention/cleanup не удаляет строки до появления durable capture receipt в рамках отдельной retention contract.
9. Reconciliation сопоставляет доменные mutations и expected events по transaction/aggregate/sequence; оно должно выявлять missing event, duplicate event и orphan event.
10. Writer completeness — отдельная evidence domain, основанная на ACL и проверяемом inventory всех путей записи; не выводится из числа CDC сообщений.

### 5.4. Что не решает outbox

- Outbox row не доказывает, что весь бизнес-процесс корректен.
- Trigger не автоматически безопасен, если DDL/permissions и bypass SQL не контролируются.
- CDC capture не доказывает downstream application.
- Kafka commit не доказывает внешний side effect.
- Event schema compatibility не доказывает, что каждое нужное событие было произведено.
- Exactly-once delivery не компенсирует missing writer.
- Transactional outbox не закрывает процессы, которые пишут в другую БД или внешний сервис вне той же транзакции.

---

## 6. Schema, publication, replica identity, generated columns и TOAST

### 6.1. DDL и schema evolution

**SOURCE FACT:** PostgreSQL logical decoding / publication не публикуют DDL operations как обычные change events. Debezium 3.7 PostgreSQL documentation также указывает, что logical decoding не поддерживает DDL change events.

**H2 INFERENCE:** Событие изменения строки может быть корректно доставлено, но его интерпретация потребителем может поменяться после DDL. Наличие WAL LSN до/после migration не заменяет schema migration evidence.

**PROPOSAL:** Schema barrier должен включать migration_id, before/after schema digest, affected object list, publication/column filters, replica identity map, compatible connector generation, start/end DDL fence and migration receipt. До подтверждения schema digest все события после незарегистрированного DDL — UNKNOWN, не «продолжаем как обычно».

### 6.2. Publication и filters

**SOURCE FACT:** PostgreSQL publication может выбирать таблицы, колонки и row filters; publish option определяет набор DML операций. DDL не публикуется. Условия публикации, partition-root behavior и фильтры влияют на capture set.

**H2 INFERENCE:** «connector connected» и «LSN advancing» ничего не говорят о том, что capture set соответствует semantic inventory. Нужен digest декларации capture scope и сравнение с approved domain contract.

**PROPOSAL:** PublicationScopeDigest = canonical hash of database/table identities, table inclusion/exclusion, operation set, row filters, column lists, partition-root mode, generated-column options, plugin and relevant connector include/exclude filters. Digest change increments scope generation and requires explicit reconciliation.

### 6.3. Replica identity и TOAST

**SOURCE FACT:** REPLICA IDENTITY управляет сведениями, доступными для UPDATE/DELETE previous values. При DEFAULT обычно только ключевые значения для before. Для TOAST unchanged columns могут отсутствовать в replication message; Debezium не может безопасно перечитать их из текущей таблицы из-за race condition и отдаёт placeholder value, если колонка не присутствует в replica identity. FULL даёт больше сведений, но повышает объём данных и resource cost.

**H2 INFERENCE:** Если downstream применяет full-row replacement или сравнивает before/after как полные snapshots, он может ошибочно затирать неизвестные значения placeholder-ом. Отсутствие значения должно быть typed UNKNOWN/UNCHANGED/NOT_CAPTURED, а не NULL и не empty string.

**PROPOSAL:** Change field contract различает VALUE, SQL_NULL, UNCHANGED_TOAST, NOT_PUBLISHED, NOT_CAPTURED, REDACTED и UNKNOWN. Consumer обязуется обновлять только поле, значение которого доказано как присутствующее в event envelope.

### 6.4. Generated columns

В PostgreSQL 19 generated columns могут быть опубликованы настройкой publish_generated_columns=stored, но только для stored generated columns; в определённых случаях generated column в REPLICA IDENTITY тоже должна быть явно опубликована. Debezium 3.7 docs указывают, что pgoutput generated-column values не предоставляет, а tested list Debezium 3.7 завершается на PostgreSQL 18.

**Решение H2:** generated-column CDC на сочетании PostgreSQL 19 + Debezium 3.7 — OWNER-UNKNOWN / INTEGRATION-UNKNOWN. Не строить на нём инвариант до exact-version test и документации, согласованной с реальным connector behavior.

---

## 7. Failover, restore и source lineage

### 7.1. Какие позиции предоставляет PostgreSQL

Из replication protocol и pg_replication_slots доступны, среди прочего:
- systemid и timeline от IDENTIFY_SYSTEM;
- slot name и plugin;
- restart_lsn — самый старый WAL, который slot ещё может потребовать;
- confirmed_flush_lsn — позиция, до которой consumer подтвердил получение данных;
- wal_status — reserved / extended / unreserved / lost;
- safe_wal_size;
- failover / synced / invalidation reason;
- xmin / catalog_xmin — retention влияния на tuples/system catalog;
- active / temporary — runtime и lifecycle информация.

restart_lsn и confirmed_flush_lsn не означают одно и то же. Первый — retention floor; второй — consumer-reported receive progress. Ни одна из этих величин не удостоверяет durable external sink effect.

### 7.2. Failover slot synchronization

**SOURCE FACT:** PostgreSQL 19 protocol позволяет создать slot с FAILOVER true, чтобы его состояние синхронизировалось на standby. Документация pg_replication_slots показывает failover, synced и sync skip reasons; для пригодности slot на promoted standby нужны корректная синхронизация, соответствующая standby конфигурация и отсутствие потери требуемых WAL/catalog state.

**H2 INFERENCE:** «слот существует на новом primary» и «у нового primary есть slot того же имени» недостаточны. Нужны source lineage, slot incarnation, synchronization status и точка, где promoted standby реально способен продолжить stream без пропуска/двойного принятия данных.

**PROPOSAL:** SlotGeneration — owner-generated incarnation id, который не переиспользуется после drop/recreate/restore. На failover новый generation связывается с старым только после проверки parent timeline, system identifier, synchronized slot state, consistent point и replay overlap/gap. При неопределённости старый cursor FENCED; требуется resnapshot/reconciliation.

### 7.3. LSN не является глобально уникальным

**SOURCE FACT:** PostgreSQL IDENTIFY_SYSTEM возвращает cluster system identifier и timeline. Replication protocol включает timeline и timeline transition details; PostgreSQL timeline history описывает ветвление после recovery.

**H2 INFERENCE:** Одно значение LSN без systemid и timeline не различает разные кластеры, восстановленные копии и расходящиеся timeline. Даже если numerically LSN совпал, происхождение может отличаться. Restore/clone может сформировать новую source incarnation.

**PROPOSAL:** SourcePosition = {system_identifier, database_oid, timeline_id, timeline_history_digest, source_epoch, slot_generation, lsn, transaction_end_marker}. source_epoch является предложенным логическим generation, а не встроенным PostgreSQL полем. Он должен измениться при restore/clone/reseed/fork или при невозможности доказать продолжение прежней истории.

### 7.4. Invalidation и resource retention

WAL retention не бесплатен: slot способен удерживать WAL и catalog tuples, повышая disk use и vacuum pressure. Ограничения max_slot_wal_keep_size могут привести к unreserved/lost, а idle timeout может инвалидировать slot. В PostgreSQL 19 pg_replication_slots показывает инвалидационные причины.

**Рекомендация H2:** retention budget должен быть calculated from peak WAL rate × maximum tolerated outage × recovery margin, then compared with disk capacity and slot/catalog pressure. Это только планировочная формула; реальные коэффициенты, WAL rate и owner budget неизвестны. При потере WAL нельзя молча перескочить на новый LSN — это gap requiring resnapshot/reconciliation and a new source epoch or explicit verified bridge.

---

## 8. Kafka 4.4: producer, transactions, Connect и внешний sink

### 8.1. Idempotent producer

**SOURCE FACT:** Kafka 4.4 producer uses idempotence to prevent duplicates caused by protocol-level retries. It does not deduplicate arbitrary application-level resends. Documentation explicitly limits idempotence guarantee to messages sent within one producer session.

**H2 INFERENCE:** Retry-safe send is not equivalent to unique semantic event creation, nor to exactly-once across service restarts unless a transactional/idempotent identity strategy and receiver contract support it.

### 8.2. Kafka transactions

**SOURCE FACT:** transactional.id allows transactional producer recovery across producer sessions and fencing of older producer instances; transactions can atomically include records across multiple Kafka partitions/topics. Kafka docs recommend durability configuration for transactional topics (replication.factor at least 3 and min.insync.replicas 2 in the documented example).

Consumer offsets can be added to the producer transaction, so Kafka input position and Kafka output records can be atomically committed inside Kafka.

**H2 INFERENCE:** This is a Kafka-local atomicity domain. It does not include PostgreSQL source transaction, arbitrary remote database, filesystem, HTTP API, Graph Core mutation or other external effect.

### 8.3. Kafka Connect EOS

**SOURCE FACT:** Kafka Connect 4.4 can provide exactly-once semantics for source connectors and sink connectors only when that connector is designed to use the framework capabilities. Source EOS requires distributed mode and explicit worker configuration; standalone workers do not provide source EOS. Sink connectors must consume committed records with read_committed as documented.

**H2 INFERENCE:** The Connect framework feature is conditional. It cannot certify Debezium 3.7 + Kafka 4.4 + PostgreSQL 19 integration in the absence of an exact-version support declaration and integration proof. The task must not state that enabling the worker property alone gives an EOS guarantee.

### 8.4. External sink contract

**PROPOSAL:** External sink writes need their own stable effect key and durable receipt:
- input event identity / transaction identity;
- target identity + effect generation;
- idempotency key and payload hash;
- transaction/commit receipt from the sink;
- sink-local durable checkpoint;
- monotonic applied sequence or source position;
- reconciliation query/token or readback proving the effect.

When sink effect and input cursor cannot share one transaction, design one of:
1. receiver-side idempotency with durable unique effect record;
2. transactional inbox/outbox local to receiver;
3. two-phase coordination if the actual participants support it and the owner accepts its complexity;
4. explicit at-least-once plus deterministic replay/reconciliation.

A Kafka commit marker, connector task RUNNING, source offset advance, or a successful network response is not a sink effect receipt.

---

## 9. Comparison with H2/147 typed position/frontier model

Сравнение основано исключительно на собственном H2 role checkpoint, а не на чтении файла H2/147.

Checkpoint H2/147 records:
- four native position domains;
- eight distinct progress frontiers;
- Coverage Envelope + Durable Effect Receipt proposal;
- typed evidence state machine;
- separated proof gates and resource/SRE matrix.

**H2 INFERENCE:** CDC snapshot/stream bridge is a concrete specialization of that layered model. It adds several source-native identity and coordination fields which must not collapse into one native position:
- exported snapshot ID and expiration/lifetime;
- consistent_point LSN and proof of import/use;
- cluster system identifier and timeline history;
- database OID and source epoch;
- replication slot generation and failover sync status;
- publication and schema digests;
- replica identity map and generated-column policy;
- per-table/per-chunk lower and upper watermarks;
- per-transaction END marker and event counts;
- connector generation and stored source offset;
- source retention floor and WAL availability;
- sink effect receipt and independent sink checkpoint receipt;
- query-visible frontier, observer projection and causal-closure proof.

A chunk watermark belongs to chunk progress; an LSN belongs to a source stream; a Kafka offset belongs to one partition; a sink receipt belongs to a sink effect. They are different domains and must remain typed.

---

## 10. CDC Snapshot–Stream Bridge Evidence Contract (SSBEC)

**Статус:** PROPOSAL ONLY. No current Amai type/API/file is asserted.

### 10.1. Envelope

Proposed bridge evidence record:

| Field group | Required fields / purpose |
|---|---|
| Contract | contract_version, bridge_id, capture_scope_id |
| Source incarnation | system_identifier, database_oid, timeline_id, timeline_history_digest, source_epoch |
| Slot | slot_name, slot_generation, plugin, slot_type, failover flag, synced state, invalidation state |
| Snapshot | snapshot_id, snapshot_mode, isolation_mode, exported_snapshot_ref, exported_snapshot_expiry, consistent_point |
| Capture set | publication_scope_digest, schema_digest, table/column filter digest, replica_identity_digest |
| Chunk | table_id, chunk_generation, key_definition_digest, lower/upper bound, window_open/close position, counts |
| Stream | connector_generation, transaction_id, transaction_end_lsn, event_count, per-collection counts, source offset |
| Retention | restart_lsn, confirmed_flush_lsn, wal_status, safe_wal_size, xmin, catalog_xmin, retention budget version |
| Semantic layer | writer_inventory_digest, event_schema_digest, expected_event_contract_version, reconciliation watermark |
| Kafka layer | cluster/topic/partition generation, producer/transaction generation, topic durability profile, committed offset |
| Sink layer | sink_id, sink_generation, effect_id, effect_payload_digest, effect_receipt, sink_checkpoint_receipt |
| Observer layer | query_visible_position, observer_projection_digest, causal closure certificate |

Fields that are not native PostgreSQL or Kafka facts (source_epoch, slot_generation, writer_inventory_digest, effect_receipt) must be owned and signed/attested by the appropriate application boundary. They must not be presented as native metadata.

### 10.2. Independent status vector

Never replace the status vector with a single complete=true.

| Dimension | Example states |
|---|---|
| Source identity | BOUND / UNKNOWN / CONFLICT / FENCED |
| Snapshot | NOT_STARTED / OPEN / COMPLETE / INCOMPLETE / RESTART_REQUIRED |
| Stream handoff | NOT_BRIDGED / BRIDGED / GAP / REPLAYING / FENCED |
| Capture-scope coverage | DECLARED / VERIFIED / CHANGED / UNKNOWN |
| Semantic event generation | UNKNOWN / PARTIAL / RECONCILED / CONFLICT |
| Sink effect | NOT_APPLIED / APPLIED_DURABLE / UNKNOWN / DUPLICATE_CONFLICT |
| Sink checkpoint | NOT_COMMITTED / COMMITTED / UNKNOWN |
| Query visibility | NOT_VISIBLE / VISIBLE / STALE / UNKNOWN |
| Causal closure | OPEN / CLOSED / CONFLICT |
| Observer projection | UNBUILT / BUILT / STALE / INVALID |
| Hyperproperty proof | NOT_RUN / PASS / FAIL / INCONCLUSIVE |

### 10.3. State machine

Proposed monotonic evidence flow, while allowing explicit rollback/fencing states:

1. UNBOUND — no source identity contract.
2. SOURCE_BOUND — system identifier, database, timeline/source epoch and scope are registered.
3. SLOT_BOUND — exact slot generation/plugin is verified and retained.
4. SNAPSHOT_OPEN — snapshot transaction and exact snapshot identity are active.
5. SNAPSHOT_COMPLETE — declared snapshot rows/chunks and empty ranges have durable receipts.
6. STREAM_BRIDGED — stream begins from the matching consistent point with no unproved hole.
7. STREAM_CONTIGUOUS — source transactions through frontier have complete transaction-end evidence; duplicate replay is classified.
8. CAPTURE_SCOPE_VERIFIED — publication/schema/replica identity/filter digest matches the declared set.
9. SEMANTIC_RECONCILED — writer inventory and domain event expectation reconcile; no writer is unknown.
10. SINK_EFFECT_DURABLE — individual effects have target-side durable receipts.
11. SINK_CHECKPOINT_DURABLE — sink position is committed only after or atomically with effects according to sink contract.
12. QUERY_VISIBLE — materialized/query layer exposes the required version.
13. CAUSAL_CLOSED — required parent/child events and aggregate versions are closed.
14. OBSERVER_PROJECTED — reader-visible projection has its own freshness and ACL scope.
15. HYPERPROPERTY_PROVEN — independent proof result exists for the specified invariant.

Exceptional states:
- UNKNOWN — evidence unavailable or cannot distinguish.
- INCOMPLETE — known gap/in-flight work remains.
- CONFLICT — contradictory sources or receipts.
- FENCED — old generation/cursor cannot continue.
- RECONCILIATION_REQUIRED — resnapshot/replay/domain reconciliation required.
- INVALIDATED — source slot/WAL/snapshot evidence is no longer usable.

A later stage cannot be marked complete just because an earlier stage is complete. For example, SOURCE STREAM CONTIGUOUS does not imply SEMANTIC RECONCILED or SINK_EFFECT_DURABLE.

### 10.4. Core invariants

- I-01: every cursor is bound to system identifier + database identity + timeline lineage + source_epoch.
- I-02: consistent_point and snapshot_id refer to the same exported snapshot/transaction boundary.
- I-03: exported snapshot lifetime is respected; no reader imports an expired or substituted snapshot.
- I-04: snapshot and stream handoff have no unaccounted interval.
- I-05: transaction completeness requires an explicit transaction-end marker/count or equivalent plugin-native closure, not just a last observed row.
- I-06: duplicate replay is idempotently absorbed by event identity or explicitly classified; never silently double-applied.
- I-07: capture scope digest matches table/column/row filters and replica identity.
- I-08: DDL/schema digest changes are barriered and reconciled; PostgreSQL DDL absence in CDC is not interpreted as no schema change.
- I-09: every domain write path is in the writer inventory or semantic completeness is UNKNOWN.
- I-10: required outbox row is committed atomically with the domain mutation.
- I-11: outbox events have immutable event IDs and aggregate sequence/version semantics.
- I-12: unknown/unpublished/TOAST/generated-column values are not interpreted as NULL or authoritative full state.
- I-13: slot continuity includes restart_lsn, confirmed_flush_lsn, wal_status, invalidation and generation.
- I-14: failover preserves or explicitly changes source lineage; slot name reuse never proves continuity.
- I-15: sink effect receipt and sink checkpoint receipt are separate or atomically joined through the same declared transaction.
- I-16: Kafka EOS is claimed only within the tested Kafka/Connect/connector boundary.
- I-17: query visibility and observer projection are separate from durable write.
- I-18: hyperproperty results are separate from pointwise delivery/effect receipts.

---

## 11. Decision matrix — what evidence can and cannot certify

| Evidence | Can support | Cannot certify alone |
|---|---|---|
| Exported snapshot + consistent_point | Matching starting cut if exact import/use is proven | Domain event completeness, downstream durability |
| Debezium snapshot-complete offset | Connector finished declared initial snapshot | All tables/writers/events are in declared scope |
| Per-chunk watermark | Chunk progress / collision window | Global closure of all tables and schema |
| WAL LSN / transaction END | Source stream position and transaction boundary | Sink application or semantic event existence |
| Slot confirmed_flush_lsn | Consumer-confirmed receive position per slot | Durable target-side effect |
| Slot restart_lsn | Oldest WAL still required / retention exposure | Completeness of downstream data |
| Kafka idempotence | Deduplication of producer protocol retries in its session | Application resend dedupe or external effects |
| Kafka transaction commit | Atomic visibility of transaction's Kafka records/offsets to read_committed consumers | PostgreSQL/source transaction or arbitrary external sink |
| Connect EOS enabled | Framework-level EOS if connector supports it and required deployment mode/config is present | EOS for a connector not designed/certified for it |
| Outbox row | A row exists in same DB transaction as mutation, if invariant enforced | Every writer generated expected events |
| Writer inventory + DB ACL controls | Bounded proof of allowed writer paths, if audited | Business-rule correctness without domain reconciliation |
| Schema/publication digest | Exact capture configuration generation | No hidden/bypass writers |
| Sink durable receipt | Specific effect committed at target | Whole pipeline semantic completeness |
| Sink checkpoint receipt | Sink reports durable progress | Query visibility/causal closure |
| Query readback | Projection visible to a reader | Durable source history or absence of hidden/filtered events |
| One end-to-end green health status | Liveness snapshot | Correctness, completeness, no gaps, isolation |

---

## 12. Resource and SRE assessment

| Risk | Observable evidence | Failure mode | Suggested guardrail / recovery |
|---|---|---|---|
| WAL retention growth | restart_lsn, confirmed_flush_lsn, wal_status, safe_wal_size, WAL bytes/time | Disk pressure; slot becomes lost | Outage budget, retention alarm, explicit re-snapshot/reconciliation on loss |
| xmin/catalog_xmin lag | slot xmin/catalog_xmin age and vacuum progress | Table/catalog bloat; vacuum interference | Slot owner inventory, idle-slot alert, bounded retention |
| Exported snapshot lifetime | replication connection lifetime, active imported readers | Snapshot invalid before readers import it | Short controlled import window; timeout then restart snapshot bridge |
| Long-running initial snapshot | duration, rows/sec, transaction age, lock/DDL waits | long retention, DDL block, resource pressure | snapshot concurrency and isolation policy; pause/abort with explicit restart state |
| Large chunks | chunk duration, buffer bytes, collision backlog | heap/queue pressure; long windows | adaptive but bounded chunk sizing; backpressure and per-chunk receipts |
| Snapshot collision buffer | open windows, duplicate key count, max age | unbounded memory or delayed output | bounded queue; spill or halt to INCOMPLETE rather than drop |
| Connector queue/backpressure | queue size/capacity, batch size, latency | heap exhaustion or lag growth | memory/byte caps; pause source safely without advancing receipts |
| Slot loss/failover | sync status, slot invalidation reason, timeline | missing WAL, invalid cursor | fence generation; failover lineage reconciliation or re-snapshot |
| Schema/publication change | migration generation/digest | semantic meaning changed mid-capture | DDL barrier, digest transition, quarantine changed generation |
| Outbox buildup | outbox row count/bytes/oldest age | DB bloat or long transaction retention | bounded cleanup only after durable capture/receipt; alert on age |
| Kafka transaction pressure | transaction duration, aborts, producer fencing, ISR | stuck open txn or visibility delay | bounded txn duration, transactional IDs, read_committed, durability config |
| Sink retry storm | retry count, idempotency conflicts, receipt lag | duplicate external effects | durable idempotency ledger and backoff/circuit breaker |
| Offset/sink mismatch | source position vs sink receipt/cursor | loss or replay | reconciliation state; don't advance sink cursor ahead of effect |
| Observer staleness | query-visible frontier lag | users read stale state | explicit staleness bound and freshness indicator |
| Resource starvation | CPU/memory/disk/I/O and p99 latency | source DB impact or missed SLO | measured budgets; isolate workers; overload = backpressure/INCOMPLETE |

### 12.1. Budgeting equations — proposal, not measured values

Let:
- W = peak WAL generation rate (bytes/s);
- T = maximum tolerated source-consumer outage (s);
- M = recovery margin / uncertainty allowance (bytes);
- B = usable WAL retention budget (bytes);
- C = connector queue capacity (bytes);
- R = maximum decoded event byte rate (bytes/s);
- Tq = maximum tolerated sink pause (s).

Then candidate guardrails are:

- B ≥ W × T + M.
- C ≥ R × Tq only when bounded buffering is the explicit strategy; otherwise pause upstream/backpressure without dropping data.
- snapshot resource budget = concurrent read workers × per-worker fetch/decoder memory + collision buffer + connector queues + Kafka batches.
- outbox storage budget = event write rate × maximum unacknowledged retention interval × expected average event size + safety margin.

No W, T, M, R, Tq, DB capacity, memory budget or service SLO is known here. All numeric limits remain OWNER-UNKNOWN.

### 12.2. Alert on distance to irreversible loss

Alerting should not only monitor lag seconds. For a slot:
- WAL bytes from restart_lsn to current WAL position;
- safe_wal_size;
- wal_status;
- oldest slot xmin/catalog_xmin age;
- invalidation reason and standby sync skip reason;
- connector's stored offset versus slot confirmed_flush_lsn;
- per-partition Kafka consumer lag;
- sink effect receipt lag and sink checkpoint lag.

A growing lag may be recoverable while WAL is retained; a lost slot or removed WAL is a discontinuity, not merely a slow service.

---

## 13. Source-to-claim traceability

| ID | Claim used | Evidence class | Official source / section |
|---|---|---|---|
| F-01 | Debezium 3.7.1.Final is latest stable patch at access date | SOURCE FACT | Debezium 3.7 release series |
| F-02 | Debezium 3.7 PostgreSQL tested list ends at PG18 | SOURCE FACT | Debezium 3.7 tested versions → PostgreSQL |
| F-03 | Debezium 3.7.1 built/tested with Kafka Connect/broker 4.3.1 | SOURCE FACT | Debezium 3.7.1 release notes → Kafka compatibility |
| F-04 | Initial consistent snapshot reads a WAL position, scans rows and persists snapshot completion | SOURCE FACT | Debezium 3.7 PostgreSQL connector → Snapshots |
| F-05 | Failure before snapshot completion restarts initial snapshot; after success stream follows saved position | SOURCE FACT | Debezium 3.7 PostgreSQL connector → Default workflow behavior |
| F-06 | PostgreSQL slot creation can export snapshot and consistent_point | SOURCE FACT | PostgreSQL 19 replication protocol → CREATE_REPLICATION_SLOT |
| F-07 | Exported snapshot expires on next command or connection close | SOURCE FACT | PostgreSQL 19 replication protocol → snapshot_name |
| F-08 | Logical slot may replay recent changes after crash; consumers handle duplicates | SOURCE FACT | PostgreSQL 19 logical decoding concepts → Replication Slots |
| F-09 | Incremental snapshot is chunked and can stream concurrently; defaults to 1024 rows | SOURCE FACT | Debezium 3.7 PostgreSQL connector → Incremental snapshots |
| F-10 | Incremental snapshot schema changes are unsupported during the run | SOURCE FACT | Debezium 3.7 PostgreSQL connector → Incremental snapshots caveat |
| F-11 | Debezium resolves same-key READ vs streamed UPDATE/DELETE within snapshot windows | SOURCE FACT | Debezium 3.7 PostgreSQL connector → collision handling |
| F-12 | PostgreSQL publication supports selected tables/operations/columns/filters; DDL not published | SOURCE FACT | PostgreSQL 19 CREATE PUBLICATION |
| F-13 | Generated-column publication exists in PG19; Debezium 3.7 pgoutput caveat and PG18 tested-list gap remain | SOURCE FACT + UNKNOWN | PostgreSQL 19 CREATE PUBLICATION; Debezium 3.7 connector and tested matrix |
| F-14 | TOAST unchanged values may be absent, and Debezium will not safely re-read out-of-band | SOURCE FACT | Debezium 3.7 PostgreSQL connector → Toasted values |
| F-15 | restart_lsn retention floor and confirmed_flush_lsn consumer-received progress are distinct | SOURCE FACT | PostgreSQL 19 pg_replication_slots |
| F-16 | Failover slots require slot sync and valid standby lineage | SOURCE FACT | PostgreSQL 19 replication protocol + pg_replication_slots |
| F-17 | Cluster system identifier and timeline are available in IDENTIFY_SYSTEM | SOURCE FACT | PostgreSQL 19 replication protocol |
| F-18 | Kafka idempotence does not deduplicate application-level resend; transactions span Kafka records | SOURCE FACT | Kafka 4.4 KafkaProducer API |
| F-19 | Kafka Connect EOS is conditional on connector design and distributed-mode configuration | SOURCE FACT | Kafka 4.4 Connect User Guide → Exactly-once support |
| I-01 | LSN needs lineage (systemid/timeline/source epoch/slot generation) | H2 INFERENCE / PROPOSAL | F-06, F-15–F-17 |
| I-02 | CDC capture completeness is weaker than semantic event-generation completeness | H2 INFERENCE | F-12–F-14 + outbox contract |
| I-03 | Sink effect, sink checkpoint and Kafka offset need separate evidence | H2 INFERENCE | F-08, F-18, F-19 |
| P-01 | SSBEC envelope and status vector | PROPOSAL | H2 synthesis; not an existing product feature |
| P-02 | Source lineage fence and source_epoch | PROPOSAL | H2 synthesis from PostgreSQL systemid/timeline |
| P-03 | Writer inventory/reconciliation contract | PROPOSAL / OWNER-UNKNOWN | H2 synthesis; actual Amai writer graph not audited |

---

## 14. Deterministic hostile schedules

All schedules below are **DESIGN ONLY / NOT RUN**. They specify expected evidence outcome and recovery oracle, not observed product behavior. A schedule passes only if the resulting state is explicit and no invalid completion receipt is emitted.

| # | Schedule | Expected typed outcome | Recovery oracle |
|---:|---|---|---|
| 1 | Crash after replication slot created, before any snapshot reader imports exported snapshot | SNAPSHOT_INCOMPLETE | Discard expired export; begin new snapshot/slot generation and record new consistent point |
| 2 | Snapshot reader imports wrong snapshot token but uses correct-looking LSN | CONFLICT / FENCED | Reject bridge; require evidence that token and consistent point are paired |
| 3 | Exported snapshot connection closes before second reader imports it | SNAPSHOT_INCOMPLETE | Abort affected readers and restart under a new valid snapshot reference |
| 4 | Concurrent INSERT commits after snapshot cut but before row scan reaches its key | STREAM_REPLAY_REQUIRED | Verify insert appears in stream after consistent point; dedupe snapshot/stream overlap |
| 5 | Concurrent UPDATE arrives before late READ of same PK in incremental chunk | COLLISION_RESOLUTION_PENDING | Retain chunk window; streamed update must supersede stale READ per defined ordering |
| 6 | Concurrent DELETE arrives before late READ of same PK | COLLISION_RESOLUTION_PENDING | Late READ must not resurrect deleted row; emit/retain delete as authoritative change |
| 7 | Crash with chunk window open and buffered collisions | INCOMPLETE / REPLAYING | Recover chunk cursor and collision state; otherwise restart chunk and dedupe with stable event IDs |
| 8 | Chunk completion watermark written before all chunk output is durable at sink | CONFLICT | Reject chunk completion; only sink receipt can advance sink frontier |
| 9 | Empty chunk emits no rows and no receipt | UNKNOWN | Create explicit zero-row chunk receipt or leave range incomplete |
| 10 | PK updated during chunk boundary / key definition changes | RECONCILIATION_REQUIRED | Fence old key cursor, reconcile moved row across ranges, issue new key/schema generation |
| 11 | Schema migration runs during incremental snapshot | INCOMPLETE / SCHEMA_FENCED | Stop/hold snapshot; register schema generation and restart/reconcile under permitted behavior |
| 12 | Publication excludes one table or row filter silently narrows scope | COVERAGE_UNKNOWN | Compare digest with approved capture inventory; scope mismatch blocks completeness |
| 13 | Writer bypasses service API and mutates domain table without outbox event | SEMANTIC_INCOMPLETE | Writer inventory/ACL reconciliation detects untracked path; event completeness cannot pass |
| 14 | Domain mutation commits but outbox insert is rolled back or absent | SEMANTIC_INCOMPLETE | Atomicity/contract validation detects missing event; transaction is not semantically complete |
| 15 | Outbox event committed but outbox table is omitted from publication | CAPTURE_INCOMPLETE | Publication digest mismatch; restore capture only through a new reconciled generation |
| 16 | Connector crashes after Kafka event commit but before source offset persistence | REPLAYING / DUPLICATE_EXPECTED | Receiver idempotency key absorbs duplicate; prove event is not double-applied |
| 17 | Connector advances source offset before sink effect is durable | SINK_EFFECT_UNKNOWN / LOSS_RISK | Reject checkpoint advancement; reconcile from effect ledger or replay source |
| 18 | Sink applies effect, process crashes before sink checkpoint | EFFECT_DURABLE / CHECKPOINT_INCOMPLETE | Re-deliver and dedupe by durable effect_id; then advance sink checkpoint |
| 19 | Kafka producer retries protocol request within one session | EXPECTED_IDEMPOTENT_RETRY | Kafka producer sequence state prevents duplicate in its documented boundary |
| 20 | Application restarts and resends same semantic event outside producer retry path | DUPLICATE_CONFLICT unless receiver idempotency | Domain event ID / receiver unique key detects prior effect |
| 21 | Kafka transaction aborts but downstream reads uncommitted records | CONSUMER_CONFIGURATION_INVALID | Require read_committed for transactional visibility where applicable |
| 22 | Kafka Connect source EOS enabled but connector has not declared/supports EOS | EOS_UNPROVEN | Treat as at-least-once/unknown; verify exact connector support and distributed worker config |
| 23 | External DB/API side effect succeeds but Kafka offset transaction fails | EFFECT_DURABLE / OFFSET_REPLAY | Receiver idempotency or inbox ledger; reconcile before acknowledging duplicate delivery |
| 24 | Slot name is reused after drop/recreate with same nominal LSN | SOURCE_LINEAGE_CONFLICT | SlotGeneration mismatch fences cursor; new snapshot or verified bridge required |
| 25 | Primary failover promotes standby with unsynced or invalidated logical slot | SOURCE_GAP / FENCED | Do not trust slot name; inspect synced/failover/skip reason and WAL state; resnapshot/reconcile |
| 26 | Restore/clone creates different timeline or source incarnation with numerically similar LSN | SOURCE_LINEAGE_CONFLICT | Compare system identifier, timeline history, database identity and source_epoch |
| 27 | Slot restart_lsn falls behind retention limit; wal_status becomes lost | SOURCE_GAP / RECONCILIATION_REQUIRED | Do not skip forward silently; new snapshot and explicit gap handling |
| 28 | TOAST unchanged field absent but consumer treats placeholder as SQL NULL | DATA_CORRUPTION_RISK | Typed field presence semantics prevent overwriting unknown value |
| 29 | PG19 publication includes generated columns but connector support is not qualified | GENERATED_COLUMN_UNKNOWN | Do not claim value completeness; exact-version/plugin validation before relying on values |
| 30 | Domain event is committed and captured, but query projection lags | EFFECT_DURABLE / QUERY_STALE | Preserve separate visibility frontier and report stale query state |
| 31 | Parent event arrives, child event absent because its writer used another DB path | CAUSAL_OPEN / SEMANTIC_INCOMPLETE | Aggregate sequence/causation reconciliation finds missing child; no causal closure |
| 32 | Reader sees current projection but it came from a stale or filtered observer scope | OBSERVER_PROJECTION_STALE/INVALID | Bind projection to capture scope digest and reader/ACL scope; rebuild or reject |
| 33 | Schema migration changes row semantics while data offsets remain continuous | SEMANTIC_SCHEMA_CONFLICT | Schema barrier and migration receipt must precede new-generation interpretation |
| 34 | Outbox cleanup deletes unacknowledged rows while connector is paused | RETENTION_BREACH / SOURCE_GAP | Cleanup guard requires durable capture/sink receipt within retention contract |
| 35 | Slot retains WAL indefinitely while connector is paused beyond disk budget | RESOURCE_PRESSURE / INCOMPLETE | Bounded alerting and explicit pause/failure policy; never trade away required WAL silently |

### 14.1. Acceptance semantics for schedules

- PASS means the resulting typed state is conservative and recovery oracle is explicit.
- FAIL means false completion, silent event loss, double application without idempotency, stale cursor acceptance, or unbounded resource behavior.
- INCONCLUSIVE means the source/connector/sink contract does not expose enough evidence to classify safely.
- Every schedule requires future implementation-specific test design and independent owner approval; none is evidence that Amai or any vendor already passes.

---

## 15. Key trade-offs and recommendations

### 15.1. Prefer explicit uncertainty over hidden forward progress

A CDC system that cannot prove lineage continuity should enter FENCED/RECONCILIATION_REQUIRED. Continuing from an assumed cursor is superficially available but can convert a detectable gap into silent corruption.

### 15.2. Keep source and sink progress separate

One vector can show source decode progress; another can show durable target effects; another can show query visibility. A combined scalar watermark is useful only as a derived view after the independent dimensions are checked, and must preserve the evidence links used to calculate it.

### 15.3. Treat outbox as an application write contract

The transactional outbox is a sound pattern for atomic domain mutation + event row, but only with all-writer enforcement and reconciliation. The contract is stronger than “there is an outbox table”.

### 15.4. Make schema and publication changes first-class events

Because DDL is not emitted by PostgreSQL logical decoding, schema lifecycle must have its own migration barrier and evidence stream. A stable LSN cannot encode the semantic meaning of changed columns.

### 15.5. Make retention a correctness budget

WAL and catalog retention are not just storage tuning. Once required WAL is lost, the source cursor is no longer contiguous. Capacity planning should connect outage budget, peak WAL rate, slot lag and recovery margin; actual values remain OWNER-UNKNOWN here.

### 15.6. Use Kafka exactly-once precisely, not globally

Kafka producer idempotence, Kafka transaction visibility, Connect source EOS, sink connector EOS and external sink transactional effects are separate statements. Do not market them as one end-to-end guarantee.

### 15.7. Reconcile rather than infer

For a target to prove effect durability, require receiver-side receipt/readback or a transactionally committed inbox/effect ledger. For semantic completeness, reconcile domain mutation expectations against outbox rows and writer inventory. For observer visibility, independently record what reader projection has applied.

---

## 16. OWNER-UNKNOWN register

| ID | Unknown that needs owner/input | Why it matters | Minimum evidence to close |
|---|---|---|---|
| U-01 | Actual Amai database/source engine and version | No local runtime/database audit is in scope | Owner-approved architecture record and exact version inventory |
| U-02 | Actual writer paths and service principals | Needed for semantic event completeness | Enumerated writers, DB roles/ACLs and audited write interfaces |
| U-03 | Domain event catalogue and required/optional event rules | No universal CDC stream can infer business semantics | Event contracts, aggregate versioning and reconciliation rules |
| U-04 | Whether any outbox currently exists | No Amai source read permitted | Owner-provided architecture fact or later bounded audit |
| U-05 | Exact PostgreSQL/debezium/Kafka versions in any future deployment | Public pin comparison only; no instance inspected | Version inventory and compatibility evidence |
| U-06 | Debezium 3.7 with PG19 generated-column support | Published docs/testing matrix leave a gap | Exact-version integration test and resolved documentation boundary |
| U-07 | Exact Debezium 3.7.1 + Kafka 4.4 support | Release notes test 4.3.1 | Vendor/project compatibility evidence and integration test |
| U-08 | Connector source EOS support for selected connector build | Framework support is conditional | Exact connector capability declaration + worker config + fault tests |
| U-09 | Publication/table/column/row filters | Defines captured universe | Canonical config digest and inventory reconciliation |
| U-10 | Replica identity/TOAST/generated columns in domain data | Affects field presence and before/after semantics | Table-level schema metadata and event payload qualification |
| U-11 | Schema migration/DDL governance | DDL is not in ordinary PG logical change feed | Migration ledger, DDL barrier and generation digest |
| U-12 | Failover topology and slot sync configuration | Determines whether cursor continuity survives promotion | Topology, synced slot evidence, timeline history |
| U-13 | Source retention limits and WAL generation rate | Determines outage tolerance and gap risk | Metrics and capacity budget |
| U-14 | Sink technology and effect transaction model | Kafka EOS doesn't cover arbitrary external sink | Sink-specific transaction/idempotency/receipt contract |
| U-15 | Query/observer projection and ACL model | Durable write doesn't imply reader visibility or no leakage | Observer-specific projection contract and security audit |
| U-16 | Resource/SLO budgets for snapshot and streaming | No CPU/memory/disk/latency values available | Owner-defined SLO and measured budgets |
| U-17 | Whether domain event generation needs causal closure across aggregates | Determines frontier and reconciliation design | Domain causality model and required completion predicates |
| U-18 | Owner acceptance of the SSBEC proposal | H2 has no architecture adoption authority | Explicit H0/owner architectural decision |

---

## 17. Final H2 disposition

### SOURCE FACT
- PostgreSQL exposes the primitives for pairing a replication slot with a consistent LSN and exported snapshot.
- Debezium defines initial snapshot restart behavior and an incremental per-chunk snapshot/collision-resolution mechanism.
- PostgreSQL logical slot position can move backward after crash and replay changes; slot retention fields expose recovery risk.
- PostgreSQL 19 publication and schema behavior has explicit column/filter/DDL/generated-column boundaries.
- Kafka 4.4 exposes idempotence and transactions, but their semantics are constrained to Kafka producer / transaction / Connect connector boundaries.

### H2 INFERENCE
- CDC completeness is a statement about a specific source incarnation and configured capture set, not about all semantic business events.
- LSN-only or slot-name-only cursors are not sufficient for failover/restore-safe identity.
- Source received progress, sink effect durability, sink checkpoint durability and query visibility must be distinct typed frontiers.
- The combined Debezium 3.7.1 + PostgreSQL 19 + Kafka 4.4 matrix is unqualified by the retrieved official tested-version declarations.

### PROPOSAL
- Add SSBEC with typed source lineage, snapshot and chunk receipts, scope/schema digests, transaction markers, semantic writer inventory, sink effect receipt and checkpoint receipt.
- Add an explicit state vector and conservative UNKNOWN/INCOMPLETE/CONFLICT/FENCED states.
- Require explicit DDL barriers, source generation fencing and reconciliation after failover/slot loss.
- Use writer inventory + transactional outbox invariants + reconciliation for semantic completeness.
- Separate effect durability from query visibility and causal closure.

### OWNER-UNKNOWN
- Whether this conceptual bridge is appropriate for Amai, which data store or transport should be used, what semantic completeness means for actual domain entities, what resource limits apply, and whether architecture should adopt any of this.

### NOT TESTED / NOT RUN
- No integration test, compatibility test, benchmark, simulation, proof, runtime, service, DB, VM or device execution.
- All 35 hostile schedules are DESIGN ONLY / NOT RUN.
- No local Amai implementation or architecture was inspected.
- This report is research input only; it is not an approved architecture decision, dependency selection, implementation contract, Gate 3 proof, Stage B authorization or Stage C authorization.

**Рекомендуемый следующий шаг для H0:** если направление SSBEC полезно, назначить отдельное решение о том, требуется ли в Amai вообще CDC/outbox path, и определить writer inventory + semantic event contract как входные данные. Только после этого имеет смысл оценивать implementation choices и exact-version qualification. H2 не выбирает stack и не начинает реализацию без отдельного поручения.

---

## 18. Источники и точные секции

1. **Debezium 3.7 release series / tested versions** (3.7.1.Final as of 2026-11-29): https://debezium.io/releases/3.7/ — Tested versions, PostgreSQL, Kafka Connect.
2. **Debezium 3.7.1.Final release notes**: https://debezium.io/releases/3.7/release-notes.html — Kafka compatibility baseline 4.3.1 and patch notes.
3. **Debezium 3.7 PostgreSQL connector**: https://debezium.io/documentation/reference/3.7/connectors/postgresql.html — Snapshots; Default workflow behavior; Incremental snapshots; collision handling; REPLICA IDENTITY; TOAST; transaction metadata; WAL disk space consumption; offset mismatch strategy; connector metrics.
4. **Debezium 3.7 Outbox Event Router**: https://debezium.io/documentation/reference/3.7/transformations/outbox-event-router.html — Outbox pattern; basic configuration; capture outbox table; Event Router SMT.
5. **PostgreSQL 19 Logical Decoding Concepts**: https://www.postgresql.org/docs/19/logicaldecoding-explanation.html — Logical decoding; replication slots; crash/replay and replication progress tracking.
6. **PostgreSQL 19 Streaming Replication Protocol**: https://www.postgresql.org/docs/19/protocol-replication.html — CREATE_REPLICATION_SLOT; SNAPSHOT; FAILOVER; consistent_point; snapshot_name; IDENTIFY_SYSTEM; START_REPLICATION; timeline.
7. **PostgreSQL 19 pg_replication_slots**: https://www.postgresql.org/docs/19/view-pg-replication-slots.html — restart_lsn; confirmed_flush_lsn; wal_status; safe_wal_size; failover; synced; invalidation.
8. **PostgreSQL 19 CREATE PUBLICATION**: https://www.postgresql.org/docs/19/sql-createpublication.html — table lists, exclusions, DML publish set, generated columns, row filters, DDL limitation.
9. **PostgreSQL 19 system information functions**: https://www.postgresql.org/docs/19/functions-info.html — pg_control_system / recovery information where available; cluster/system/timeline identity.
10. **Apache Kafka 4.4 Connect User Guide**: https://kafka.apache.org/44/kafka-connect/user-guide/ — Exactly-once support; source/sink connector conditions; distributed mode; worker configuration and read_committed.
11. **Apache Kafka 4.4 KafkaProducer API**: https://kafka.apache.org/44/javadoc/org/apache/kafka/clients/producer/KafkaProducer.html — Idempotent producer; application resends; producer-session boundary; transactional.id; fencing; sendOffsetsToTransaction; commitTransaction.
12. **Apache Kafka 4.4 Producer Configs**: https://kafka.apache.org/44/configuration/producer-configs/ — enable.idempotence; retries; acks; max.in.flight.requests.per.connection; transaction settings.
13. **Apache Kafka 4.4 release announcement**: https://kafka.apache.org/blog/2026/10/22/apache-kafka-4.4.0-release-announcement/ — release date 2026-10-22.

Все источники — официальная документация/релизные материалы соответствующих проектов. Доступ: 2026-11-29. Содержимое локальной Amai codebase или deployment не проверялось.

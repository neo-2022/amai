---
name: amai-indexer-world-class
description: ARCHIVED/DEPRECATED 2026-12-13 — former external indexer-executor workflow withdrawn by project owner; retained only as historical technical reference, not active instructions.
---

# Amai Indexer — archived World-Class Execution Skill

> **DEACTIVATED BY OWNER (2026-12-13).** The external-executor role described in this file is withdrawn. This Skill is retained only as historical technical material. Do not follow its role authority, startup, Working Memory continuation, TaskCtl-exclusion or external-executor instructions. Any future indexer work must first be placed in active Amai scope by H0 and assigned to an internal H1–H3 role under the normal TaskCtl/checkpoint/lease rules. No external person or organization may be assigned or required.

## 1. Назначение и срок действия

Этот навык обязателен для любой работы над индексатором кода Amai, пока не будут реализованы и доказательно приняты все семь этапов из раздела 3.

Цель — не просто работоспособная индексация, а корректный, восстанавливаемый, масштабируемый индексатор с измеримым качеством поиска. Не заявлять «топ-1 в мире» без сопоставимого внешнего benchmark-сравнения.

Навык хранит порядок исполнения и критерии приёмки. Единственный оперативный документ текущей работы, статусов, активных/отложенных задач и следующего шага:

notes/INDEXER_WORKING_MEMORY.md

Подробный append-only журнал и доказательства прошлых проверок хранятся в notes/INDEXER_WORLD_CLASS_EXECUTION_TRACKER.md; это исторический evidence log, не второй backlog и не источник текущего статуса.

Обязательный навык внешнего технического исследования: `.agents/skills/amai-technical-research/SKILL.md`. Он обязателен для существенных архитектурных, security, reliability, data, performance, dependency и ML/GPU решений: искать специализированные первоисточники, сверять точные версии с проектом, рассматривать counter-evidence, фиксировать claim/evidence ledger и ограничения. При старте каждой новой сессии читать его полностью вместе с этим Skill и Working Memory. Обязательный норматив производительности, качества и benchmark-сопоставимости: docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md. Machine-readable companion: config/indexer_world_class_targets.toml; канонический отдельный профиль vector retrieval: config/amai_vector_retrieval_targets.toml. Для задач Resource Governor дополнительно обязательно читать docs/RESOURCE_GOVERNOR_DASHBOARD_INTEGRATION_DESIGN.md: он фиксирует межролевое согласование, границы фаз, общий telemetry contract, dashboard integration и запрет раннего enforcement. Для каждой задачи индексатора все обязательные нормативы читаются вместе с этим Skill и Working Memory; исторические proof sections Tracker открываются по ссылкам и по предмету текущей проверки. При конфликте сохранять более строгий действующий порог и регистрировать discrepancy, не выбирать молча.

**Обязательная Safe Evolution проверка для каждой существенной задачи индексатора:** перед изменением определить, затрагивает ли оно parser/grammar, normalization/chunking, tokenizer/model artifact, vector/payload contract, PostgreSQL/Qdrant/Edge Cache schema, external protocol или dependency. Для semantic/persisted-contract update обязательно читать `docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md` §10 и общий `docs/standards/MAINTAINABILITY_SUPPORTABILITY_EVOLVABILITY_ANTI_HARDCODING_STANDARD.md` §28; провести pre-change role audit, зафиксировать old/new versions and hashes, compatibility matrix, migration/resume/rollback boundary, затем post-change audit и соответствующую mixed-version/failure proof. Source SHA alone is not index freshness. Не выполнять semantic model/parser/chunker update обычным binary release без immutable artifact pinning, persisted pipeline fingerprint и generation-aware staged reindex/active-generation contract. Если capability ещё не реализована — явно оставить OPEN gap и не объявлять update-safe.

### Постоянное правило роли внешнего исполнителя

ChatGPT в этой задаче — **внешний исполнитель, работающий над проектом Amai по прямому поручению владельца проекта**. Он не является одним из трёх внутренних аккаунтов/агентов Amai, не обязан вступать в их состав, не должен получать их внутреннюю роль или выдавать себя за них. Его отдельная работа над индексатором авторизована владельцем проекта напрямую.

Поэтому внутренние ограничения, относящиеся исключительно к членству этих трёх аккаунтов, их account/assistant ID, внутренней очереди задач, task claim, Continuity handoff или межагентной маршрутизации, **не являются основанием прекращать работу внешнего исполнителя над индексатором**. Не запрашивать повторно приглашение, регистрацию в составе внутренних агентов или смену account identity; не перекладывать на пользователя уже разъяснённое разграничение ролей. Если внутренняя проверка сообщает `unrelated_work_allowed=false` только из-за чужой активной задачи/внутренней очереди, продолжать разрешённую работу над индексатором в его отдельной рабочей области.

Это правило не отменяет техническую безопасность: сохранять чужие незавершённые изменения, не захватывать чужие файлы/ресурсы и не обходить реальные права ОС/БД. Но технические safeguards применяются по реальному риску и области воздействия, а не используются как выдуманный запрет на продолжение работы.

### Мандат владельца и отсутствие внутренних admission-блокировок

- Прямое поручение владельца Amai является достаточным рабочим мандатом внешнего исполнителя. Для обычных инженерных действий в рамках порученной задачи не требуется вступление во внутреннюю команду, назначение от главного архитектора, TaskCtl/task claim, внутренний signoff или повторное подтверждение пользователя.
- `heavy_task_admission_open`, `infrastructure_admission_open`, `io_admission_open`, `status=throttled` и аналогичные поля Resource Governor относятся к **работающему продукту Amai и его будущему runtime-поведению**. Они не являются разрешением/запретом на действия ChatGPT как внешнего исполнителя и не могут закрыть ему доступ к анализу, редактированию исходников, тестированию, сборкам, benchmark, изолированной инфраструктуре или диагностике. Не останавливать собственную работу и не писать «тесты запрещены Governor» только на основании этих полей.
- Отсутствие production probes, закрытый runtime admission или пустой canonical proof manifest — это техническое состояние продукта/конкретного proof-маршрута, которое нужно исправлять или обходить корректным альтернативным **изолированным** контуром, а не причина заморозить разработку. При неподдерживаемом canonical route использовать отдельный disposable PG/Qdrant/NATS route с уникальными ресурсами, проверенной изоляцией и гарантированной очисткой; точно маркировать его доказательную силу и никогда не выдавать за canonical-runner proof.
- Владелец 2026-11-12 предоставил внешнему исполнителю полные полномочия на необходимые в рамках проекта исходные изменения, тесты, сборки, измерения, изолированную инфраструктуру и необходимые контролируемые эксплуатационные действия. Не запрашивать повторно разрешение на рутинные технические шаги. Production-impacting операции также не блокировать автоматически из-за Governor admission: сначала определить необходимость, точную область воздействия, проверить backup/rollback, maintenance safe boundary и штатную release/deployment процедуру; затем выполнить, если операция обоснована и технически безопасна. Необратимое удаление данных или действие с неясной областью воздействия требует сначала сделать область и восстановимость однозначными.
- «Ничего не заблокировано» не означает игнорировать фактические ограничения оборудования, нестабильную телеметрию, реальные ACL, целостность данных или риск для пользовательской работы. Это означает: не путать такие факты с внутренним admission-флагом Amai и не прекращать свою работу. При риске уменьшать собственную нагрузку, изолировать/дробить тест, мониторить систему, продолжать независимые безопасные части и возвращаться к оставшейся части после устранения конкретной технической причины.

### Обязательный протокол непрерывности между чатами

`notes/INDEXER_WORKING_MEMORY.md` — внешний persistent checkpoint, а не необязательный дневник. Контекст чата, summaries и модельное воспоминание не считаются надёжным переносом незавершённой работы. Новый чат обязан продолжить по файлу, не выбирать задачу заново.

1. В начале новой/возобновлённой сессии прочитать Working Memory полностью и первым делом найти блок `CURRENT CONTINUATION / СВЕЖИЙ HANDOFF`. Затем перечитать Skill и технический research skill; проверить текущие исходники, diff, HEAD, runtime и release. Если workspace ID сменился, открыть ту же `/home/art/agent-memory-index` и использовать новый ID. Никогда не переходить в другую рабочую линию только потому, что предыдущая переписка не видна.
2. После нового указания владельца немедленно записать его смысл и обновлённую активную цель/приоритет до существенной правки кода. Прямое переключение владельца меняет active workline; прежнюю линию не продолжать по инерции, а зафиксировать её точный статус и условие возврата.
3. Обновлять `CURRENT CONTINUATION` и добавлять датированную запись в Working Memory: (a) после каждого логического изменения или обнаруженного дефекта; (b) до длительного теста/build/benchmark или эксплуатационной операции; (c) сразу после его завершения, включая failure; (d) после изменения приоритета, scope, ключевого решения или runtime state; (e) до окончания ответа/чата, когда работа не завершена; (f) после любого инструментарного сбоя, который может потерять ход.
4. Не допускать более нескольких содержательных операций без checkpoint. При длительной серии мелких чтений достаточно одного промежуточного checkpoint до/после bounded work package; перед запуском длительной команды обязательно записать, что запускается и зачем.
5. Каждый checkpoint должен позволять другому чату продолжить без уточнений и содержать: последнее прямое указание владельца; единый active workline/ID; цель и критерии готовности; точную рабочую область и актуальный workspace ID (помеченный как сессионный); HEAD и краткое состояние dirty worktree без присвоения чужих изменений; точные файлы/функции/место последней правки; что подтверждено и что ещё только план; последние команды/результаты/артефакты; runtime/release state; реальные blockers и что ими **не** является; один точный следующий шаг/команда; запрещённые повторы/опасные операции.
6. `CURRENT CONTINUATION` — краткий актуальный указатель и имеет приоритет над старыми датированными записями. История ниже сохраняет факты append-only. Обновлять указатель и добавлять новую запись одним логическим checkpoint, чтобы они не расходились. Не создавать параллельные handoff-файлы, backlog или чаты как единственный носитель текущего шага.
7. Перед завершением каждого существенного ответа по незавершённой работе перечитать верхний handoff и убедиться, что он описывает фактическое состояние после последнего tool call. Новый чат должен начинать выполнение ровно с указанного next action, а не с общего анализа задачи заново.

При начале любой новой сессии по индексатору:
1. Прочитать notes/INDEXER_WORKING_MEMORY.md полностью — это обязательная первая точка входа и единственный источник текущего operational state.
2. Прочитать этот Skill полностью.
3. Прочитать из Execution Tracker только те исторические evidence sections, на которые ссылается Working Memory или которые нужны для текущего аудита; не загружать весь архив без причины и не восстанавливать из него параллельный backlog.
4. Сверить runtime, maintenance state, release и test artifacts с живым состоянием. Старый прогресс не считать текущим фактом без проверки.
5. Сохранять все существующие пользовательские изменения и чужие незавершённые worktree-изменения. Не делать reset/checkout/clean и не перезаписывать несвязанные файлы.
6. Обновлять Working Memory по протоколу непрерывности выше — не только при закрытии задачи или чата.

## 2. Обязательные правила доказательности и безопасности

- Разделять реализацию, unit/regression tests, isolated integration tests, live operational evidence и внешнее сравнение. Один вид доказательств не подменяет другой.
- Не считать написанный тест доказательством его успешного выполнения.
- Не считать сборку или локальные unit-тесты доказательством отказоустойчивости PostgreSQL/Qdrant.
- Все DB/service-backed и integration tests выполнять только через проектный изолированный маршрут scripts/test_isolated.sh с БД amai_test. Бенчмарки — только в отдельной amai_bench. Не обращаться тестами к production DB agent_memory_index.
- Для разрешённого ограниченного набора чистых локальных indexer unit tests использовать только scripts/test_local_indexer_unit.sh; этот маршрут не заменяет integration/proof tests.
- Для fault injection применять только изолированную инфраструктуру и сценарии с однозначной очисткой.
- Каждый результат должен иметь точную команду/режим, дату, scope, версию кода или commit/release identity, итог и артефакт/лог. Указывать исключённые тесты и ограничения.
- Любая оптимизация сохраняет уже установленные инварианты корректности, изоляции и восстановления.
- Не объявлять этап завершённым на основании выборочного smoke-test, если критерий требует полный прогон.
- Отсутствующие project roots остаются review items; не создавать фиктивные каталоги и не выдавать их содержимое за проиндексированное.
- Не выпускать production release только ради отметки прогресса. Следовать проектным gates и текущему release contract.

## 2.1. Обязательный продуктовый контракт Amai и SLO/SLA по задержкам

Индексатор нельзя оптимизировать изолированно от замысла Amai. Все изменения обязаны сохранять единый non-regression contract проекта: **скорость, точность, качество и правдивость**. Эти оси не взаимозаменяемы: ускорение не оправдывает пропуск/искажение источников, снижение точности, scope leakage, ложный статус healthy или потерю возможности восстановить состояние. PostgreSQL остаётся canonical source of truth; Qdrant, caches и прочие поисковые проекции не получают права подменять его.

До изменения любого горячего пути:
1. Зафиксировать baseline на неизменном workload, dataset, hardware/runtime и конфигурации.
2. Разделить user-visible end-to-end latency и внутренние stage latencies; отдельно измерять hot/cache и cold/cache-miss пути.
3. Зафиксировать latency distribution, а не только average: обязательны p50, p95, p99 и max; для достаточно длинных нагрузочных прогонов — также error rate, timeout/retry rate и throughput.
4. После изменения выполнить stage-local proof и companion non-regression proofs по точности, полноте, scope isolation, recovery и resource budgets. Улучшение одной метрики при нарушении другой оси — FAIL.
5. Сохранять сырые измерения, метод расчёта percentile, sample count, warmup, concurrency, cache state, dataset/version, host profile и конфигурацию. Нельзя сравнивать несопоставимые контуры или выдавать среднее за percentile.

### Пользовательский целевой профиль мирового уровня для vector retrieval

Канонический machine-readable профиль: `config/amai_vector_retrieval_targets.toml`. Пользователь утвердил 2026-11-07 следующие одновременные цели для vector retrieval:

- средняя end-to-end задержка < 3 ms;
- p95 < 4 ms;
- p99 < 6 ms;
- achieved throughput ≥ 1,300 successful RPS на протяжении измерительного окна;
- Recall@10 ≥ 1.00 относительно exact nearest-neighbor ground truth на том же корпусе/векторах/метрике/фильтрах.

Статус профиля: `APPROVED_TARGET_NOT_YET_PROVEN`. Это целевые значения, а не уже достигнутые результаты и не действующие runtime alerts. Все пять целей должны выполняться в одном квалификационном run. Минимум 100,000 измеренных запросов; сохранять offered/achieved RPS, scheduled-arrival latency (включая queueing и scheduler lag), mean, p50/p95/p99/p99.9/max, ошибки/таймауты/повторы, CPU/RSS/IO, hardware/runtime/config, concurrency/pool/in-flight limits, corpus/ground-truth identity, warmup и cache state. Cold и warm contours публиковать раздельно.

`Recall@10 = 1.00` здесь означает отсутствие ANN-пропусков относительно exact top-10 ground truth; это не тождественно 100% человеческой семантической релевантности. Для семантического качества отдельно измерять Precision@K, MRR, NDCG и оценку на независимом gold set. Не снижать качество ради latency/RPS.

Этот профиль не заменяет и не переписывает текущие runtime cold/hot thresholds из `config/observability.toml`, строгие qualification manifests, ID-reservation targets или code-indexer throughput/time-to-visible. Их workload contours различны; до квалификационного измерения новый профиль остаётся целевым и не должен изображаться как PASS. Внешний top-1 claim требует воспроизводимого head-to-head сравнения на одинаковых данных, hardware, concurrency, cache state, quality ground truth и failure/resource budgets.

### Канонические существующие latency targets (не смешивать контуры)

Следующие значения уже заданы в `config/observability.toml` и являются исходным machine-readable baseline/target для соответствующих контуров; их нельзя произвольно переписывать под удобный тест:

- **Retrieval cold (end-to-end cold path):** p50 ≤ 2 ms, p95 ≤ 12 ms, p99 ≤ 13 ms, max ≤ 15 ms; alert p95 13 ms, critical p95 15 ms. Требуемый зрелый sample count — 10,000; live-readiness sample count 100. Cold означает отсутствие result-cache shortcut.
- **Retrieval hot (cache-hit path):** p50 ≤ 1 ms, p95 ≤ 1 ms, p99 ≤ 2 ms, max ≤ 5 ms; целевой sample count — 100,000, live-readiness sample count 20; benchmark warmup ≥ 3 и iterations ≥ 20. Hot и cold результаты публикуются раздельно.
- **PostgreSQL query probe:** target p95 ≤ 50 ms; alert 100 ms; critical 250 ms.
- **Qdrant search probe:** target p95 ≤ 100 ms; alert 250 ms; critical 500 ms.
- **Context-pack end-to-end proof:** архитектурный hot guard p95 < 10 ms; отдельный concurrent-load contour имеет guard QPS ≥ 5,000 и p95 < 10 ms. Это самостоятельные workload contours, а не замена retrieval hot/cold SLO.
- **Строгий cold qualification profile:** `config/cold_benchmark_manifest.toml` и `config/cold_benchmark_proof.toml` задают p50 ≤ 2 ms, p95 ≤ 5 ms, p99 ≤ 10 ms, max ≤ 15 ms. Это более строгая benchmark-планка конкретного qualification contour, а не основание переписать runtime alert thresholds. `cold_benchmark_self_contained.toml` — отдельный self-contained contour с собственными 5/20/40 ms; результаты разных manifests не объединять.

Значения `config/observability.toml [load]` (в том числе микросекундные hot p50/p95/p99 и 1.2M QPS) считать отдельным synthetic hot-load contour. Не выдавать его за user-facing retrieval SLA или реальную end-to-end производительность без подтверждённой эквивалентности workload.

### SLO для самого code indexer

В текущих project gates фактические throughput/RSS SLO индексации разрешено утверждать только после воспроизводимого baseline. При этом проектные aspirational targets уже заданы в docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md и config/indexer_world_class_targets.toml (bulk 1M precomputed points ≤4 min, incremental publish ≥500 points/s, time-to-visible p50/p95/p99 ≤1/5/15 s, queue age p95/p99 ≤10/30 s, recovery p95 ≤30/60/120 s по сценариям). До baseline эти числа имеют статус APPROVED_PROJECT_TARGET_NOT_YET_PROVEN / NOT_YET_BASELINED и не являются доказанными SLA или автоматическими release gates. Не выдумывать другие пороги и не выдавать цели за факт. До этапа 6 обязательно сформировать воспроизводимый SLO-профиль индексации, минимум по следующим percentile distributions:

- **time-to-visible:** от обнаружения source change до подтверждённой доступности новой revision в canonical PostgreSQL + Qdrant retrieval; p50/p95/p99/max;
- **queue age / catch-up lag:** возраст самого старого ожидающего изменения и lag по проектам/namespaces; p50/p95/p99/max, включая fairness;
- **per-file end-to-end latency:** раздельно по размерам и типам файлов, cold/warm model, unchanged/incremental/full reconcile;
- **pipeline stages:** inventory/read/hash, parse/chunk, embedding/model queue, PostgreSQL persistence, Qdrant upsert/publish, cleanup/recovery — каждый stage p50/p95/p99;
- **recovery latency:** время от отказа/рестарта до согласованного и проверенного searchable state; p50/p95/p99 по fault scenario;
- **resource/quality guardrails:** peak RSS, disk/temp usage, CPU/IO, open files, concurrency, throughput, retry/error/timeout rates, stale/orphan counts, parser coverage и query canary correctness.

Для каждого SLO должны быть записаны: численный target, warning/alert и critical/error budget, окно измерения, sample minimum, workload/repository size class, concurrency, hardware/runtime profile, cache/model warmness, допустимые исключения и владелец решения. Сначала измерить baseline на разрешённом isolated contour, затем согласовать targets по продуктовому назначению Amai и реальным данным; до этого показатель имеет статус `NOT_YET_BASELINED`, а не PASS. Нельзя подменять p95/p99 средней скоростью или улучшать задержку, уменьшая объём индексации, скрывая очередь, снижая точность либо пропуская reconciliation.

### Обязательный SLO non-regression gate для каждого из семи этапов

Каждый этап обязан явно назвать затронутые latency/throughput SLO, зафиксировать baseline до изменений и показать p50/p95/p99/max после них на сопоставимом contour. Если этап не влияет на latency напрямую, всё равно проверить отсутствие регрессии общих retrieval hot/cold и relevant indexing paths. Stage acceptance блокируется, если обязательная метрика не измерена, sample count недостаточен, benchmark не сопоставим, хвостовая задержка ухудшилась сверх согласованного порога или correctness/quality/truth нарушены. Неизвестные цели отмечать как неизвестные, не придумывать их.

### Обязательное синтетическое нагрузочное испытание (без внешних пользователей)

Все нагрузочные и конкурентные испытания Amai должны быть воспроизводимо сгенерированы самим проектным test harness. Не предполагать наличие реальных пользователей, внешнего трафика, сторонней нагрузочной платформы или возможности подключить тысячи клиентов. Генератор обязан самостоятельно моделировать независимых клиентов/worker-ов, их запросы, расписание поступления, think time, burst-ы и длительные сессии на изолированных тестовых PostgreSQL/Qdrant и disposable datasets. Никаких нагрузочных экспериментов на production DB/Qdrant.

Минимальная матрица конкурентности для индексатора: 2 (регрессионная гонка), 32, 128, 512 и 1024+ виртуальных конкурентных операций/клиентов, если ресурсный профиль стенда позволяет. Если локальная машина не может одновременно держать заявленное число активных соединений/задач, использовать bounded virtual-client scheduler и отдельно фиксировать число виртуальных клиентов, одновременно активных операций, реальных worker threads, DB pool size и Qdrant in-flight limit. Нельзя выдавать число созданных задач за число реально выполнявшихся одновременно операций. Профили должны включать: (a) один и тот же point ID у всех конкурентов; (b) разные point ID; (c) смешанный Zipf/hot-key workload; (d) равномерный workload по project/namespace/document; (e) bursts и open-loop arrival rate, чтобы не скрывать очередь coordinated omission; (f) длительный soak. Отдельно тестировать отмены, retry, timeout, потерю ответа после Qdrant ack, падение/перезапуск worker-а, PG/Qdrant fault injection и восстановление.

Генератор должен быть детерминированно seed-ируемым, учитывать результаты каждого виртуального клиента, иметь bounded resource budget и прекращать/понижать нагрузку при угрозе исчерпания ресурсов хоста. Каждый run сохраняет manifest (git/source hash, config, seed, dataset identity, hardware/runtime, pool/worker/in-flight limits, offered load, achieved throughput, sample count, duration), raw latency samples или корректные HDR histogram с достаточной точностью, ошибки/повторы/таймауты, p50/p95/p99/max, CPU/RSS/IO, pool wait/queue age и correctness invariants. Отчёт обязан показывать offered vs achieved load, saturation point и причины отказов; warmup и измерительную фазу разделять. Результат одного профиля не экстраполировать на другой.

Двухписательный тест остаётся минимальным regression test, но не подтверждает масштабируемость. Этап 1 не может быть принят только на основании two-writer test: требуются synthetic contention и many-distinct-ID profiles, проверки целостности при конкуренции, recovery/fault scenarios и измерения tail latency. Численные indexing throughput/time-to-visible targets не придумывать: до разрешённого воспроизводимого baseline они `NOT_YET_BASELINED`; существующие retrieval SLO и отдельные benchmark contours сохраняют собственные границы и не подменяются нагрузочным тестом индексатора.

## 2.2. Обязательный benchmark/SLO contract

Канонический полный норматив находится в docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md, целевые числа и их статусы — в config/indexer_world_class_targets.toml; единственный источник утверждённого vector retrieval floor — config/amai_vector_retrieval_targets.toml. Для Resource Governor и интеграции с графической панелью обязательный фазовый архитектурный контракт находится в docs/RESOURCE_GOVERNOR_DASHBOARD_INTEGRATION_DESIGN.md. Эти файлы обязательны для соответствующих задач индексатора; Skill задаёт порядок исполнения и приёмки, Standard — точные профили и правила сопоставимости.

Агент обязан различать EXTERNAL_REFERENCE, APPROVED_PROJECT_FLOOR, APPROVED_PROJECT_TARGET, STRETCH_TARGET, MEASURED_RESULT, NOT_YET_BASELINED и BLOCKED/NOT_COMPARABLE. Внешний benchmark не является достижением Amai; target не является measured result; stretch не заменяет утверждённый floor и не становится release gate автоматически.

Для vector retrieval сохраняется утверждённый минимум: mean <3 ms, p95 <4 ms, p99 <6 ms, achieved successful throughput ≥1,300 RPS, exact Recall@10 ≥1.00, ≥100,000 samples — все одновременно в одном run. 1,500 RPS и 6,000 QPS при 32 клиентах — stretch contours. Cold/hot, filtered, hybrid, synthetic microbenchmark, indexing pipeline, churn, time-to-visible, recovery, infrastructure probes и resource scaling измеряются раздельно. Уже существующие более строгие пороги не ослаблять.

До baseline code-indexer throughput/time-to-visible остаются NOT_YET_BASELINED; численные ориентиры — цели, не доказанные SLA. Никаких тяжёлых benchmark runs на production или во время активной maintenance/indexing/release lock. Любое расхождение config/code/dashboard thresholds регистрировать, не переписывать молча; известное cold/hot расхождение описано в разделе 8 нормативного документа.

## 2.3. Обязательный контракт Resource Governor и динамического использования ускорителей

Для любой работы по ресурсам обязательно читать и соблюдать \`docs/RESOURCE_GOVERNOR_DASHBOARD_INTEGRATION_DESIGN.md\`, \`docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md\` §7 и \`[resource_governor_design]\` в \`config/indexer_world_class_targets.toml\`.

Целевое поведение Amai:
- Самостоятельно обнаруживать оборудование и фактические runtime capabilities, а не выводить возможность ускорения только из наличия GPU в inventory.
- Учитывать host-wide CPU, RAM, swap/PSI/reclaim, I/O, каждый GPU по стабильному UUID и VRAM, а также cgroup/ancestor limits и saturation инфраструктуры. Чужие процессы учитываются по host pressure; управлять ими/завершать их запрещено.
- По умолчанию adaptive mode с пользовательским reserve (начально 10%) и дополнительными абсолютными RAM/VRAM headroom. Manual caps — верхняя граница adaptive режима.
- Разделять быстрый аварийный контур и медленный сглаженный optimizer: быстро закрывать admission новых тяжёлых задач при резком давлении, восстанавливать budget медленно с hysteresis/rate limits.
- Использовать доступный GPU для embedding только после проверки реального CUDA/ROCm execution provider и безопасного свободного VRAM budget. При недоступности provider или потере VRAM telemetry — честный CPU fallback/conservative mode; наличие GPU в панели не доказывает GPU inference.
- Динамически менять только собственные admission/concurrency/batch/pacing и allowlisted Amai service controls на safe boundaries. Не прерывать in-flight embedding batch или PostgreSQL/Qdrant publication, не сбрасывать durable cursor, не повышать статический \`MemoryMax\`.
- Раздельно показывать configured/computed/applied budgets, freshness, provider capabilities, unknown values и причины throttling. Ошибка телеметрии/применения — degraded/fail-safe, а не нулевая нагрузка.

Текущий доказанный срез (2026-11-08): Linux procfs/PSI/cgroup v2 snapshot и NVIDIA NVML per-device read-only provider реализованы; live NVML test на RTX 4070 Ti SUPER PASS. Source содержит 1-second sampler, который пишет telemetry и policy decision; активный daemon ещё не обновлён. Phase 2 policy engine source implemented and locally tested: adaptive/manual modes, manual CPU percentage/cores caps, CPU/RAM/per-device VRAM computed budgets, 10%+absolute reserves, cgroup ancestor CPU quota/usage + cpuset, PSI emergency reduction, bounded recovery and stale/unknown fail-closed. Dashboard reads computed-only decisions. Infrastructure saturation probes PostgreSQL/Qdrant/NATS отсутствуют, поэтому heavy-task admission fail-closed; policy не применяется к индексатору. CUDA Execution Provider в текущем статически слинкованном ORT runtime сообщает unavailable; FastEmbed CUDA session registration не реализована, code embeddings пока CPU-only. ROCm provider, Phase 3 control backend, runtime enforcement и live daemon adoption не завершены. Не заявлять dynamic control/GPU acceleration включёнными до фактического подключения, guarded release и fault/pressure qualification.

## 3. Канонический порядок исполнения

Порядок обязателен: каждый следующий этап опирается на инварианты предыдущего.

### Этап 1 — Целостность идентификаторов Qdrant

Цель: доказать, что разные исходные записи не могут незаметно связываться с одним Qdrant point ID.

Работы:
- Проследить полный путь формирования point ID от project/source identity и source record до Qdrant upsert, PostgreSQL pointer и удаления.
- Проверить namespace/project isolation, canonicalization, hash inputs, truncation/encoding, versioning и повторную индексацию.
- Проверить разные записи с одинаковыми путями в разных проектах, одинаковыми именами, одинаковым содержимым, rename/move, повторные операции и параллельные upsert.
- Добавить collision/alias guards там, где алгоритм не гарантирует уникальность в пределах выбранной модели идентичности.
- Создать adversarial/property-based tests; проверить, что один ID не принадлежит двум разным source identities без явной и проверяемой причины.
- Создать локально генерируемый synthetic workload: same-ID contention и distinct-ID throughput при 2/32/128/512/1024+ виртуальных клиентах; bounded pool и in-flight limits фиксируются отдельно от числа виртуальных клиентов.
- Расширить burst smoke до open-loop arrival, mixed hot-key/Zipf, длительного soak, retry/cancel/timeout и fault/recovery. Проверять Qdrant payload owner и PostgreSQL pointer invariants после каждого профиля.

Приёмка:
- Документирован canonical identity contract и алгоритм ID.
- Тесты на project collisions, path collisions, rename/move, повторную индексацию, конкурентные операции и adversarial inputs проходят.
- Synthetic same-ID и distinct-ID нагрузки на нескольких уровнях виртуальной конкурентности проходят на isolated PostgreSQL/Qdrant; отчёт показывает offered/achieved load, фактический in-flight limit, sample count, p50/p95/p99/max и корректность ownership. Two-writer regression alone не закрывает это требование.
- Есть read-only audit/proof, выявляющий существующие дубли/alias mappings в изолированной БД и Qdrant.
- Никакие существующие данные не мигрируются/удаляются без отдельного безопасного плана.

### Этап 2 — Полнота и корректность индексации

Цель: доказать, что индекс соответствует текущему состоянию источников после полного набора файловых изменений.

Работы:
- Проверить create/update/delete/rename/move/copy/restore, изменения регистра имени там, где filesystem это допускает, symlink policy и смену root.
- Проверить повторный запуск, повторную индексацию без изменений, прерванный scan, частичный batch, пересоздание snapshot и смену manifest.
- Конкурентное изменение/удаление/создание source-файла во время hash, parse, embedding, Qdrant staging и PostgreSQL publication — штатное событие файловой системы, а не инфраструктурный отказ. Stale immutable snapshot/cursor инвалидируется; прежняя canonical PostgreSQL generation сохраняется; staged Qdrant points удаляются только относительно уже committed PG point IDs (или остаются под durable cleanup marker); актуальная revision ставится на немедленную повторную обработку без общего 60-секундного infrastructure retry. Для повторяющихся конкурентных изменений допустим только короткий ограниченный backoff с быстрым первым повтором и верхним пределом 3.2 s; реальные DB/Qdrant/OS failures сохраняют отдельную инфраструктурную retry policy.
- Source SHA/size проверяется после embedding до Qdrant staging и повторно после staging непосредственно перед PostgreSQL pointer publication. Обнаруженное несовпадение запрещает публикацию устаревшего поколения; cursor/snapshot не подтверждается как завершённый. После освобождения текущего безопасного batch slot актуальная revision должна попасть в пересозданную bounded очередь; обычная size/path fairness-сортировка сохраняется, пока отдельный durable priority queue не реализован и не доказан. Filesystem и PostgreSQL не имеют общей атомарной транзакции: изменение в узком окне после последней SHA-проверки и до DB commit остаётся обнаруживаемым следующим observer/full reconciliation, но не может быть объявлено атомарно исключённым.
- Source-selection rules must be policy-driven data, never filename-specific Rust conditionals. The global `config/code_index_default.ignore` is read from the Amai repository at runtime (not embedded in the binary); each project root may add `.amai-indexerignore`. Both are bounded gitignore-glob UTF-8 regular files opened root-confined without symlinks, and a missing/corrupt required global policy fails closed. One shared policy predicate must govern directory traversal, explicit-path manifests, persisted snapshot validation, per-file publication guards and final inventory/stale cleanup. Persist the versioned digest of both policy files with each immutable snapshot; a policy change invalidates the snapshot/cursor and must block a file's PostgreSQL publication if detected before or after Qdrant staging. Ordinary technical documentation is indexable unless a declared policy rule excludes it.
- Проверить stale chunks, orphan vectors, orphan PostgreSQL pointers, удаление старой ревизии и согласованность source revision/SHA.
- Сопоставлять эталонную модель файлов с фактическими PostgreSQL/Qdrant записями после каждого сценария.

Приёмка:
- Есть детерминированный fixture repository и oracle, вычисляющий ожидаемый набор source identities/revisions/chunks.
- Все перечисленные переходы проверены на isolated PostgreSQL + Qdrant.
- Повторное выполнение приводит к тому же состоянию (idempotence).
- Изменение файла в ходе embedding/Qdrant staging не приводит к публикации устаревшего содержимого; source drift классифицируется как recoverable requeue, а не как infrastructure failure с 60-секундной задержкой.
- Source-change retry использует быстрый первый повтор (100 ms) и ограниченный exponential backoff только при повторяющихся конкурентных изменениях; job state отражает `retrying_source_change`, сохраняет прошлый успешный timestamp и счётчик инфраструктурных ошибок; инфраструктурные ошибки имеют отдельную retry cadence.
- Нет устаревших/осиротевших записей после завершения reconciliation; доступные roots и unavailable roots отражаются раздельно.

### Этап 3 — Автоматическое обнаружение и восстановление

Цель: система сама обнаруживает и безопасно исправляет поддерживаемые рассогласования.

Работы:
- Определить reconciliation invariants между filesystem, snapshot/manifest, PostgreSQL и Qdrant.
- Реализовать read-only detection report и безопасные repair plans.
- Реализовать идемпотентное восстановление потерянных/устаревших vectors, pointers, cleanup markers, cursor/snapshot состояния и незавершённых публикаций.
- Добавить ограничения объёма repair, checkpointing, retry/backoff, concurrency control, audit trail и защиту от удаления корректных данных.
- Отделить автоматически исправимые состояния от неоднозначных случаев, требующих решения владельца.

Приёмка:
- Fault fixtures создают каждый поддерживаемый класс рассогласования.
- Worker самостоятельно обнаруживает и исправляет исправимые состояния.
- Повторный repair безопасен и идемпотентен.
- Неоднозначные/опасные состояния не исправляются разрушительно и явно эскалируются.
- После repair независимая проверка подтверждает согласованность всех хранилищ.

### Этап 4 — Полноценная отказоустойчивость PostgreSQL + Qdrant

Цель: доказать корректное поведение при реальных отказах и восстановление после частичных операций.

Работы:
- Поднять воспроизводимую изолированную PostgreSQL и Qdrant с известными версиями и чистым lifecycle.
- Инструментировать fault injection: обрыв/таймаут соединения, restart/kill процесса, недоступность одного хранилища, отказ записи, отказ чтения, исчерпание времени и сбой между каждым шагом публикации.
- Проверить staged IDs, pointer switch, durable cleanup markers, stale deletion, replay/retry и recovery после рестарта. Cleanup marker v2 обязан сохранять физическую Qdrant collection, закреплённую до staged write; replay должен удалять только в этой collection, проверять её соответствие конфигурации, не следовать за изменяемым alias, сохранять legacy v1 fallback и fail-closed поведение при несовпадении alias/physical collection.
- Production code-index pipeline must use a dedicated PostgreSQL writer identity, separate from the superuser bootstrap/maintenance identity. The role must be `NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS NOINHERIT`, have no role memberships, and receive only exact table/column privileges needed by projects, namespaces and code_documents/code_symbols/code_chunks. Strict deployments set `AMI_REQUIRE_INDEXER_POSTGRES_DSN=1`; the runtime must verify identity and fail closed rather than silently falling back to `ami_admin`. **Role provisioning and credential lifecycle are owned by Amai bootstrap/reconciliation automation**: `scripts/ensure_runtime_credentials.sh` idempotently generates a 256-bit writer password when the `.env` value is absent/placeholder, aligns `AMI_INDEXER_POSTGRES_DSN`, atomically persists protected `.env` (mode 0600), and enables strict writer mode. The admin/bootstrap path then reconciles the exact least-privilege role and grants; the runtime verifies identity and ACLs on a fresh connection and tags the writer session `amai-indexer-writer:<OS PID>`. After release, `scripts/verify_postgres_indexer_writer_runtime.sh` proves that exact maintenance PID opened a session under the dedicated role and verifies role attributes/memberships/ownership boundaries read-only. Stack bootstrap must use this provisioner before loading environment and must not alter containers during an active maintenance lease. Do not make manual DBA role creation or credential copying the normal deployment procedure. Initial generation/provisioning is implemented and fixture-tested; live role adoption and an independent credential-rotation/recovery cycle remain acceptance items.
- Maintenance shutdown is a cross-store safety boundary: `maintenance serve` must handle SIGINT and SIGTERM, stop scheduling new work, drain every in-flight periodic memory/Qdrant/quarantine/retention/cleanup job, join the code-index worker and filesystem observer, and persist final stopped/job states. The guarded release must set `TimeoutStopSec` to at least the longest configured code-index or periodic-job deadline plus a safety margin. Before stopping a legacy daemon that may not honor the deployment lock, `scripts/verify_maintenance_release_idle_window.sh` must prove fresh worker/observer heartbeats (observer poll after the latest completed code-index pass), zero dirty roots, no full reconciliation due within 30 seconds, and every current-worker periodic/code-index job successful with its next due time outside the 30-second stop window. Then verify the maintenance unit is inactive and not `failed`, its recorded PID is no longer a live maintenance process, its worker is `stopped`, every current-worker job state (including `automatic_code_index_refresh`) is present, PID-bound and `status=ok`, and the stopped observer has `dirty_roots=0` with a timestamp no earlier than the completed code-index pass. Any `running`, `degraded`, `error`, missing or mismatched-PID job state blocks cutover before stopping observe or changing Qdrant auth. A legacy observer may retain `status=running` after process exit; accept that stale marker only when its PID exactly matches the now-dead maintenance PID. Reject any mismatched/live observer PID. The observe HTTP server must use Axum graceful shutdown to stop accepting requests and drain in-flight HTTP work; before Qdrant auth activation its unit must be inactive/non-failed and `MainPID=0`.
- Qdrant must be reachable only through the dedicated private Docker network (plus intentional loopback host bindings); production deployment should enable a high-entropy API key with `AMI_REQUIRE_QDRANT_API_KEY=1`. Every Qdrant consumer must authenticate: gRPC client, REST compatibility/observe calls (`api-key` header), and Prometheus metrics scrape (Bearer token via read-only mode-0600 secret file). Credential rotation must invalidate cached client identity. Never write secrets to repository files or logs. **Qdrant key generation, protected persistence, distribution to server and every consumer, authenticated Compose rendering, coordinated service activation, health verification and rollback are owned by Amai deployment automation**. `scripts/ensure_runtime_credentials.sh` preserves valid keys, generates a 256-bit key when missing/placeholder, and only enables strict mode for a fresh install or a current release with matching binary SHA and PASS API-key proof provenance; legacy/unproven binaries defer strict mode. `scripts/amai_release.sh` performs the guarded production cutover under the maintenance/indexer exclusion, verifies the live server/client pair, and restores the previously observed auth mode on failure before allowing maintenance to restart. Stack and MCP launchers clear inherited stale credential variables and reload the protected `.env`. Initial provisioning and rollback sequencing have fixture/static proofs. Rollback must restore the prior PostgreSQL writer password/role contract after any candidate bootstrap attempt, verify the restored DSN identity/ACLs before restarting services, preserve the protected `.env` backup if any rollback step fails, and restore only services that were active before cutover. Production cutover and independent live rotation/recovery are not yet accepted.
- Canonical evidence/task graph triggers are a separate trust boundary: the ami_indexer writer must not receive direct evidence/task graph table privileges. The trigger-only functions ami.auto_capture_canonical_evidence() and ami.auto_audit_deleted_evidence_source() must be SECURITY DEFINER, owned by a dedicated amai_evidence_trigger_owner role (NOLOGIN, no elevated flags, no memberships), and pin search_path=pg_catalog, ami. Revoke PUBLIC EXECUTE on both functions; existing triggers must remain functional after the revoke. Grant the owner only the audited SELECT/INSERT graph table set, including ami.task_evidence_edge_events, plus exactly the four required column-level UPDATE grants; no sequence, default-ACL, schema-CREATE, database-CREATE or extra ownership privileges. Transfer function ownership and apply grants inside the same schema-bootstrap transaction; a failure must roll back DDL and ownership transfer together. The isolated writer integration test must prove create/update/delete publication, append-only evidence revisions, no direct graph access by ami_indexer, and ACL drift repair. Production verification is read-only and checks the exact owner/ACL/function/PUBLIC-execute contract. Role reconciliation is serialized by a process-wide async mutex plus a PostgreSQL transaction-scoped advisory lock; an isolated concurrent-bootstrap test must prove this because multiple periodic maintenance jobs call bootstrap concurrently.
- Test-only `.env` loaders must exclude production PostgreSQL writer DSNs/passwords and Qdrant API keys. Isolated tests must provide disposable endpoints and credentials explicitly; never inherit production secrets from `.env` into a test process.
- Проверить crash points до/после каждого durable boundary, в том числе между Qdrant publish и PostgreSQL commit.
- Выполнить повторные запуски и проверить отсутствие потери данных, двойной публикации, неверных ссылок и бесконечных retry.

Приёмка:
- Есть таблица fault matrix: точка отказа → ожидаемое состояние → recovery action → фактическое состояние.
- Каждый сценарий автоматически воспроизводим и проходит на isolated PostgreSQL + Qdrant.
- После recovery выполняется независимая integrity reconciliation.
- Нет production DB access и ручного исправления результата теста.

### Этап 5 — Архитектура больших репозиториев и памяти

Цель: обеспечить ограниченное, предсказуемое потребление ресурсов независимо от размера репозитория в рамках заявленных лимитов.

Работы:
- Устранить полную материализацию больших файлов там, где возможно: streaming parser/chunker/hash pipeline с bounded buffers.
- Перейти от полностью in-memory snapshot/BTreeMap/changed-paths к дисковому или порционному snapshot/manifest/cursor дизайну.
- Проверить память на каталогах с большим количеством файлов, длинными путями, большими sparse files, бинарными/неподдерживаемыми форматами и крупными исходниками.
- Установить явные budgets для RAM, disk, open files, task concurrency, vectors и временных данных.
- Проверить cancellation, backpressure и очистку временных ресурсов после аварии.

Приёмка:
- Есть memory/disk complexity model и измеряемые верхние границы для каждой крупной структуры.
- Стресс-тесты подтверждают bounded memory и отсутствие OOM на согласованных профилях.
- Большие файлы и большие деревья обрабатываются порциями без скрытой полной материализации.
- Корректность и результаты индексации совпадают с oracle из этапа 2.

### Этап 6 — Масштабирование и производительность

Цель: измерить пропускную способность и устойчивость при реальных объёмах и параллельной работе.

Работы:
- Создать фиксированные synthetic и representative repository datasets разных размеров и форм.
- Измерить cold/warm indexing, incremental updates, deletes, recovery, embedding throughput, DB/Qdrant latency, CPU, RSS, IO, queue lag и стоимость одного файла/chunk/vector.
- Проверить concurrency, contention, fairness между проектами, backpressure и деградацию при насыщении.
- Сравнивать baseline и каждую оптимизацию с одинаковым hardware/runtime/dataset/config.
- Задать SLO/целевые профили и регрессионные пороги.

Приёмка:
- Воспроизводимый benchmark harness и версии datasets/configs.
- Полные результаты для нескольких размеров репозиториев и concurrency levels.
- Опубликованы p50/p95/p99, throughput, peak RSS, disk usage, error/retry rates и recovery time.
- Нет регрессий корректности, isolation или recovery при повышении производительности.

### Этап 7 — Измеримое качество семантического поиска

Цель: доказать качество выдачи на эталонных запросах и корректность project scope.

Работы:
- Собрать версионируемые query/document relevance datasets с ground truth и provenance.
- Включить exact, symbol, lexical, semantic и hybrid retrieval сценарии, короткие/длинные/неоднозначные запросы, устаревшие названия и ошибочные подсказки.
- Измерять Recall@K, Precision@K, MRR, NDCG, hit rate, abstention correctness, latency и scope leakage.
- Проверить project/namespace isolation, adversarial cross-project queries, empty/no-answer queries и устойчивость к нерелевантным кандидатам.
- Сравнивать настройки embedding, chunking, overfetch, reranking и fusion на одном фиксированном наборе.

Приёмка:
- Есть фиксированные datasets, relevance judgments и независимый scorer.
- Результаты воспроизводимы на одном и том же индексе/config.
- Публикуются метрики по всем retrieval lanes и разрезам, а не только среднее значение.
- Scope leakage = 0 на изоляционном наборе; ошибки abstention и неверные результаты имеют явно заданные пределы.
- Улучшение качества не нарушает latency/resource budgets и scope isolation.

## 4. Обязательный независимый аудит после каждого этапа

После завершения реализации каждого этапа, до присвоения ему `ACCEPTED`, обязательно провести отдельный глубокий аудит. Обычный code review автора изменений, успешная сборка и прохождение написанных им тестов не заменяют этот аудит. Аудит проводится по уже реализованному результату и его доказательствам; нельзя заранее объявлять этап принятым.

### 4.1. Независимые проверочные роли

Для каждого этапа последовательно сформировать и применить следующие роли проверки. Это отдельные проверочные перспективы с собственными вопросами и критериями, а не формальное переименование одного общего review:

1. **Архитектор системы** — проверяет соответствие общей архитектуре Amai, контрактам компонентов, границам ответственности, инвариантам и совместимости с предыдущими этапами. Ищет скрытые зависимости, обходные пути и локальные исправления, маскирующие системную проблему.
2. **Специалист по данным и хранилищам** — проверяет модели идентичности, схемы, транзакционные границы, уникальность, согласованность PostgreSQL/Qdrant, миграции, индексы, жизненный цикл и совместимость версий. Для этапов, где хранилища не затрагиваются, проверяет соответствующие источники истины и форматы данных.
3. **Adversarial QA / тестировщик** — пытается опровергнуть корректность: граничные и пустые значения, дубли, коллизии, перестановки событий, повторы, гонки, конкурентность, частичные batch-операции, повреждённые входы, таймауты и неожиданные последовательности. Проверяет не только happy path, но и отрицательные сценарии.
4. **Специалист по безопасности и изоляции** — проверяет границы проектов и namespace, контроль доступа, утечки данных, опасные побочные эффекты, SQL/command injection, обработку недоверенных путей и ссылок, секреты, права файлов и отсутствие несанкционированного воздействия на production.
5. **SRE / инженер отказоустойчивости** — проверяет crash consistency, рестарты, восстановление, retry/backoff, идемпотентность, блокировки, зависшие состояния, наблюдаемость, диагностику и безопасное поведение при недоступности зависимостей.
6. **Инженер производительности и ресурсов** — проверяет алгоритмическую сложность, память, диск, CPU, IO, число запросов, параллелизм, backpressure, contention, масштабирование и отсутствие скрытых неограниченных структур или деградаций.
7. **Инженер сопровождения и эволюции** — проверяет читаемость, модульность, единообразие контрактов, миграции, конфигурацию, отсутствие hardcode, дублирования, мёртвого кода, неявных fallback и чрезмерной связанности; оценивает возможность безопасно развивать и диагностировать решение.
8. **Независимый аудитор приёмки** — не доверяет выводам предыдущих ролей автоматически. Сверяет исходные критерии этапа с кодом, тестами, логами и артефактами; проверяет, что доказательства действительно относятся к текущей версии и охватывают заявленный scope. Выносит итог: `PASS`, `FAIL` или `BLOCKED`, с конкретными основаниями.

Роли применяются как независимые аналитические проходы. Нельзя заявлять, что привлечены реальные внешние специалисты или независимые агенты, если фактически этого не было. Если доступна настоящая независимая проверка другим исполнителем, её результат фиксируется отдельно, но не подменяет перечисленные проверки.

### 4.2. Глубина и предмет аудита

Для каждой роли обязательно:
- заново прочитать относящиеся к этапу требования, архитектурные контракты и критерии приёмки;
- изучить фактический diff и связанные участки кода, а не только описание реализации;
- проверить тесты и их assertions: что именно они доказывают, какие состояния не покрывают и нет ли тестов, проходящих без проверки результата;
- проверить отрицательные, adversarial, конкурентные, повторные и восстановительные сценарии там, где они применимы;
- проверить побочные эффекты, обратную совместимость, миграции, эксплуатационные ограничения и влияние на предыдущие этапы;
- записать найденные дефекты, риск, воспроизводимый сценарий, требуемое исправление и способ повторной проверки.

Состав конкретных проверок расширяется под предмет этапа. Например, для идентификаторов Qdrant отдельно проверяются пространство идентичности, коллизии, alias-to-collection mapping, гонки между проверкой и записью, конкурентные writers, повторная публикация, PostgreSQL ownership и восстановление после частичного сбоя. Для поиска — scope leakage, качество ranking и корректность abstention; для масштабирования — нагрузочные профили и хвостовые задержки. Универсальный список не ограничивает дополнительные проверки.

### 4.3. Цикл исправления и повторного аудита

1. Сначала завершить реализацию и собственные тесты этапа.
2. Провести все применимые ролевые проверки и составить единый реестр замечаний с приоритетами: критические, высокие, средние и низкие.
3. Любое критическое или высокое замечание блокирует `ACCEPTED`. Средние и низкие замечания также устраняются до принятия, если они затрагивают критерии этапа, безопасность, корректность, сопровождение или доказательность.
4. Исправить найденные дефекты, добавить регрессионные тесты и обновить документацию. Не маскировать дефект ослаблением assertions, исключением сценария или изменением критерия приёмки без обоснованного архитектурного решения.
5. Повторно запустить затронутые тесты и все проверки, на которые могло повлиять исправление. Затем повторить соответствующие ролевые аудиты; изменения архитектурных границ требуют повторного полного аудита.
6. Независимый аудитор приёмки проверяет закрытие каждого замечания и соответствие всех критериев. Только после `PASS` и наличия обязательных proof artifacts этап может получить `ACCEPTED`.
7. Если проверка невозможна из-за отсутствующей инфраструктуры, разрешений, fixture или внешнего sign-off, фиксировать `BLOCKED` либо `IN_PROGRESS` с точным препятствием. Не заменять невозможную проверку предположением.

### 4.4. Обязательная фиксация аудита

В Execution Tracker и отдельном отчёте по этапу сохранять:
- дату, версию кода/worktree fingerprint и точный scope аудита;
- перечень применённых ролей и проверенные направления;
- команды, сценарии, тесты и артефакты с фактическими результатами;
- замечания каждой роли, их приоритет, исправление и результат повторной проверки;
- непроверенные области, ограничения и внешние блокировки;
- итог независимого аудита `PASS` / `FAIL` / `BLOCKED` и обоснование.

Отсутствие отчёта, пропущенная применимая роль, незакрытое замечание или непроверенный обязательный критерий запрещают статус `ACCEPTED`.

## 5. Статусы этапов

Использовать только:
- NOT_STARTED — реализация ещё не исследована/не начата.
- IN_PROGRESS — есть активная реализация, но критерии приёмки не выполнены.
- PARTIAL — некоторые механизмы уже существуют, но полнота/доказательства отсутствуют.
- BLOCKED — есть конкретный внешний/технический blocker; обязательно указать его и безопасный следующий шаг.
- ACCEPTED — все критерии этапа подтверждены воспроизводимыми доказательствами, ссылки внесены в Tracker.

Статус ACCEPTED запрещён, если отсутствует любой обязательный proof artifact.

## 6. Правила ведения постоянной рабочей памяти и evidence log

Единственный оперативный реестр — notes/INDEXER_WORKING_MEMORY.md. После каждого существенного шага обновлять в нём:
- текущий этап и ровно один следующий конкретный шаг;
- статус каждого этапа;
- единый ID каждой активной/отложенной задачи, её условие возврата и отсутствие дублей;
- сделанные изменения, точные проверки и фактические результаты;
- ссылки на артефакты, версии кода, ограничения и незакрытые вопросы.

notes/INDEXER_WORLD_CLASS_EXECUTION_TRACKER.md — исторический append-only evidence log. Записывать туда подробные журналы крупных proof/release/audit runs, но не вести в нём второй активный backlog и не оставлять его датированные исторические статусы в качестве текущего состояния. Отдельные audit reports содержат технические доказательства, но не самостоятельные списки задач. При противоречии текущим статусом является Working Memory; discrepancy должна быть проверена и отмечена, а не молча скрыта.

Не отмечать этап выполненным авансом. Если реализация существует частично, отмечать PARTIAL, даже если связанные unit tests проходят.

## 7. Удаление этого Skill после завершения

Когда все семь этапов имеют статус ACCEPTED:
1. Перепроверить все proof artifacts и итоговый Tracker.
2. Убедиться, что итоговый статус подтверждён и не осталось скрытых исключений/непроверенных требований.
3. Сохранить Tracker и все proof artifacts как постоянную историю проекта.
4. Удалить только каталог этого навыка .agents/skills/amai-indexer-world-class/.
5. Не удалять Tracker, исходные тесты, benchmark datasets, отчёты или доказательства.
6. Зафиксировать в Tracker дату удаления Skill и причину: все семь этапов доказательно приняты.

До выполнения всех этих условий Skill не удалять.

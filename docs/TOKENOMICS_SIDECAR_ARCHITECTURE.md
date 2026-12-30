# Amai Tokenomics — целевая архитектура отдельной аналитической системы

Дата решения: 2026-11-08  
Владелец архитектуры: главный архитектор Amai  
Статус: **TARGET ARCHITECTURE / ACTIVE DESIGN**  
Тип документа: целевая продуктовая архитектура; не отчёт о текущей реализации.

## 1. Главное архитектурное решение

**Память Amai — ядро продукта. Tokenomics — отдельная, необязательная аналитическая система.**

Amai существует прежде всего для того, чтобы надёжно сохранять информацию, связывать её с контекстом, находить нужные воспоминания и точно возвращать их агенту. Скорость, точность, полнота и достоверность памяти не должны зависеть от токеномики, расчётов стоимости, отчётности, прогнозов, provider API или финансового хранилища.

Tokenomics должна быть полноценным полезным инструментом, но находиться за пределами критического контура памяти. Она наблюдает и анализирует уже существующие внешние и независимые источники данных. Она не участвует в решениях о том, что Amai запоминает, как индексирует и связывает воспоминания, что извлекает и что возвращает.

Это не режим «аналитика с пониженным приоритетом» внутри ядра. Это **отдельная подсистема с отдельным runtime и отдельным отказовым доменом**.

### 1.1. Закон нулевого влияния на память

Обычные операции памяти не должны:

- вызывать расчёты Tokenomics или собирать финансовые агрегаты;
- ожидать ответов Tokenomics, provider API, rate-card parser, tokenizer или отчётного сервиса;
- читать token-budget cache, финансовый ledger, billing/settlement state или аналитику;
- записывать token-budget events, делать аналитические DB writes или обновлять tokenomics cache;
- ставить tokenomics callbacks, try_send, async jobs или фоновые задачи;
- выполнять синхронный IPC/HTTP/SQL для передачи аналитических данных;
- брать общие блокировки, worker slots, connection pools, очереди или resource permits Tokenomics;
- ждать запуска, health-check, prewarm или восстановления Tokenomics.

Это правило распространяется на memory write, remember, recall, retrieval, ranking, context-pack assembly/delivery, continuity handoff/restore, task/evidence graph operations и startup.

Нельзя считать асинхронный callback автоматически безопасным: постановка работы в очередь, захват блокировки, сериализация или конкуренция за worker/CPU — тоже работа ядра. Для обычного memory request не должно существовать вызова Tokenomics вообще.

### 1.2. Закон независимости результата

Tokenomics не имеет права менять:

- какие воспоминания сохраняются или удаляются;
- жизненный цикл, доверие, актуальность и разрешения воспоминаний;
- порядок, score, threshold и состав retrieval-кандидатов;
- разрешение конфликтов и выбор актуального факта;
- графы памяти, task graph, evidence graph и ExecCtl;
- размер или состав context pack, который Amai возвращает;
- решение о fallback, restore или продолжении рабочей линии;
- содержание ответа агента.

Даже при полностью выключенной Tokenomics память должна возвращать те же результаты при одинаковом состоянии данных и тех же правилах retrieval. Любые будущие эксперименты с экономическими рекомендациями не получают права автоматически менять модель, prompt, retrieval или memory policy.

## 2. Две независимые системы

### A. Amai Memory Core

Зона ответственности:

- canonical memory records и их provenance;
- project/namespace scope, ACL, sensitivity и trust;
- temporal validity, conflict/supersession и lifecycle;
- memory graph, task graph и evidence graph;
- lexical/semantic retrieval и candidate validation;
- context-pack assembly и continuity;
- ExecCtl и durable task state.

Memory Core отвечает на главный вопрос: **«Что Amai действительно знает, что из этого относится к текущему контексту и что разрешено вернуть?»**

### B. Amai Tokenomics Sidecar

Отдельное приложение/служба, которая может быть установлена и включена независимо от Memory Core. По умолчанию она не обязательна для работы памяти.

Зона ответственности:

- сбор и нормализация usage facts из внешних источников;
- учёт токенов/модельных единиц и расходов по провайдерам, моделям, проектам и агентам;
- сверка provider usage с выгрузками и счетами;
- версионированные тарифы и стоимость собственной инфраструктуры;
- экономика использования памяти: измеренные savings, cost per successful task и качество измерения;
- бюджеты, прогнозы, аномалии, уведомления и аналитические панели;
- аудит расчётов, источников, корректировок и полноты покрытия.

Sidecar отвечает на вопрос: **«Сколько ресурсов и денег было потрачено, на что именно, насколько достоверен расчёт и что можно улучшить экономически?»**

Это аналитическое представление, а не источник истины о содержимом памяти.

## 3. Целевая схема

```
                     КРИТИЧЕСКИЙ КОНТУР
┌──────────────────────────────────────────────────────────────┐
│                       Amai Memory Core                       │
│                                                              │
│  Remember / Write → Canonical Memory → Graphs → Retrieval    │
│        → Scope & Trust Validation → Context Pack → Recall    │
│                                                              │
│  PostgreSQL / Qdrant / S3 / NATS / Continuity / ExecCtl       │
│                                                              │
│  Нет вызовов Tokenomics. Нет ожидания Tokenomics.             │
└──────────────────────────────────────────────────────────────┘
                         │
          независимые, уже существующие источники
          (не синхронный callback из memory request)
                         │
                         ▼
                 ВНЕШНИЙ АНАЛИТИЧЕСКИЙ КОНТУР
┌──────────────────────────────────────────────────────────────┐
│                  Amai Tokenomics Sidecar                     │
│                                                              │
│  Source Adapters → Immutable Usage Facts → Attribution       │
│       → Pricing & Reconciliation → Analytics → Forecasts     │
│                                → Dashboard / Reports / Alerts │
│                                                              │
│  Отдельный процесс, БД/хранилище, pool, лимиты и secrets.     │
│  Ошибка, остановка или перегрузка sidecar не меняет Core.     │
└──────────────────────────────────────────────────────────────┘
```

У sidecar не должно быть обратной стрелки в retrieval или memory-control. Для первого полноценного релиза интерфейс между системами — только независимое чтение/получение данных и пользовательские отчёты. Никаких управляющих команд ядру.

## 4. Откуда Tokenomics получает данные

Источники разделяются по степени достоверности.

### 4.1. Внешние provider facts

- официальные provider usage API и usage exports;
- provider invoices/billing exports;
- model response usage metadata, если оно уже доступно во внешнем клиентском execution log;
- rate cards с точной версией, валютой, провайдером и периодом действия.

Provider adapters принадлежат только sidecar. В Memory Core не добавляются provider-specific модели, API-клиенты, тарифные справочники или секреты.

### 4.2. Данные о работе агентов

При наличии независимого источника sidecar учитывает:

- agent/account/role;
- project и namespace;
- thread/run/turn с псевдонимизированными идентификаторами;
- provider/model и версию модели;
- input/output/cached/reasoning tokens — отдельными полями, если источник их действительно предоставляет;
- modality units для image/audio/video, если они присутствуют;
- timestamp события и timestamp получения;
- retry, timeout, fallback и завершённый/незавершённый run;
- provider receipt ID и idempotency key.

Отсутствующее поле остаётся неизвестным, а не превращается в ноль.

### 4.3. Данные об эффективности памяти

Измерение пользы Amai может использовать только независимые read-only источники, которые существуют независимо от аналитической обработки:

- уже сохранённые context-pack artifacts и их delivery lineage;
- внешние клиентские/model usage records, если они доступны;
- изолированные benchmark/proof datasets;
- независимо экспортированные retrieval/quality results.

Sidecar не должен заставлять Core создавать token-budget event или пересчитывать context pack только ради аналитики. Если корректного источника нет, метрика остаётся unknown / not_measured. Нельзя придумывать savings на основании предположительного baseline.

Для чтения core-данных допускается отдельная read-only реплика или независимый экспортный источник. Прямое чтение основной БД допустимо только после отдельной оценки нагрузки и с доказанными лимитами; отдельный pool не делает запрос бесплатным для основной БД.

### 4.4. Инфраструктурные расходы

Sidecar может получать из отдельного host monitoring:

- CPU/GPU time и peak utilization;
- RAM/VRAM usage;
- storage growth и I/O;
- DB resources и network egress;
- расходы на embedding/model hosting и другие инфраструктурные компоненты.

Сбор инфраструктурных метрик не должен запускать дополнительные синхронные измерения в memory request.

## 5. Каноническая модель данных Tokenomics

Внутри sidecar данные хранятся в нормализованных сущностях. Это самостоятельная модель, не расширение Memory Core.

### 5.1. Usage Fact

Неизменяемый факт потребления:

- уникальный event ID и idempotency key;
- source/provider и source receipt ID;
- project, namespace, agent, model, modality;
- input/output/cached/reasoning tokens и иные измеряемые единицы;
- occurred-at и observed-at timestamps;
- измерительная область и source revision;
- trust/coverage class и raw-evidence reference.

Повторный импорт одного события не создаёт вторую трату. Исправление исходных данных оформляется новым корректирующим событием со ссылкой на исходное, а не незаметной заменой истории.

### 5.2. Cost Fact

Денежный факт хранит отдельно:

- usage event или provider invoice line;
- тарифную версию и источник цены;
- provider/model/SKU;
- валюту;
- период действия тарифа;
- рассчитанную сумму и формулу;
- исходные данные и их fingerprints.

Смешивание разных валют запрещено без явного FX source с курсом, датой и версией.

### 5.3. Rate Card и Cost Profile

Тарифы и инфраструктурные цены — версионированные записи с:

- provider/model/SKU;
- input/output/cache/modal pricing units;
- currency;
- valid-from/valid-to;
- source document, checksum, import time;
- review/approval status;
- scope, к которому тариф применим.

Новая версия не переписывает исторические расчёты: старый отчёт продолжает ссылаться на тот тариф, который действовал для него.

### 5.4. Attribution

Отдельная сущность распределяет расходы:

- provider usage → project/agent/model;
- Amai infrastructure cost → service/host/project или allocation pool;
- shared overhead → явно заданное правило распределения с опубликованной формулой.

Неизвестная атрибуция остаётся в unallocated, а не распределяется пропорционально молча.

### 5.5. Reconciliation / Invoice / Adjustment

Разделять:
- измеренный usage;
- provider reported usage;
- provider invoice;
- расчёт по rate card;
- расхождение между ними;
- ручную корректировку;
- предварительный и сверенный финансовый результат.

Любая корректировка append-only, с автором, причиной, датой и ссылкой на исходную запись.

## 6. Что должен уметь готовый продукт

### 6.1. Usage explorer

Показывать фактическое потребление по:

- временному диапазону;
- проекту и namespace;
- агенту/роли;
- provider и model;
- виду операции;
- modality и виду токенов.

Поддерживать drill-down до исходного события/receipt и объяснять, почему оно включено или исключено.

### 6.2. Cost explorer

Показывать:
- стоимость input/output/cached usage;
- cost per agent/project/run;
- стоимость retries и fallback;
- инфраструктурную себестоимость Amai;
- общий расход и динамику;
- нераспределённую часть.

Токены и деньги не смешивать в одну безразмерную метрику.

### 6.3. Экономическая эффективность памяти

Показывать отдельно:

- measured input-token reduction;
- verified paired savings;
- cost saved;
- дополнительный расход на retries/follow-up;
- качество результата и его полноту;
- confidence и coverage метода.

Savings можно считать подтверждённой только при сопоставимом baseline, одинаковой измерительной области и проверенном качестве. Retrieval-only lower bound нельзя выдавать за реальные provider-billed savings. Недостаточные данные означают not_measured, а не красивое число.

### 6.4. Бюджеты и прогнозы

Пользователь задаёт бюджеты по проекту, агенту, provider или периоду. Sidecar рассчитывает:

- burn rate;
- ожидаемый расход до конца периода;
- отклонение от бюджета;
- сезонность/тренд;
- аномальные всплески;
- вероятность превышения бюджета с указанием допущений.

Уведомления — внешние alerts. Sidecar не блокирует memory request и не меняет автоматически модель или retrieval policy.

### 6.5. Provider reconciliation

Показывать:
- usage по данным ответов/API;
- usage из provider export;
- invoice totals;
- разницу;
- неизвестные/непривязанные строки;
- периодические расхождения;
- причину неполной сверки.

### 6.6. Экономика самой Amai

Отдельно учитывать:
- внутренние model/embedding costs;
- storage, DB, compute и network;
- shared infrastructure allocation;
- себестоимость обслуживаемого объёма;
- cost per successful memory operation/task как аналитическую метрику.

Не смешивать экономию пользователя на токенах внешней модели с выручкой, себестоимостью или прибылью Amai.

### 6.7. Отчётность и экспорт

Поддержать:
- интерактивную панель;
- отчёты за период;
- CSV/JSON export;
- финансовый evidence pack;
- сравнение тарифов и моделей;
- аудит входных данных, преобразований и допущений.

Любой итоговый показатель должен открываться до исходных фактов и формулы.

## 7. Истина, качество и неопределённость

Каждое число маркируется источником и классом достоверности:

1. **Provider confirmed** — usage или стоимость из provider receipt/export/invoice.
2. **Client measured** — измерение внешнего клиента с понятной границей.
3. **Amai observed** — факт, полученный из независимого Amai artifact/export.
4. **Estimated** — расчёт по tokenizer/rate card/модели с раскрытыми допущениями.
5. **Inferred** — косвенная оценка; не подходит для финансового подтверждения.

Для каждой метрики публикуются:
- source class;
- coverage;
- completeness;
- freshness;
- attribution state;
- confidence;
- исключения и причины;
- формула и версия методики.

Правила:

- неизвестное — null + reason, никогда не ноль;
- stale source не выдаётся за live;
- incomplete export не выдаётся как полный usage;
- estimate не переименовывается в observed;
- invoice и rate-card estimate не считаются одним и тем же источником;
- неоднозначное сопоставление не разрешается эвристикой без статуса ambiguous;
- baseline не может быть искусственно раздут ради красивой экономии;
- корректировки сохраняют прежнюю историю и доказательства.

## 8. Жёсткая изоляция Sidecar

### 8.1. Изоляция runtime

Отдельные:
- процесс и lifecycle;
- service unit/container;
- CPU/RAM/IO/disk quotas;
- worker pool и scheduler;
- database/storage и connection pool;
- cache namespace;
- secrets и credentials;
- health/readiness/alerts.

Sidecar не делит с Core блокировки, очереди, worker slots и connection pools.

### 8.2. Политика нагрузки и backpressure

Sidecar сам отвечает за:
- ограничение параллельных imports;
- batch size и maximum source page size;
- задержку/повтор запросов к provider API;
- rate limiting и exponential backoff;
- bounded spool и retention;
- pause/resume;
- защиту от бесконечного replay;
- recovery checkpoint и idempotent reprocessing.

При перегрузке sidecar замедляет или останавливает **собственную** работу. Он не создаёт backpressure на Core.

Если источник временно недоступен, sidecar показывает отставание/coverage gap и продолжает с последнего подтверждённого checkpoint после восстановления. Он не просит Core повторять memory operation.

### 8.3. Безопасность

- read-only credentials к исходным данным;
- отдельные provider secrets с минимальными scopes;
- project/namespace isolation при ingestion и выдаче отчётов;
- encryption at rest/in transit;
- audit log доступа и корректировок;
- запрет на ingestion prompt/transcript/raw memory contents без отдельной необходимости и явного режима;
- псевдонимизация thread/run IDs, если идентичность не нужна для расчёта;
- retention и delete policy, не меняющие retention памяти.

Sidecar не получает права на изменение canonical memory, trust state, ACL или ExecCtl.

## 9. Независимый отказ и восстановление

Проверяются сценарии:

- Tokenomics не установлена;
- sidecar выключен;
- процесс аварийно завершился;
- его БД недоступна;
- provider API недоступен;
- export неполный/повреждён;
- очередь или собственный spool переполнены;
- ошибочный rate card;
- дублирующиеся и поздние события;
- несовпадение provider identity/currency/period;
- восстановление из checkpoint после сбоя;
- повторный импорт тех же данных.

Во всех случаях Memory Core должен продолжать работать как прежде. Разница проявляется только в Tokenomics: delayed, incomplete, source_unavailable, reconciliation_blocked или not_configured.

## 10. Интеграционная граница

Для первой целевой реализации допускаются только независимые read-only источники и отдельный интерфейс самого sidecar.

Запрещено:
- вызывать sidecar из MCP remember/recall;
- синхронно вызывать его из retrieval/context-pack/Continuity/ExecCtl;
- делать tokenomics queries в обычном observe snapshot, health или startup;
- добавлять tokenomics gate в memory readiness;
- использовать tokenomics score для retrieval ranking;
- передавать sidecar возможность изменять Core policy;
- запускать provider API request на пути выдачи памяти.

Если в будущем потребуется новый source adapter, он добавляется в sidecar. Если потребуется новый Core artifact source, он сначала проектируется как самостоятельный, не обязательный для memory путь, и проходит отдельный performance/security review. Нельзя возвращать старую связность под видом «лёгкой телеметрии».

## 11. Порядок разработки

### Этап 0. Зафиксировать текущую реальность

- полностью инвентаризировать token-budget/reporting/provider dependencies;
- установить все reachable paths в обычном memory/runtime/startup/Observe;
- отделить полезные memory/continuity facts от необязательных analytics facts;
- определить имеющиеся независимые provider/client/host/artifact sources;
- снять baseline memory p50/p95/p99, throughput, CPU/RAM/DB load;
- составить migration map, data-retention и rollback plan.

Результат: проверенный current-state и перечень того, что действительно надо убрать из Core, а что можно читать независимо.

### Этап 1. Sidecar foundation без интеграции в Core

- отдельный executable/service;
- отдельное хранилище;
- canonical usage fact schema;
- idempotent source ingestion;
- source freshness/coverage model;
- provider-neutral adapter contract;
- bounded scheduler, quotas, checkpoint/retry;
- read-only security model.

Sidecar сначала живёт отдельно и не добавляет никакого нового вызова в Amai Memory Core.

### Этап 2. Provider usage и pricing

- минимум один provider adapter как первый пример, но контракт provider-neutral;
- imports of usage exports/invoices;
- versioned rate cards и currency;
- exact reconciliation and discrepancy report;
- replay/idempotency and audit.

### Этап 3. Amai cost and memory-efficiency analytics

- read-only ingest из заранее существующих независимых artifacts/exports;
- сведение usage и memory-operation facts без подмены источников;
- baseline/equivalence/quality methodology;
- measured vs estimated savings;
- Amai infrastructure cost and allocation.

Если независимых источников недостаточно, не возвращать event writer в hot path: показывать ограничение покрытия до появления безопасного источника.

### Этап 4. Budgeting, forecasting, anomaly detection

- budgets per project/agent/provider;
- spend forecast;
- threshold alerts;
- anomaly and drift analysis;
- no automatic control of Memory Core.

### Этап 5. User-facing product

- dashboard;
- drill-down;
- explainable statements;
- export/evidence packs;
- operational status of sidecar;
- clear distinction of observed/estimated/unknown.

### Этап 6. Isolation and correctness proof

- sidecar disabled/uninstalled/down tests;
- CPU/RAM/IO/DB contention under maximum admitted sidecar load;
- ingestion delay, replay and crash recovery;
- duplicate/late/malformed data;
- reconciliation arithmetic and currency compatibility;
- project/namespace isolation;
- proof that no Core request calls, awaits or shares resources with Tokenomics.

### Этап 7. Optional activation

Sidecar may be enabled only after its own correctness, security, data-source and isolation gates pass. Memory Core does not need a release or configuration change to remain healthy if Tokenomics is disabled.

## 12. Приёмочные критерии

### Gate A — память не зависит от Tokenomics

- отсутствие прямых и транзитивно достижимых tokenomics calls из memory critical path;
- отсутствие tokenomics DB reads/writes, cache operations, callbacks, queues, locks и provider calls в request path;
- sidecar off/down/crash/overload не меняет memory result и не ухудшает доступность;
- нет shared resource pools между Core и sidecar;
- измеренные p50/p95/p99 и throughput Core не имеют статистически значимого регресса относительно сопоставимого baseline под sidecar load.

### Gate B — аналитика полезна и достоверна

- все цифры имеют источник, freshness, coverage и метод;
- immutable/idempotent event ingestion;
- reproducible calculations;
- provider/invoice/rate-card reconciliation;
- корректная валютная и периодная область;
- unknown/partial/stale/ambiguous отражаются явно;
- стоимость Amai отделена от расходов клиента;
- пользователь может проследить итоговую сумму до исходных фактов.

### Gate C — автономность и восстановление sidecar

- restart не дублирует usage;
- replay не портит финансовую историю;
- backpressure ограничен sidecar;
- повреждённый источник изолируется;
- recovery не требует остановки или перезапуска Core;
- sidecar можно удалить/отключить без миграции памяти.

### Gate D — разные роли и повторный аудит

Для каждого существенного архитектурного решения:
1. архитектор формирует bounded design и threat/performance assumptions;
2. другая роль делает pre-implementation audit;
3. реализация проходит только в отдельном утверждённом scope;
4. независимая роль делает post-implementation audit;
5. проходят isolated correctness, security, load, failure/recovery и regression proofs;
6. документация и статус обновляются по фактическим доказательствам.

Закрытие этапа не допускается по одному зелёному тесту или факту запуска sidecar.

## 13. Решения, которые нельзя принимать молча

До отдельного решения владельца и архитектурного review нельзя:
- включать tokenomics в обязательную поставку Core;
- делать её обязательной зависимостью startup/health;
- вводить тарификацию/выставление счетов пользователям;
- автоматически выбирать provider/model по cost score;
- менять retrieval/context policy по экономическим рекомендациям;
- хранить промпты и тексты памяти в финансовом ledger;
- возвращать синхронный callback/queue/DB write из memory request ради аналитической полноты.

В спорных случаях приоритет имеет память: аналитика показывает неполноту данных и ждёт независимого источника.

## 14. Как трактовать прежние документы

- docs/TOKEN_LEDGER.md — историческая и текущая инвентаризация прежних token-budget метрик, report fields и расчётных правил. Он может служить справочником для миграции данных, но не задаёт архитектуру Core и не является целевой спецификацией Tokenomics.
- notes/TOKENOMICS_ZERO_HOT_PATH_CORE_DETACHMENT_PLAN_20261107.md — журнал аудита и удаления существующих зависимостей из hot paths. Его source findings сохраняют доказательную ценность, но его старые решения не заменяют эту целевую архитектуру.
- docs/OPERATIONS.md и старые report contracts описывают фактически существовавшие operational surfaces. Они подлежат постепенному сверению и обновлению по мере построения Sidecar, но не должны заставлять Memory Core обслуживать аналитику.

Если старый документ, код или контракт требует обратного, это регистрируется как legacy discrepancy и не превращается автоматически в архитектурное требование.

## 15. Ожидаемый конечный результат

Готовая Amai Tokenomics — самостоятельный, опциональный, provider-neutral инструмент, который позволяет владельцу видеть:

- сколько реально потребляют модели и агенты;
- сколько это стоит по проверенным источникам;
- какие проекты, роли и типы работы формируют расходы;
- где память Amai действительно уменьшает потребление и насколько это доказано;
- сколько стоит сама инфраструктура Amai;
- как меняются расходы и что произойдёт при текущем темпе;
- где аномалии, переплаты, неполные источники и расхождения с invoice;
- какие решения можно принять для экономии, не ухудшая качество памяти.

И при этом Amai Memory Core работает так, словно Tokenomics вообще не установлена.

**Приоритет неизменен: сначала помнить и правильно возвращать запомненное; всё остальное обслуживает этот приоритет, а не конкурирует с ним.**

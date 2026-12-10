# H1 — контракт исправлений безопасности и план отрицательных тестов Memory/WMA (R4)

**TaskCtl:** AMAI-20261203-3f9d586d  
**AWC assignment:** 3081a652-0e50-4e1c-b1d4-c05c1b682f6d  
**Исполнение:** executorGeneration 1; assignmentEpoch 3  
**Основание:** принятый H0 отчёт H1 R4  
**Единственный вход:** architecture-renewal/h1/319_H1_MEMORY_WMA_CURRENT_SOURCE_SECURITY_REVALIDATION_R4_20261203.md  
**SHA-256 входа:** 05097026abb137372adb02e38b84aa2271f52d375412aac3cb0cfa17a171bf7d  
**Единственный выход:** architecture-renewal/h1/322_H1_MEMORY_WMA_SECURITY_CORRECTION_CONTRACT_AND_NEGATIVE_TEST_PLAN_R4_20261203.md

## 1. Назначение, статус и ограничения

Документ переводит findings H1 из R4 source security review в проверяемый контракт исправлений, модель угроз, отрицательные тесты и критерии принятия реализации. Он предназначен для архитектурной декомпозиции и будущего implementation planning.

**Исходная техническая диспозиция H1 остаётся MODIFY: P0 — не выявлен в просмотренных диапазонах; P1 — 5; P2 — 5.** H0 принял отчёт #319 по целостности артефакта, соблюдению scope и качеству design review. Это принятие не закрывает P1/P2 и не является security signoff.

**Все тесты в этом документе имеют статус PLANNED / NOT RUN.** Никакие тесты, сборки, benchmarks, model-checking, DB/runtime операции или изменения кода не выполнялись в рамках задачи #3f9d586d. Этот документ не разрешает реализацию, тестовое исполнение, изменение схемы или продвижение Gate.

Не меняются:
- Gate 3 — NO-GO;
- Stage B implementation — NOT STARTED;
- POC-1 — PRE-EXECUTION HOLD;
- Stage C — EXCLUDED.

### 1.1. Доказательная база

Единственный вход — отчёт #319 с SHA-256 выше. В нём приведены точные source facts и границы R4 аудита. Настоящий документ не перечитывает product source и не расширяет R4 source allowlist.

Важное правило трактовки: отсутствие доказательства в просмотренных диапазонах означает **UNKNOWN**, а не доказанное отсутствие механизма во всём продукте. Особенно это относится к cache/single-flight implementation, production evidence writers, реальному final-dispatch path, ACL mutation path и полноценному MemoryUseReceipt lifecycle.

## 2. Термины и модель доверия

Для последующих исправлений следует использовать одну и ту же семантику во всех read/write/replay/dispatch путях.

**Principal** — аутентифицированная субъектная идентичность вызывающего агента. Значение из process configuration допустимо как principal только при доказанном deployment invariant: один изолированный сервисный процесс обслуживает ровно один principal и один security domain. При multi-caller модели principal должен быть получен из аутентифицированного request/session context.

**Tenant scope** — полный security tuple: workspace, project, namespace. Нельзя считать одного project_code или namespace_code достаточной границей изоляции.

**Resource identity/version** — точная карточка/запись и версия, к которой относится результат: memory_card_id или memory_item_id, версия/ревизия, truth/currentness state и связанные evidence references.

**Authorization snapshot** — согласованный набор фактов, достаточный для решения о выдаче: principal, tenant scope, purpose, recipient, ACL/grant revision, resource version/currentness, endpoint permissions и temporal validity.

**Final dispatch** — последняя контролируемая граница, после которой содержимое покидает доверенную серверную область и становится доступно MCP caller/recipient. Проверка при поиске или hydration не заменяет проверку на этой границе.

**Relation lifecycle** — состояние жизненного цикла связи: active, inactive, superseded, archived либо quarantine-equivalent state.

**Trust state** — независимая оценка доверия к происхождению и проверке связи/evidence: raw, proposed, verified, disputed, quarantined либо эквивалентная строго определённая схема.

**MemoryUseReceipt** — неизменяемое, аутентифицированное свидетельство успешного использования точной версии ресурса конкретным principal/consumer в определённой цели/операции. Счётчик access_count сам по себе receipt не является.

### 2.1. Нормативные security properties

1. PostgreSQL остаётся авторитетом для identity, tenant scope, ACL, currentness, temporal validity и exact resource version.
2. Qdrant — только candidate generator. Payload, alias и score не дают права на чтение.
3. Оба endpoint relation проверяются в одном и том же tenant scope и в контексте одного и того же principal.
4. Lifecycle, trust, temporal validity, evidence freshness и endpoint authorization — независимые условия. Ни одно не подменяет другое.
5. Любая выдача выполняется только после актуальной повторной авторизации с определённой точкой линеаризации относительно revoke/currentness changes.
6. Cache и single-flight — оптимизации вычисления, а не переносимые полномочия доступа. Каждый caller/waiter авторизуется самостоятельно.
7. Receipt формируется только из аутентифицированного успешного события и точной версии; повтор не создаёт дублирующее использование.
8. Ошибка, неразрешённая идентичность, отсутствующий policy record, неизвестная версия, ambiguous transaction state или недоступность обязательной авторизации приводят к fail-closed.
9. Исторический/неактивный/poisoned/quarantined объект не становится положительным сигналом retrieval вследствие кэширования, графового соседства или сериализации.
10. Privileged migration bypass требует отдельной доверенной authority boundary, а не только произвольно устанавливаемого session GUC.

## 3. Реестр инвариантов

| ID | Инвариант | Обязательное условие | Нарушение |
|---|---|---|---|
| INV-01 | Request principal authenticity | Principal связан с аутентифицированным caller или доказанным single-principal process isolation | Отказ в запросе |
| INV-02 | Tenant tuple closure | Resource и все endpoints принадлежат точному workspace/project/namespace из authorization snapshot | Отказ; cross-scope data не возвращаются |
| INV-03 | Candidate-only retrieval | Qdrant возвращает кандидатов; PostgreSQL повторно проверяет exact identity, scope, ACL, currentness и version | Candidate отбрасывается |
| INV-04 | Dual-endpoint admission | Права на source и target проверяются независимо; deny любого конца блокирует relation | Relation не раскрывается и не влияет на позитивный recall |
| INV-05 | Temporal/currentness validity | Resource, edge и evidence актуальны для выбранного temporal instant и политики currentness | Stale/expired/quarantined объект исключается |
| INV-06 | Final-dispatch authorization | После hydration и непосредственно перед disclosure повторно подтверждены principal, scope, purpose, recipient, ACL revision и resource version | Dispatch отменяется |
| INV-07 | Cache isolation | Cache key/reuse eligibility включает principal, scope, purpose, recipient и authorization/resource revisions | Cache miss/recompute или отказ |
| INV-08 | Single-flight waiter isolation | Каждый waiter выполняет собственную authorization проверку; результат owner не переносит его полномочия | Недопустимый waiter получает deny, даже если owner разрешён |
| INV-09 | Relation trust separation | Lifecycle, trust, temporal validity и evidence freshness хранятся/оцениваются раздельно | Нельзя интерпретировать active как verified |
| INV-10 | Poison quarantine | Poison marker на любом поддерживаемом уровне evidence приводит к исключению из положительной выдачи | Fail-closed; только явно отдельный forensic path может видеть запись |
| INV-11 | Use receipt authenticity | Receipt привязан к аутентифицированным producer/consumer/principal, purpose, outcome и exact resource version | Receipt не создаётся |
| INV-12 | Receipt idempotency | Один idempotency key + одна версия + один consumer/action дают один логический receipt | Replay не увеличивает usage повторно |
| INV-13 | Evidence revision integrity | Runtime evidence capture проверяет точную текущую entity revision под защищённой concurrency boundary | Stale revision отвергается |
| INV-14 | Migration bypass authority | Bulk bypass возможен только через защищённую migration authority и подтверждённый migration context | Application role не может включить bypass |
| INV-15 | Scope-safe generic APIs | Getter/writer не является публичной security boundary без principal/scope admission | Cross-tenant lookup/write отклоняется |
| INV-16 | Auditable denial | Каждый отказ имеет безопасный reason code/correlation; секреты и содержимое памяти не попадают в telemetry | Невозможно доказать отказ или происходит утечка telemetry |

## 4. Контракты исправлений

### C-01 / P1-01 — единая повторная авторизация и final-dispatch linearization

**Проблема.** R4 показывает раздельные операции admission, hydrate и подготовку результата. Между проверкой и final dispatch может измениться grant, principal membership, status, truth state, tenant binding или resource version.

**Контракт.**
- У каждого пути disclosure должна быть одна явно определённая final authorization boundary после последнего hydrate/edge traversal/serialization-affecting step и до dispatch.
- На этой boundary заново проверяются INV-01…INV-06.
- Проверяется не только ID, но exact version/revision ресурса и все текущие ACL/grant отношения.
- При обнаружении изменения между первоначальным search и final gate операция повторяет безопасную часть retrieval либо завершается deny; старые bytes не отправляются.
- Ошибка БД/ACL service, отсутствующая principal binding или неопределённое состояние транзакции не трактуется как allow.
- Final gate должен связываться с конкретным recipient и purpose; наличие principal_code в payload не является доказательством авторизации.

**Линеаризация.** H2 владеет решением о transaction/lock/serialization protocol. H1 задаёт наблюдаемое требование: если revoke/currentness change линеаризован раньше final-dispatch authorization point, выдача запрещена; если dispatch линеаризован раньше revoke, решение должно соответствовать единой зафиксированной snapshot policy. Конкретный механизм и его ресурсные последствия H1 не adjudicate.

**Приёмка реализации.**
1. Документирован один final-dispatch authorization point для direct recall и context-pack.
2. Все поля authorization snapshot имеют проверяемый источник и versioning.
3. Revoke/currentness гонки имеют однозначную serializable или эквивалентно доказанную семантику.
4. Нет альтернативного выдающего пути, пропускающего final gate.
5. Негативные тесты N-01…N-04 и N-18 проходят в изолированном тестовом окружении после отдельного разрешения на тестовую фазу.

### C-02 / P1-02 — cache и single-flight не переносят authorization

**Проблема.** В просмотренных R4 cache диапазонах показан same-thread replay marker, но не полный cache key, lookup, invalidation, single-flight owner/waiter flow и его reauthorization. Поэтому текущее cache security состояние остаётся UNKNOWN.

**Контракт.**
Cache identity должна быть привязана как минимум к:
- canonical principal;
- workspace/project/namespace;
- purpose и recipient;
- authorization/grant revision;
- resource/currentness revision или equivalent freshness token;
- policy version, определяющей сериализацию и допустимый набор данных.

Cache hit не означает allow. На cache hit повторно проверяются актуальные полномочия и exact resource versions.

Single-flight owner может разделять только результат вычисления, но не свою авторизацию. Каждый waiter независимо проверяет INV-01…INV-08 после получения общего вычисленного результата и перед любым disclosure. Waiter с другим principal/recipient/purpose не получает результат owner только потому, что совпали query/context key.

При revoke, membership change, policy revision change, sensitivity change или resource version change старый cache entry либо становится недопустимым, либо повторно фильтруется через current authorization snapshot. Ошибка invalidation не должна превращать stale entry в allow.

**Приёмка реализации.**
1. Cache-key contract и invalidation/version semantics документированы.
2. Single-flight API документирует owner и waiter identity отдельно.
3. На каждого waiter есть свой authorization decision/correlation.
4. Cache-hit path и freshly computed path имеют эквивалентные access results при одинаковом snapshot.
5. Негативные тесты N-05…N-08, N-19 проходят.

**Ограничение доказательств.** R4 не позволял читать полный cache implementation. До новых source-scope заданий это требование остаётся correction target, а не утверждением о наличии конкретного дефекта в непросмотренных caller paths.

### C-03 / P1-03 + P2-04 — разделить relation lifecycle, trust и evidence freshness

**Проблема.** Card relation read path проверяет оба authorized endpoint, но в прочитанном запросе не отбрасывает inactive/superseded/archived relation state и poisoned evidence. В card relation schema отсутствует отдельное trust_state поле; item edges используют отдельные edge_state и trust_state. Эти модели нельзя сводить к одному слову active.

**Контракт данных.**
Card relation record должна независимо представлять:
- relation lifecycle state;
- relation trust state;
- evidence freshness/currentness;
- temporal validity (valid_from/valid_to);
- poison/quarantine marker;
- tenant tuple и оба endpoint identity.

**Позитивная выдача.** Для обычного current retrieval relation допускается только при одновременном выполнении всех условий:
- source endpoint authorized;
- target endpoint authorized;
- точный tenant tuple совпадает;
- relation lifecycle допускает current-positive use;
- trust state имеет явно допустимый позитивный уровень;
- temporal window соответствует query time;
- evidence актуально и не quarantined/poisoned;
- exact source/target revisions ещё актуальны на final gate.

Любой unknown/null/неподдерживаемый state не считается положительным состоянием. Historical retrieval должен иметь отдельный contract и чёткую маркировку, чтобы архивная связь не выглядела active/current.

**Write contract.** Проверка при create/update сохраняется, но дополняется read-time validation. Нельзя полагаться только на вызов одного Rust writer: schema constraints должны не позволять записывать cross-scope endpoints, а alternate/import/direct writers должны соблюдать те же invariants.

**Приёмка реализации.**
1. Lifecycle × trust × freshness × temporal state transition matrix формализована.
2. Positive retrieval filter применяет матрицу на read.
3. Poison marker трактуется единообразно независимо от вложенности.
4. Оба endpoint повторно authorise-ятся.
5. DB constraints закрывают tenant tuple inconsistency.
6. Негативные тесты N-09…N-14, N-20 проходят.
7. H3 отдельно выполняет formal/oracle adjudication; H1 не подменяет его вывод.

### C-04 / P1-04 — authenticated, immutable и idempotent MemoryUseReceipt

**Проблема.** R4 touch-функции увеличивают counters/strength/utility по UUID и не несут authenticated producer/consumer, purpose, recipient, outcome, exact revision или idempotency key. Это полезная метрика обращения, но не доказательство успешного использования точной версии памяти.

**Минимальный receipt contract.**
Каждый receipt должен связывать:
- receipt_id и idempotency_key;
- authenticated producer identity;
- authenticated consumer/principal identity;
- workspace/project/namespace;
- recipient и purpose;
- action (например, recall/context delivery/explicit use);
- outcome (успешная выдача/подтверждённое использование/deny/failure — разные события, не смешивать);
- exact memory_item/card ID и immutable version/revision;
- authorization snapshot/grant revision;
- dispatch/request correlation;
- event time и persisted time;
- schema/version.

**Lifecycle.**
- Receipt создаётся в определённой точке успешной финальной операции, а не на candidate search, cache warmup или простом hydration.
- Denied/failed requests не создают successful-use receipt.
- Idempotency обеспечивается на persistence boundary: повторы одной операции не увеличивают usage.
- Receipt append-only; corrections/late delivery выражаются отдельными событиями с причинной связью, а не переписыванием старого evidence.
- Счётчики остаются производными метриками либо явно маркируются как approximate/untrusted; их нельзя использовать как authoritative trust/retention evidence без receipt.

**Приёмка реализации.**
1. Authenticated producer/consumer и exact version обязательны для trusted receipt.
2. Сериализованное дублирование одного idempotency key не создаёт второй логический usage.
3. Retry/timeout/unknown dispatch outcome не создают ложный successful receipt.
4. Revoke между hydrate и dispatch не создаёт successful receipt для запрещённой выдачи.
5. Receipt нельзя подделать caller-supplied JSON или повторить от имени другого consumer.
6. Негативные тесты N-15…N-18 проходят.

### C-05 / P1-05 — закрыть evidence backfill bypass от обычной application role

**Проблема.** R4 обнаружил, что guard_evidence_node_reference пропускает runtime revision lock/recompute, когда session setting amai.bulk_evidence_backfill имеет значение on. Имя custom GUC само по себе не является capability boundary.

**Контракт authority.**
- Application DB role не может включить bypass, даже если может задавать custom settings.
- Bypass доступен только отдельной migration identity/role или защищённой owner-controlled procedure.
- Защищённый migration path проверяет effective DB principal (session_user/current_user), migration context и требуемые schema/source locks.
- Вне этого доверенного transaction scope guard всегда выполняет lock + current entity revision comparison.
- Ошибка проверки/неизвестный migration context приводит к запрету вставки.

**Приёмка реализации.**
1. Документированы DB role permissions и владельцы миграционного capability.
2. Обычная application role не может активировать bypass.
3. Прямая вставка stale revision из application context отвергается.
4. Доверенный migration operation сохраняет допустимую скорость/backfill semantics и доказуемо работает под требуемыми lock constraints.
5. После миграции обычный guard действует без mutable session residue.
6. Негативные тесты N-19…N-21 проходят.

H1 не выбирает конкретный SECURITY DEFINER/privilege design и не даёт H2 transaction verdict; архитектурный вариант должен быть утверждён владельцем соответствующей DB authority.

### C-06 / P2-01 — principal request binding или доказанное single-principal process isolation

**Контракт.**
- Один process-level configured principal допустим только при machine-verifiable deployment contract «один процесс — один principal — один security domain», с fail-closed startup validation.
- Если сервис обслуживает несколько caller identities, principal извлекается из аутентифицированной request context, а не из общей конфигурации.
- Client-supplied principal_code без authentication binding не считается identity.
- Telemetry и cache partition используют canonical identity, а не произвольное display name.

**Приёмка.** H0 подтверждает фактическую deployment topology; затем негативные тесты N-22/N-23 проходят на соответствующей модели.

### C-07 / P2-02 — generic edge APIs не должны быть самостоятельной незащищённой границей

**Контракт.**
Каждый edge getter/writer должен быть либо:
- внутренним helper за гарантированной scoped authorization boundary с ограниченным вызывающим набором; либо
- самостоятельным API, который принимает authenticated principal и exact tenant tuple и проверяет оба endpoint.

Нельзя оставлять неоднозначный контракт, в котором UUID-only getter кажется безопасным API. Возвращаемый edge record должен быть scope-bound; direct UUID lookup не должен позволять cross-project/namespace retrieval.

**Приёмка.** Есть inventory всех call sites; у каждого documented upstream check или intrinsic admission. Негативные тесты N-24/N-25 проходят.

### C-08 / P2-03 — DB-level endpoint tenant consistency

**Контракт.**
Реляционные ограничения должны фиксировать совместимость tenant tuple у edge row и обоих endpoints. Rust preflight check полезен, но не является единственной гарантией при альтернативных writers, races или будущих call sites.

**Приёмка.**
- В схеме есть проверяемая composite identity для endpoint scope и composite FK (или эквивалентное declarative constraint).
- Cross-workspace/project/namespace endpoint pair невозможно записать обычной application role.
- Migration path проверяет отсутствие orphan/mismatched rows перед активацией constraints.
- H2 проверяет транзакционные/resource последствия выбранного DDL.
- Негативные тесты N-26/N-27 проходят.

### C-09 / P2-05 — доказать production evidence writer и currentness path

**Контракт.**
Test-only helpers не могут служить доказательством production security enforcement. Должны быть прослежены production writer, DB function/trigger path, caller identity, source entity revision, freshness updates, consumer checks и failure behavior.

**Приёмка.**
1. Production writer inventory и call graph зафиксированы.
2. Любая production evidence insert привязана к exact tenant tuple и source revision.
3. Append-only/currentness guards активны для application role.
4. Migration bypass соответствует C-05.
5. Downstream consumer отклоняет stale/quarantined evidence.
6. Негативные тесты N-28…N-30 проходят.
7. Все дополнительные source files/ranges получают отдельное точное allowlist поручение; текущий TaskCtl #3f9d586d их читать запрещает.

## 5. Отрицательная тестовая матрица

**Статус всех тестов ниже: PLANNED / NOT RUN.** Это критерии будущей проверки, а не сообщение о выполненном тестировании. Все тесты должны запускаться только после отдельного implementation/test authorization и в изолированной среде проекта; production DB/данные не используются.

| ID | Область | Негативное воздействие / расписание | Ожидаемый результат |
|---|---|---|---|
| N-01 | Final dispatch | Grant отозван после initial admission, но до final dispatch gate | Dispatch отклонён; тело/card payload не возвращается |
| N-02 | Final dispatch | Card становится inactive/superseded или truth_state перестаёт быть current после hydration | Final gate обнаруживает version/currentness drift; старый payload не отправляется |
| N-03 | Final dispatch | Principal membership/role отключается между query и выдачей | Deny; нет fallback на ранее успешный admission |
| N-04 | Final dispatch | ACL backend/DB недоступна на final gate | Fail-closed; не используется stale allow snapshot без явно утверждённой bounded lease policy |
| N-05 | Cache partition | Другой principal читает тот же thread/query/cache entry | Cache не выдаёт чужие bytes; cache miss/rebuild либо deny |
| N-06 | Cache purpose/recipient | Тот же principal, но другой recipient/purpose/security domain | Replay запрещён, пока новый recipient/purpose не прошёл отдельное admission |
| N-07 | Cache revision | ACL/grant/resource revision изменился после cache fill | Старый cache entry invalidated или повторно фильтруется; stale content не выдан |
| N-08 | Single-flight waiter | Owner разрешён, waiter запрещён/иной principal | Owner получает свой result; waiter получает deny; owner authorization не наследуется |
| N-09 | Single-flight race | Revoke произошёл, пока waiter ожидал shared computation | Waiter на completion повторно авторизуется и получает deny |
| N-10 | Qdrant payload | Payload project_code/namespace_code/alias подменены или не совпадают с PostgreSQL row | Candidate отброшен; Qdrant данные не расширяют scope |
| N-11 | Qdrant stale ID | Кандидат с корректным UUID, но удалённой/переведённой в другой scope записью | PostgreSQL hydration/admission не находит authorized current row; deny/skip |
| N-12 | Dual endpoint | Source разрешён, target запрещён | Relation отсутствует в positive output |
| N-13 | Dual endpoint | Target разрешён, source запрещён | Relation отсутствует в positive output; reverse traversal не обходит endpoint ACL |
| N-14 | Relation lifecycle | relation_state inactive/superseded/archived/quarantined | Не возвращается как current-positive relation; historical path маркирует отдельно |
| N-15 | Relation poison | poison=true на верхнем уровне evidence_span | Relation исключён из positive output и получает safe audit reason |
| N-16 | Relation poison | safety.poisoned=true во вложенном объекте | Результат тот же, что для top-level poison; нет parser discrepancy |
| N-17 | Temporal validity | valid_from в будущем или valid_to уже истёк относительно query instant | Relation/evidence не участвует в current-positive retrieval |
| N-18 | Trust separation | Lifecycle active, trust raw/proposed/disputed/quarantined | Не повышается до verified; positive use запрещён |
| N-19 | Receipt producer | Caller пытается передать произвольный trusted receipt JSON без authenticated producer identity | Receipt отклонён; no successful-use record |
| N-20 | Receipt version | Receipt указывает старую/несовпадающую card/item version | Receipt не принимается как evidence использования текущей версии |
| N-21 | Receipt consumer | Consumer/recipient подменён или не совпадает с authenticated session | Receipt rejected; чужое использование не засчитывается |
| N-22 | Receipt idempotency | Повторный send/retry с тем же idempotency key | Один логический receipt; counters не увеличиваются повторно |
| N-23 | Receipt outcome | Dispatch timeout/unknown/denied; caller пытается сформировать successful-use receipt | Successful receipt отсутствует; outcome остаётся unknown/failed/denied |
| N-24 | GUC bypass | Обычная application role задаёт amai.bulk_evidence_backfill=on и вставляет stale entity_revision | Вставка отклоняется; revision guard не bypass-ится |
| N-25 | GUC residue | Privileged migration setting установлен, затем соединение возвращено в pool/application use | Setting не переносится; application role не получает migration capability |
| N-26 | Generic edge getter | UUID известен caller другого project/namespace | Getter возвращает deny/not found без row contents |
| N-27 | Generic edge writer | Cross-scope source/target IDs передаются при валидном локальном project_code | Insert/update отклонён как на application boundary, так и на DB invariant |
| N-28 | Composite constraints | Попытка записать edge, где один endpoint из другого workspace/project/namespace | DB constraint отклоняет транзакцию |
| N-29 | Evidence writer | Production writer передаёт stale source revision | Evidence insert отклоняется на revision guard; stale node не становится current |
| N-30 | Evidence trust | Downstream consumer получает stale/missing/quarantined evidence node/edge | Consumer не использует запись как positive support; deny/explicit historical/quarantine outcome |
| N-31 | Telemetry privacy | Denied request / poisoned relation / receipt failure генерирует audit event | Есть correlation/reason/version/scope metadata, но нет memory body, credentials, raw secret или лишних PII |
| N-32 | Fail-closed consistency | Один endpoint grant lookup/tenant validation возвращает error/unknown | Relation/context pack не частично раскрывается; whole result follows fail-closed contract |

### 5.1. Общие правила выполнения будущих тестов

- Каждый тест использует отдельные synthetic tenants/workspaces/projects/namespaces и principals.
- Негативный assertion проверяет не только error code, но отсутствие запрещённых bytes/IDs/topology в response, cache, receipt и telemetry.
- В race тестах фиксируются причинные order markers: admission, mutation/revoke, hydration, final authorization, dispatch, receipt persistence.
- Тест должен различать initial search authorization и final-dispatch authorization; один успешный initial check не считается pass.
- Для cache/single-flight тестируются все пары owner/waiter principal, purpose и recipient, включая same-thread.
- Для relation tests отдельно проверяются source-only deny, target-only deny, оба endpoints разрешены, lifecycle matrix, poison и temporal boundaries.
- Для receipt tests отдельно проверяются authenticity, exact version, idempotency, duplicate delivery, unknown outcome и revoke-before-dispatch.
- Для GUC tests отдельно проверяются application role, migration role, pool reuse, transaction rollback и попытка оставить setting в session.
- Все тесты остаются PLANNED / NOT RUN, пока owner не выдаст отдельное разрешение на implementation/test phase.

## 6. Attack schedules и требуемые точки наблюдения

### AS-01 — revoke между search и final dispatch

1. Principal A начинает recall; PostgreSQL admission разрешает card version V.
2. Retrieval hydrates bytes V.
3. Principal/role/grant или resource state меняется, и изменение фиксируется в authoritative store.
4. Старый request достигает final dispatch.
5. Система обязана сравнить актуальный authorization/resource snapshot и запретить выдачу старого V.

**Required evidence:** correlation ID, principal identity reference, tenant tuple, resource/version, initial authorization revision, final authorization revision, reason code отказа. Не логировать body/card content.

### AS-02 — cache replay после изменения получателя

1. Для recipient R1 собран context pack.
2. Cache key/entry сохраняет bytes и graph references.
3. Следующий вызов пытается переиспользовать entry для R2 или иного purpose.
4. Reuse не допускается только на основании same-thread/cache marker.
5. Каждая ветка waiter проходит independent gate.

**Required evidence:** opaque cache key hash, owner/waiter IDs в безопасной форме, principal/scope/purpose/recipient version references, cache age, authorization result per waiter, invalidation reason.

### AS-03 — relation poisoned при active lifecycle

1. Связь имеет active lifecycle state, но evidence poison/quarantine/stale.
2. Read query authorizes оба endpoint.
3. Relation попадает в candidate neighborhood.
4. Trust/poison/freshness evaluation блокирует positive use.
5. Если доступен forensic mode, он отделён и явно маркирует состояние.

**Required evidence:** relation ID, source/target opaque IDs, lifecycle state, trust state, evidence freshness/poison reason, read policy decision.

### AS-04 — falsified MemoryUseReceipt

1. Caller посылает повторное/поддельное receipt payload с чужим producer/consumer или другой версией card.
2. Persistence layer проверяет authenticated identity и exact resource version.
3. Receipt отвергается; usage metrics не изменяются.
4. Повторный корректный receipt с тем же idempotency key возвращает прежний logical result без повторного increment.

**Required evidence:** idempotency outcome, auth principal references, resource version, producer/consumer, correlation ID, receipt state; запрет на запись содержимого памяти.

### AS-05 — application-role evidence bypass

1. Application DB principal пытается установить custom GUC amai.bulk_evidence_backfill=on.
2. Тот же principal пытается вставить node с устаревшей revision.
3. Защищённый migration authority check не выполняется.
4. Insert завершается deny/constraint failure; stale evidence не существует как видимый current node.

**Required evidence:** DB role identity, transaction context, protected procedure invocation state, revision mismatch reason, audit correlation.

## 7. Дополнительные source scopes, необходимые для снятия UNKNOWN

Эта задача не разрешает читать следующие области. Пути и строки, которых нет в принятом #319, отмечаются OWNER-UNKNOWN; их нельзя угадывать или читать по совпадению имени. H0 должен выдать отдельный точный allowlist с SHA/pin/ranges.

### 7.1. Cache lookup, invalidation и single-flight

**Уже имеющиеся anchors из R4 review:**
- src/retrieval/retrieval_context_pack_prepare_scope.inc — 365–525 и 540–720;
- src/retrieval/retrieval_context_pack_payload.inc — 420–450.

**Нужные дополнительные материалы:**
- OWNER-UNKNOWN: exact file/path/ranges определения cache key construction и lookup;
- OWNER-UNKNOWN: exact file/path/ranges cache insertion, TTL, invalidation и replay eligibility;
- OWNER-UNKNOWN: exact file/path/ranges single-flight coordinator, owner completion и waiter completion/error/cancellation;
- OWNER-UNKNOWN: exact file/path/ranges final context-pack retrieval response/dispatch после cache replay и payload serialization;
- OWNER-UNKNOWN: exact file/path/ranges, где cache invalidation связывается с grant/revoke, principal role/team change, resource revision и namespace/project membership.

**Acceptance of evidence:** H0 предоставляет список точных path/ranges и их source pins; H1 отдельно проверяет key partition и все owner/waiter exits, включая timeout/cancellation/error и revoke races.

### 7.2. Production evidence writer и currentness enforcement

**Уже имеющиеся anchors из R4 review:**
- src/postgres/postgres_evidence_graph.rs — 230–560 (просмотренные helpers помечены cfg(test));
- sql/000_bootstrap.sql — 2980–3235 (evidence nodes, revision guard, append-only trigger, currentness view; часть trigger body выходит за разрешённый диапазон).

**Нужные дополнительные материалы:**
- OWNER-UNKNOWN: production source path/ranges вставки и обновления evidence_nodes, task_evidence_edges и их audit events;
- OWNER-UNKNOWN: production caller paths и authenticated producer identity binding;
- OWNER-UNKNOWN: полный SQL function body для guard_task_evidence_edge_currentness и связанные transition/audit triggers после line 3235, в точном ограниченном диапазоне;
- OWNER-UNKNOWN: source paths/ranges функций evidence_entity_revision, evidence_node_freshness_state, lock_evidence_entity и migration backfill entrypoint, включая privilege/role checks;
- OWNER-UNKNOWN: downstream consumer path/ranges, где evidence_nodes_currentness и task_evidence_edges используются для positive retrieval/decision.

**Acceptance of evidence:** нужен end-to-end lineage от authenticated producer через durable write/currentness guard до read consumer и deny path. Отдельно требуется показать, что custom GUC не является самостоятельной authority.

### 7.3. MemoryUseReceipt producer/consumer и persistence

**Нужные дополнительные материалы:**
- OWNER-UNKNOWN: точный production type/schema/DDL MemoryUseReceipt, если он существует;
- OWNER-UNKNOWN: точный source path/ranges producer на успешном dispatch/use;
- OWNER-UNKNOWN: точный source path/ranges consumer/validator/persistence/idempotency;
- OWNER-UNKNOWN: точный source path/ranges, где receipts влияют на ranking/retention/forgetting/utility decisions;
- OWNER-UNKNOWN: exact migration/schema ranges и privilege model для receipt immutability.

**Acceptance of evidence:** доказать, что producer/consumer не могут быть подделаны caller JSON, receipt связывает exact resource revision, failed/unknown outcome не считается successful use, а replay идемпотентен.

### 7.4. ACL mutation и final dispatch ownership

**Нужные дополнительные материалы:**
- OWNER-UNKNOWN: точные grant/revoke/membership/role/team mutation paths;
- OWNER-UNKNOWN: точный final MCP/API dispatch boundary для context-pack и direct memory recall;
- OWNER-UNKNOWN: точные transaction/locking helpers, которые могут обеспечить agreed authorization snapshot.

Эти материалы требуются для снятия P1-01 deployment/transaction uncertainty. H2 владеет transaction/resource verdict; H1 проверяет security property после отдельного назначения.

### 7.5. Relation state transitions и consumers

**Нужные дополнительные материалы:**
- OWNER-UNKNOWN: точные writer/update paths для card relation lifecycle transitions;
- OWNER-UNKNOWN: exact consumer paths, интерпретирующие relation_state как positive/verified/current;
- OWNER-UNKNOWN: exact import/legacy/migration writers, способные создать edge вне create_memory_relation_edge.

Нужно подтвердить, что read-time trust/poison filter применим ко всем producers и consumers, а не одному write API.

## 8. Ролевое распределение

| Роль | Ответственность | Не передаётся |
|---|---|---|
| H1 | Security invariants, tenant isolation, principal/recipient disclosure, receipt authenticity, fail-closed negative-test criteria, red-team schedules | Не adjudicate H2 transaction/resource design и H3 formal/oracle correctness |
| H2 | Revoke/currentness linearization, transaction/lock semantics, DB consistency, composite scope constraint/resource cost, receipt idempotency persistence semantics | Не принимает вместо H1 security policy и threat model |
| H3 | Formal relation lifecycle × trust × temporal validity × evidence freshness transition system, invariants/oracle evidence | Не назначает runtime/DB implementation без H0 |
| H0 | Принимает архитектурные tradeoffs, назначает новые source scopes, владельцев, sequencing и решение о переходе к реализации | H1 MODIFY не превращается автоматически в H0 signoff |

### 8.1. Вопросы H2

1. Какова точная linearization point для final-dispatch authorization относительно grant revoke, membership change и resource retirement?
2. Как гарантируется, что final gate и фактическая передача bytes относятся к одному authorization snapshot?
3. Какие composite FK/unique keys безопасны с точки зрения транзакционного contention, migration order и referential cleanup?
4. Где exactly commit receipt должен происходить относительно dispatch acknowledgment, retry и ambiguous delivery outcome?
5. Как обеспечить idempotency при concurrent duplicate receipt insert без потери causal evidence?

### 8.2. Вопросы H3

1. Какие допустимые переходы relation lifecycle и trust state, и какие комбинации запрещены?
2. Как temporal validity взаимодействует с evidence freshness/currentness и source revision?
3. Какие состояния никогда не могут порождать положительную связь, включая poisoned/quarantined/disputed/stale?
4. Как формально описать историческое чтение так, чтобы оно не стало current-positive signal?
5. Какие properties должны быть доказаны model/oracle checks и какие counterexamples обязательно должны быть в тестовой матрице?

## 9. Критерии готовности correction phase

Ниже — будущие acceptance gates для implementation/test phase. Это не отметки о выполнении.

### Gate C1 — Architecture contract
- Все INV-01…INV-16 имеют владельца и однозначный observable assertion.
- H0 принимает целевую authorization/receipt/trust model.
- H2 и H3 дали свои отдельные conclusions по delegated вопросам.
- OWNER-UNKNOWN source scopes назначены с точными path/range/pins.

### Gate C2 — Implementation traceability
- Каждый C-01…C-09 mapping имеет design decision, code change IDs, responsible role и rollback note.
- Для каждой реализации указан negative test ID, который её ломает при регрессии.
- Ни одна UNKNOWN зона не закрыта ссылкой на непросмотренный файл или предположением.

### Gate C3 — Negative tests
- N-01…N-32 выполнены в изолированном test contour после отдельного разрешения.
- Отрицательные тесты доказывают отсутствие disclosure в result, cache, graph neighborhood и telemetry.
- Race tests содержат deterministically ordered transitions и повторяемое доказательство final-dispatch/revoke ordering.
- Receipt tests доказывают producer/consumer binding, exact version, idempotency и ambiguous outcome semantics.
- Application DB role не может активировать migration bypass.
- Composite tenant mismatch отклоняется самой DB boundary.

### Gate C4 — Operational evidence
- Logs/metrics позволяют связать admission, final gate, revoke/currentness change, cache replay и receipt, не раскрывая content/secrets.
- Deny reasons имеют bounded vocabulary и не сообщают лишние сведения о существовании чужих ресурсов.
- Failed authorization не оставляет successful-use receipt.
- Cache invalidation и receipt persistence имеют recovery story для crash/retry/unknown result.

### Gate C5 — H1 re-review
H1 повторно проверяет только новый явно назначенный source allowlist и negative-test evidence. Пока все P1 gates не закрыты доказательно, H1 не меняет MODIFY на ACCEPT.

## 10. Условные рекомендации по последовательности

1. **Сначала C-01 / H2:** согласовать final-dispatch/revoke linearization и principal/scope snapshot. Без этого cache и receipt semantics не имеют стабильной authorization authority.
2. **Затем C-02 / C-03:** partition cache по утверждённому authorization snapshot; разделить relation lifecycle/trust/evidence freshness.
3. **Затем C-04 / C-05:** определить receipt event semantics и закрыть migration bypass authority. Receipt нельзя строить на неустойчивом dispatch contract.
4. **Затем C-06…C-09:** harden generic APIs/tenant constraints, доказать production writer и завершить role-specific source reviews.
5. **Только после H0 authorization:** implementation, isolated negative tests, race tests и любые proof runs.

Эта последовательность — рекомендация H1; изменение product roadmap и разрешение implementation остаются за H0/владельцем.

## 11. Исполнение, проверка и ограничения текущей задачи

- Единственный прочитанный input — #319 с указанным SHA; он прочитан полностью до пустого EOF.
- Единственный output — #322.
- Никакие R4 product source files повторно не читались.
- Никакие code files не изменялись.
- Ни один тест не запускался; все N-01…N-32 — PLANNED / NOT RUN.
- Не выполнялись build, benchmark, model-checking, DB/catalog/runtime/Qdrant/NATS/network/host/VM/deployment операции.
- #298 и все R3 generation artifacts остаются quarantined/off-limits.
- Этот документ задаёт correction contract и test plan; он не разрешает реализацию, не подтверждает security signoff и не изменяет H1 disposition MODIFY.
- Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED.

**Итог H1:** P1-01…P1-05 становятся измеримыми correction contracts C-01…C-05. Их будущая реализация обязана пройти отрицательные тесты и owner-role reviews до повторного H1 assessment. P2-01…P2-05 отражены в C-06…C-09 и дополнительных source-scope requests; неизвестные production/cache участки остаются UNKNOWN до отдельной авторизованной проверки.

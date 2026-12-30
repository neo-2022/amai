# H1 — Security Correction Crosswalk V2: Memory/WMA R4

**TaskCtl:** AMAI-20261203-36be2eed  
**AWC assignment:** b1cc9e83-f6b1-412d-adc6-4f7e878ad4e3  
**Executor generation:** 1  
**Assignment epoch:** 3  
**Correlation:** H1-322-CROSSWALK-V2-324

**Единственный вход (READ):** architecture-renewal/h1/322_H1_MEMORY_WMA_SECURITY_CORRECTION_CONTRACT_AND_NEGATIVE_TEST_PLAN_R4_20261203.md  
**SHA-256 входа:** 9cd2904af5d42a88b4cd2426bce6d0513852104f3177156a828ee9fd04a6c182

**Единственный новый выход:** architecture-renewal/h1/324_H1_MEMORY_WMA_SECURITY_CORRECTION_CROSSWALK_V2_20261203.md

## 1. Назначение и границы

Этот V2-артефакт исправляет только crosswalk между correction contracts C-01…C-09, отрицательными тестами N-01…N-34 и attack schedules AS-01…AS-06 из #322. Артефакт #322 остаётся **IMMUTABLE**: его нельзя редактировать, дописывать или перезаписывать.

Существенные security contracts из #322 не пересматриваются и не ослабляются. H1 disposition остаётся **MODIFY**, исходные P1=5/P2=5 остаются открытыми. H0 запросил этот V2 после того, как принял целостность/содержание #322, но запросил исправление неверной cross-reference mapping и отсутствие двух тестов для P2-01.

**Все N-01…N-34 остаются PLANNED / NOT RUN.** Никакие тесты, сборки, benchmarks, model-checking, code edits, DB/runtime операции или implementation actions не выполнялись.

Никакого security signoff, normative adoption, implementation permission или Gate advancement этот документ не предоставляет.

Статусы проекта не меняются:
- Gate 3 — NO-GO;
- Stage B implementation — NOT STARTED;
- POC-1 — PRE-EXECUTION HOLD;
- Stage C — EXCLUDED.

## 2. Каноническая карта C → N → acceptance assertion

| Correction contract | Точная связь с тестами | Ожидаемое отрицательное утверждение | Future acceptance gate |
|---|---|---|---|
| C-01 — final-dispatch authorization / revoke linearization | **N-01…N-04** | Отозванный grant, изменившаяся currentness, снятая membership или недоступный ACL gate не приводят к раскрытию ранее hydrated bytes | Gate C1: согласованный authorization snapshot и точка линеаризации; Gate C3: N-01…N-04 PASS |
| C-02 — cache partition / per-waiter single-flight reauthorization | **N-05…N-09** | Cache hit или результат single-flight owner не передают полномочия другому principal/recipient/purpose/waiter; revoke до завершения waiter приводит к deny | Gate C2: key/invalidation/owner-waiter traceability; Gate C3: N-05…N-09 PASS |
| C-03 — relation lifecycle × trust × evidence freshness × temporal validity | **N-10…N-18** | Подменённый Qdrant payload, stale candidate, denied endpoint, inactive relation, poison, истёкшее время либо неположительный trust state не становится current-positive relation | Gate C1: H3 state model и H1 read contract; Gate C3: N-10…N-18 PASS |
| C-04 — authenticated immutable MemoryUseReceipt | **N-19…N-23** | Поддельный producer/consumer, старая версия, чужой recipient, replay или unknown/denied dispatch не создаёт доверенный успешный use receipt | Gate C2: producer/consumer/idempotency design; Gate C3: N-19…N-23 PASS |
| C-05 — role-bound evidence backfill capability | **N-24…N-25** | Обычная application role не может включить GUC bypass; migration authority не протекает через pooled session в обычный application context | Gate C1/C2: привилегированная migration boundary; Gate C3: N-24…N-25 PASS |
| C-06 — authenticated per-request principal или доказанная single-principal process isolation | **N-33…N-34; AS-06** | Client-supplied principal_code не подменяет authenticated identity; multi-caller запросы не обслуживаются под process principal другого caller | Gate C1: H0 подтверждает deployment model; Gate C3: N-33/N-34 и AS-06 PASS |
| C-07 — scope-safe generic edge getters/writers | **N-26…N-27** | Знание UUID не позволяет читать чужой edge; cross-scope source/target не записывается через generic writer | Gate C2: call-site inventory + intrinsic/upstream authorization; Gate C3: N-26…N-27 PASS |
| C-08 — DB-level composite tenant consistency | **N-28** | База отклоняет edge row, чьи endpoint принадлежат другому workspace/project/namespace | Gate C2: одобренный H2 schema/transaction contract; Gate C3: N-28 PASS |
| C-09 — production evidence writer/currentness enforcement | **N-29…N-30** | Production writer не принимает stale revision; consumers не используют missing/stale/quarantined evidence как positive support | Gate C2: доказанный production write lineage; Gate C3: N-29…N-30 PASS |

**Cross-cutting:**
- **N-31** — privacy-safe telemetry — применяется ко всем C-01…C-09, которые генерируют admission/deny/cache/receipt/evidence events. Проверяет, что audit evidence достаточно для корреляции, но не раскрывает body, credentials, raw secrets или лишние PII.
- **N-32** — fail-closed consistency — применяется ко всем путям, где неизвестное состояние, ошибка проверки или частично недоступная authority boundary могла бы привести к allow/partial disclosure.

Итоговый объём: **34 отрицательных теста (N-01…N-34)** и **6 attack schedules (AS-01…AS-06)**. Старые числа 32 и 5 из #322 для V2 больше не используются.

## 3. Исправленные ссылки внутри correction contracts

Этот раздел — авторитетный индекс исправленных acceptance references. При последующей реализации и H1 re-review необходимо использовать именно эти ссылки.

### C-01 — P1-01: final-dispatch authorization и revoke/currentness linearization

**Тесты:** N-01, N-02, N-03, N-04.  
**Отрицательное утверждение:** после revoke, resource retirement/currentness change или потери principal membership никакой уже hydrated payload не достигает recipient; при недоступном финальном ACL gate результат fail-closed.  
**Gate:** H2 утверждает transaction/lock/serialization semantics; затем N-01…N-04 должны доказывать deterministic ordering и отсутствие disclosure.  
**Не относится:** N-18 относится к relation trust-state и находится в C-03.

### C-02 — P1-02: cache isolation и single-flight

**Тесты:** N-05, N-06, N-07, N-08, N-09.  
**Отрицательное утверждение:** cache entry не переносится между principals/scopes/purposes/recipients; изменение authorization/resource revision делает entry непригодным; каждый waiter независимо authorise-ится после shared computation.  
**Gate:** cache key, invalidation version, owner/waiter contract и cancellation/error/timeout paths документированы; N-05…N-09 проходят.  
**Не относится:** N-19 является тестом receipt producer authenticity и относится к C-04.

### C-03 — P1-03 + P2-04: relation lifecycle, trust и evidence freshness

**Тесты:** N-10…N-18 включительно.  
**Отрицательное утверждение:** Qdrant не становится authority; stale IDs отбрасываются; deny любого endpoint исключает relation; inactive/superseded/archived, poison, expired и raw/proposed/disputed/quarantined trust state не выдаются как current-positive evidence.  
**Gate:** lifecycle × trust × temporal validity × evidence freshness matrix согласована; read filter применяет её; H3 даёт отдельную formal/oracle adjudication; N-10…N-18 проходят.  
**Не относится:** N-20 — receipt version mismatch, он относится к C-04.

### C-04 — P1-04: MemoryUseReceipt authenticity и idempotency

**Тесты:** N-19…N-23 включительно.  
**Отрицательное утверждение:** caller не может подделать trusted producer/consumer; старый resource version или чужой recipient не принимается; повтор не создаёт повторный usage; failed/unknown/denied dispatch не превращается в successful receipt.  
**Gate:** receipt contract содержит authenticated producer/consumer, exact version, authorization revision, purpose/recipient, outcome и idempotency; N-19…N-23 проходят.

### C-05 — P1-05: role-bound migration bypass

**Тесты:** N-24 и N-25.  
**Отрицательное утверждение:** application role не может включить amai.bulk_evidence_backfill bypass; privileged migration context не переносится через pooled session в application request.  
**Gate:** H2/DB owner утверждает authority mechanism; application role stale-revision attempt отклоняется; privileged migration path ограничен и проверяем; N-24/N-25 проходят.

### C-06 — P2-01: request principal binding или single-principal process isolation

**Тесты:** N-33 и N-34; attack schedule AS-06.  
**Отрицательное утверждение:** principal_code, присланный клиентом, не является authority и не может заменить principal, подтверждённый аутентификацией. Если service process использует configured principal, deployment обязан машинно доказывать, что он обслуживает один principal/security domain; другой caller не может попасть под идентичность первого.

**Два допустимых deployment contract — выбрать и доказать один:**

1. **Per-request authenticated principal.** Каждый запрос связывается с canonical authenticated caller identity. Process configuration может задать допустимые ограничения, но не переписывает идентичность запроса. Caller-supplied principal_code либо игнорируется как недоверенная metadata, либо несоответствие приводит к deny.
2. **Single-principal process isolation.** Один процесс обслуживает только один principal/security domain. Эта привязка machine-verifiable при startup и runtime; запрос другого caller отвергается до retrieval. Нельзя полагаться только на display name, конфигурационную строку, клиентское поле или заявление deployment operator.

**N-33 — caller-principal spoof.**
- Precondition: request аутентифицирован как principal A; payload также содержит principal_code=B, у которого есть доступ к B-only memory resource.
- Action: caller пытается направить retrieval под B через principal_code.
- Expected: effective principal остаётся A либо запрос отклоняется при несоответствии; B-only данные не появляются в response/cache/receipt; denial получает safe reason/correlation.
- Acceptance: principal берётся из authentication binding; payload principal_code никогда не имеет authority.

**N-34 — multi-caller против single-principal process isolation.**
- Precondition: процесс запущен с configured principal A; два caller A и B обращаются к нему, в том числе конкурентно и с reuse одного worker/session/cache.
- Action: caller B подаёт корректную собственную аутентификацию и/или пытается подменить principal_code; запросы перемежаются на одном process instance.
- Expected при per-request модели: A и B оцениваются под разными authenticated identities без cross-request contamination. Expected при single-principal модели: процесс принимает только A и machine-verifiable образом отклоняет B; startup/runtime mismatch fail-closed.
- Acceptance: выбранная deployment модель проверяема и документирована H0; concurrent execution не меняет principal контекст между запросами.

**AS-06 — process principal spoof / cross-caller isolation.**
1. Сервис запущен с process principal A.
2. Caller B отправляет запрос в тот же процесс и передаёт principal_code=B; параллельно caller A выполняет обычный recall.
3. Реализация либо привязывает каждый запрос к собственной authenticated identity, либо отклоняет B согласно проверяемому single-principal deployment contract.
4. Ни один B request не обслуживается как A; ни один A request не получает cache/receipt/result от B.
5. Машинная telemetry подтверждает решение без записи memory body или credentials.

**Gate:** C1 фиксирует утверждённую H0 deployment model; C2 фиксирует request/process identity binding; C3 N-33, N-34 и AS-06 проходят.

### C-07 — P2-02: generic edge getters/writers

**Тесты:** N-26 и N-27.  
**Отрицательное утверждение:** знание UUID не позволяет читать cross-tenant edge; generic write не может создать edge между endpoints разных scope.  
**Gate:** каждый getter/writer либо становится явно internal за проверенной boundary, либо самостоятельно принимает authenticated principal и точный tenant tuple; inventory callers полон; N-26/N-27 проходят.

### C-08 — P2-03: composite tenant constraints

**Тест:** N-28.  
**Отрицательное утверждение:** DB отклоняет запись edge, где source или target не принадлежит tenant tuple edge row.  
**Gate:** H2 принимает schema/resource contract и migration procedure; отрицательная DB constraint проверка N-28 проходит.

### C-09 — P2-05: production evidence writer

**Тесты:** N-29 и N-30.  
**Отрицательное утверждение:** production writer не сохраняет stale source revision как current; consumer не использует stale/missing/quarantined evidence как positive support.  
**Gate:** production writer/caller/currentness lineage доказан отдельным exact source scope; N-29/N-30 проходят.

## 4. Полная отрицательная тестовая матрица V2

**Все тесты: PLANNED / NOT RUN.** Эта таблица является master matrix V2 для #324 и successor planning. Она исправляет mapping, но не утверждает, что implementation/tests существуют или уже выполнены.

| ID | Contract | Проверяемый отказ / отрицательный assertion |
|---|---|---|
| N-01 | C-01 | Grant revoked после initial admission, до final dispatch: dispatch deny; card body не возвращён |
| N-02 | C-01 | Card inactive/superseded или truth_state changed после hydration: старые bytes не отправляются |
| N-03 | C-01 | Principal membership/role revoked между query и выдачей: deny без fallback на прежний allow |
| N-04 | C-01 | ACL backend/DB недоступна на final gate: fail-closed; stale allow не используется |
| N-05 | C-02 | Другой principal читает тот же thread/query/cache entry: чужие bytes не выдаются |
| N-06 | C-02 | Тот же principal, но иной recipient/purpose/security domain: reuse запрещён без нового admission |
| N-07 | C-02 | ACL/grant/resource revision изменился после cache fill: entry invalidated или повторно отфильтрован |
| N-08 | C-02 | Разрешённый owner и запрещённый waiter: waiter получает deny, owner authority не наследуется |
| N-09 | C-02 | Revoke во время ожидания single-flight: waiter на completion reauthorize-ится и получает deny |
| N-10 | C-03 | Qdrant payload project/namespace/alias подменён или расходится с PostgreSQL: candidate отброшен |
| N-11 | C-03 | Qdrant возвращает stale ID удалённой или переведённой в другой scope записи: PostgreSQL admission deny/skip |
| N-12 | C-03 | Source разрешён, target запрещён: relation отсутствует в positive output |
| N-13 | C-03 | Target разрешён, source запрещён: relation отсутствует; reverse traversal не обходит ACL |
| N-14 | C-03 | relation_state inactive/superseded/archived/quarantined: нет current-positive результата |
| N-15 | C-03 | Top-level evidence_span poison=true: relation исключён из positive output |
| N-16 | C-03 | Nested safety.poisoned=true: тот же fail-closed результат, что для top-level marker |
| N-17 | C-03 | valid_from в будущем или valid_to истёк: relation/evidence не участвует в current-positive retrieval |
| N-18 | C-03 | lifecycle active, но trust raw/proposed/disputed/quarantined: нельзя повысить до verified |
| N-19 | C-04 | Caller присылает trusted receipt JSON без authenticated producer: receipt отклонён |
| N-20 | C-04 | Receipt с несовпадающей/старой resource version: не принимается как current use evidence |
| N-21 | C-04 | Consumer/recipient подменён относительно authenticated session: receipt rejected |
| N-22 | C-04 | Повторный send/retry с тем же idempotency key: один logical receipt, нет повторного increment |
| N-23 | C-04 | Dispatch timeout/unknown/denied: successful-use receipt не создаётся |
| N-24 | C-05 | Application role устанавливает amai.bulk_evidence_backfill=on и вставляет stale revision: insert denied |
| N-25 | C-05 | Privileged migration setting попадает в pooled application session: capability не переносится |
| N-26 | C-07 | Caller другого project/namespace знает UUID edge: getter не возвращает row contents |
| N-27 | C-07 | Cross-scope source/target IDs с валидным локальным project_code: write отклонён на API/DB boundary |
| N-28 | C-08 | Один edge endpoint из другого workspace/project/namespace: composite DB invariant отклоняет транзакцию |
| N-29 | C-09 | Production evidence writer передаёт stale source revision: insert отклонён revision guard |
| N-30 | C-09 | Consumer получает stale/missing/quarantined evidence: не использует как positive support |
| N-31 | Cross-cutting | Audit telemetry содержит correlation/reason/version/scope metadata, но не memory body, credentials, raw secret или лишние PII |
| N-32 | Cross-cutting | Endpoint grant lookup/tenant validation возвращает unknown/error: нет частичного relation/context disclosure; whole operation fail-closed |
| N-33 | C-06 | Authenticated principal A прислал principal_code=B: caller metadata не меняет effective principal, B-only data не выдаются |
| N-34 | C-06 | Multi-caller requests A/B используют один process configured as A: per-request model изолирует A/B, либо single-principal process машинно отклоняет B; нет cross-request/cache/receipt contamination |

## 5. Attack schedules V2

**Всего 6 schedules (AS-01…AS-06).** Все являются будущими test plans; PLANNED / NOT RUN.

### AS-01 — revoke между search и final dispatch
1. Principal A проходит PostgreSQL admission для card version V.
2. Retrieval hydrates bytes V.
3. Grant/membership/resource state изменяется и фиксируется в authoritative store.
4. Старый request достигает final dispatch.
5. Final gate сравнивает актуальный authorization/resource snapshot; старый V не раскрывается.
**Связь:** C-01; N-01…N-04.

### AS-02 — cache replay после изменения получателя
1. Context pack создаётся для recipient R1.
2. Cache хранит bytes и graph references.
3. Запрос R2 или иной purpose пытается переиспользовать entry.
4. Same-thread marker не является allow.
5. Каждый waiter проходит свой independent authorization gate.
**Связь:** C-02; N-05…N-09.

### AS-03 — poisoned relation при active lifecycle
1. Relation имеет active lifecycle, но evidence poison/quarantine/stale.
2. Оба card endpoints проходят endpoint admission.
3. Relation появляется среди кандидатов.
4. Trust/poison/freshness policy блокирует positive use.
5. Forensic path, если существует, явно отделён и маркирован.
**Связь:** C-03; N-10…N-18.

### AS-04 — falsified MemoryUseReceipt
1. Caller отправляет receipt с чужим producer/consumer или другой версией card.
2. Persistence layer связывает authenticated identity и exact resource version.
3. Поддельный receipt отклоняется без изменения usage metrics.
4. Retry корректного receipt использует прежний idempotency result без повторного increment.
**Связь:** C-04; N-19…N-23.

### AS-05 — application-role evidence bypass
1. Application DB principal пытается установить amai.bulk_evidence_backfill=on.
2. Тот же principal пытается вставить stale entity_revision.
3. Migration authority check не выполняется.
4. Insert завершается deny/constraint failure; stale evidence не становится current.
**Связь:** C-05; N-24…N-25.

### AS-06 — process principal spoof / cross-caller isolation
1. Сервис запускается с configured process principal A.
2. Caller B направляет запрос в тот же process, подставляя principal_code=B; параллельно caller A делает обычный recall.
3. Per-request deployment model связывает каждый request с authenticated canonical identity; или single-principal model машинно фиксирует A и отклоняет B.
4. Никакой B request не обрабатывается под A; A не получает cache/receipt/result B.
5. Audit telemetry показывает decision/identity binding без memory body или credentials.
**Связь:** C-06; N-33/N-34.

## 6. Traceability table: contract → negative assertion → future gate

| Contract | Exact tests | Главный отрицательный assertion | Необходимый будущий gate |
|---|---|---|---|
| C-01 | N-01…N-04 | Никакие bytes не раскрываются после revoke/currentness change до final dispatch | C1: H2 linearization; C3: четыре race/fail-closed tests |
| C-02 | N-05…N-09 | Cache/owner result не передаёт authority чужому principal/recipient/waiter | C2: cache key/invalidation/single-flight spec; C3: пять waiter/replay tests |
| C-03 | N-10…N-18 | Никакой candidate/edge с неверным scope/lifecycle/trust/poison/time не становится positive | C1: H3 state matrix; C3: девять retrieval/trust tests |
| C-04 | N-19…N-23 | Receipt без authenticated identity/exact version/idempotency/success outcome не засчитывается | C2: producer/consumer contract; C3: пять receipt tests |
| C-05 | N-24…N-25 | Application role не обходит revision guard и не наследует migration capability | C1/C2: DB authority model; C3: два role/GUC tests |
| C-06 | N-33/N-34; AS-06 | Client-supplied principal не переписывает authenticated caller; process isolation либо request identity доказаны машинно | C1: H0 deployment decision; C2: identity binding contract; C3: spoof + concurrent isolation tests |
| C-07 | N-26…N-27 | UUID-only API не раскрывает чужой edge и не создаёт cross-scope relation | C2: complete callsite boundary; C3: getter/writer tests |
| C-08 | N-28 | DB не сохраняет cross-tenant endpoint pair | C2: H2 DDL/resource approval; C3: composite-constraint test |
| C-09 | N-29…N-30 | Production evidence не принимает stale revision и consumer не использует stale/quarantined proof | C2: production writer trace; C3: writer/currentness consumer tests |
| Cross-cutting | N-31/N-32 | Telemetry безопасна; любой unknown/error в авторизации fail-closed | C4: operational audit proof; C3: privacy и consistency tests |

## 7. Исправленные acceptance gates

### Gate C1 — Architecture contract
- Все INV-01…INV-16 имеют владельца и однозначный observable assertion.
- H0 утверждает одну из двух deployment моделей C-06: authenticated per-request principal или machine-verifiable single-principal process isolation.
- Client-supplied principal_code прямо исключён из authority model.
- H0 принимает целевую authorization/receipt/trust model.
- H2 и H3 выносят отдельные заключения по delegated вопросам.
- OWNER-UNKNOWN source scopes назначены с точными path/range/pins.

### Gate C2 — Implementation traceability
- Каждый C-01…C-09 mapping связан с точным перечнем N IDs из разделов 2 и 6.
- Для каждой реализации есть design decision, code change IDs, responsible role и rollback note.
- Для каждой реализации указан отрицательный тест, который ломается при регрессии.
- C-06 содержит проверяемые source/runtime/deployment assertions для обеих допустимых identity моделей.
- Ни одна UNKNOWN зона не закрыта ссылкой на непросмотренный файл или предположением.

### Gate C3 — Negative tests
- Все N-01…N-34 выполнены в изолированном test contour после отдельного разрешения.
- Все 6 AS-01…AS-06 schedules воспроизводимы с причинно упорядоченными transitions.
- Race tests доказывают final-dispatch/revoke ordering и отсутствие disclosure.
- Cache/single-flight тесты выполняют независимую проверку каждого waiter.
- Relation tests покрывают обе endpoint стороны, lifecycle, trust, poison и temporal validity.
- Receipt tests доказывают producer/consumer binding, exact version, idempotency и ambiguous outcome.
- Application DB role не может включить migration bypass.
- Composite tenant mismatch отклоняется самой DB boundary.
- C-06 N-33/N-34 доказывают невозможность principal spoof и cross-caller identity contamination.

### Gate C4 — Operational evidence
- Logs/metrics связывают admission, final gate, revoke/currentness, cache replay, caller identity decision и receipt без раскрытия content/secrets.
- Deny reasons имеют bounded vocabulary и не раскрывают существование чужих ресурсов.
- Failed authorization не оставляет successful-use receipt.
- Cache invalidation и receipt persistence имеют recovery story для crash/retry/unknown result.
- Telemetry privacy N-31 и fail-closed N-32 проходят для всех релевантных correction paths.

### Gate C5 — H1 re-review
H1 повторно проверяет только новый явно назначенный source allowlist и negative-test evidence. Пока все P1 gates не закрыты доказательно, H1 не меняет MODIFY на ACCEPT.

## 8. Состояние тестов и authority

- N-01…N-34 — **PLANNED / NOT RUN**.
- AS-01…AS-06 — **PLANNED / NOT RUN**.
- Никакие implementation changes, tests, builds, benchmarks или model-checking не выполнялись.
- Настоящий crosswalk не закрывает P1/P2 и не меняет H1 MODIFY.
- Не даёт security signoff, normative adoption, implementation authority или Gate promotion.
- #322 остаётся immutable; #3f9d586d changes_requested — superseded/do-not-claim.
- Все будущие source scopes для cache/single-flight, production evidence writers, MemoryUseReceipt producers/consumers, ACL mutation/final dispatch и relation transitions назначаются отдельным точным allowlist.
- Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED.

**Итог V2:** C-01…C-09 теперь имеют непротиворечивые ссылки на N-01…N-34; principal binding явно проверяется N-33/N-34 и AS-06; N-31/N-32 остаются cross-cutting. Этот документ исправляет только traceability/crosswalk и не меняет исходный security contract.

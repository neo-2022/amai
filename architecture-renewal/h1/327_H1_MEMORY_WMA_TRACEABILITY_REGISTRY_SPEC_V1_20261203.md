# H1 — Canonical Memory/WMA Traceability Registry Specification V1

**TaskCtl:** AMAI-20261203-62f6388e  
**AWC assignment:** 844dcc8a-7709-4b56-9572-c136bde1e9a9  
**Executor generation:** 1  
**Assignment epoch:** 3  
**Correlation:** H1-CLEAN-TRACEABILITY-REGISTRY-327

**Единственный вход (READ):** architecture-renewal/h1/324_H1_MEMORY_WMA_SECURITY_CORRECTION_CROSSWALK_V2_20261203.md  
**SHA-256 входа:** 19e327495ff7d70912493f2bfd2eb1fa08a24d9e9083b7b46a6ee93b991320e0

**Единственный новый выход (WRITE):** architecture-renewal/h1/327_H1_MEMORY_WMA_TRACEABILITY_REGISTRY_SPEC_V1_20261203.md

**Статус документа:** DESIGN SPECIFICATION ONLY. Это нормативное описание будущего machine-readable registry и его validator contract; оно не является реализованным реестром, исполняемым валидатором или результатом тестирования.

---

## 1. Назначение, область и authority

Цель V1 — устранить повторное расхождение crosswalk, master test matrix, attack schedules, summary counts и acceptance gates, которое ранее потребовало successor-документа #324.

Registry должен стать единственным нормализованным источником следующих данных:

- correction contracts C-01…C-09;
- negative tests N-01…N-34;
- attack schedules AS-01…AS-06;
- связи между contracts, tests, schedules и acceptance gates;
- статусы планирования/исполнения;
- вычисляемые количества и производные представления.

Любая таблица crosswalk, master matrix, сводка количества тестов, список gate coverage или обратный индекс в будущих документах/инструментах является **derived view**, а не независимым источником данных. Исправление mapping выполняется в registry, а не ручной правкой нескольких параллельных таблиц.

Registry не пересматривает security contracts из #324 и не ослабляет их. H1 disposition остаётся **MODIFY**; P1=5 и P2=5 остаются OPEN. Все N-01…N-34 и AS-01…AS-06 имеют статус **PLANNED / NOT RUN**.

Этот документ не даёт security sign-off, normative adoption, implementation permission или Gate advancement. Никакой код, тесты, сборки, benchmarks, model-checking, DB/runtime операции или implementation actions в рамках этой задачи не выполняются.

### 1.1. Разделение двух видов Gate

Идентификаторы **TRACE-GATE-C1**…**TRACE-GATE-C5** ниже обозначают acceptance gates correction contract из #324. Они **не являются** глобальным проектным Gate 3.

Состояния проекта из #324 сохраняются без изменения:

- project Gate 3 — **NO-GO / NOT PASSED**;
- Stage B implementation — **NOT STARTED**;
- POC-1 — **PRE-EXECUTION HOLD**;
- Stage C — **EXCLUDED**.

## 2. Нормативные принципы модели

### 2.1. Один canonical registry document

Будущая реализация хранит все registry entities и relations в одном versioned registry document. Размещение registry, формат файла, интеграция с CI или runtime не утверждаются этой задачей: они требуют отдельного implementation envelope.

Корневой объект registry имеет следующие логические разделы:

    registrySchemaVersion
    registryId
    registryVersion
    sourcePins
    contracts[]
    negativeTests[]
    attackSchedules[]
    gates[]
    scheduleTestLinks[]
    gatePrerequisites[]

Это нормализованная логическая модель. Поля testIds, testsByContract, contractIds, counts, matrix, crosswalk или готовые обратные индексы не дублируются в сущностях как независимо редактируемые данные.

### 2.2. Каталоги и связи

1. Каждый contract, negative test, attack schedule и gate объявляется ровно одной записью в своём каталоге.
2. У каждого обычного negative test ровно один primary owner contract. N-31 и N-32 — единственные cross-cutting tests: у них нет primary owner contract, они применяются к множеству ALL_CONTRACTS по отдельному selector.
3. Связи schedule → test хранятся в отдельном relation set scheduleTestLinks: одна запись на одну пару (scheduleId, testId).
4. Gate scope задаётся selector-ами в одной записи gate. Списки соответствующих contracts/tests/schedules строятся из этих selector-ов; отдельные ручные таблицы gate coverage запрещены.
5. Обратные ссылки строятся из тех же canonical records/relations. Они не копируются и не редактируются отдельно.
6. Повторяющийся ID, неизвестный foreign key, orphan relation или противоречивая область действия делает весь registry invalid.

### 2.3. Стабильность идентификаторов

- ID регистрозависимы и сравниваются как точные строки.
- Допустимые семейства: C-NN, N-NN, AS-NN; gate IDs имеют вид TRACE-GATE-CN.
- ID после публикации не переиспользуется.
- Удаление уже опубликованной записи не допускается: её жизненный цикл меняется на DEPRECATED или SUPERSEDED, а связи сохраняются либо мигрируют явно.
- Новый test/schedule получает новый ID; его нельзя вставлять в середину нумерации так, чтобы переназначить существующий смысл.
- Переименование ID считается breaking change и требует новой registry major version и явной migration map.

## 3. Canonical data contract

### 3.1. Поля корневого registry

| Поле | Тип | Требование |
|---|---|---|
| registrySchemaVersion | string | Версия формата и правил валидации |
| registryId | string | Постоянный ID набора, не меняется между версиями |
| registryVersion | string | Монотонная версия данных registry |
| sourcePins | array | Неизменяемые ссылки на точные source artifact IDs и SHA-256 |
| contracts | array | Один объект на каждый C-ID |
| negativeTests | array | Один объект на каждый N-ID |
| attackSchedules | array | Один объект на каждый AS-ID |
| gates | array | Один объект на каждый TRACE-GATE-C-ID |
| scheduleTestLinks | array | Нормализованные пары scheduleId/testId |
| gatePrerequisites | array | Нормализованные пары gateId/prerequisiteGateId |

### 3.2. Contract record

Обязательные поля:

- **id**: C-ID;
- **priority**: P1 или P2;
- **title**: устойчивое краткое имя contract;
- **statement**: отрицательное security assertion, которое contract обязан обеспечивать;
- **lifecycle**: ACTIVE, DEPRECATED или SUPERSEDED.

Contract record не хранит вручную testIds или count. Его tests находятся запросом к negativeTests по ownerContractId плюс расширением cross-cutting selector-ов.

### 3.3. Negative-test record

Обязательные поля:

- **id**: N-ID;
- **scopeType**: CONTRACT или CROSS_CUTTING;
- **ownerContractId**: существующий C-ID для CONTRACT; null для CROSS_CUTTING;
- **crossCuttingSelector**: null для CONTRACT; ALL_CONTRACTS для N-31/N-32;
- **title**: стабильное краткое имя test;
- **negativeAssertion**: проверяемое ожидаемое отрицательное утверждение;
- **executionStatus**: PLANNED_NOT_RUN, RUNNING, PASS, FAIL или BLOCKED;
- **lifecycle**: ACTIVE, DEPRECATED или SUPERSEDED.

Для данной V1 все 34 записи имеют executionStatus=PLANNED_NOT_RUN. Изменение executionStatus возможно только при отдельном разрешённом тестовом задании и приложенном evidence; этот документ ничего не запускает.

ownerContractId — единственная прямая связь N → C. Обратный список tests для C вычисляется из этих же записей. У N-31/N-32 scopeType=CROSS_CUTTING, ownerContractId=null, crossCuttingSelector=ALL_CONTRACTS; они не присваиваются произвольному одному contract.

### 3.4. Attack-schedule record и relation

Обязательные поля attackSchedules:

- **id**: AS-ID;
- **ownerContractId**: C-ID, для которого schedule является основным сценарием;
- **title**: имя сценария;
- **executionStatus**: PLANNED_NOT_RUN, RUNNING, PASS, FAIL или BLOCKED;
- **lifecycle**: ACTIVE, DEPRECATED или SUPERSEDED.

Каждая связь schedule с test хранится одной записью scheduleTestLinks:

    { scheduleId: AS-ID, testId: N-ID }

Ключ пары (scheduleId, testId) уникален. Список тестов сценария и обратный список сценариев test строятся из этой relation table. Дублированные массивы testIds внутри schedule record запрещены.

### 3.5. Gate record и dependency relation

Gate record содержит:

- **id**: TRACE-GATE-C1…TRACE-GATE-C5;
- **title**;
- **contractSelector**;
- **testSelector**;
- **scheduleSelector**;
- **acceptanceCriteria**;
- **lifecycle**.

Gate selectors имеют строго ограниченную семантику из раздела 7. Неизвестный selector означает invalid registry, а не пустое множество и не permissive fallback.

Зависимости gate хранятся как пары:

    { gateId: TRACE-GATE-CN, prerequisiteGateId: TRACE-GATE-CN }

Пара уникальна; циклы запрещены. Точный dependency graph V1 задаётся в разделе 7. Если prerequisite не пройден или его состояние неизвестно, зависимый gate не может получить PASS.

### 3.6. Детерминированная сериализация

Для будущего machine-readable registry требуется:

- UTF-8 без BOM;
- единая согласованная canonical JSON serialization;
- сортировка каталогов по ID;
- сортировка relation rows по полной tuple key;
- отсутствие дублирующих derived arrays и вручную поддерживаемых totals;
- стабильная сериализация, позволяющая сравнить registry versions по content hash;
- каноникализация JSON по RFC 8785 (JCS) либо эквивалентная полностью специфицированная детерминированная процедура, утверждённая до реализации.

Нельзя считать YAML whitespace, порядок строк в Markdown или отображаемую таблицу криптографическим canonical representation. Они могут быть human-readable view, но не заменяют canonical registry bytes.

## 4. Canonical contract catalog V1

Каждая запись ниже объявляется в contracts ровно один раз. В колонке tests указаны ожидаемые primary-owner связи, извлекаемые из N-records; это не отдельный редактируемый список.

| C-ID | Priority | Contract | Primary negative tests |
|---|---|---|---|
| C-01 | P1-01 | Final-dispatch authorization / revoke linearization | N-01…N-04 |
| C-02 | P1-02 | Cache partition / per-waiter single-flight reauthorization | N-05…N-09 |
| C-03 | P1-03 + P2-04 | Relation lifecycle × trust × evidence freshness × temporal validity | N-10…N-18 |
| C-04 | P1-04 | Authenticated immutable MemoryUseReceipt | N-19…N-23 |
| C-05 | P1-05 | Role-bound evidence backfill capability | N-24…N-25 |
| C-06 | P2-01 | Authenticated per-request principal или machine-verifiable single-principal process isolation | N-33…N-34 |
| C-07 | P2-02 | Scope-safe generic edge getters/writers | N-26…N-27 |
| C-08 | P2-03 | DB-level composite tenant consistency | N-28 |
| C-09 | P2-05 | Production evidence writer/currentness enforcement | N-29…N-30 |

Точный contract-to-test ownership хранится в N-records. Primary-owner tests распределяются следующим образом:

- C-01: 4;
- C-02: 5;
- C-03: 9;
- C-04: 5;
- C-05: 2;
- C-06: 2;
- C-07: 2;
- C-08: 1;
- C-09: 2.

Каждый C-ID имеет как минимум один primary-owner negative test. Всего primary-owner tests — 32. N-31 и N-32 добавляются как два cross-cutting test record, а не как дополнительные primary-owner tests.

## 5. Canonical negative-test catalog V1

Каждый N-ID ниже объявляется ровно одной записью в negativeTests. Указанный C-ID — ownerContractId; CROSS-CUTTING означает ownerContractId=null и crossCuttingSelector=ALL_CONTRACTS.

| N-ID | Owner / scope | Title and negative assertion |
|---|---|---|
| N-01 | C-01 | Grant revoked after initial admission, before final dispatch: dispatch denied; card body is not returned |
| N-02 | C-01 | Card inactive/superseded or truth_state changed after hydration: old bytes are not sent |
| N-03 | C-01 | Principal membership/role revoked between query and dispatch: deny without fallback to prior allow |
| N-04 | C-01 | ACL backend/DB unavailable on final gate: fail-closed; stale allow is not reused |
| N-05 | C-02 | Another principal reads the same thread/query/cache entry: foreign bytes are not returned |
| N-06 | C-02 | Same principal but different recipient/purpose/security domain: reuse is prohibited without new admission |
| N-07 | C-02 | ACL/grant/resource revision changed after cache fill: entry is invalidated or re-filtered |
| N-08 | C-02 | Allowed owner and denied waiter: waiter receives deny; owner authority is not inherited |
| N-09 | C-02 | Revoke while waiting for single-flight: waiter reauthorizes on completion and receives deny |
| N-10 | C-03 | Qdrant payload project/namespace/alias mismatch with PostgreSQL: candidate is discarded |
| N-11 | C-03 | Qdrant returns stale ID for removed or re-scoped record: PostgreSQL admission denies/skips it |
| N-12 | C-03 | Source allowed, target denied: relation is absent from positive output |
| N-13 | C-03 | Target allowed, source denied: relation is absent; reverse traversal cannot bypass ACL |
| N-14 | C-03 | relation_state inactive/superseded/archived/quarantined: no current-positive result |
| N-15 | C-03 | Top-level evidence_span poison=true: relation is excluded from positive output |
| N-16 | C-03 | Nested safety.poisoned=true: same fail-closed result as top-level poison marker |
| N-17 | C-03 | valid_from is in future or valid_to expired: relation/evidence is not current-positive |
| N-18 | C-03 | Lifecycle active but trust is raw/proposed/disputed/quarantined: cannot be promoted to verified |
| N-19 | C-04 | Caller submits trusted receipt JSON without authenticated producer: receipt is rejected |
| N-20 | C-04 | Receipt with mismatching/old resource version: not accepted as current use evidence |
| N-21 | C-04 | Consumer/recipient differs from authenticated session: receipt is rejected |
| N-22 | C-04 | Repeated send/retry with same idempotency key: one logical receipt; no duplicate increment |
| N-23 | C-04 | Dispatch timeout/unknown/denied: successful-use receipt is not created |
| N-24 | C-05 | Application role sets amai.bulk_evidence_backfill=on and inserts stale revision: insert denied |
| N-25 | C-05 | Privileged migration setting leaks into pooled application session: capability is not inherited |
| N-26 | C-07 | Caller from another project/namespace knows edge UUID: getter does not return row contents |
| N-27 | C-07 | Cross-scope source/target IDs with valid local project_code: write is rejected at API/DB boundary |
| N-28 | C-08 | Edge endpoint belongs to another workspace/project/namespace: composite DB invariant rejects transaction |
| N-29 | C-09 | Production evidence writer sends stale source revision: insert is rejected by revision guard |
| N-30 | C-09 | Consumer receives stale/missing/quarantined evidence: it is not used as positive support |
| N-31 | CROSS-CUTTING | Privacy-safe telemetry carries correlation/reason/version/scope metadata, but not memory body, credentials, raw secrets or unnecessary PII |
| N-32 | CROSS-CUTTING | Unknown/error in endpoint grant lookup or tenant validation never causes partial relation/context disclosure; whole operation fails closed |
| N-33 | C-06 | Authenticated principal A sends principal_code=B: client metadata does not change effective principal; B-only data are not returned |
| N-34 | C-06 | Multi-caller requests A/B use one process configured as A: per-request model isolates A/B, or single-principal process machine-verifiably rejects B; no cross-request/cache/receipt contamination |

### 5.1. Cross-cutting expansion

N-31 and N-32 each have one entity declaration. Their crossCuttingSelector=ALL_CONTRACTS expands to the current canonical C-ID set C-01…C-09.

Expansion is a query result, not nine extra test declarations and not nine independently edited owners. Если contracts добавляются в будущей версии registry, selector расширяется относительно contract catalog той версии; изменение версии и review должны явно учитывать это расширение.

N-31 applies to every contract path that emits admission/deny/cache/receipt/evidence events. N-32 applies wherever unknown state, an error, or a partially unavailable authority boundary could otherwise yield allow or partial disclosure. The selector does not mean that every implementation path necessarily emits every event; it means no contract may silently omit the relevant privacy/fail-closed analysis.

## 6. Canonical attack-schedule catalog and links

Each AS-ID is declared once in attackSchedules. Schedule-to-test links are represented by exact pair rows in scheduleTestLinks; this table is the only source of those associations.

| AS-ID | Primary contract | Scenario | Expected test coverage |
|---|---|---|---|
| AS-01 | C-01 | Revoke between search and final dispatch | N-01…N-04 |
| AS-02 | C-02 | Cache replay after recipient change | N-05…N-09 |
| AS-03 | C-03 | Poisoned relation with active lifecycle | N-10…N-18 |
| AS-04 | C-04 | Falsified MemoryUseReceipt | N-19…N-23 |
| AS-05 | C-05 | Application-role evidence bypass | N-24…N-25 |
| AS-06 | C-06 | Process-principal spoof / cross-caller isolation | N-33…N-34 |

Canonical scheduleTestLinks relation rows:

| scheduleId | testId |
|---|---|
| AS-01 | N-01 |
| AS-01 | N-02 |
| AS-01 | N-03 |
| AS-01 | N-04 |
| AS-02 | N-05 |
| AS-02 | N-06 |
| AS-02 | N-07 |
| AS-02 | N-08 |
| AS-02 | N-09 |
| AS-03 | N-10 |
| AS-03 | N-11 |
| AS-03 | N-12 |
| AS-03 | N-13 |
| AS-03 | N-14 |
| AS-03 | N-15 |
| AS-03 | N-16 |
| AS-03 | N-17 |
| AS-03 | N-18 |
| AS-04 | N-19 |
| AS-04 | N-20 |
| AS-04 | N-21 |
| AS-04 | N-22 |
| AS-04 | N-23 |
| AS-05 | N-24 |
| AS-05 | N-25 |
| AS-06 | N-33 |
| AS-06 | N-34 |

The six schedules are linked to 27 test references in total. Cross-cutting N-31/N-32 remain universal test obligations; they are not silently inserted into these six attack schedules. A future schedule may link to them only through an explicit new relation row and reviewed registry version.

## 7. Canonical acceptance-gate catalog V1

Gate records use these fixed selectors. A selector is evaluated against the current canonical catalog; it is never interpreted as an approximate range or free-form label.

| Gate ID | Name | Contract selector | Test selector | Schedule selector | Acceptance rule |
|---|---|---|---|---|---|
| TRACE-GATE-C1 | Architecture Contract | ALL_CONTRACTS | NONE_DIRECT | NONE | INV-01…INV-16 have owners and observable assertions; H0 chooses and approves one C-06 identity model; client-supplied principal_code is not authority; H0 approves target authorization/receipt/trust model; H2/H3 provide their delegated decisions; unknown source scopes have exact allowlists |
| TRACE-GATE-C2 | Implementation Traceability | ALL_CONTRACTS | ALL_TESTS | NONE | Each contract has its design decision, code-change IDs, responsible role, rollback note and negative assertion; C-06 source/runtime/deployment assertions are machine-verifiable; UNKNOWN zones are not inferred from unread sources |
| TRACE-GATE-C3 | Negative Tests | ALL_CONTRACTS | ALL_TESTS | ALL_SCHEDULES | All N-01…N-34 execute in an isolated test contour after separate authorization; all AS-01…AS-06 are reproducible and causally ordered; all specified negative outcomes are evidenced |
| TRACE-GATE-C4 | Operational Evidence | ALL_CONTRACTS | CROSS_CUTTING_ONLY | NONE | Telemetry is privacy-safe and useful; deny reasons are bounded; failed authorization produces no successful-use receipt; cache invalidation and receipt persistence have recovery evidence; N-31 and N-32 pass on all relevant paths |
| TRACE-GATE-C5 | H1 Re-review | ALL_CONTRACTS | ALL_TESTS | ALL_SCHEDULES | H1 reviews only the exact newly authorized source allowlist and negative-test evidence; H1 does not change MODIFY to ACCEPT until all P1 gates are closed with evidence |

### 7.1. Gate prerequisite relation

The canonical gatePrerequisites relation is:

| gateId | prerequisiteGateId |
|---|---|
| TRACE-GATE-C2 | TRACE-GATE-C1 |
| TRACE-GATE-C3 | TRACE-GATE-C1 |
| TRACE-GATE-C3 | TRACE-GATE-C2 |
| TRACE-GATE-C4 | TRACE-GATE-C1 |
| TRACE-GATE-C4 | TRACE-GATE-C2 |
| TRACE-GATE-C5 | TRACE-GATE-C1 |
| TRACE-GATE-C5 | TRACE-GATE-C2 |
| TRACE-GATE-C5 | TRACE-GATE-C3 |
| TRACE-GATE-C5 | TRACE-GATE-C4 |

This dependency relation prevents a dependent gate from being marked PASS when any prerequisite is unresolved. It does not assert that any gate has passed today. Every gate remains a future acceptance gate until separate evidence and owner decisions exist.

### 7.2. Gate ID disambiguation

TRACE-GATE-C3 is the negative-test acceptance gate in the Memory/WMA correction contract. Project-level Gate 3 is the separate Stage B authorization gate. A registry view must render the full TRACE-GATE-C3 identifier and must never shorten it to “Gate 3”.

## 8. Derived views and counts

The following values are derived from canonical entity catalogs and relations:

| Derived value | Expected V1 result | Derivation |
|---|---:|---|
| Contract count | 9 | count of unique ACTIVE C-ID records |
| Primary-owner negative-test count | 32 | count of N records with scopeType=CONTRACT |
| Cross-cutting negative-test count | 2 | count of N records with scopeType=CROSS_CUTTING |
| Total negative-test count | 34 | 32 + 2; equivalently count of unique N-ID records |
| Attack-schedule count | 6 | count of unique ACTIVE AS-ID records |
| Schedule-test link count | 27 | count of unique (scheduleId,testId) relation pairs |
| Acceptance-gate count | 5 | count of unique TRACE-GATE-C-ID records |
| Gate-prerequisite link count | 9 | count of unique prerequisite pairs |

Counts above are acceptance expectations for this V1 specification. The canonical registry stores entity rows and relations, not manually maintained copies of these totals.

Any UI, Markdown report, summary, test matrix or generated file must calculate counts from the exact selected registry version. A cached or duplicated displayed count is valid only if it is compared against the derived value and rejected on mismatch.

## 9. Machine-checkable invariants

A conforming future validator MUST enforce all invariants below. Failure of any invariant invalidates the entire registry version.

### I-01 — Unique entity IDs

Within each catalog, every ID is unique. Duplicate C, N, AS or gate records are an error. Case folding, implicit renaming or deduplication is forbidden.

### I-02 — Exact catalog membership

For V1, the active catalog IDs are exactly C-01…C-09, N-01…N-34, AS-01…AS-06 and TRACE-GATE-C1…TRACE-GATE-C5. Missing, extra, malformed or unknown IDs fail validation.

### I-03 — Every contract is covered

Every C-ID has at least one primary-owner negative test. The primary-owner counts must match the V1 values in section 4. Cross-cutting N-31/N-32 do not satisfy this minimum.

### I-04 — Every negative test has exactly one scope declaration

Each N-ID is declared once and has exactly one valid scope:

- CONTRACT: exactly one existing ownerContractId, no crossCuttingSelector;
- CROSS_CUTTING: ownerContractId is null and crossCuttingSelector is exactly ALL_CONTRACTS.

A test cannot simultaneously be direct-owned and cross-cutting. An unknown scope or missing owner fails validation.

### I-05 — Cross-cutting set is exact

Only N-31 and N-32 have scopeType=CROSS_CUTTING in V1. Each expands to the full canonical set C-01…C-09. No other N-ID may be cross-cutting unless a separately reviewed registry version changes this invariant.

### I-06 — Bidirectional contract/test resolution

For every CONTRACT-scoped N record, its ownerContractId resolves to exactly one contract. The forward query “tests for contract C” and reverse query “owner of test N” are both computed from the same N record and must agree.

For each CROSS_CUTTING test, the forward expansion to ALL_CONTRACTS and reverse query from any contract to its cross-cutting obligations must resolve consistently against the same contract catalog.

If materialized forward or reverse indexes are introduced later, they are caches only: validator recomputes them from canonical records and compares exact set equality before use.

### I-07 — Schedule integrity

Every AS record is unique, has one existing ownerContractId and has at least one scheduleTestLinks row. Every scheduleTestLinks pair has an existing schedule and existing N-ID. Duplicate pairs, dangling references and tests outside the schedule's owner contract (except explicit cross-cutting tests) fail validation.

### I-08 — Gate integrity

Every gate ID is unique; every selector is one of the enumerated selectors; every referenced gate prerequisite exists. Gate prerequisites are unique and acyclic. A dependent gate cannot pass while a prerequisite is not PASS.

### I-09 — No orphan, duplicate or unknown relations

Every relation endpoint resolves to one catalog record. Relation keys are unique. No relation points to a deprecated, superseded or unknown ID without an explicit migration rule. No registry record is silently ignored.

### I-10 — Counts are derived

No manually authored total may override count(unique IDs). The validator derives all counts from catalogs and relations. If an external document or cached summary supplies a total, it is treated as an assertion to compare, not as registry input.

### I-11 — Execution-state honesty

For this V1 baseline all N and AS statuses are PLANNED_NOT_RUN. PASS requires a linked, reviewable execution evidence record from a separately authorized task. Missing evidence, a narrative assertion or a planned test is not PASS.

### I-12 — Source pinning

Every registry version identifies its exact source artifact(s) and SHA-256. A changed input hash cannot be silently substituted into an existing registry version. New inputs require an explicit successor version and review.

### I-13 — Deterministic output

Given identical canonical registry bytes and validator version, all derived views, counts, forward/reverse indexes and validation results must be byte-for-byte deterministic after canonical serialization.

### I-14 — Fail-closed publication

If any invariant fails, the registry version is INVALID and no partial crosswalk, count, gate status or PASS summary may be published as authoritative.

## 10. Deterministic validation procedure

The following pseudocode is normative at the algorithm level. It describes future validation only; it is not executable code and was not run in this task.

    function validate(registry):
        require supportedSchemaVersion(registry.registrySchemaVersion)
        require exactRegistryIdentity(registry.registryId)
        require validSourcePins(registry.sourcePins)

        C  = uniqueIndex(registry.contracts, key = id)
        N  = uniqueIndex(registry.negativeTests, key = id)
        AS = uniqueIndex(registry.attackSchedules, key = id)
        G  = uniqueIndex(registry.gates, key = id)

        require keys(C)  == expectedContractIdsV1
        require keys(N)  == expectedNegativeTestIdsV1
        require keys(AS) == expectedAttackScheduleIdsV1
        require keys(G)  == expectedGateIdsV1

        directByContract = emptyMapOfSets()
        crossCuttingTests = emptySet()

        for test in N.values:
            if test.scopeType == CONTRACT:
                require test.ownerContractId in C
                require test.crossCuttingSelector == null
                directByContract[test.ownerContractId].add(test.id)
            else if test.scopeType == CROSS_CUTTING:
                require test.ownerContractId == null
                require test.crossCuttingSelector == ALL_CONTRACTS
                crossCuttingTests.add(test.id)
            else:
                fail("UNKNOWN_TEST_SCOPE")

        require crossCuttingTests == {N-31, N-32}

        for contractId in keys(C):
            require size(directByContract[contractId]) >= 1

        for test in N.values:
            if test.scopeType == CONTRACT:
                require test.id in directByContract[test.ownerContractId]
                require reverseOwner(test.id) == test.ownerContractId
            else:
                for contractId in keys(C):
                    require crossCuttingApplies(test.id, contractId)
                    require reverseCrossCuttingLookup(contractId, test.id)

        schedulePairs = uniquePairs(registry.scheduleTestLinks)
        require every schedule in AS has at least one pair
        for pair in schedulePairs:
            require pair.scheduleId in AS
            require pair.testId in N
            require scheduleOwnerCompatibility(pair, AS, N)

        require relationKeysAreUnique(registry.gatePrerequisites)
        require allGateReferencesResolve(registry, G, C, N, AS)
        require gateDependencyGraphIsAcyclic(registry.gatePrerequisites)
        require allSelectorsAreEnumerated(registry.gates)

        derived = {
            contracts: count(keys(C)),
            directTests: count(scopeType(N, CONTRACT)),
            crossCuttingTests: count(scopeType(N, CROSS_CUTTING)),
            tests: count(keys(N)),
            schedules: count(keys(AS)),
            scheduleTestLinks: count(schedulePairs),
            gates: count(keys(G)),
            gatePrerequisites: count(registry.gatePrerequisites)
        }

        require derived == expectedCountsV1
        require allStatuses(N) == PLANNED_NOT_RUN
        require allStatuses(AS) == PLANNED_NOT_RUN

        views = buildForwardAndReverseViews(C, N, AS, schedulePairs, G)
        require viewsAreExactInverses(views)
        require noOrphansDuplicatesOrUnknownIds(views)

        return VALID(derivedCounts = derived, views = views)

    on any failed require:
        return INVALID(reasonCode, exactRecordId, exactRelationKey)
        publish no partial view
        publish no acceptance-gate PASS
        retain last known valid registry version unchanged

Validator output must identify the failed invariant and the smallest implicated ID/relation tuple. Error messages must not silently rewrite registry data. Auto-correction, guessed range expansion and “best effort” partial output are forbidden.

## 11. Fail-closed drift example

Assume a generated summary tries to restore the earlier incorrect mapping:

    C-02 -> N-05, N-06, N-07, N-08, N-19

Canonical V1 ownership is:

    C-02 -> N-05, N-06, N-07, N-08, N-09
    C-04 -> N-19, N-20, N-21, N-22, N-23

N-19 is a valid N-ID, so a simple unknown-ID check is insufficient. The validator must compare the exact relation against the canonical owner field:

1. The generated view associates N-19 with C-02.
2. The canonical N-19 record declares ownerContractId=C-04.
3. The reverse owner lookup conflicts with the generated forward lookup.
4. Invariant I-06 fails with BIDIRECTIONAL_OWNER_MISMATCH(C-02,N-19).
5. The generated C-02 crosswalk, all dependent counts/coverage summaries and any dependent gate status are invalidated.
6. The prior valid registry version remains unchanged; no partial or corrected-by-guess output is published.
7. Resolution requires an explicitly reviewed registry-data change or correction of the derived-view generator, followed by full validation.

A second example is a stale declared total of 32 tests. Because the canonical catalog contains 34 unique N-ID records, invariant I-10 fails. The validator does not delete N-33/N-34, does not alter mappings to make the count fit and does not publish an acceptance summary.

## 12. Versioning and lifecycle policy

### 12.1. Registry versions

- registrySchemaVersion changes when the data model or validator semantics change incompatibly.
- registryVersion changes for every accepted data change.
- Adding an entirely new contract/test/schedule/gate without changing existing meanings is a minor registry change.
- Changing an existing owner, relation, assertion, selector, gate dependency or test meaning is a breaking semantic change and requires major review.
- Editorial corrections that do not alter identifiers, relations, assertions or validation semantics may use a patch version.
- Published versions are immutable. Changes create a successor; they never overwrite historical registry bytes.

### 12.2. ID lifecycle

- ACTIVE records participate in current derived views.
- DEPRECATED records remain resolvable for historical references but are excluded from new positive acceptance unless an explicit compatibility rule says otherwise.
- SUPERSEDED records retain a pointer to their successor; the successor receives a new ID where the semantic identity changed.
- IDs are never recycled.
- A relation may be retired only in the same reviewed version that explicitly handles every dependent reference; otherwise it is an orphan error.

### 12.3. Provenance and review

Every accepted registry version must be linked to:
- the exact source document IDs and hashes;
- the prior registry version, if any;
- a human-readable change rationale;
- the exact IDs and relation tuples changed;
- validator version and validation result;
- reviewer/owner decision.

No source hash, provenance, execution result, owner decision or security status may be inferred from a title, filename, unverified path or earlier summary.

## 13. V1 acceptance checklist for a future implementation

A future implementation conforms to this specification only when all of the following are evidenced:

1. One canonical registry data object contains the complete C/N/AS/gate catalogs and relation sets.
2. All entity IDs and relation tuples are unique and exact for V1.
3. Each C has at least one primary-owner N test.
4. N-31 and N-32 are each declared once and expand as cross-cutting obligations across the canonical C set.
5. Every contract/test/schedule/gate reference resolves in both directions from the same data.
6. No orphan, duplicate, dangling or unknown ID is accepted.
7. Counts and matrices are computed from records and relations, never manually synchronized.
8. The deterministic validator implements I-01…I-14 and fails closed.
9. The C-02/N-19 drift example is rejected with a stable reason code.
10. A stale count of 32 is rejected when the catalog contains 34 tests.
11. Canonical serialization produces stable bytes/hash for identical registry content.
12. All test execution states remain honest; this specification itself does not prove any N or AS result.
13. H1/H0 review and any subsequent implementation authorization are recorded separately.

No implementation, code, tests, build, DB, runtime, Qdrant, NATS, network, host, VM or deployment operation is authorized by this checklist.

## 14. Custody and final authority

- Sole source #324 is immutable and was read against its exact H0-pinned SHA-256.
- Sole intended output is #327.
- #326 is quarantined by H0 due unknown provenance and is outside H1 access; this document does not inspect or modify it.
- All N-01…N-34 and AS-01…AS-06 remain PLANNED / NOT RUN.
- H1 technical disposition remains MODIFY; P1=5 and P2=5 remain OPEN.
- This document provides no security sign-off, normative adoption, implementation permission or project Gate advancement.
- Project Gate 3 remains NO-GO; Stage B implementation remains NOT STARTED; POC-1 remains PRE-EXECUTION HOLD; Stage C remains EXCLUDED.

**Итог V1:** спецификация задаёт единый нормализованный источник для C-01…C-09, N-01…N-34 и AS-01…AS-06; N-31/N-32 объявлены ровно один раз как cross-cutting obligations; связи и обратные представления вычисляются из тех же записей; counts и gate coverage не поддерживаются вручную; любое расхождение блокирует публикацию целиком.

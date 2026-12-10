# Amai Stage B — R17.1: интегрированное дополнение H1 по security/privacy

**Document ID:** ARCH-R17_1-H1-SECURITY-SUCCESSOR-DELTA-20261126  
**TaskCtl:** AMAI-20261126-94e5e8ec  
**TaskCtl session:** 6c0886df-d5cb-43a2-bfb3-7556b6b96baf  
**Parent metadata:** AMAI-20261111-8091f46a  
**Role:** H1 — безопасность и приватность  
**Тип артефакта:** DESIGN-ONLY / additive successor delta  
**Единственные входы:** H1/120, H1/121, H1/122, H1/123 — точные версии и fingerprints приведены в §2  
**Единственный выход:** `architecture-renewal/h1/124_R17_1_SECURITY_SUCCESSOR_DELTA_H1_20261126.md`  
**Disposition:** R17.1 MODIFY / WITHHOLD — NOT ACCEPTED  
**Статус доказательств:** статический анализ документов; TESTS / PROOFS / RUNTIME NOT RUN

---

## 1. Итог и границы решения

Этот документ объединяет два остаточных H1 P1-дефекта R17.1 в одно согласованное дополнение для следующей неизменяемой версии Stage B security contract:

1. **H1-R17.1-P1-01 — отсутствующая сквозная привязка security namespace, principal и authority.** Один семантически неизменяемый `SecurityScopeBindingV1` должен быть связан с канонической identity операции, полным request-digest preimage, аутентифицированными receipt/journal preimages, spend/journal/outbox/worker effect records, replay, ACK и lost-ACK lookup.
2. **H1-R17.1-P1-02 — незакрытая TPC/FD-модель.** Профиль TPC должен иметь конечный versioned/digest-pinned набор слотов, закрытый реестр `EvidenceKind`, точную cardinality и полную per-slot матрицу producer/receiver/process-instance/object/operation/ownership/terminal-close.

Дополнение задаёт обязательную семантику и структуру следующего контракта. Оно **не подменяет решения владельцев** по конкретным authority, principal source, trust roots, algorithms, serialization, digest widths, numeric limits, slot inventory, process identities, kernel guarantees или owners. Все такие значения, отсутствующие в разрешённых входах, явно остаются UNKNOWN / OWNER DECISION REQUIRED.

### 1.1 Итоговый статус

| Область | Статус после этого delta |
|---|---|
| H1-R17.1-P1-01 | OPEN; определены обязательная семантика binding и полный propagation map; конкретные authority/source/encoding/trust values не предоставлены |
| H1-R17.1-P1-02 | OPEN; определена структура конечного TPC profile и per-slot ownership matrix; actual slot IDs/cardinality/registry entries/owners не предоставлены |
| Перенесённые H1 P1/P2 | OPEN |
| H1 cross-review H2 P1/P2 | OPEN |
| H1-NA-01..05 | NOT_ASSESSED / OPEN |
| Gate 3 | NOT PASSED |
| Security sign-off | NOT GRANTED |
| Normative adoption / freeze | NOT GRANTED |
| Stage B implementation | NOT AUTHORIZED |
| Stage C | EXCLUDED |

Два новых R17.1 P1 residuals уточняют уже открытые семейства проблем. Они **не являются дополнительными агрегатными findings** и не должны повторно увеличивать число P1.

### 1.2 Нормативная граница

Термины MUST / MUST NOT в этом документе задают требования к следующему owner-approved successor contract. Они не утверждают, что существующий R17.1-кандидат или текущий runtime уже выполняют эти требования.

- **REQUIRED** — successor обязан определить и обеспечить требуемую семантику.
- **OWNER DECISION REQUIRED** — значение может быть утверждено только accountable owner/architect; H1 его не выбирает.
- **UNKNOWN** — входы не дают подтверждённого значения или источника.
- **OPEN** — finding не закрыт.
- **NOT_ASSESSED** — доказательств оценки/контроля нет; отсутствие finding не является доказательством безопасности.
- **DESIGN ONLY / NOT RUN** — описан дизайн или ожидаемая проверка; операция не выполнялась.

---

## 2. Точная доказательная база

### 2.1 Разрешённые входы и raw-byte fingerprints

Все четыре входа были получены через точную H1 TaskCtl-карточку и четыре READ leases. PRE fingerprint был снят после получения всех пяти аренд и до чтения. Каждый файл прочитан последовательно с начала до установленного пустого EOF; затем был вычислен POST fingerprint. PRE и POST полностью совпали с карточкой и друг с другом.

| Вход | SHA-256 | Строки | Байты | Тип / mode | inode | device | nlink | Пустой EOF |
|---|---|---:|---:|---|---:|---:|---:|---:|
| `architecture-renewal/h1/120_R17_1_SECURITY_PRIVACY_REVIEW_H1_20261125.md` | `2a10fb5b121a24f00128341f77d59a24c691bd43de1c4da79161753bb69dc164` | 183 | 20 610 | regular / 0600 | 113119183 | 66306 | 1 | 184 |
| `architecture-renewal/h1/121_R17_1_SECURITY_REMEDIATION_MATRIX_H1_20261126.md` | `b7ce3cc2bfc491c4997d91dc4348c6945576d4cc20430f85d99bf07ba79a669f` | 450 | 44 962 | regular / 0600 | 113119196 | 66306 | 1 | 451 |
| `architecture-renewal/h1/122_R17_1_H1_NOT_ASSESSED_OWNER_EVIDENCE_REGISTER_H1_20261126.md` | `aaaf8f5fd55bb3c89068a47182c4d84ac850d7e54c922fddcf8b94a4eeacf728` | 817 | 67 334 | regular / 0600 | 113119204 | 66306 | 1 | 818 |
| `architecture-renewal/h1/123_R17_1_REQUEST_IDENTITY_CANONICALIZATION_SECURITY_PRIOR_ART_H1_20261126.md` | `f499848dcd9fe1d07c865566fd2338ae2173acda6018314b96c9c0fabf62561a` | 1 081 | 112 477 | regular / 0600 | 113119221 | 66306 | 1 | 1082 |

Для каждого входа подтверждены: regular file, mode 0600, указанная inode/device/link count, точная byte count и raw SHA-256. Чтение завершено на пустой EOF-строке. Изменений источников не обнаружено.

### 2.2 Единственный выход и lease set

Единственный выходной путь:

`architecture-renewal/h1/124_R17_1_SECURITY_SUCCESSOR_DELTA_H1_20261126.md`

До записи путь отсутствовал в проектном workspace. На него получена одна WRITE lease. Одним атомарным вызовом получены все пять leases:
- READ: H1/120;
- READ: H1/121;
- READ: H1/122;
- READ: H1/123;
- WRITE: только H1/124.

`tools/locks.sh` до чтения и после завершения четырёх входов подтвердил пять активных записей под текущими H1 account/role/session. Повторная проверка подтвердила тот же TaskCtl session audit. Никаких дополнительных путей в lease set не добавлялось.

### 2.3 Что было исключено

Не открывались, не читались и не использовались как производные:
- `architecture-renewal/36_STAGE_B_IMPLEMENTATION_CONTRACT_2026-11-25_R17_1_CANDIDATE.md` (quarantined #36);
- H3/122 canonical-digest delta и incident artifacts;
- любые H2/H3 reports, cross-reviews, proposals или peer outputs;
- R16 и R5–R15 материалы;
- Graph Core source;
- Crosswalk R2 D2;
- любые другие документы вне четырёх указанных READ входов.

Фраза H1/120 о clauses/line ranges кандидата воспроизводится здесь как зафиксированное содержание разрешённого H1 отчёта. Кандидат #36 для независимой перепроверки не открывался.

### 2.4 Операционные ограничения

Не выполнялись тесты, proofs, model checking, builds, benchmarks, fixtures, runtime, VM/QEMU, host/cgroup, database, SQL, schema, network, service, deployment или indexing операции. Ни один production source или schema не изменялся. Единственная planned write operation — создание H1/124 под единственной WRITE lease.

---

## 3. Сводка residual findings и non-duplication

### 3.1 H1-R17.1-P1-01

**Основание:** H1/120 §3 и §4. В кандидатных структурах, как они процитированы в H1/120:
- §4.1 — authenticated field lists `ERReceiptAuthV1` и `ReservationJournalAuthV1` не связывают явно stable security namespace и authorized principal/authority;
- §4.2 — canonical recipient-consumption identity не содержит этот отдельный scope/principal/authority;
- §4.11 — minimum complete-request digest preimage не связывает эти значения;
- §4.14.1 — позднее требует security namespace и authorized principal/authority для grant/spend/journal/receipt/replay/lost-ACK.

**Дефект:** позднее security-scope требование не включено последовательно в identity и authenticated preimages, которыми определяется сама операция.

**Crosswalk:** то же логическое семейство, что H1-R16-H2-02. Не добавлять отдельный aggregate P1 count.

### 3.2 H1-R17.1-P1-02

**Основание:** H1/120 §3 и §4. В кандидатной TPC-модели, как она процитирована в H1/120:
- §4.3 одновременно называет `TPCInputManifestV2` closed, но использует “at least” и “all explicitly required typed evidence records”;
- `EvidenceKindRegistryV1` упомянут без полного version-pinned inventory;
- finite FD slot list/cardinality и полностью заполненная producer/receiver/process-instance/ownership matrix не предоставлены;
- §4.14.3 задаёт требуемые matrix columns, но не actual rows/assignments.

**Дефект:** complete accepted descriptor set и owners жизненного цикла не могут быть независимо проверены как конечные и авторизованные.

**Crosswalk:** то же логическое семейство H1-R16-P1-02 и H1-R16-H2-03. Не добавлять отдельный aggregate P1 count.

---

## 4. H1-R17.1-P1-01 — SecurityScopeBindingV1

### 4.1 Обязательный инвариант

Следующий successor MUST определить один семантически неизменяемый объект `SecurityScopeBindingV1`. Он является частью идентичности одной авторизованной операции и должен оставаться неизменным от admission до terminal outcome и любого последующего result lookup.

`SecurityScopeBindingV1` отделяет три самостоятельные области:
1. **security namespace** — стабильная граница безопасности, в которой операция разрешена;
2. **authenticated principal** — канонический субъект, чьи полномочия используются для операции;
3. **authority scope** — конкретный набор полномочий/authority context, по которому principal имеет право на операцию.

Эти области нельзя выводить друг из друга и нельзя подменять:
- tenant ID или tenant incarnation;
- ledger namespace или ledger incarnation;
- resource identity epoch;
- recipient role/process instance;
- session ID, connection ID или telemetry label;
- key ID/kid или иной lookup hint.

Изменение любой части binding означает другую семантическую security scope и не является retry той же самой операции.

### 4.2 Обязательные семантические поля

Следующая таблица задаёт обязательные значения, которые successor должен представить в одной версии binding. Имена являются design labels для точных семантических значений; они не утверждают, что текущая схема уже имеет эти поля или что выбраны их конкретные wire types.

| Semantic field | Обязательное значение | Проверка и запреты | Authority/value |
|---|---|---|---|
| `security_namespace_id` | Стабильная идентичность security namespace, внутри которого авторизуется операция. | Обязателен, canonical, не пуст; независим от tenant/ledger incarnation. Одинаковая tenant/ledger пара в разных security namespaces не совпадает. | Источник, формат, uniqueness domain и lifecycle: UNKNOWN / OWNER DECISION REQUIRED. |
| `authorized_principal_id` | Канонический principal, прошедший authenticated request admission. | Обязателен; не заменяется role/session/client telemetry. Principal другого субъекта образует другую identity. | Authentication source, mapping и canonical identity: UNKNOWN / OWNER DECISION REQUIRED. |
| `authority_scope_id` | Стабильное обозначение exact authority/capability scope, в котором principal разрешено совершить операцию. | Обязателен; scopes не взаимозаменяемы. Проверяется применительно к конкретной operation kind/recipient/resource. | Authority owner, policy semantics и identifier: UNKNOWN / OWNER DECISION REQUIRED. |
| `authority_binding_ref` | Неизменяемая owner-authorized ссылка на конкретное правило/decision/version, связывающее principal, namespace, authority и разрешённую операцию. | Обязателен; ссылка должна разрешаться в owner-authorized evidence, быть версионирована и проверяться на currentness/revocation. Ссылка сама по себе не является authorization proof. | Представление, issuer, trust source, versioning и revocation: UNKNOWN / OWNER DECISION REQUIRED. |
| `security_scope_schema_version` | Версия семантического field set и его правил. | Обязательна; unknown/unsupported version отклоняется до identity lookup и effects. Изменение смысла требует явной версии. | Числовое/version encoding и migration policy: UNKNOWN / OWNER DECISION REQUIRED. |

Successor может выбрать точные schema member names и typed representation, но обязан сохранить каждое из пяти смысловых значений. Удаление/слияние поля требует отдельного owner-approved replacement invariant с эквивалентной проверяемостью.

### 4.3 Строгие правила формирования и проверки binding

1. Binding создаётся на определённой owner-approved admission/authorization boundary.
2. Все пять semantic fields определены ровно один раз; required field не может отсутствовать, быть пустым, null, ambiguous или неразрешимым.
3. Principal и authority source проверяются независимо от успешного нахождения key material.
4. `authority_binding_ref` должен указывать на конкретную неизменяемую owner-approved authority decision/version; mutable “current policy” alias без pinned version недостаточен.
5. До принятия операции receiver проверяет principal, security namespace, authority scope, binding reference, schema version и разрешение на exact operation.
6. После admission binding неизменяем на протяжении grant/spend/journal/outbox/worker/ACK/recovery lifecycle.
7. Retry считается тем же logical operation только при exact semantic equality полного request fingerprint **и** той же SecurityScopeBinding.
8. Изменение namespace, principal, authority scope, binding version или binding semantics означает другую scope; такая попытка не получает prior outcome исходной scope.
9. Current requester проходит новую authentication/authorization check перед любым prior-result, receipt, ACK-reconciliation или lost-ACK lookup.
10. Revoked, stale, missing или ambiguous authority evidence не даёт права раскрыть уже существующий результат. Конкретные freshness/revocation bounds задаёт owner; до этого результат не возвращается.
11. Отказ не должен раскрывать, существует ли совпадающая operation в другой security namespace/principal/authority scope.
12. После restore/recovery scope binding восстанавливается и повторно проверяется; его нельзя переинтерпретировать через новое tenant/ledger incarnation или session.

### 4.4 Полная propagation matrix

Следующий successor MUST явно внести одну и ту же `SecurityScopeBindingV1` в semantic identity и authenticated context всех объектов и lookup путей. Простого заявления “authorization is checked elsewhere” недостаточно.

| Operation object / path | Обязательная binding связь | Что receiver обязан проверить | Отказ |
|---|---|---|---|
| `ERReceiptAuthV1` | Полный semantic binding включён в authenticated preimage или в exact authenticated scope object, на который этот preimage прямо и однозначно ссылается. | Поля, schema version, issuer authority, exact operation/receipt relation и соответствие исходной operation scope. | Не принимать receipt; не создавать success claim. |
| `ReservationJournalAuthV1` | Та же binding и тот же operation scope связаны с authenticated journal preimage. | Журнал не может ссылаться на другой namespace/principal/authority даже при совпадающих ledger/run/reservation fields. | Не принимать journal entry и не продвигать состояние. |
| Canonical recipient-consumption identity | Binding является самостоятельной частью unique identity вместе с уже определёнными ledger/run/reservation/recipient/issuer/sequence/operation fields. | Проверяется точное равенство всего binding и остальных identity fields перед uniqueness/idempotency decision. | Cross-scope reuse не является retry; no alias/no prior-result. |
| Complete-request digest preimage | Полный binding является частью effect-determining preimage. | Изменение любого semantic field binding меняет request identity по owner-approved canonical profile. | Same-key/different-scope или different-fingerprint conflict. |
| Grant / authorization result | Grant фиксирует тот же binding и authority decision/version, на основании которого принято admission. | Проверяются canonical principal, security namespace, authority scope, operation/recipient и currentness. | Grant не переносится на другую scope. |
| Spend / consumption record | Запись сохраняет тот же binding, который использовался в canonical recipient identity. | Любое subsequent read/replay/reconcile подтверждает original binding. | Не выполнять spend и не считать его состоявшимся. |
| Journal / receipt lookup | Lookup key включает binding и полную operation identity. | Результат принадлежит точной scope и той же operation fingerprint. | Не раскрывать наличие записи другой scope. |
| Outbox / worker effect record | Binding переносится через deferred/asynchronous execution без mutable scope substitution. | Worker rechecks immutable binding, authenticated role/process and permitted operation at defined effect boundary. | Не выполнять effect при mismatch/stale authority. |
| ACK / lost-ACK lookup | Original binding и operation fingerprint входят в lookup context. | Новый requester повторно аутентифицируется/авторизуется и сравнивается с original scope до выдачи результата. | No cross-scope lookup or disclosure. |
| Replay / collision path | Replay key, sequence and idempotency state сохраняют scope separation. | Replay-state admission и operation identity decision атомарно согласованы. | Reject collision/replay; не возвращать чужой результат. |
| Recovery / restore path | Durable operation record сохраняет исходный immutable binding. | Recovery не может пересоздать binding из current tenant/session/ledger values; revoked scope не serving. | Quarantine/deny до owner-approved recovery decision. |

В authenticated receipt/journal preimages должен быть связан не просто lookup hint, key ID или неаутентифицированный metadata field, а exact semantic binding, использованный операцией. Как эти bytes кодируются и чем аутентифицируются — криптографическое решение владельца; настоящий delta не назначает алгоритм, digest или key.

### 4.5 Canonical recipient-consumption identity и complete request

Пусть existing non-scope tuple сохраняет semantic поля, зафиксированные в H1/120 §3:
- `ledger_namespace_id`;
- `ledger_incarnation_id`;
- `run_binding`;
- `reservation_id`;
- `recipient_role_id`;
- `recipient_instance_id`;
- `issuer_key_epoch`;
- `one_use_sequence`;
- `operation_kind`.

Successor MUST включить полную `SecurityScopeBindingV1` как отдельную составную часть canonical recipient-consumption identity. Эти поля не заменяют друг друга; namespace binding не сводится к tenant/ledger incarnation или recipient identity.

Complete request digest preimage MUST также включать точный semantic binding и полный effect-determining request content, включая authenticated references/versions, от которых зависит meaning операции. Не допускается partial fingerprint, который пропускает authority, namespace, principal, recipient, target, operation kind или effect-determining parameter.

Точная canonical byte representation, digest algorithm, digest width, field widths, integer representation, byte order и serializer не определяются этим delta. Их утверждает owner/architect в следующем version-pinned contract. До выбора одного exact profile проверки equality являются semantic contract requirement, а не утверждением о выбранном алгоритме.

### 4.6 Admission, idempotency, replay и prior-result state rules

Successor MUST различать следующие случаи:

| Case | Input relationship | Required outcome |
|---|---|---|
| New operation | Нет принятой операции с тем же complete scope-bound identity. | Одна admission/consume winner по согласованному atomic boundary. |
| Exact retry after completion | Same SecurityScopeBinding + same full request fingerprint + valid current requester authorization. | Результат исходной завершённой операции может быть возвращён без повторного effect. |
| Exact retry while in progress | Same binding + same full fingerprint, исходная operation ещё in progress. | Не запускать второй effect; применить owner-defined bounded in-progress/conflict response. |
| Same idempotency key, different request | Одинаковый key, но другой effect-determining fingerprint. | Hard conflict; не возвращать первичный результат и не выполнять второй effect под старой identity. |
| Same non-scope tuple, different scope | Отличается namespace, principal, authority scope или authority binding. | Это не retry исходной операции; cross-scope lookup/alias запрещён. |
| Revoked/stale requester | Старый operation record существует, но current requester уже не имеет действующих полномочий. | До раскрытия результата требуется новая owner-approved authorization check; при fail — no disclosure. |
| Replay/nonce/sequence repeated | Authenticated message sequence уже consumed по своему replay domain. | Reject/reconcile only under separately defined exact-retry semantics; не сбрасывать replay state. |
| Replay-state lost after crash/restore | Receiver не может доказать monotonic replay state. | Old context не serving до безопасного recovery/new-context decision. |

Replay prevention, business idempotency и prior-result retrieval — самостоятельные механизмы. Они должны быть согласованы на одном operation boundary, но их keys/state lifecycles нельзя автоматически считать идентичными.

### 4.7 Owner responsibilities и оставшиеся решения

| Responsibility class | Требуемое решение | Текущее состояние |
|---|---|---|
| Security namespace authority | Canonical namespace source, uniqueness, issuance, lifecycle, revocation/recreation. | UNKNOWN |
| Principal authentication authority | Source of authenticated principal, mapping/canonicalization, principal lifecycle. | UNKNOWN |
| Authority policy owner | Authority scopes, grant/reference format, permitted operations, freshness/revocation. | UNKNOWN |
| Receipt/journal issuer authority | Кто может sign/authenticate exact scope-bearing preimages, key lifecycle and trust source. | UNKNOWN |
| Recipient-consumption/ledger owner | Scope-bearing uniqueness and exact transaction/atomicity semantics. | UNKNOWN |
| Outbox/worker authority | Scope-preserving handoff and effect-boundary validation. | UNKNOWN |
| ACK/lost-ACK owner | Reauthentication and non-disclosing scope-bound prior-result lookup. | UNKNOWN |
| Independent security reviewer | Source-backed review of all bindings and negative cases. | UNKNOWN |

Ни одна responsibility class не сопоставлена конкретному H0/H1/H2/H3 account/person/service в этом документе. Реальные accountable identities и evidence of authority должны быть предоставлены H0.

### 4.8 Negative design cases — DESIGN ONLY / NOT RUN

| ID | Adversarial input | Required result |
|---|---|---|
| SEC-SCOPE-NEG-01 | Same full non-scope tuple and idempotency key, different `security_namespace_id`. | No alias, no prior-result reuse, no cross-scope disclosure; reject mismatched retry/lookup. |
| SEC-SCOPE-NEG-02 | Same namespace and tuple, different `authorized_principal_id`. | Different authenticated principal; no result inheritance. |
| SEC-SCOPE-NEG-03 | Same namespace/principal, different `authority_scope_id` or `authority_binding_ref`. | Different authority context; deny cross-binding reuse. |
| SEC-SCOPE-NEG-04 | Required binding field missing, empty, null, malformed or unknown. | Fail closed before mutation and result disclosure. |
| SEC-SCOPE-NEG-05 | Duplicate/ambiguous field or non-canonical/unsupported representation. | Reject; no normalization or parser fallback into another identity. |
| SEC-SCOPE-NEG-06 | Receipt/journal auth preimage omits scope or authenticates a different binding. | Reject evidence; no success claim. |
| SEC-SCOPE-NEG-07 | Complete request differs only in scope, while all other fields and caller key are equal. | Scope-bound identity/fingerprint differs; no old-result lookup. |
| SEC-SCOPE-NEG-08 | Current requester is revoked or no longer authorized at retry/lost-ACK time. | Deny before returning prior state; do not reveal whether another scope has an operation. |
| SEC-SCOPE-NEG-09 | Valid receipt from another namespace is replayed with matching ledger/run/recipient fields. | Reject by scope mismatch. |
| SEC-SCOPE-NEG-10 | Worker, ACK or recovery path substitutes session/role/tenant/ledger field for the security binding. | Reject; the original binding must remain end-to-end. |

**Closure evidence for P1-01:** owner-approved binding schema and authority sources; exact canonical/presence/version rules; mapping to all authenticated identities and record lookups in §4.4; owner-approved freshness/revocation policy; negative cases mapped to successor clauses; no unresolved UNKNOWN that affects identity/authentication/cross-scope separation. Until then P1-01 remains OPEN.

---

## 5. H1-R17.1-P1-02 — finite TPCInputManifestV2 and FD ownership profile

### 5.1 Обязательный инвариант

Следующий successor MUST определить для каждого accepted TPC profile одну конечную, versioned and digest-pinned set of descriptor slots and typed evidence objects. Verifier MUST be able to reconstruct the complete allowed set without an external unspecified list.

`TPCInputManifestV2` не является закрытым, если accepted-set описан словами “at least”, “all required”, wildcard, open-ended registry или ссылкой на список, содержание которого не version-pinned. Называние `EvidenceKindRegistryV1` не закрывает реестр без точных accepted IDs/versions/status и immutable registry digest.

Для каждого принятого slot MUST быть определены producer, authenticated producer process instance, sender/transfer mechanism, authenticated receiving role/process instance, object identity, permitted operation and complete ownership lifecycle, включая один terminal close owner.

### 5.2 Profile header — обязательные semantic fields

Следующая таблица задаёт состав metadata конечного профиля. Конкретные значения остаются owner-approved values.

| Profile field | Обязательное назначение | Текущее значение |
|---|---|---|
| `manifest_schema_id` | Идентификатор schema TPC manifest. | UNKNOWN |
| `manifest_schema_version` | Версия schema, подлежащая строгой проверке. | UNKNOWN |
| `manifest_profile_id` | Идентификатор конкретного FD/evidence profile. | UNKNOWN |
| `manifest_profile_version` | Immutable profile version. | UNKNOWN |
| `manifest_profile_digest` | Digest exact canonical profile bytes including ordered slots. | Algorithm/preimage/authority UNKNOWN |
| `evidence_kind_registry_id` | Идентификатор закрытого EvidenceKind registry. | Название упомянуто; accepted contents UNKNOWN |
| `evidence_kind_registry_version` | Версия полного accepted registry. | UNKNOWN |
| `evidence_kind_registry_digest` | Digest complete registry inventory and versions. | Algorithm/preimage/authority UNKNOWN |
| `expected_slot_count` | Точная cardinality всех slot entries в профиле. | Numeric value UNKNOWN |
| `ordered_slot_inventory` | Полный ordered list of every accepted slot with immutable slot definitions. | Actual entries/order UNKNOWN |
| `required_optional_policy` | Явный required/optional status каждого slot. | Per-slot decisions UNKNOWN |
| `multiplicity_policy` | Exact descriptor cardinality/duplicate policy per slot. | Per-slot values UNKNOWN |
| `run_base_binding` | Точное authenticated run/base context, к которому относится manifest. | Canonical identifiers/lifecycle UNKNOWN |
| `security_scope_binding` | Тот же `SecurityScopeBindingV1`, который связывает operation/request/evidence scope. | Owner source/encoding UNKNOWN |

Эта структура не вводит чисел, IDs или algorithm names. Все значения должны поступить от accountable owners и попасть в pinned successor.

### 5.3 Закрытый EvidenceKindRegistry

Следующий successor MUST предоставить полный inventory `EvidenceKindRegistryV1`:
- exact registry ID/version;
- exact list of every accepted evidence kind ID;
- schema/type version for each kind;
- status: accepted/retired/revoked with unambiguous effective version;
- allowed slot bindings and permitted operation per kind;
- profile compatibility/migration rule;
- canonical registry bytes and immutable registry digest;
- accountable registry owner and trust source.

Unknown kind, unknown version, retired/revoked kind, unrecognized critical extension or mismatching registry/profile digest fails closed before evidence dereference. Новые kinds не добавляются в существующий closed profile неявно; расширение требует новой profile/registry version.

**Фактические accepted kind IDs and versions не перечислены в H1/120–123.** H1 не реконструирует их из peer documents и не выбирает по догадке. Следовательно registry contents пока UNKNOWN, а P1-02 остаётся OPEN.

### 5.4 Полная per-slot descriptor schema

Для каждого slot в exact ordered inventory должна существовать ровно одна полная row со всеми полями ниже. Ни один slot не может отсутствовать в матрице, ни одна row не может ссылаться на unlisted slot.

| Slot field | Требуемое содержание |
|---|---|
| `slot_id` | Stable unique slot ID within exact pinned profile. |
| `slot_ordinal` | Exact deterministic position in ordered inventory. |
| `cardinality` | Exact number of accepted descriptors/evidence objects for this slot. |
| `required_optional` | Explicit required or optional flag. |
| `evidence_kind_id` | Exact member of pinned EvidenceKindRegistryV1. |
| `evidence_kind_version` | Exact accepted schema/type version. |
| `producer_role` | Authorized logical producer role. |
| `producer_process_instance` | Authenticated process-instance identity of producer. |
| `sender_role_and_instance` | Authenticated role/process instance transferring descriptor. |
| `receiver_role` | Authorized logical receiver role. |
| `receiver_process_instance` | Authenticated receiving process instance. |
| `object_identity` | Exact object identity, immutable reference and security-scope binding; descriptor number alone is insufficient. |
| `run_base_binding` | Exact authenticated run/base context. |
| `permitted_operation` | Exact allowed operation (e.g. read or map) and explicit forbidden operations. |
| `byte_length_and_digest` | Exact byte length plus owner-selected digest or immutable authenticated reference. |
| `authentication_reference` | Exact receipt/envelope/attestation and the bytes/fields it authenticates. |
| `seal_profile` | Required seal state/profile and verifier predicate. |
| `forwarding_duplication_policy` | Explicit deny or approved exception, including which actor may authorize it. |
| `inheritance_cloexec_policy` | Exact inheritance/CLOEXEC rule and default, not inferred by receiver. |
| `child_process_exception` | Explicit NONE or exact child role/process-instance and scoped exception. |
| `ownership_transfer_event` | Authenticated event for each ownership transfer; sender, receiver and transition are pinned. |
| `terminal_close_owner` | One accountable role/process instance responsible for terminal close/cleanup. |
| `cleanup_failure_state` | Exact fail-closed/quarantine/accounting state for partial or failed cleanup. |

Matrix population MUST satisfy one-to-one equality with inventory: every inventory slot has one row; each row names one inventory slot; row ordinal matches profile order; cardinality is explicit; no duplicate or undeclared slot is accepted. If multiple descriptors of a kind are needed, profile must enumerate unique slot IDs or otherwise define one unambiguous owner-approved cardinality model. H1 does not choose actual slot count.

### 5.5 Admission before dereference

Successor MUST define admission order such that no evidence object is dereferenced/read/mapped/consumed until the entire manifest and descriptor set passes validation.

Minimum required checks:
1. Resolve exact manifest schema/profile version and profile digest.
2. Resolve complete registry ID/version/digest and verify owner authority/currentness.
3. Verify manifest canonical bytes, authenticated security-scope binding and run/base context.
4. Compare supplied ordered slot IDs to the exact pinned inventory; no superset/subset matching.
5. Verify exact global expected slot count and per-slot cardinality.
6. Verify required/optional and multiplicity rules per slot.
7. Verify evidence kind ID/version membership in pinned registry.
8. Authenticate producer/sender role and process instance; authenticate receiving role and current process instance.
9. Verify object identity, scope, run/base, byte length/digest and authentication reference.
10. Verify seals and all forwarding/duplication/inheritance/CLOEXEC/child-process rules.
11. Verify each authorized ownership-transfer event and current owner before the permitted operation.
12. Resolve terminal close owner and cleanup-failure policy before accepting lifecycle.
13. Only after the full set is accepted may consumers dereference evidence, perform permitted read/map or pass it to the next authenticated role.

Any mismatch rejects/quarantines the **whole bundle** before dereference. Partial acceptance of a subset, silent dropping of an extra slot, or selecting one of multiple conflicting descriptors is not a valid acceptance path.

Exact system-call ordering, kernel guarantee, timeout, byte/count/resource bound, seal combination, transfer primitive and exception policy are UNKNOWN pending owner decision. This document does not infer them.

### 5.6 Ownership lifecycle and terminal cleanup

Для каждого slot the successor must describe this lifecycle explicitly:
- creation/production;
- authenticated handoff to sender/transfer mechanism;
- sender-to-receiver transfer event;
- receiver/process-instance verification;
- bounded permitted use;
- any further explicitly authorized ownership transfer;
- transition to terminal close/cleanup owner;
- exact close result evidence;
- partial transfer and partial cleanup failure state;
- recovery/quarantine authority and accounting.

A descriptor number is only a process-local handle; it is not object identity, owner identity or authorization. Every transfer is bound to exact object and process incarnation. Duplication, forwarding, inheritance to children, or post-lifecycle reuse must have explicit policy. Absence of an exception is not permission.

No actual producer, sender, receiver, child process, close owner, seal state or numeric lifecycle limit is identified by the four H1 sources. These cells remain UNKNOWN until owner-supplied.

### 5.7 Required negative design cases — DESIGN ONLY / NOT RUN

| ID | Adversarial condition | Required result |
|---|---|---|
| TPC-FD-NEG-01 | Missing required slot. | Reject full bundle before evidence dereference. |
| TPC-FD-NEG-02 | Extra/unlisted slot or kind. | Reject; exact inventory only. |
| TPC-FD-NEG-03 | Duplicate slot ID or descriptor when multiplicity is not explicitly allowed. | Reject; no silent winner/merge. |
| TPC-FD-NEG-04 | Slot order differs from pinned ordered inventory. | Reject non-canonical set/order. |
| TPC-FD-NEG-05 | Unsupported kind ID, type or schema version. | Reject. |
| TPC-FD-NEG-06 | Wrong producer role or wrong authenticated producer process instance. | Reject before dereference. |
| TPC-FD-NEG-07 | Wrong receiver role or receiver process instance. | Reject before dereference. |
| TPC-FD-NEG-08 | Object identity, security namespace, run/base, length or digest mismatch. | Reject; descriptor number/path cannot substitute for identity. |
| TPC-FD-NEG-09 | Missing/invalid authentication reference or wrong-object seal. | Reject; digest alone is not issuer authority. |
| TPC-FD-NEG-10 | Unauthorized forwarding, duplication, process inheritance or child access. | Reject or quarantine under exact owner-approved policy. |
| TPC-FD-NEG-11 | Ownership transfer missing, duplicated, out of order or names unauthorized receiver. | Reject transfer; retain previous authorized ownership/accounting state. |
| TPC-FD-NEG-12 | Reuse after lifecycle/run/base binding expires or after close. | Reject stale/reused descriptor. |
| TPC-FD-NEG-13 | Interrupted transfer leaves only a subset of expected slots. | Incomplete/failure; never accepted as complete manifest. |
| TPC-FD-NEG-14 | Partial cleanup: some FDs closed, rest not reconciled. | Explicit partial cleanup/accounting; no terminal-complete claim. |
| TPC-FD-NEG-15 | Close attempted by role/process other than pinned terminal owner. | Reject unauthorized close/ownership transition; preserve approved recovery state. |
| TPC-FD-NEG-16 | Registry/profile digest stale, unknown, revoked or mismatch. | Fail closed before parse/dereference/use. |

Все cases являются design obligations для будущей отдельной authorization. Ни один FD transfer, IPC, parsing, sealing, forwarding, inheritance, close или recovery test не выполнялся.

### 5.8 Closure evidence for P1-02

P1-02 может быть предложен к documentary closure только когда successor содержит:
1. Self-contained finite TPC profile, exact ID/version/canonical bytes and pinned digest.
2. Complete EvidenceKindRegistry with all accepted IDs, versions, lifecycle/status and digest.
3. Exact owner-approved expected slot count and ordered inventory.
4. Required/optional/multiplicity rule per slot with no open-ended language.
5. Fully populated per-slot producer/sender/receiver/process/object/operation/ownership/close matrix.
6. Authenticated security-scope, run/base, bytes/digest, type/version and seal binding for each slot.
7. Forwarding/duplication/inheritance/CLOEXEC/child exceptions explicitly enumerated and owner-approved.
8. Pre-dereference whole-bundle admission sequence.
9. Partial-transfer/partial-cleanup state, accounting and terminal ownership.
10. All negative cases mapped to successor clauses and separate future proof/test obligations.
11. Owner identities, trust/authority sources and UNKNOWN values recorded; any P1-affecting unknown keeps this finding OPEN.

Registry name alone, a declared count without inventory, matrix columns without rows or “closed” label without pinned contents are not closure evidence.

---

## 6. Перенос H1-NA-01..05 и owner-evidence obligations

H1/122 фиксирует пять унаследованных областей как NOT_ASSESSED / OPEN. Настоящий successor delta сохраняет этот статус. Он не закрывает эти области только потому, что общая security-scope формулировка стала точнее.

| H1 area | Обязательная предметная область | Exact owner evidence request | Authority class / current state |
|---|---|---|---|
| H1-NA-01 | Canonical principal, tenant and incarnation mapping, independent source and exact binding rules. | OER-01: versioned identity model; principal/tenant/incarnation/security namespace/authority mapping; lifecycle, uniqueness, reassignment, revocation, recreation and consumer verification. | Canonical identity/tenant/authority owner UNKNOWN; NOT_ASSESSED / OPEN. |
| H1-NA-02 | ACL enforcement and deletion across stores, replicas, backups and recovery. | OER-02: complete actor/resource/action/scope ACL matrix and enforcement map. OER-03: copy inventory, deletion lifecycle, backup/restore reconciliation, retention and terminal deletion evidence. | ACL policy, storage, backup/restore, deletion and recovery authorities UNKNOWN; NOT_ASSESSED / OPEN. |
| H1-NA-03 | Taint, provenance and classification propagation across transformations/consumers. | OER-04: approved taxonomy and provenance schema; full transformation/consumer matrix; mixed-input, missing-label and declassification rules. | Classification/provenance authority and pipeline inventory UNKNOWN; NOT_ASSESSED / OPEN. |
| H1-NA-04 | O38 and telemetry side channels, linkability and cross-scope correlation. | OER-05: authoritative O38 definition or explicit undefined/blocked decision; complete telemetry channel/field/reader/writer/sink inventory; correlation, retention and deletion controls. | O38 authority, telemetry owners and field inventory UNKNOWN; NOT_ASSESSED / OPEN. |
| H1-NA-05 | ActualUse and cross-tenant negative vectors. | OER-06: owner-defined ActualUse semantics/source/schema; full cross-tenant negative-vector catalogue and expected no-effect/no-disclosure oracle. | ActualUse authority and event/effect oracle UNKNOWN; NOT_ASSESSED / OPEN. |
| Independent acceptance for OER-01..06 | Independent verification that authority, completeness and expected outcomes are evidence-backed. | OER-07: independent reviewer record mapping each accepted item to authoritative immutable source and residual UNKNOWN. | Reviewer identity/approval route UNKNOWN; no independent closure evidence. |

### 6.1 Dependencies between owner decisions

- OER-01 canonical identity/scope is an upstream dependency for OER-02 ACL, OER-03 deletion/recovery, OER-05 telemetry partitioning and OER-06 ActualUse attribution.
- OER-02 supplies access decision/effect context needed by deletion and ActualUse.
- OER-03 supplies copy/restore/deletion semantics needed by ActualUse and recovery review.
- OER-04 classification/provenance supplies lineage and sensitivity context to ACL, deletion, telemetry and ActualUse.
- OER-05 defines telemetry surfaces, metadata/linkability and cross-scope correlation; it must use OER-01 scope and OER-04 classification.
- OER-06 requires identity, ACL, provenance and telemetry to establish expected no-use/no-disclosure outcomes.
- OER-07 independently reviews each evidence package before H0 adjudication.

Owner role names above are responsibility categories only. H1 did not assign them to a person, account, service or project role.

### 6.2 Exact handling of UNKNOWN

UNKNOWN is a positive recorded state of missing evidence, not an implicit default. It must remain explicit for:
- principal/tenant/authority source, identity lifecycle and canonical mapping;
- ACL resource/path inventory and enforcement owner;
- stores/replicas/backups/recovery copies, deletion authority, retention and terminal evidence;
- classification taxonomy, provenance schema and actual transformation/consumer coverage;
- O38 meaning, telemetry fields, readers, sinks, linkability and retention;
- ActualUse source, event semantics, effect oracle and full negative-path coverage;
- trust anchors, signing authorities, algorithms, key lifecycle and revocation/freshness;
- TPC profile slot IDs/cardinality, EvidenceKind registry entries/version/digest;
- per-FD producer/sender/receiver/close owner, process identities, operation/transfer/seal/inheritance/cleanup policy;
- all numeric limits, byte widths, integer encodings, endian rules, timeouts and expiry bounds absent from owner evidence.

A successor cannot turn UNKNOWN into a concrete value by copying prior-art defaults, choosing a convenient library or inferring a likely implementation.

---

## 7. Перенос остальных открытых security/privacy findings

The following existing finding families remain OPEN. This delta preserves their current status and does not double-count the two R17.1 P1 residuals.

| Existing finding family | Subject recorded by H1/120 and H1/121 | Treatment in this delta |
|---|---|---|
| H1-R16-P1-01 | Receipt/journal origin authenticity; owner-approved trust roots, issuer/key authority, canonical preimage and lifecycle. | OPEN; scope binding in §4 does not select trust roots/algorithms or close origin authenticity. |
| H1-R16-P1-02 | BAP/AMABSA02/TPC completeness and descriptor ownership family. | OPEN; R17.1 residual P1-02 is refined by §5, not added as new aggregate count. |
| H1-R16-P2-01 | Trusted-time `scope_kind` / `status` maps, exact field/context table and rejection predicate. | OPEN; code values/context semantics require owner ratification and exact evidence. |
| H1-R16-P2-02 | Registry currentness/high-water/revocation freshness. | OPEN; trust source, signer, rotation/revocation/recovery and numeric freshness bound UNKNOWN. |
| H1-R16-H2-01 | Authenticated authority records. | OPEN; actual issuer roles, independent roots and auth preimages remain UNKNOWN. |
| H1-R16-H2-02 | Stable security namespace and full replay identity. | OPEN; refined by §4, same logical finding family, no duplicate count. |
| H1-R16-H2-03 | TPC FD sender/receiver/ownership. | OPEN; refined by §5, same logical finding family, no duplicate count. |
| H1-R16-H2-04 | External controller commit freshness/fencing. | OPEN; authority, fencing-token semantics and commit arbitration are not established by these inputs. |
| H1-R16-H2-05 | Trusted external reaper and terminal evidence. | OPEN; reaper identity, authority, trust root and exact terminal evidence remain UNKNOWN. |
| H1-R16-H2-06 | Privacy classification, telemetry, deletion and field-level policy. | OPEN; related owner requests OER-02–OER-05 do not by themselves close the finding. |
| H1-R16-H2-07 | Recovery authority separation. | OPEN; principal/capability assignments, independent roots and certificate/evidence predicates remain UNKNOWN. |

Inherited R5–R15 material, Graph Core behavior, actual host/reaper behavior, cryptographic trust roots and owner/platform guarantees remain UNKNOWN / NOT_ASSESSED wherever recorded. Crosswalk R2 D2 remains excluded. The H1/124 document does not inspect or reopen those sources.

---

## 8. Prior-art boundaries — context only, not an adopted Amai profile

H1/123 is used only as external design context. It is not itself a normative Amai decision and is not imported as a selected library, wire format, cryptographic suite or trust architecture.

The following separations are relevant to successor review:

1. **Semantic request identity** determines which authority, principal, target, recipient, operation and effects are being requested.
2. **Canonical serialization** maps one already validated semantic object to deterministic bytes under one explicitly selected profile.
3. **Cryptographic authentication** binds exact bytes/context to an authorized signer or issuer; a digest alone is not origin authentication.
4. **Signer authorization** maps verified key material to a principal/authority and verifies that it may perform the exact operation; key IDs are lookup hints, not permission.
5. **Freshness and replay control** determine whether a valid authenticated message may still be admitted and whether its nonce/sequence was already consumed.
6. **Idempotency** determines whether a retry is the same complete logical operation or a same-key/different-request conflict.
7. **Result reconciliation** allows an authorized current requester to retrieve a completed prior outcome after loss of acknowledgement without repeating the effect or disclosing another scope's result.

These are separate security layers and must not be collapsed into a single “request hash” or “signature check”.

### 8.1 No primitive or numeric profile selected

This delta does not select:
- deterministic CBOR, JCS, COSE, DSSE or any other serialization/envelope;
- hash/digest/signature algorithm, digest width, key size or cryptographic provider;
- canonical field encoding, integer width, float semantics, endian, Unicode normalization or delimiter/framing bytes;
- trust anchor, signer, issuer, public key, principal source, key ID or key rotation/revocation service;
- nonce width, sequence range, replay-window size, freshness TTL, idempotency expiry or retry limit;
- any TPC slot ID, FD count, evidence-kind value, process instance, kernel guarantee or close owner.

Prior art can constrain future decision-making, but it cannot fill Amai's owner-evidence gaps. Algorithm/profile/value decisions require explicit owner source, version and H0 adjudication.

---

## 9. Verification boundary and operations performed

### 9.1 Static document operations

Completed operations:
1. Read the exact TaskCtl card #94 and parent metadata through the official workbench TaskCtl interface.
2. Claimed #94 into the current H1 TaskCtl session.
3. Atomically acquired four READ leases and one WRITE lease.
4. Verified five active leases with `tools/locks.sh`.
5. Captured PRE fingerprints for H1/120–123 after all leases were active; all matched the TaskCtl pins.
6. Read each input sequentially through its empty EOF.
7. Captured POST fingerprints after each complete read; all PRE/POST values matched.
8. Confirmed output path H1/124 was absent in the project workspace before write lease use.
9. Used only the exact four input files and the single allowed output path.

### 9.2 Exact read fingerprints

PRE/POST evidence is recorded in §2.1. The exact read boundaries were:
- H1/120: lines 1–183; empty EOF at 184.
- H1/121: lines 1–450; empty EOF at 451.
- H1/122: lines 1–817; empty EOF at 818.
- H1/123: lines 1–1081; empty EOF at 1082.

### 9.3 Tests / proofs / runtime

No unit/integration/security tests, formal proofs, model checking, build, benchmark, fixture execution, host/runtime, VM/QEMU, cgroup, database, SQL, schema, network, service or deployment operation was performed. No negative vector in this document was executed. All vectors remain DESIGN ONLY / NOT RUN.

### 9.4 Output verification record

Final output verification is recorded after write/readback in the TaskCtl result and H0 mailbox/status. It is not embedded as a self-referential SHA-256 field in this file. The verifier must record:
- output raw SHA-256;
- physical lines and byte count;
- regular-file type, mode, inode, device and link count;
- empty EOF position;
- full readback result;
- placeholder/TODO/forbidden-marker scan result;
- release of all five leases and post-release ZERO_LOCK result.

A hash of a document that embeds its own final hash is self-referential; therefore the final exact output hash is carried by the durable task/coordination evidence rather than inserted into the bytes it hashes.

---

## 10. Final disposition and handoff

**H1 result:** this is an additive DESIGN-ONLY successor delta for the next immutable Stage B contract.

- H1-R17.1-P1-01 remains OPEN until owner-approved identity/authority fields and all authenticated propagation/lookups are evidenced.
- H1-R17.1-P1-02 remains OPEN until the exact finite TPC profile, registry inventory, slot cardinality and per-slot ownership rows are owner-approved and pinned.
- Existing P1/P2/H2 cross-review families remain OPEN; no duplicate aggregate counts are added.
- H1-NA-01..05 remain NOT_ASSESSED / OPEN.
- All negative vectors remain DESIGN ONLY / NOT RUN.
- R17.1 remains MODIFY / WITHHOLD — NOT ACCEPTED; this delta does not amend or adopt the quarantined candidate.
- No security sign-off, Gate 3 pass, architecture freeze, implementation authority or Stage C authority is granted.
- Stage B implementation remains NOT AUTHORIZED.

**H1 recommendation to H0:** use this exact output as a bounded successor requirement packet. Route OER-01..OER-07 to accountable authorities, populate the finite TPC/FD rows from owner-backed system decisions, and prepare a new immutable successor with explicit versions/pins. Do not convert UNKNOWN to assumed defaults. Any subsequent H1 review must receive its own exact task assignment, source pins, file/range allowlist and leases.


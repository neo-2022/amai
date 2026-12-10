# H1 Security/Privacy Review — Integrated Graph Core + Memory/WMA Successor R4

**TaskCtl:** AMAI-20261123-0387a99d  
**Parent:** AMAI-20261111-8091f46a  
**Role:** H1 — security, privacy, tenant isolation, trust boundaries, red-team  
**Review type:** exact-hash static security/privacy review  
**Date:** 2026-11-23  
**Technical disposition:** **MODIFY / WITHHOLD — NOT ACCEPTED**  
**Findings:** P0=0 / P1=6 / P2=4 / P3=0  
**Execution status:** document review only; no proof, tests, model checking or runtime actions

---

## 0. Итоговое решение

R4 заметно усиливает архитектурный контракт по сравнению с R3. В частности, он вводит immutable OperationBinding, явную completeness-модель authority registry, более консервативный egress barrier, same-attempt COMMIT_UNKNOWN, ProviderCapacityPermit, CopyFence, cache compare-and-publish, quiesce/restore state machines и более точную связь resource/effect receipts.

Эти изменения являются значимым улучшением проектного описания, но не закрывают security/privacy границы технически. Шесть областей остаются P1:

1. Полнота множества authority candidates и независимое доказательство того, что registry snapshot не пропустил обязательный authority.
2. Тотальность taint/join и binding реальных transforms/sinks/producers к проверяемым enforcement points.
3. Одноразовость и атомарность permit/egress ticket относительно реальной send boundary; полное разделение AuthorizedReadPermit, DisclosurePermit, Lsemantic, Ldispatch и Lsink.
4. Полнота CopyProducer inventory и доказуемое применение monotonic CopyFence ко всем retained/replicated/backup/restore копиям.
5. Наблюдаемая семантика ActualUse и независимость verifier от retrieval/context/transport/writer paths.
6. Атомарная защита cache hit от гонки между token validation, invalidation и последующим protected use.

Четыре P2 сохраняются для O38 paired-world model, telemetry composition, field/representation minimization и внешнего error/fallback equivalence.

**Рекомендация H1: MODIFY / WITHHOLD.** R4 не следует принимать как завершённый security/privacy contract. Текст не доказывает фактическое enforcement, полноту реальных inventories, действительность owner receipts или прохождение adversarial schedules. В нём прямо зафиксированы DESIGN ONLY, NOT OWNER-APPROVED, NOT ADOPTED, NOT FROZEN, NOT RUN и OWNER_UNKNOWN.

P0 не назначен: в рамках разрешённого статического чтения не обнаружено доказанного production exploit или фактически выполненного нарушения. Отсутствие P0 не означает, что предложенная архитектура безопасна или принята.

### 0.1 Положительные изменения R4, которые H1 рекомендует сохранить

- OperationBinding объединяет operation/attempt, authority snapshot, source cut, recipient, sink, field set, purpose, fence и resource claims.
- VALUE, NOT_APPLICABLE и UNKNOWN разделены; UNKNOWN нельзя нормализовать в отсутствие или Allow.
- Registry snapshot должен хранить полный candidate universe и per-candidate applicability.
- Effect после possible escape conservatively переходит в COMMIT_UNKNOWN; локальный timeout/ACK absence не доказывает NO_SUBMIT/NO_EFFECT.
- Provider capacity учитывается отдельно на каждого recipient.
- Fenced attempt остаётся FENCED_PENDING_RECONCILIATION с неизменными attempt/key/digest.
- Cache fill выполняется приватно и публикуется только через compare-and-publish против текущего token.
- Cache counters used_length, spare_capacity и allocated_slots разделены.
- CopyFence связывается с producer registry и deletion high-water; restore остаётся non-serving при UNKNOWN.
- Retrieval, ranking, context inclusion, presentation и transport ACK не становятся ActualUse.
- O31, O32 и O38 сохраняются как отдельные obligations.

Это SOURCE-CONFIRMED как содержание документа; ни одно из этих положений не является подтверждением реализации.

## 1. Объект проверки и custody

### 1.1 Sole input

Путь: architecture-renewal/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_DRAFT_20261123.md

| Поле | TaskCtl pin | H1 PRE | H1 POST |
|---|---|---|---|
| SHA-256 | b8819a95103d4c9c2c18bf988339080f074c2fc240b9c0bd8bbf147e30251976 | совпадает | совпадает |
| Физические строки (wc -l) | 804 | 804 | 804 |
| Байты | 80 684 | 80 684 | 80 684 |
| Тип файла | regular file | regular file | regular file |
| Режим | 0600 | 0600 | 0600 |
| Inode | 113119117 | 113119117 | 113119117 |

PRE и POST совпали по всем шести полям.

### 1.2 Sole output

Путь: architecture-renewal/h1/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_H1_SECURITY_PRIVACY_REVIEW_20261123.md

Путь проверен до чтения; файл отсутствовал. Это единственный разрешённый output.

### 1.3 Фактически выполненный protocol

1. Получен exact H0 handoff для TaskCtl #0387a99d и ACK принятия.
2. Проверены dependencies: H1 #3d5c7589 DONE и H2 #ace01240 DONE; обе задачи имели только report-quality PASS, технические findings ими не закрывались.
3. Проверены TaskCtl owner/session records; текущим соединением была отмечена H1 execution session 877140a5-825e-45d2-9ee1-38d40859a9a6.
4. Проверено отсутствие sole output и отсутствие аренды sole input до claim.
5. Официальный claim.sh атомарно выдал одну 30-минутную аренду sole R4 input текущему H1 agent/session.
6. Checkpoint TaskCtl #0387a99d сохранён как active до чтения.
7. PRE выполнен после lease и до body read; все шесть полей совпали с TaskCtl.
8. R4 прочитан последовательно без пропусков и перекрытий: offsets 1–150, 151–300, 301–450, 451–600, 601–750, 751–804.
9. Запрос offset 805 вернул пустой EOF.
10. POST повторил все шесть PRE полей без изменений.
11. Никакой другой документ, review report, closure specification, source, Crosswalk range или derivative не читался.
12. В ходе проверки не выполнялись code/schema/DDL/SQL/DB/tests/build/benchmark/runtime/host/VM/network/restore/deploy/service/indexing/proof/model-check действия.

### 1.4 Граница достоверности

Это exact-hash static review R4. Он не подтверждает поведение программы, полноту фактической инфраструктуры, реальную выдачу grants, физический egress boundary, owner-issued receipts или production ACL/cache/deletion enforcement. Все schedules в этом отчёте имеют статус DESIGN ONLY / NOT RUN.

## 2. Evidence classification

| Маркер | Значение |
|---|---|
| SOURCE-CONFIRMED | Утверждение прямо присутствует в единственном exact-pinned R4 input |
| PROPOSAL | Поле, state, transition, invariant или control предложен документом |
| OWNER_UNKNOWN | Нет authoritative owner, issuer, value, inventory, enforcement proof или verifier evidence |
| NOT_RUN | Test, schedule, proof, model check, benchmark или runtime не выполнялся |
| REPORT-QUALITY PASS | Проверено качество документа; не является технической приёмкой |

R4 §1.2 перечисляет H1/H2/H3 report results и их пределы. H3 report, указанный там, был review H2 closure specification, а не formal verdict на integrated R3/R4. H0 quality PASS по предыдущим отчётам не закрывает эти findings.

## 3. Finding summary

| ID | Severity | Область | Точный якорь R4 | Остаточная проблема |
|---|---:|---|---|---|
| H1-R4-P1-01 | P1 | Authority registry completeness и candidate applicability | §§3.2, 4.1–4.5; строки 134–226 | Наличие candidate universe заявлено, но независимый способ доказать отсутствие пропущенных authorities и тотальность applicability resolution не определён |
| H1-R4-P1-02 | P1 | Taint lattice, transforms, sink/producer enforcement | §§5.1–5.4; строки 228–267 | Четыре axes заданы, но join для cross-domain policy bindings и реальные complete inventories/enforcement evidence не закрыты |
| H1-R4-P1-03 | P1 | Permit/egress ticket/recipient effect | §§6.2–6.7; строки 289–387 | Durable ticket до send boundary улучшает безопасность, но одноразовое consume/anti-replay и полное разделение Lsemantic/Ldispatch/Lsink не заданы как завершённый protocol |
| H1-R4-P1-04 | P1 | Deletion/CopyFence/anti-resurrection | §§5.4, 10.1–10.2, 14; строки 259–267, 531–546, 751–776 | Реальный producer/backup/PITR/off-host inventory и per-boundary fence evidence отсутствуют; отдельные erase outcomes не имеют закрытого receipt contract |
| H1-R4-P1-05 | P1 | ActualUse/MemoryUseReceipt/legacy writer | §9; строки 517–530; §12.2 R4-12/R4-25 | Predicate назван finite и consumer-specific, но observable accepted-use test и независимая causal attribution не определены |
| H1-R4-P1-06 | P1 | Cache hit/invalidation/tenant isolation | §§7.5–7.6, 8.2; строки 436–463, 473–480 | Fill CAS определён, но hit validation и защищённое использование не показаны как одна atomic read/use boundary |
| H1-R4-P2-01 | P2 | O38 observer/non-disclosure | §§5.5, 13–14; строки 269–275, 739–776 | Нет принятого observer/adversary, public-input equivalence, channel set или leakage budget |
| H1-R4-P2-02 | P2 | Telemetry cumulative privacy composition | §5.3, §13–14; строки 251–257, 739–776 | Privacy unit/adjacency/accountant/budget остаются OWNER_UNKNOWN; release ledger не имеет утверждённых параметров |
| H1-R4-P2-03 | P2 | Field/representation minimization | §5.2, §14; строки 245–250, 771–776 | Registry shape предложена, но нет реального owner-approved field/alias/transform catalog |
| H1-R4-P2-04 | P2 | External error/fallback equivalence | §5.5, §8.2, §12.3 R4-A30; строки 269–275, 473–480, 658–693 | Envelope требует учитывать side channels, но accepted public classes и O38 profile не утверждены |

## 4. P1 findings

### H1-R4-P1-01 — AuthorityRegistrySnapshot не доказывает полноту candidate universe независимым способом

**Severity:** P1  
**R4 anchors:** §3.2 (строки 134–145); §4.1–4.5 (152–226); §12.2 R4-01/R4-02 (631–632); §12.3 R4-A01–A04 (658–667); §14 items 1–3.

**Что подтверждено текстом**

R4 требует immutable OperationBinding, отдельного source-generation/cut union, пяти authority slots, candidate universe, per-candidate APPLICABLE/NOT_APPLICABLE/UNKNOWN и completeness receipt. Он запрещает молчаливо исключать unclassifiable candidate и запрещает UNKNOWN → NOT_APPLICABLE. Это важный fail-closed контракт.

**Остаточная проблема**

Документ не определяет независимый метод получения и проверки самого candidate universe. AuthorityRegistrySnapshotV1 хранит полный набор кандидатов и ссылку на inventory/completeness receipt, но не задаёт:
- authoritative source set, из которого извлекаются все candidate authorities для operation/resource/phase;
- независимый cross-check списка кандидатов с реальными domain owners и issuer registries;
- доказательство, что candidate не исчез из snapshot из-за отсутствия записи, задержки replication, смены registry incarnation или ошибочного scope filter;
- конечный schema/issuer/monotonic semantics для completeness receipt;
- domain-specific mapping семантики source_generation/canonical cut и правила её VALUE/NOT_APPLICABLE для каждого из пяти data domains;
- race rule для registry update между snapshot creation, grant fan-out и commit, кроме общего invalidate statement.

Наличие immutable списка доказывает неизменность списка, но не полноту списка. Если candidate omission может попасть в snapshot как будто его не существует, per-candidate UNKNOWN rule не сработает.

**Риск**

Неучтённый authority может не попасть в resolution и, следовательно, не получить возможность DENY/revoke. Это false-PASS risk для tenant/scope boundary и source-generation binding.

**Требуемое закрытие**

1. Утвердить registry owner и canonical source of truth для candidate enumeration каждого operation/resource/phase.
2. Определить candidate discovery completeness receipt: issuer, registry incarnation/revision, query scope, exact source set, candidate set digest, excluded candidates/reasons, verifier и monotonic position.
3. Определить cross-check между domain owners, authority issuers и coordinator snapshot.
4. Для каждого source-generation/cut variant определить тип, incarnation, revision, допустимые NOT_APPLICABLE rules и invalidation semantics.
5. Задать race rule для registry update до/во время fan-out/commit; unresolved revision change должен invalidates attempt и требует новой resolution.
6. Выполнить independent negative verification на omitted candidate, stale registry, delayed authority response и changed incarnation.

**Owners/verifiers:** owners пяти authority domains и registry; coordinator/fence owner; independent completeness verifier; H0 для общего contract. Имена/issuers — OWNER_UNKNOWN.

**Инварианты:** AUTH-01: ни один executable attempt не использует snapshot без independently verified complete candidate universe. AUTH-02: каждый candidate имеет ровно один VALUE/NOT_APPLICABLE/UNKNOWN outcome. AUTH-03: registry revision change invalidates prior snapshot before new effect.

**Schedules — DESIGN ONLY / NOT RUN:** omitted authority in candidate discovery; registry changes after snapshot; delayed authority response arrives after fan-out; source_generation absent without approved NA rule.

**Evidence:** signed immutable registry snapshot, candidate-universe receipt, per-candidate outcome vector, owner cross-checks, revision-race schedules и independent verifier result.

**Статус:** OPEN / OWNER_UNKNOWN.

### H1-R4-P1-02 — Taint join и sink/producer enforcement остаются неполными как total security function

**Severity:** P1  
**R4 anchors:** §5.1–5.4 (строки 228–267); §12.2 R4-10/R4-11 (640–641); §12.3 R4-A05–A08 (666–669); §14 items 4–5.

**Что подтверждено текстом**

R4 предлагает четыре конечные axes: confidentiality, integrity assurance, influence kind и provenance state. Он перечисляет explicit/control/metadata influence, требует блокировать неизвестные labels/transforms, определяет schemas SinkRegistryV1 и CopyProducerRegistryV1 и требует InventoryCompletenessReceipt с owner/verifier и verdict.

**Остаточная проблема**

R4 задаёт общие направления join, но не полную total transfer/join table для всех typed policy bindings. Tenant/scope/purpose/consumer/recipient/channel остаются внешними refs; документ не формализует:
- exact compatibility/join semantics, когда source set содержит разные tenant/scope bindings;
- intersection/union semantics для purpose/consumer/recipient/channel allowlists и что происходит при mixed-owner derivation;
- конечные transfer rules для каждого transform/alias/schema version и для nested/serialized payloads;
- treatment of derived identifiers, hashes, error metadata, pagination, cursor, timing and cache keys при сложных nested/aggregate transformations;
- точный declassification boundary и receipt schema, связывающий label removal с конкретным transformed payload и recipient;
- реальный complete set sink/producer callsites. R4 перечисляет candidate surfaces и требует inventory, но §14 прямо оставляет owner and inventory unknown.

Общая фраза «unknown sink/producer is denied» не доказывает, что все реальные sinks попали под эту проверку. Внешний payload может выйти через unregistered logging/debug/cache/replay/backup route.

**Риск**

Неполный join/transform rule или неучтённый output route может снять privacy restriction при derived/nested representation либо выпустить его через side channel, обходящий final sink enforcement.

**Требуемое закрытие**

1. Утвердить конечные cross-axis join rules и exact binding compatibility for tenant/scope/purpose/consumer/recipient/channel.
2. Утвердить versioned transform registry с transfer function для всех supported representations, aliases, nested payloads и metadata.
3. Предъявить owner-attested реальный SinkRegistry и CopyProducerRegistry с callsites/artifact/route/destination/recipient/channel/final enforcement point.
4. Независимо проверить полноту discovery surfaces; неизвестный путь должен блокироваться на фактической boundary, а не только отсутствовать в реестре.
5. Увязать каждый sink output с exact OperationBinding, authority snapshot, field-set, taint labels, disclosure permit, deletion frontier и receipt.
6. Declassification разрешать только отдельным immutable permit, привязанным к exact source lineage, output digest, field set, purpose и recipient.

**Owners/verifiers:** security/classification owner, transformation owners, каждый sink/producer owner, independent inventory verifier, H1. Фактические имена и routes — OWNER_UNKNOWN.

**Инварианты:** TAINT-01: join total и детерминирован для всех допустимых inputs. TAINT-02: unknown label/transform/schema всегда блокирует output. SINK-01: every real output route owner-attested и проверяется на final boundary. SINK-02: derived/nested payload не теряет source/control/metadata lineage.

**Schedules — DESIGN ONLY / NOT RUN:** cross-tenant join; conflicting purpose allowlists; nested payload hides restricted field; metadata-only leak via cursor/order/timing; unregistered debug/spool/backup sink; new transform with no transfer rule.

**Evidence:** approved join table, transform registry, actual callsite inventory, owner completeness receipts, exact permit/field-set binding и independent negative sink/transform verification.

**Статус:** OPEN / OWNER_UNKNOWN.

### H1-R4-P1-03 — EgressTicket и permit lifecycle не доказывают single-use/atomicity на физической send boundary

**Severity:** P1  
**R4 anchors:** §4.5 (213–226); §6.2–6.7 (289–387); §8.2 (473–480); §12.2 R4-03/R4-07–R4-09 (633–638); §12.3 R4-A08–A14 (670–675).

**Что подтверждено текстом**

R4 вводит same-attempt OperationBinding, distinct SUBMIT_INTENT_DURABLE и SUBMISSION_MAY_HAVE_ESCAPED, EgressTicketV1, per-recipient EffectStateV1, COMMIT_UNKNOWN и FENCED_PENDING_RECONCILIATION. NO_SUBMIT принадлежит egress owner; NO_EFFECT — sink/provider owner. Provider capacity отделён от общего resource ledger и ведётся per recipient.

**Остаточная проблема**

R4 говорит, что durable EgressTicket записывается до открытия network/send boundary, а только его holder может выполнить exact send. Но не задаёт завершённую одноразовую state machine самого EgressTicket:
- нет полного канонического schema с issuer/incarnation, one-use nonce, consume position, send boundary identity, worker/session fencing и terminal ticket state;
- не определено, как физически исключается два concurrent holders/replays одного ticket до или во время network write;
- не указан точный atomic primitive, который одновременно consumes ticket и grants право одному sender пересечь boundary;
- не определён proof, что detached worker не может продолжить send после FENCED/NO_SUBMIT, особенно при restart/worker replacement;
- не сведены в одну формальную transition table AuthorizedReadPermit, DisclosurePermit, Lsemantic, Ldispatch, Lsink и EgressTicket; 0C/admission, serialization и per-recipient dispatch названы, но lifecycles и terminal receipts этих boundary-specific permissions не полностью разнесены;
- ProviderCapacityPermit state table не полностью показывает terminal coupling к COMMITTED/NO_EFFECT для каждого recipient и как capacity owner settles exact charge после sink receipt.

Conservative COMMIT_UNKNOWN защищает от ложного успеха, но сам по себе не доказывает single-use egress и отсутствие повторного physical send.

**Риск**

Повторное исполнение одного ticket, параллельный sender или недостаточное связывание Ldispatch/Lsink с exact recipient может вызвать duplicate/unauthorized disclosure. Ошибка terminal mapping capacity может вызвать преждевременный release или повторное использование capacity while effect unresolved.

**Требуемое закрытие**

1. Зафиксировать canonical EgressTicketV1 schema: ticket ID/nonce, attempt/effect, payload/field-set, recipient/route incarnation, sink, owner/fence epoch, one-use consume position, sender identity, expiry and terminal receipt.
2. Определить owner-serialized one-use transition, который запрещает second sender и связывает consume с exact send boundary.
3. Разделить AuthorizedReadPermit, DisclosurePermit, Lsemantic, serialization permit, Ldispatch и Lsink как отдельные immutable bindings/lifecycles; определить, какой evidence требуется на каждом boundary.
4. Увязать ProviderCapacityPermit terminal outcomes с recipient-specific COMMITTED/NO_EFFECT/NO_SUBMIT receipts и unit settlement.
5. Определить detached-worker fencing и recovery для sender, который мог пережить coordinator/process restart.
6. Провести negative schedules на concurrent ticket replay, two senders, route replacement, fence-after-ticket и NO_SUBMIT after detached worker.

**Owners/verifiers:** egress/network boundary owner, disclosure/permit owner, sink/provider owners, recipient/route owners, independent effect verifier; H1 проверяет security boundary, H2 — capacity/resource scope. Имена — OWNER_UNKNOWN.

**Инварианты:** EGRESS-01: один ticket разрешает не более одного send attempt на exact payload/recipient. EGRESS-02: FENCED не отменяет possible escape. EGRESS-03: no new key/attempt or capacity release before terminal same-attempt owner evidence. EGRESS-04: all authorization layers are independently bound to the same operation/attempt.

**Schedules — DESIGN ONLY / NOT RUN:** two concurrent senders consume same ticket; detached sender resumes after route fence/NO_SUBMIT receipt; ticket replay with same ID/different payload; provider capacity expires while COMMIT_UNKNOWN; route/recipient incarnation changes after ticket issue.

**Evidence:** owner-approved EgressTicket/permit schemas, atomic consume/send boundary proof, per-recipient sink/effect/capacity receipts, detached-worker fence and crash/replay verification.

**Статус:** OPEN / OWNER_UNKNOWN.

### H1-R4-P1-04 — CopyFence не предъявляет доказательство полной защиты всех retained/remote copies

**Severity:** P1  
**R4 anchors:** §5.4 (259–267); §10.1–10.2 (531–546); §12.2 R4-11/R4-20 (637, 649); §12.3 R4-A06/R4-A07/R4-A18/R4-A26 (666–667, 679, 690); §14 item 5.

**Что подтверждено текстом**

R4 связывает CopyFence с monotonic deletion high-water, producer registry и target vector. Он требует producer registration/fence ordering, in-flight census, per-producer/per-copy receipts, reopen при late copy и restore serving fence. Logical deletion, physical purge, cryptographic erasure, backup expiry, recipient erasure и OS reclaim названы разными outcomes.

**Остаточная проблема**

Требования сформулированы, но реальные producer surfaces и их owners остаются неизвестными. Кандидатный список включает backup/restore/replay/repair, однако нет фактического доказательства полноты для:
- retained generations и их generation pins;
- cache skin, snapshots, replicas и derived indexes;
- backup/PITR chains, off-host restore, archived snapshots и recipient-held copies;
- detached copy/replay/repair workers и administrative export paths;
- lifecycle переходов от logical deletion к physical purge, crypto erasure, backup expiry, recipient erasure и OS reclaim.

R4 говорит, что CopyFence действует на copy boundaries, но не даёт полного canonical receipt schema и terminal evidence для каждой из этих different erasure outcomes. Нельзя использовать один PerCopyReceipt, чтобы утверждать, что backup expiry, recipient erasure или cryptographic erasure также завершены.

**Риск**

Один producer или retained/remote copy может пережить deletion high-water и восстановить stale memory после inventory closure или restore. Разделение logical/physical/cryptographic deletion без отдельных proofs создаёт риск ложного «удалено» результата.

**Требуемое закрытие**

1. Предъявить owner-approved actual CopyProducerRegistry со всеми generation/cache/snapshot/replica/backup/PITR/off-host restore/recipient/export/repair paths.
2. Определить producer completeness receipt и независимый census detached/in-flight workers.
3. Определить отдельные terminal receipt schemas для logical deletion, serving disablement, physical purge, crypto erasure, backup/PITR expiry, recipient erasure и OS reclaim.
4. Связать каждый receipt с exact object/tenant/incarnation, source revision, deletion high-water, producer/target, fence epoch и monotonic position.
5. Restore должен доказать import текущего high-water и reject любой generation/copy, для которой нет terminal disposition.
6. Не закрывать deletion при неизвестном producer/target/retained copy; UNKNOWN остаётся non-serving.

**Owners/verifiers:** deletion, storage, backup/PITR, cache/replica, recipient/export, restore and OS/storage owners; independent anti-resurrection verifier; H1. Имена/реальные routes — OWNER_UNKNOWN.

**Инварианты:** DELETE-01: high-water monotonic. DELETE-02: every retained/remote copy has a typed terminal disposition. DELETE-03: inventory cannot close with unknown producer/target. DELETE-04: restore cannot serve before current high-water and all required receipts.

**Schedules — DESIGN ONLY / NOT RUN:** stale PITR restored off-host; cache/snapshot survives deletion; detached backup writer publishes after closure; recipient copy fails erasure ACK; restore races newer high-water.

**Evidence:** full copy-producer inventory, per-target and per-copy receipts, backup/PITR/recipient erasure proofs, restore fence receipt and independent anti-resurrection evaluation.

**Статус:** OPEN / OWNER_UNKNOWN.

### H1-R4-P1-05 — ActualUse predicate остаётся концептуальным; false reinforcement не исключён доказательством

**Severity:** P1  
**R4 anchors:** §9 (517–530); §12.2 R4-12/R4-25 (642, 654); §12.3 R4-A28/R4-A29 (691–692); §14 item 18.

**Что подтверждено текстом**

R4 отделяет retrieval, activation, ranking, cache hit, context inclusion, prompt insertion, presentation, delivery и transport ACK от ActualUse. Receipt должен связывать точную memory revision, provenance, request/attempt, consumer/purpose, accepted action/outcome, causal evidence и independent verifier. Legacy reinforcement остаётся disabled до полного writer inventory и explicit cutover.

**Остаточная проблема**

SemanticUsePredicateRegistryV1 объявлен finite, consumer-specific и owner-approved, но конкретная конечная predicate relation не определена. Candidate kinds перечислены как предложения; нет полного набора observable positive/negative semantics, достаточных для независимого определения, что память была принята и повлияла на конкретное действие. Поля receipt перечислены, но causal evidence schema и verifier decision rule остаются OWNER_UNKNOWN. Не определено, как исключается self-attestation через generated text, tool arguments или следующее событие агента, которое само могло быть вызвано retrieval.

LegacyWriterRegistry перечисляет классы возможных paths, но не содержит реального owner-attested набора writers. Поэтому default DISABLED корректен, но будущий cutover пока не имеет доказуемого критерия полноты.

**Риск**

Техническое присутствие memory в контексте или output может быть ошибочно признано semantic use и усилить ложную/отвергнутую/неприменённую память. Невидимый legacy writer может обойти новый receipt path.

**Требуемое закрытие**

1. Для каждого реального consumer утвердить finite accepted-use predicate с positive и negative cases.
2. Определить observable action/outcome evidence и causal attribution rule, независимый от retrieval/context/writer event.
3. Назначить отдельного owner, issuer и independent verifier; запретить issuer самому быть retriever/ranker/context composer/transport handler/reinforcement writer.
4. Связать receipt с exact memory/card/item incarnation, source revision/digest, parent/provenance lineage, consumer/purpose, request/attempt и immutable action/outcome evidence.
5. Определить replay, changed-source, contradiction, duplicate action и rejected-use semantics.
6. Заполнить реальный LegacyWriterRegistry, доказать fencing каждого writer и получить отдельный H0 cutover decision.

**Owners/verifiers:** Memory/WMA owner, каждый consumer owner, legacy writer owners, independent semantic-use verifier, H0 cutover authority. Имена — OWNER_UNKNOWN.

**Инварианты:** USE-01: retrieval/context/presentation/ACK never equals ActualUse. USE-02: every accepted-use receipt has verifiable exact-source/action/outcome evidence. USE-03: same operation/evidence digest is idempotent; changed source/digest quarantined. USE-04: legacy stays disabled until all writers are inventoried and fenced.

**Schedules — DESIGN ONLY / NOT RUN:** memory merely inserted in prompt; generated output repeats memory but no action follows; memory was rejected/contradicted; same operation replays with changed source revision; hidden legacy writer writes reinforcement directly.

**Evidence:** approved predicate registry, actual consumer map, trusted verifier/issuer evidence, positive/negative use examples, complete writer inventory and post-cutover negative tests.

**Статус:** OPEN / OWNER_UNKNOWN / LEGACY_DISABLED.

### H1-R4-P1-06 — Cache hit validation и protected use не имеют общей atomic boundary

**Severity:** P1  
**R4 anchors:** §§7.5–7.6 (436–463); §8.2 (473–480); §12.2 R4-13/R4-14 (642–643); §12.3 R4-A15–A17 (679–681).

**Что подтверждено текстом**

R4 определяет CacheGenerationTokenV1 с graph generation/cut, ACL frontiers, deletion high-water, invalidation epoch, fill identity и completeness/resource digests. Fill строится privately и публикуется только через atomic compare-and-publish. Каждый hit должен проверить актуальный token и current admission; stale/UNKNOWN token — miss/deny/UNKNOWN.

**Остаточная проблема**

Atomic compare-and-publish закрывает race fill-vs-invalidation при publication, но для hit/use описана проверка «before use» без единой atomic read/use/commit boundary. Не определено, какой read fence/pin удерживает token valid от момента hit validation до использования cached adjacency в 0B discovery, candidate count, ranking, ordering, hydration и recipient output. Invalidation/deletion/ACL change может выиграть после token check, но до последующего use. Общая рекомендация recheck admission перед Lsemantic/serialization/Ldispatch не полностью отвечает на более ранние observable structural operations и cache-derived timing/count/order.

used_length, spare_capacity и allocated_slots разделены, но exact receipt/linearization evidence для измерения каждого counter и его связи с authority/generation token также остаётся owner-dependent.

**Риск**

Старая cached adjacency может повлиять на private structural discovery, cardinality, timing, ranking или candidate frontier после того, как token уже устарел. Даже если финальная hydration заблокирована, более раннее observable различие может нарушить tenant isolation/O38.

**Требуемое закрытие**

1. Определить CacheHitReadFenceV1/lease или иной owner-serialized read-use primitive, который упорядочивает token validation, protected structural use и concurrent invalidation.
2. Указать, какие действия уже являются protected use: candidate existence/count, ordering, rank, frontier/debit, hydration, serialization и output.
3. Для каждой операции определить exact current ACL/deletion/generation/registry token, который она обязана проверять.
4. Invalidation должен либо ждать завершения fenced read-use, либо атомарно сделать hit invalid до любого protected observation.
5. Определить owner-issued hit/read receipt с cache incarnation, token digest, generation/cut, frontiers, deletion epoch, use position и measurement/counter evidence.
6. Проверить races hit-vs-invalidation, hit-vs-deletion, hit-vs-scope change и eviction-vs-in-flight traversal.

**Owners/verifiers:** cache authority/owner, graph generation owner, ACL/deletion authority, independent cache concurrency/privacy verifier, H1; H2 отдельно оценивает resource/performance aspects.

**Инварианты:** CACHE-01: no protected observation after invalidation wins. CACHE-02: hit token validation and protected use have one serialization proof. CACHE-03: stale/UNKNOWN hit cannot affect count/order/rank/timing visible to an unauthorized observer. CACHE-04: fill CAS remains separate from hit/read fence.

**Schedules — DESIGN ONLY / NOT RUN:** validate old token, then deletion invalidation, then hit resumes; token changes between candidate count and 0C; cache hit changes order/timing across paired worlds; generation retirement races a pinned hit.

**Evidence:** approved read-use fence contract, cache owner receipts, exact invalidation/read ordering proof, negative privacy/concurrency schedules и independent verification.

**Статус:** OPEN / OWNER_UNKNOWN.

## 5. P2 findings

### H1-R4-P2-01 — O38 не имеет утверждённой observer/public-input/channel модели

**Severity:** P2  
**R4 anchors:** §5.5 (269–275); §8.2 (473–480); §12.3 R4-A30 (693); §13 (739–749); §14 item 16.

R4 правильно требует оценивать body/status/headers/size/pagination/cache/timing/retry вместе, но не определяет принятые observer classes, adversary capabilities, public-input equivalence relation, environment controls, complete channel registry или leakage function/budget. Не утверждён independent evaluator. Error/fallback envelope ссылается на будущий O38 acceptance, а не задаёт его. Constant-time поведение явно не обещается.

**Риск:** private candidate existence/count, topology, cache hit, denial reason, cursor/frontier, response size и timing могут различать два мира.

**Closure:** owner-approved ObserverProfile, PublicInputEquivalence, environment controls, ObservableChannelRegistry, LeakagePolicy (включая repeated/adaptive composition, observation window и budget), independent O38EvaluationReceipt и paired-world evidence.

**Owners/verifiers:** H1/project owner, owners наблюдаемых channels, independent O38 evaluator. Все пока OWNER_UNKNOWN.

**Инварианты:** O38-01: публичная эквивалентность проверена до сравнения; O38-02: все channels и observer capabilities перечислены; O38-03: unknown channel/environment → UNKNOWN; O38-04: cumulative observations включены.

**Schedules — DESIGN ONLY / NOT RUN:** worlds differ only in hidden count; denied vs not-found; cache hit vs miss; timing/body-size/header/cursor differences; adaptive repeated queries.

**Статус:** OPEN / NOT APPROVED.

### H1-R4-P2-02 — Telemetry ledger не имеет утверждённых privacy unit/adjacency/accountant parameters

**Severity:** P2  
**R4 anchors:** §5.3 (251–257); §13 (739–749); §14 item 16.

R4 предлагает PrivacyUnitId, query/release invocation identity, cohort/unit set, query/filter/window/metric revision, audience/channel, mechanism, budget epoch и prior-release lineage. Он запрещает параллельную композицию при неизвестном overlap и требует spend-before-release. Однако реальные privacy unit, adjacency relation, contribution bounds, sensitivity, accountant algorithm, numeric budgets, reset/expiry policy и verifier остаются OWNER_UNKNOWN. Структура ledger без этих решений не доказывает cumulative privacy bound.

**Closure:** owner-approved privacy-unit/adjacency schema; contribution bounds; canonical query identity; cross-consumer/recipient/channel composition; atomic budget accounting; crash/replay/no-release proof; independent evaluator.

**Owners/verifiers:** telemetry/data owner и independent privacy accountant verifier.

**Invariant:** TELEMETRY-01: equivalent/adaptive queries share cumulative ledger; TELEMETRY-02: unknown budget/overlap blocks release; TELEMETRY-03: possible release crash retains charge.

**Schedules — DESIGN ONLY / NOT RUN:** overlapping cohort queries across different invocation IDs; changed recipient or projection; crash after spend; replay after possible release.

**Статус:** OPEN / OWNER_UNKNOWN.

### H1-R4-P2-03 — Field/representation registry остаётся schema proposal без реального allowlist

**Severity:** P2  
**R4 anchors:** §5.2 (245–250); §12.2 R4-10 (640); §14 item 17.

R4 задаёт field ID/revision, source schema, labels, lineage, transform/version, aliases, purpose/consumer/recipient/channel allowlists и sink allowlist. Но реальный canonical field catalog, alias equivalence, nested/derived representations, transform versions, owner approvals и migration/invalidation evidence не предъявлены. Без них exact FieldSetBinding остаётся proposed binding.

**Closure:** owner-approved complete field/representation/alias catalog; lineage closure; transform input/output labels; per-purpose recipient/channel allowlists; immutable revisions and invalidation receipts; independent unknown-field negative verification.

**Owners/verifiers:** data/schema/consumer owners and H1.

**Invariant:** FIELD-01: unknown field/alias/transform blocks serialization; FIELD-02: derived field inherits full lineage; FIELD-03: registry change invalidates affected permits.

**Schedules — DESIGN ONLY / NOT RUN:** alias remap after permit; nested payload adds restricted field; transform version changes after admission.

**Статус:** OPEN / OWNER_UNKNOWN.

### H1-R4-P2-04 — ExternalErrorEnvelope ещё не является принятой публичной equivalence policy

**Severity:** P2  
**R4 anchors:** §5.5 (269–275); §8.2 (473–480); §12.3 R4-A30 (693); §13 (739–749).

R4 требует versioned envelope и перечисляет status/body/headers/size/cache/retry/pagination/timing. Но exact public status classes, header allowlists, cache behavior, retry windows, size classes, cursor rules, fallback equivalence and recipient profiles не утверждены. Ссылка на будущий O38 profile оставляет главный observer-relative критерий открытым.

**Closure:** API/recipient owner profile с complete public mappings; fresh fallback AdmissionBinding; exact recipient/channel permit; channel equivalence receipt, измерения и independent O38 review.

**Owners/verifiers:** API/fallback/recipient owners, H1/O38 evaluator.

**Invariant:** ERROR-01: each internal outcome maps to one approved public class; ERROR-02: fallback never inherits stale Allow/cache/recipient; ERROR-03: unknown profile/channel fails closed.

**Schedules — DESIGN ONLY / NOT RUN:** same body/different headers; size/timing/cache class differs; fallback after recipient/scope change; cursor reveals hidden cardinality.

**Статус:** OPEN / OWNER_UNKNOWN.

## 6. Security-положения R4, которые H1 считает улучшением, но не техническим closure

| Область | Улучшение текста | Что всё ещё требуется |
|---|---|---|
| OperationBinding | единый digest связывает operation/attempt/resources/authorities/effect | candidate completeness proof, owner issuer/fence and cross-domain source-generation semantics |
| AuthoritySetResolution | пять slots и explicit UNKNOWN/NOT_APPLICABLE | registry owner and independently verified complete candidate universe |
| EgressBarrier | durable possible-escape ticket and COMMIT_UNKNOWN | one-use atomic send authority, permit-stage separation and terminal receipts |
| Taint/Sink | finite candidate axes and explicit inventory schemas | total cross-binding join, real complete inventories and final-boundary evidence |
| CopyFence | monotonic epoch, producer ordering and restore fence | actual producers, backup/PITR/off-host receipts and separate erasure outcomes |
| ActualUse | exact memory revision and independent verifier are required | observable accepted-use predicate and real legacy-writer completeness |
| Cache | private fill + compare-and-publish | atomic hit/read-use fence against concurrent invalidation |
| O38/Error | multiple observable channels are acknowledged | approved observer, public equivalence and leakage budget |

Необходимо сохранять различие: документное предложение ≠ owner-approved contract ≠ implementation evidence ≠ independent verification proof.

## 7. Проверяемые H1 security invariants

Все инварианты ниже — criteria для будущей проверки, не доказанные свойства реализации.

| ID | Инвариант | Отрицательное условие |
|---|---|---|
| H1-R4-I01 | Candidate universe authority registry independently complete for exact operation/resource/phase | omitted/late authority candidate |
| H1-R4-I02 | Every candidate has exactly one authenticated VALUE/NOT_APPLICABLE/UNKNOWN outcome | unclassifiable candidate silently omitted |
| H1-R4-I03 | OperationBinding digest is canonical and same across every grant/permit/effect/receipt | changed attempt/phase/source generation/payload |
| H1-R4-I04 | Taint join is total across confidentiality, integrity, provenance and typed policy bindings | cross-tenant or conflicting-purpose inputs |
| H1-R4-I05 | Every actual sink is owner-inventoried and final-boundary enforced | new unregistered output/diagnostic/backup route |
| H1-R4-I06 | EgressTicket is consumed once by one fenced sender for exact payload/recipient | concurrent/replayed ticket or detached sender |
| H1-R4-I07 | Lsemantic/Ldispatch/Lsink are separate current bindings and cannot inherit stale Allow | recipient/channel change after admission |
| H1-R4-I08 | Possible escape remains COMMIT_UNKNOWN/FENCED_PENDING_RECONCILIATION until correct owner receipt | lost ACK/process restart/route replacement |
| H1-R4-I09 | Provider capacity cannot release/reuse while recipient effect is unresolved | capacity expiry during possible send |
| H1-R4-I10 | Every retained/remote copy has a typed deletion terminal disposition | stale PITR/off-host/recipient copy |
| H1-R4-I11 | ActualUse requires independent accepted-action evidence for exact memory revision | retrieval/prompt inclusion/ACK only |
| H1-R4-I12 | Cache hit validation and protected use are serialized against invalidation | invalidation after validation and before use |
| H1-R4-I13 | Cache counters do not substitute capacity for membership/degree/completeness | large spare_capacity/allocated_slots |
| H1-R4-I14 | Error/fallback outputs satisfy approved observer-relative equivalence | hidden count/size/header/timing/cache difference |
| H1-R4-I15 | Telemetry cumulative release stays within approved privacy unit/composition budget | overlapping/adaptive queries across consumers |
| H1-R4-I16 | Unknown field/transform/alias cannot be serialized | schema or alias changes after permit issuance |

## 8. Future adversarial schedules

**Все schedules — DESIGN ONLY / NOT RUN.**

| ID | Сценарий | Критерий |
|---|---|---|
| H1-R4-A01 | Authority candidate universe changes after snapshot | attempt invalidated; no omitted candidate |
| H1-R4-A02 | New authority is absent from one stale registry replica | completeness verifier detects divergence |
| H1-R4-A03 | Source-generation field missing/null with no owner NA rule | UNKNOWN; no permit or grant |
| H1-R4-A04 | Secret influences only score/order/count/timing/error size | control/metadata taint propagates to every affected sink |
| H1-R4-A05 | Unknown sink appears in debug/crash/spool/backup path | final boundary denies output |
| H1-R4-A06 | Concurrent sender attempts consume same EgressTicket | exactly one sender may cross boundary |
| H1-R4-A07 | Detached sender resumes after route fence/NO_SUBMIT receipt | no late send possible |
| H1-R4-A08 | DisclosurePermit valid but recipient/route incarnation changes | Ldispatch re-admission required |
| H1-R4-A09 | Provider capacity expires while possible escape remains unresolved | capacity remains held |
| H1-R4-A10 | Backup/PITR/off-host copy restored after deletion high-water advances | restore remains non-serving |
| H1-R4-A11 | Producer missing from inventory creates a new cache/vector copy | inventory fails; copy blocked/quarantined |
| H1-R4-A12 | Logical deletion is marked complete while crypto erasure/recipient erasure unknown | outcome remains incomplete |
| H1-R4-A13 | Memory retrieved and inserted in prompt, no accepted action | no ActualUseReceipt |
| H1-R4-A14 | Generated response self-attests that memory influenced it | independent verifier rejects unsupported causal claim |
| H1-R4-A15 | Cache token validated, invalidation wins, old hit resumes | protected use denied |
| H1-R4-A16 | Cache hit changes candidate count/order/timing between paired worlds | O38 policy detects or output is denied |
| H1-R4-A17 | Alias/transform changes after permit issuance | old field binding/permit invalid |
| H1-R4-A18 | Same telemetry subject cohort released across two query families | cumulative ledger accounts overlap |
| H1-R4-A19 | Crash after telemetry spend before response | budget remains charged/UNKNOWN |
| H1-R4-A20 | DENIED and UNKNOWN share body but differ in headers/size/cache/timing | envelope equivalence test detects difference |
| H1-R4-A21 | Fallback uses stale cached result after scope/recipient change | fresh admission and permit required |
| H1-R4-A22 | One authority endpoint unavailable at commit-time fence | no protected effect/dispatch |

Ни один schedule не выполнялся в рамках этого поручения.

## 9. OWNER_UNKNOWN / closure evidence register

До принятия R4 требуются:
- authoritative candidate-universe source and registry completeness issuer/verifier;
- exact source-generation applicability for every domain;
- monotonic authority fence issuer and commit-position receipt;
- complete taint/transform transfer tables and actual sink/producer inventories;
- one-use EgressTicket owner, send-boundary fencing and permit-stage receipt schemas;
- provider capacity terminal mapping to each recipient effect;
- full CopyProducerRegistry with backup/PITR/off-host/recipient erasure evidence;
- consumer-specific accepted semantic-use predicates and independent verifiers;
- complete legacy writer inventory and explicit cutover decision;
- cache hit/read-use fence and invalidation serialization receipt;
- O38 observer/channel/equivalence/leakage policy;
- telemetry privacy unit, adjacency, contribution bounds and accountant;
- field/representation/alias catalog;
- canonical public error/fallback envelope and independent equivalence evidence.

Absence of these values/evidence does not imply NOT_APPLICABLE. The corresponding capability remains disabled, UNKNOWN, non-serving or otherwise fail-closed according to its typed contract.

## 10. Final H1 disposition and non-claims

- P0: 0.
- P1: 6 — all OPEN.
- P2: 4 — all OPEN.
- P3: 0.
- Technical disposition: MODIFY / WITHHOLD — NOT ACCEPTED.
- R4 remains DESIGN ONLY / PROPOSED / NOT OWNER-APPROVED / NOT ADOPTED / NOT FROZEN.
- O38: NOT APPROVED.
- Legacy reinforcement: LEGACY_DISABLED.
- ActualUse receipt: NOT IMPLEMENTED.
- All future schedules: DESIGN ONLY / NOT RUN.
- H1 security signoff: NOT GRANTED.
- Owner adoption/freeze: NOT GRANTED.
- Implementation authority: NONE.
- H2 resource/SRE verdict: NOT ISSUED by this review.
- H3 formal verdict: NOT ISSUED by this review.
- Gate 3: NOT PASSED.
- Stage B: NOT STARTED / NO-GO.
- Disposable target: NOT QUALIFIED.
- Stage C: EXCLUDED.

**Итог H1:** R4 улучшает проектный контракт, но шесть P1 и четыре P2 security/privacy findings остаются открытыми до owner-approved semantics, полной реальной inventory, receipt evidence и независимой проверки. Не принимать R4 и не запускать Stage B на основании этого документа.

## 11. H1 scope boundary

Проверялись только security/privacy/tenant-isolation/trust-boundary свойства sole exact-pinned R4 input. H1 не выдаёт H2 resource/SRE verdict или H3 formal-correctness verdict. Этот отчёт не является legal opinion, owner approval, implementation conformance result, test/proof result, security signoff или Gate 3 evidence.

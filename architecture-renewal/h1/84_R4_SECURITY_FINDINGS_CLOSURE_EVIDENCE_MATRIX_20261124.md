# R4 Security/Privacy Findings — Closure Evidence Matrix

**TaskCtl:** AMAI-20261124-38753bf1  
**Parent:** AMAI-20261111-8091f46a  
**Correlation:** AMAI-H1-R4-FINDING-CLOSURE-MATRIX-20261124  
**Role:** H1 — безопасность, приватность, tenant isolation, trust boundaries  
**Date:** 2026-11-24  
**Type:** evidence-closure matrix derived exclusively from the H1 R4 report  
**Disposition:** MODIFY / WITHHOLD — NOT ACCEPTED (unchanged)  
**Severity:** P0=0 / P1=6 / P2=4 / P3=0 (unchanged)

---

## 0. Назначение и границы

Этот документ переводит десять findings из единственного H1 R4 отчёта в проверяемые условия закрытия. Он не является повторным аудитом R4, новым severity verdict, security signoff, owner acceptance, implementation authorization, разрешением на adoption/freeze или подтверждением реализации.

Матрица определяет для каждого finding:
1. точные source anchors в H1 R4 отчёте;
2. сохраняющийся дефект или недоказанное предположение;
3. clause/state/registry/receipt, которые должны быть определены или дополнены;
4. функциональный класс владельца и минимальное owner evidence;
5. независимое verification evidence;
6. позитивный и негативный closure schedule;
7. зависимости и fail-closed default;
8. достаточное условие закрытия;
9. необходимость successor clause R5.

**Все positive/negative closure schedules в этом документе имеют статус DESIGN ONLY / NOT RUN.** Они описывают будущие критерии проверки. Ни один schedule, тест, proof, model check, benchmark или runtime action этим поручением не выполнялся.

**Sole input:** `architecture-renewal/h1/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_H1_SECURITY_PRIVACY_REVIEW_20261123.md`

**Source fingerprint, совпавший PRE=POST:** SHA-256 `d2c76c9bb54d379d97ceba7601058832c7f69b7b25797aeb7117eff757e25a3a`; 558 физических строк; 55 850 байт; regular file; mode 0600; inode 113118851; device 66306. Источник был прочитан последовательно по диапазонам 1–100, 101–200, 201–300, 301–400, 401–500, 501–558; запрос offset 559 вернул пустой EOF. PRE и POST совпали по всем шести полям.

**Sole output:** `architecture-renewal/h1/84_R4_SECURITY_FINDINGS_CLOSURE_EVIDENCE_MATRIX_20261124.md`

**Owner docket mapping:** TBD by H0. В sole input нет подтверждённых OD identifiers; эта матрица не назначает и не выдумывает OD IDs, конкретных владельцев или новые TaskCtl задачи.

### 0.1 Неизменяемая классификация

| Показатель | Зафиксированное значение |
|---|---:|
| P0 | 0 |
| P1 | 6 — OPEN |
| P2 | 4 — OPEN |
| P3 | 0 |
| Technical disposition | MODIFY / WITHHOLD — NOT ACCEPTED |
| O38 | NOT APPROVED |
| Legacy reinforcement | LEGACY_DISABLED |
| ActualUse receipt | NOT IMPLEMENTED |
| H1 security signoff | NOT GRANTED |
| Owner adoption / freeze | NOT GRANTED |
| Implementation authority | NONE |
| Gate 3 | NOT PASSED |
| Stage B | NOT STARTED / NO-GO |
| Disposable target | NOT QUALIFIED |
| Stage C | EXCLUDED |

H0 ранее подтвердил PASS только качества и полноты самого R4 отчёта. Такой report-quality PASS не закрывает ни один из десяти технических findings.

### 0.2 Термины доказательств

- **Owner evidence** — первичное доказательство от функционального владельца: утверждённая семантика, реестр фактических объектов/путей, issuer receipt, state transition или operational record.
- **Independent verification evidence** — отдельная проверка того, что owner evidence полно, относится к точному объекту/версии/границе и выдерживает положительный и отрицательный сценарии.
- **Sufficient closure** — минимальная совокупность необходимых доказательств, при которой finding может быть повторно рассмотрен. Это не автоматическое присвоение статуса CLOSED.
- **R5 clause required** — текущего текстового контракта R4 недостаточно; successor contract должен закрепить недостающую семантику или state machine.
- **Owner evidence only** — R4 уже описывает требуемую форму контракта, а недостаёт фактического полного реестра, утверждения или доказательства выполнения. В этом случае изменение R5 не требуется для самого closure данного finding.

---

## 1. P1 findings

### 1.1 H1-R4-P1-01 — Completeness authority candidate universe

**Severity/status:** P1 / OPEN / OWNER_UNKNOWN

**Точные anchors в R4:**
- §§3.2, 4.1–4.5; строки 134–226.
- §12.2, R4-01/R4-02; строки 631–632.
- §12.3, R4-A01–A04; строки 658–667.
- §14, items 1–3.

**Дефект / недоказанное предположение**

R4 требует immutable OperationBinding, authority candidate universe, per-candidate applicability result и completeness receipt. Он правильно запрещает молчаливое исключение unclassifiable candidate и переход UNKNOWN → NOT_APPLICABLE. Однако неизменяемость уже построенного списка не доказывает, что сам список полон. Не задан независимый способ получить полный candidate universe для operation/resource/phase из authoritative source set. Поэтому authority может отсутствовать в snapshot из-за неполного discovery, stale registry replica, задержки replication, scope filter или смены registry incarnation, не попав в per-candidate UNKNOWN handling.

Не закрыты также конечная семантика completeness receipt, cross-check с domain owners/issuer registries, applicability source-generation/canonical cut для пяти domains и race rule при изменении registry между snapshot, grant fan-out и commit.

**Что должно измениться в successor contract**

R5 MUST определить:
1. authoritative source set и canonical enumeration procedure для candidate authorities по каждому operation/resource/phase;
2. полную схему AuthorityCandidateUniverseCompletenessReceipt: issuer, registry incarnation/revision, query scope, exact source set, candidate set digest, exclusions с причинами, verifier и monotonic position;
3. обязательный независимый cross-check candidate universe с domain-owner и issuer registries;
4. тип и applicability semantics source-generation/canonical cut для каждого authority domain, включая допустимые NOT_APPLICABLE rules;
5. registry revision race rule: изменение candidate universe или incarnation до/во время grant fan-out/commit invalidates attempt и требует новой resolution;
6. total per-candidate result contract: ровно один authenticated VALUE, NOT_APPLICABLE либо UNKNOWN для каждого найденного candidate.

**Минимальное owner evidence**

- Утверждённый authoritative source set для каждого authority domain и operation/resource/phase.
- Подписанный/аутентифицированный completeness receipt с registry incarnation/revision, query scope, candidate digest, exclusion reasons и monotonic position.
- Полный candidate vector с одним результатом для каждого candidate.
- Owner attestations domain/issuer registry о соответствии snapshot их текущему source of truth.
- Описанные issuer и semantics для source-generation/canonical cut каждого domain.

**Независимое verification evidence**

- Независимое сравнение snapshot с источниками authority, а не с тем же сформировавшим snapshot индексом.
- Отрицательная проверка omitted candidate, stale replica, delayed authority response, changed registry incarnation и source-generation без утверждённого NA rule.
- Независимый verifier result, подтверждающий полноту enumeration и отсутствие исключённого без причины candidate.
- Проверяемое подтверждение, что registry revision change инвалидирует ранее сформированный snapshot до protected effect.

**Closure schedules — DESIGN ONLY / NOT RUN**

- **Positive:** все authority candidates получены из утверждённых источников, каждый имеет ровно один authenticated outcome, independent cross-check совпадает с snapshot, receipt связывает тот же operation/resource/phase и registry revision; resolution допускается.
- **Negative:** один candidate отсутствует в snapshot, registry replica устарела, authority response опаздывает либо source-generation не имеет утверждённого NA rule; completeness не подтверждается, результат UNKNOWN, grant/permit/effect не допускается.

**Зависимости и default no-go**

Логические зависимости: OperationBinding должен связывать один и тот же authority snapshot с grants, permits и effect; sink enforcement из P1-02 не должен принимать частичную authority resolution. Отсутствие domain source, issuer, candidate или независимого completeness receipt сохраняет UNKNOWN и запрещает protected operation. Полнота одного registry не переносится на остальные authority domains.

**Достаточное условие closure**

R5 закрепляет перечисленные enumeration, receipt, applicability и race semantics; владельцы предоставляют полный source-backed candidate universe и receipts для точных registry incarnations; независимый verifier подтверждает cross-source completeness и проходит все отрицательные сценарии без false-PASS. Любой отсутствующий candidate или непроверяемый source оставляет finding OPEN.

**R5:** **YES — требуется изменение clause/protocol.** Одних owner receipts недостаточно, поскольку сам метод независимого доказательства полноты и race semantics в R4 не определён.

---

### 1.2 H1-R4-P1-02 — Total taint/join semantics and actual sink/producer enforcement

**Severity/status:** P1 / OPEN / OWNER_UNKNOWN

**Точные anchors в R4:**
- §§5.1–5.4; строки 228–267.
- §12.2, R4-10/R4-11; строки 640–641.
- §12.3, R4-A05–A08; строки 666–669.
- §14, items 4–5.

**Дефект / недоказанное предположение**

R4 предлагает четыре taint axes — confidentiality, integrity assurance, influence kind и provenance state — и требует блокировать неизвестные labels/transforms. Он вводит SinkRegistryV1, CopyProducerRegistryV1 и InventoryCompletenessReceipt. Но нет полной total join/transfer table для cross-domain tenant/scope/purpose/consumer/recipient/channel bindings, mixed-owner derivations, aliases, nested/serialized payloads и metadata. Также не предъявлен фактический owner-attested полный перечень реальных sink и producer callsites. Правило «unknown sink/producer is denied» не доказывает полноту enforcement discovery: неучтённый logging/debug/cache/replay/backup route может остаться вне registry.

**Что должно измениться в successor contract**

R5 MUST определить:
1. детерминированную total join/compatibility semantics по четырём taint axes и typed policy bindings tenant/scope/purpose/consumer/recipient/channel;
2. поведение при mixed tenant/scope и конфликтующих allowlists, включая запрет расширения прав через union;
3. versioned transform registry с transfer rules для aliases, nested/serialized payloads и metadata;
4. точный declassification boundary и immutable receipt, связывающий label transition с source lineage, transformed payload digest, field set, purpose и recipient;
5. обязательный binding каждого sink output с exact OperationBinding, authority snapshot, FieldSetBinding, taint labels, disclosure permit, deletion frontier и effect receipt;
6. правило, что неизвестный реальный output route блокируется на final enforcement boundary, а не просто отсутствует в реестре.

**Минимальное owner evidence**

- Утверждённая cross-axis join table для допустимых typed bindings и всех конфликтных комбинаций.
- Реестр supported transforms/aliases/schema versions с input/output transfer functions и owner-approved revisions.
- Фактический SinkRegistry и CopyProducerRegistry: callsite, artifact, route, destination, recipient/channel и final enforcement point.
- Inventory completeness receipts от функциональных владельцев всех перечисленных sink/producer классов.
- Для каждого declassification path — immutable permit и receipt с exact lineage, output digest, field set, purpose и recipient.

**Независимое verification evidence**

- Independent completeness discovery реальных output paths и producer paths; verifier должен сверять фактические callsites/routes, а не повторно читать только owner registry.
- Независимые проверки cross-tenant join, конфликтующих purpose/recipient allowlists, nested payload, metadata-only influence, unknown transform и unregistered debug/spool/backup sink.
- Проверка, что source/control/metadata lineage сохраняется через aliases, serialisation и transformations до final sink.
- Отдельный verifier result для declassification boundary и exact payload/recipient binding.

**Closure schedules — DESIGN ONLY / NOT RUN**

- **Positive:** все поддерживаемые transforms и фактические sinks/producers зарегистрированы; join детерминирован и сохраняет ограничения; один exact OperationBinding и lineage проходят через transform к final sink с корректным permit/receipt; output разрешается.
- **Negative:** cross-tenant input, конфликтующий purpose, unknown label/transform/schema, hidden nested field или unregistered debug/backup route; join возвращает fail-closed result, final output запрещается, unknown inventory не объявляется полным.

**Зависимости и default no-go**

Логические зависимости: authority completeness P1-01; one-use egress boundary P1-03; producer/deletion completeness P1-04; field/representation catalog P2-03. Неизвестный transform, sink, producer, binding или lineage сохраняет DENY/UNKNOWN. Наличие схемы registry без реального полного inventory не закрывает finding.

**Достаточное условие closure**

R5 содержит полную join/transfer/declassification/final-boundary semantics; owner evidence покрывает все реальные sink/producer callsites и transform versions; независимая проверка полноты и негативные сценарии подтверждают, что ни одна unknown или derived representation не обходит enforcement. Любой непроверенный путь оставляет finding OPEN.

**R5:** **YES — требуется изменение clause/semantics.** Требуются как новые total join/transform rules, так и owner evidence фактической полноты inventories.

---

### 1.3 H1-R4-P1-03 — One-use EgressTicket and atomic send-boundary permit lifecycle

**Severity/status:** P1 / OPEN / OWNER_UNKNOWN

**Точные anchors в R4:**
- §4.5; строки 213–226.
- §§6.2–6.7; строки 289–387.
- §8.2; строки 473–480.
- §12.2, R4-03/R4-07–R4-09; строки 633–638.
- §12.3, R4-A08–A14; строки 670–675.

**Дефект / недоказанное предположение**

R4 вводит same-attempt OperationBinding, SUBMIT_INTENT_DURABLE, SUBMISSION_MAY_HAVE_ESCAPED, EgressTicketV1, per-recipient EffectStateV1, COMMIT_UNKNOWN и FENCED_PENDING_RECONCILIATION. Это улучшает conservative handling после possible escape. Однако не определена завершённая one-use state machine EgressTicket: нет полной схемы one-use nonce, consume position, sender identity/fence epoch, terminal ticket state и exact send boundary identity. Не определён atomic primitive, исключающий concurrent holders/replay и одновременно разрешающий только одному sender пересечь физическую send boundary. Не закрыты detached worker/restart semantics. Также не сведены в одну transition table отдельные AuthorizedReadPermit, DisclosurePermit, Lsemantic, Ldispatch, Lsink и serialization permit. ProviderCapacityPermit не имеет полного recipient-specific terminal mapping для всех effect outcomes.

**Что должно измениться в successor contract**

R5 MUST определить:
1. canonical EgressTicketV1 schema: ticket ID/one-use nonce, operation/attempt/effect, payload/field-set digest, recipient/route incarnation, sink, owner/fence epoch, consume position, sender identity, expiry и terminal receipt;
2. owner-serialized atomic one-use transition, которая не допускает второго sender и связывает consume с exact physical send boundary;
3. отдельные immutable lifecycle/bindings для AuthorizedReadPermit, DisclosurePermit, Lsemantic, serialization permit, Ldispatch и Lsink;
4. точные доказательства admission/consume на каждой boundary, с одинаковым operation/attempt binding;
5. detached-worker fencing и recovery при coordinator/process restart;
6. recipient-specific ProviderCapacityPermit terminal mapping к COMMITTED/NO_EFFECT/NO_SUBMIT receipts и правила settlement exact charge.

**Минимальное owner evidence**

- Утверждённая EgressTicketV1 schema и описание issuer, nonce, one-use consume position, sender identity и terminal states.
- Документированное доказательство atomic consume/send boundary и fencing механизмов.
- Схемы и issuer receipts всех отдельных permit stages с одним exact operation/attempt, payload, field set, sink и recipient binding.
- Per-recipient sink/effect/capacity receipts, включая terminal outcomes и settlement.
- Owner evidence для detached sender recovery/fencing после restart и route replacement.

**Независимое verification evidence**

- Независимая проверка linearization/atomicity consume относительно physical send boundary.
- Негативная concurrency/replay проверка, подтверждающая, что только один sender может использовать ticket.
- Независимая проверка, что FENCED/NO_SUBMIT не позволяет detached worker позднее отправить payload.
- Проверка, что COMMIT_UNKNOWN сохраняется при неоднозначном possible escape и capacity не освобождается до соответствующего terminal owner evidence.
- Независимая сверка recipient-specific effect и capacity settlement.

**Closure schedules — DESIGN ONLY / NOT RUN**

- **Positive:** один ticket с exact payload/recipient/route incarnation атомарно consume-ится одним fenced sender; соответствующие permit stages действительны на каждой boundary; sink owner выдаёт terminal receipt, и recipient capacity settles по тому же effect.
- **Negative:** два concurrent senders, повтор ticket с другим payload, detached sender после fence/NO_SUBMIT, изменение route/recipient incarnation или capacity expiry при COMMIT_UNKNOWN; второй send запрещается, возможный escape остаётся UNKNOWN, capacity не переиспользуется преждевременно.

**Зависимости и default no-go**

Логические зависимости: P1-01 для authority snapshot completeness; P1-02 для sink/taint binding; полная recipient/route incarnation и owner terminal evidence. Отсутствующий permit stage, неатомарный consume, неизвестный sender или возможный escape без receipt запрещают dispatch/retry/settlement. COMMIT_UNKNOWN не нормализуется в NO_EFFECT или NO_SUBMIT.

**Достаточное условие closure**

R5 фиксирует one-use ticket state machine, atomic send-boundary consume, отдельные permit lifecycle и detached-worker recovery; owner evidence подтверждает issuer/route/sink receipts для конкретных incarnation; независимые concurrency/replay/fence проверки подтверждают единственность send и корректную terminal mapping для каждого recipient. При любой неоднозначности finding остаётся OPEN.

**R5:** **YES — требуется изменение clause/protocol.** Одних owner receipts недостаточно: R4 не определяет полный one-use atomic protocol и раздельные lifecycle permits.

---

### 1.4 H1-R4-P1-04 — Complete CopyProducer inventory and typed retained/remote-copy receipts

**Severity/status:** P1 / OPEN / OWNER_UNKNOWN

**Точные anchors в R4:**
- §5.4; строки 259–267.
- §§10.1–10.2; строки 531–546.
- §12.2, R4-11/R4-20; строки 637 и 649.
- §12.3, R4-A06/R4-A07/R4-A18/R4-A26; строки 666–667, 679 и 690.
- §14, item 5.

**Дефект / недоказанное предположение**

R4 связывает CopyFence с monotonic deletion high-water, producer registry, target vector, in-flight census, per-producer/per-copy receipts и restore serving fence. Но фактический полный набор producer/retained/remote copy paths и их owners неизвестен. Кандидатные классы backup/restore/replay/repair не доказывают полноту retained generations, cache/snapshots/replicas/derived indexes, backup/PITR/off-host restore, archived snapshots, recipient-held copies, detached workers и administrative exports. Один receipt также не может одновременно доказывать разные outcomes: logical deletion, serving disablement, physical purge, cryptographic erasure, backup expiry, recipient erasure и OS reclaim.

**Что должно измениться в successor contract**

R5 MUST закрепить:
1. canonical typed CopyProducerRegistry completeness receipt и independent census detached/in-flight producers;
2. обязательный перечень copy boundaries и точное связывание producer, target, object/tenant/incarnation, source revision, deletion high-water, fence epoch и monotonic position;
3. отдельные terminal receipt schemas для logical deletion, serving disablement, physical purge, cryptographic erasure, backup/PITR expiry, recipient erasure и OS reclaim;
4. правило, что один typed receipt не доказывает другой deletion outcome;
5. restore transition, которая импортирует current high-water и отклоняет serving любой generation/copy без terminal disposition;
6. fail-closed правило для неизвестного producer/target/retained copy.

**Минимальное owner evidence**

- Owner-approved реальный CopyProducerRegistry по generation/cache/snapshot/replica/backup/PITR/off-host restore/recipient/export/repair paths.
- Producer completeness receipt и census in-flight/detached workers.
- Per-target/per-copy receipts с точными object/tenant/incarnation, source revision, deletion high-water, producer/target, fence epoch и monotonic position.
- Отдельные terminal evidence для каждого фактически заявляемого deletion outcome.
- Restore fence receipt, подтверждающий текущий high-water и отсутствие serving unknown/stale copies.

**Независимое verification evidence**

- Независимая полнота discovery всех producer и retained/remote copy paths, включая backup/PITR/off-host и recipient paths.
- Проверка stale PITR restore, cache/snapshot survival, detached backup writer, failed recipient erasure и restore race с более новым high-water.
- Независимая проверка, что unknown producer/target остаётся non-serving и не исчезает из inventory closure.
- Отдельная проверка каждого типа erasure outcome без переноса результата одного типа на другой.

**Closure schedules — DESIGN ONLY / NOT RUN**

- **Positive:** все реальные producers/targets перечислены; каждая copy имеет типизированный terminal disposition; restore доказывает current high-water до serving; independent anti-resurrection verification подтверждает, что ни одна зарегистрированная копия не может вернуться в serving state.
- **Negative:** stale PITR/off-host copy, late detached writer, surviving cache/snapshot, recipient erasure без receipt или restore с устаревшим high-water; affected copy остаётся non-serving/UNKNOWN, а completeness closure отклоняется.

**Зависимости и default no-go**

Логические зависимости: реальный producer/sink inventory P1-02; точное deletion high-water и fencing semantics; cache и restore boundaries. Неизвестный producer, target, copy или erasure outcome запрещает считать соответствующий deletion objective закрытым. Logical deletion не означает physical/cryptographic/recipient erasure.

**Достаточное условие closure**

R5 определяет typed receipt semantics и restore behavior; владельцы предоставляют полный реальный producer/target inventory и отдельные receipts по каждому outcome; independent anti-resurrection verifier подтверждает полноту и отрицательные сценарии. Finding остаётся OPEN, пока хотя бы одна retained/remote copy или erasure outcome имеет UNKNOWN.

**R5:** **YES — требуется изменение clause/receipt contract.** Полные реальные inventory и copy receipts затем предоставляются владельцами как отдельное evidence.

---

### 1.5 H1-R4-P1-05 — Trusted ActualUse predicate and complete legacy reinforcement writer inventory

**Severity/status:** P1 / OPEN / OWNER_UNKNOWN / LEGACY_DISABLED

**Точные anchors в R4:**
- §9; строки 517–530.
- §12.2, R4-12/R4-25; строки 642 и 654.
- §12.3, R4-A28/R4-A29; строки 691–692.
- §14, item 18.

**Дефект / недоказанное предположение**

R4 отделяет retrieval, activation, ranking, cache hit, context inclusion, prompt insertion, presentation, delivery и transport ACK от ActualUseReceipt. Но SemanticUsePredicateRegistryV1 назван finite и consumer-specific без конкретной конечной approved predicate relation и observable positive/negative semantics для каждого реального consumer. Causal evidence schema и independent verifier decision rule остаются OWNER_UNKNOWN. Generated text, tool arguments или последующее событие агента сами могут зависеть от retrieval, поэтому самоподтверждение ActualUse не является независимой причинной атрибуцией. LegacyWriterRegistry перечисляет классы writer paths, но не содержит фактического owner-attested complete writer set.

**Что должно измениться в successor contract**

R5 MUST определить:
1. finite accepted-use predicate для каждого поддерживаемого consumer с явными observable action/outcome semantics;
2. canonical ActualUse/MemoryUseReceipt evidence schema, связывающую exact memory/card/item incarnation, source revision/digest, lineage, consumer/purpose, request/attempt и immutable action/outcome evidence;
3. causal attribution rule и independent verifier decision rule, исключающие self-attestation через retrieval/context/presentation/transport/writer path;
4. semantics replay, changed source, contradiction, duplicate action и rejected-use;
5. LegacyWriterRegistry completeness/cutover contract: каждый writer fenced и включён в inventory, а legacy reinforcement остаётся disabled до отдельного cutover decision.

**Минимальное owner evidence**

- Утверждённый SemanticUsePredicateRegistry для каждого реального consumer, с positive и negative examples.
- Observable action/outcome receipts и immutable lineage от exact memory revision к accepted action.
- Отдельные issuer, owner и verifier; issuer/verifier не должны совпадать с retrieval/ranking/context/transport/reinforcement path.
- Полный owner-attested LegacyWriterRegistry фактических writer callsites и доказательства fencing каждого writer.
- Явное отдельное cutover evidence; до него LEGACY_DISABLED сохраняется.

**Независимое verification evidence**

- Independent проверка positive accepted-use и negative retrieval-only/context-only/presentation-only/ACK-only cases.
- Проверка, что generated output или tool argument не принимается как самодостаточное causal proof без независимого action/outcome evidence.
- Проверка exact memory revision/digest/lineage и replay/contradiction handling.
- Независимая полнота discovery всех legacy writers и negative test fenced/unknown writer.

**Closure schedules — DESIGN ONLY / NOT RUN**

- **Positive:** consumer predicate выполнен на exact memory revision; независимый verifier связывает receipt с конкретным accepted action/outcome и полной lineage; no retrieval/context shortcut используется.
- **Negative:** память только извлечена, добавлена в prompt, повторена в generated response, доставлена или ACK-нута без accepted action; ActualUseReceipt не выдаётся. Неучтённый legacy writer остаётся fenced/disabled.

**Зависимости и default no-go**

Логические зависимости: consumer/field/source lineage semantics и независимая issuer/verifier boundary. Любой consumer без approved predicate, receipt без observable action/outcome, неполная causal lineage или неизвестный legacy writer сохраняет UNKNOWN/OPEN. Legacy reinforcement остаётся LEGACY_DISABLED; отсутствие evidence не является NOT_APPLICABLE.

**Достаточное условие closure**

R5 закрепляет predicate, causal receipt и independent verification semantics; владельцы предоставляют конечный registry всех consumers и полный legacy writer inventory; независимая проверка подтверждает accepted-use positive cases и все retrieval-only negative cases. Отдельный cutover не считается выданным самим closure finding. Finding остаётся OPEN при self-attestation или неизвестном writer.

**R5:** **YES — требуется изменение clause/receipt semantics.** Owner evidence необходимо дополнительно для фактических consumer predicates, verifiers и полного writer inventory.

---

### 1.6 H1-R4-P1-06 — Atomic cache hit/read-use guard against invalidation

**Severity/status:** P1 / OPEN / OWNER_UNKNOWN

**Точные anchors в R4:**
- §§7.5–7.6; строки 436–463.
- §8.2; строки 473–480.
- §12.2, R4-13/R4-14; строки 642–643.
- §12.3, R4-A15–A17; строки 679–681.

**Дефект / недоказанное предположение**

R4 определяет CacheGenerationTokenV1 и private fill с atomic compare-and-publish. Для hit требуется проверка current token/admission. Однако нет общей atomic read/use boundary, которая удерживает token valid от проверки hit до всех защищённых структурных наблюдений и дальнейшего использования cached adjacency: candidate existence/count, ordering, rank, frontier/debit, hydration, serialization и output. Invalidation/deletion/ACL change может произойти после проверки token, но до последующего protected use. Отдельные cache counters также не заменяют proof этой сериализации.

**Что должно измениться в successor contract**

R5 MUST определить:
1. CacheHitReadFenceV1/lease или эквивалентный owner-serialized read-use primitive;
2. полный список protected observations/use points, включая candidate existence/count, order, rank, frontier/debit, hydration, serialization и output;
3. актуальные ACL/deletion/generation/registry token requirements для каждого use point;
4. serialization rule: invalidation либо ждёт завершения fenced read-use, либо атомарно делает hit invalid до любого protected observation;
5. owner-issued hit/read receipt с cache incarnation, token digest, generation/cut, frontiers, deletion epoch, use position и counter/measurement evidence;
6. сохранение различия fill compare-and-publish и hit/read-use fence.

**Минимальное owner evidence**

- Утверждённый CacheHitReadFenceV1 contract и owner/issuer semantics.
- Receipts с exact cache incarnation/token digest/generation/cut/ACL frontiers/deletion epoch/use position.
- Точная таблица protected observation/use points и актуальных tokens для каждого.
- Evidence сериализации invalidation относительно read-use и отдельных measurement counters.

**Независимое verification evidence**

- Independent concurrency ordering verification для hit-vs-invalidation/deletion/scope change/eviction.
- Проверка, что invalidation, выигравшая гонку, не допускает protected observation после validation.
- Paired-world negative verification для count/order/rank/timing leakage от stale cache hits.
- Independent review измерительных receipts, чтобы used_length/spare_capacity/allocated_slots не подменяли completeness или membership.

**Closure schedules — DESIGN ONLY / NOT RUN**

- **Positive:** hit validation захватывает read-use fence с current token; protected operations завершаются в определённом serialization order; invalidation упорядочена после завершения либо до начала use, и независимый receipt связывает все шаги.
- **Negative:** token validated, затем deletion/invalidation/scope change выигрывает race до candidate count/0C/hydration/output; protected use блокируется, stale token не влияет на count/order/rank/timing.

**Зависимости и default no-go**

Логические зависимости: authority/ACL frontier и deletion high-water freshness; O38 channel policy P2-01 для оценки внешних наблюдений. Stale/UNKNOWN token, отсутствие read-use fence или неизвестная invalidation ordering блокируют hit. Fill CAS не считается доказательством безопасности hit.

**Достаточное условие closure**

R5 определяет atomic read-use/invalidation serialization; cache owner предоставляет receipts с exact token and use positions; независимая concurrency/privacy verification подтверждает отсутствие protected observation после invalidation и отсутствие stale-cache paired-world leakage. Finding остаётся OPEN при одной незащищённой стадии hit/use.

**R5:** **YES — требуется изменение clause/state/receipt semantics.** Нужна новая явная read-use serialization contract; текущего fill CAS недостаточно.

---

## 2. P2 findings

### 2.1 H1-R4-P2-01 — O38 observer, equivalence and channel profile

**Severity/status:** P2 / OPEN / NOT APPROVED

**Точные anchors в R4:**
- §5.5; строки 269–275.
- §8.2; строки 473–480.
- §12.3, R4-A30; строка 693.
- §13; строки 739–749.
- §14, item 16.

**Дефект / недоказанное предположение**

R4 признаёт, что observer может видеть body/status/headers/size/pagination/cache/timing/retry совместно. Однако нет утверждённых observer classes/capabilities, public-input equivalence relation, environment controls, complete ObservableChannelRegistry, leakage function/budget или независимого evaluator. Поэтому envelope не может доказывать observer-relative equivalence, а O38 остаётся NOT APPROVED.

**Что должно измениться в successor contract**

R5 MUST закрепить:
1. ObserverProfile с допустимыми observer classes и adversary capabilities;
2. PublicInputEquivalence relation и environment controls;
3. complete ObservableChannelRegistry, включая body/status/headers/size/pagination/cache/timing/retry/error/fallback;
4. LeakagePolicy с repeated/adaptive composition, observation window и leakage budget;
5. O38EvaluationReceipt и независимый evaluator decision rule;
6. fail-closed result при неизвестном channel/environment/profile.

**Минимальное owner evidence**

- Утверждённый ObserverProfile, PublicInputEquivalence и environment controls.
- Owner-attested inventory всех observable channels и их mappings.
- Утверждённая leakage policy, включая repeated/adaptive observation и budget.
- O38 evaluation inputs и receipt для точной версии профиля.

**Независимое verification evidence**

- Independent paired-world evaluation для миров, различающихся только скрытым count/topology/denial/cache state.
- Проверка body/status/header/size/cursor/pagination/cache/timing/retry channels, включая повторные/adaptive observations.
- Независимый O38 evaluator result, подтверждающий profile completeness и допустимую leakage bound.
- Проверка UNKNOWN при неполном channel/environment inventory.

**Closure schedules — DESIGN ONLY / NOT RUN**

- **Positive:** два мира эквивалентны по approved public inputs; все channels наблюдаемы и включены в профиль; cumulative leakage остаётся в утверждённых пределах; independent O38 receipt подтверждает equivalence.
- **Negative:** hidden count, denial reason, cache hit/miss, timing, body size, headers, cursor или повторные adaptive queries различаются; difference либо обнаруживается evaluator и отклоняется, либо operation остаётся недопустимой по профилю.

**Зависимости и default no-go**

Логические зависимости: complete sinks/representations P1-02/P2-03; cache read-use P1-06; canonical error/fallback mapping P2-04; telemetry composition P2-02. До approved observer/channel/leakage profile O38 остаётся NOT APPROVED; unknown channel или environment означает UNKNOWN и no-go для O38-dependent acceptance.

**Достаточное условие closure**

R5 закрепляет ObserverProfile, equivalence relation, channel registry, leakage budget и evaluator protocol; owners предоставляют полный profile/channel inventory; independent paired-world evaluation подтверждает все channels и cumulative observation bounds. Отсутствие любого profile element оставляет finding OPEN и O38 NOT APPROVED.

**R5:** **YES — требуется изменение clause/policy.** O38 acceptance semantics и leakage model ещё не установлены в R4.

---

### 2.2 H1-R4-P2-02 — Telemetry privacy unit, adjacency and cumulative accountant

**Severity/status:** P2 / OPEN / OWNER_UNKNOWN

**Точные anchors в R4:**
- §5.3; строки 251–257.
- §13; строки 739–749.
- §14, item 16.

**Дефект / недоказанное предположение**

R4 предлагает PrivacyUnitId, query/release invocation identity, cohort/unit set, query/filter/window/metric revision, audience/channel, mechanism, budget epoch и prior-release lineage. Он требует spend-before-release и запрещает параллельную composition при неизвестном overlap. Однако реальные privacy unit, adjacency relation, contribution bounds, sensitivity, accountant algorithm, numeric budgets, reset/expiry policy и verifier остаются OWNER_UNKNOWN. Наличие ledger structure не доказывает cumulative privacy bound.

**Что должно измениться в successor contract**

R5 MUST закрепить:
1. approved privacy unit и adjacency definition;
2. contribution bounds/sensitivity и supported mechanism parameters;
3. canonical query/release identity, учитывающий эквивалентные/пересекающиеся queries между consumers, recipients и channels;
4. accountant algorithm и cumulative composition/overlap semantics;
5. numeric budgets, budget epoch, reset/expiry policy и authorized release audience;
6. atomic spend-before-release state transition и crash/replay/no-release behavior;
7. independent accountant verifier receipt.

**Минимальное owner evidence**

- Owner-approved privacy unit, adjacency, contribution bounds и sensitivity.
- Утверждённый accountant/mechanism configuration с numeric budgets и reset/expiry rules.
- Complete release/query identity and lineage для всех consumers/recipients/channels.
- Durable budget ledger и receipts для spend/release/possible-release outcomes.
- Назначенный независимый accountant verifier и его decision evidence.

**Независимое verification evidence**

- Independent recomputation cumulative spend для overlapping cohorts и query families.
- Проверка эквивалентных/adaptive queries с разными invocation IDs.
- Crash-after-spend-before-response и replay-after-possible-release negative verification: budget remains charged/UNKNOWN.
- Проверка, что unknown overlap/budget запрещает release, а не трактуется как нулевой spend.

**Closure schedules — DESIGN ONLY / NOT RUN**

- **Positive:** две эквивалентные или пересекающиеся release операции учитываются в общем approved privacy-unit ledger; accountant считает cumulative spend и разрешает release только в пределах numeric budget.
- **Negative:** одинаковый cohort released через разные query families/invocation IDs, неизвестный overlap, смена recipient/projection, crash после spend или replay после possible release; расход не сбрасывается, unknown budget/overlap блокирует новый release.

**Зависимости и default no-go**

Логические зависимости: approved field/representation catalog P2-03, query identity/consumer mapping и O38 channel/audience composition P2-01. При неизвестном privacy unit, adjacency, overlap, accountant или budget выпуск telemetry не допускается. Possible release после crash не освобождает budget.

**Достаточное условие closure**

R5 закрепляет privacy unit/adjacency/accountant/composition/crash semantics; owner evidence задаёт численные параметры и complete release identities; independent verifier воспроизводит cumulative accountant и negative crash/replay cases. Finding остаётся OPEN при любой неизвестной границе композиции или бюджете.

**R5:** **YES — требуется изменение clause/parameters contract.** R4 оставляет ключевые privacy semantics и параметры неопределёнными; одних ledger receipts недостаточно.

---

### 2.3 H1-R4-P2-03 — Owner-approved field/representation/alias catalog

**Severity/status:** P2 / OPEN / OWNER_UNKNOWN

**Точные anchors в R4:**
- §5.2; строки 245–250.
- §12.2, R4-10; строка 640.
- §14, item 17.

**Дефект / недоказанное предположение**

R4 уже задаёт форму field registry: field ID/revision, source schema, labels, lineage, transform/version, aliases, purpose/consumer/recipient/channel allowlists и sink allowlist. Но фактический canonical field catalog, alias equivalence, nested/derived representations, transform versions, owner approvals и migration/invalidation evidence не предъявлены. Поэтому FieldSetBinding остаётся proposed binding, а не owner-approved complete allowlist.

**Что должно измениться в successor contract**

**R5 clause change не требуется для closure по текущему finding.** R4 уже задаёт предложенную registry shape и требуемые категории полей. Требуется заполнить, утвердить и доказать полноту фактического owner catalog в этой форме. Изменение R5 не используется как замена отсутствующего owner evidence.

Минимально должны быть заполнены и утверждены:
1. canonical field IDs и immutable revisions;
2. source schema и field labels;
3. complete aliases и alias equivalence;
4. derived/nested representations и full lineage;
5. transform IDs/versions и input/output labels;
6. purpose/consumer/recipient/channel/sink allowlists;
7. invalidation/migration receipts для изменённых field/alias/transform revisions.

Если фактическая реализация registry не может выразить обязательную категорию из списка R4, finding не закрывается на основании текущей схемы; необходимость successor amendment должна быть отдельно установлена H0.

**Минимальное owner evidence**

- Owner-approved complete canonical field/representation/alias catalog с immutable revisions.
- Полные lineage и transform/version entries для nested/derived representations.
- Allowlist mappings для purpose/consumer/recipient/channel/sink.
- Migration/invalidation receipts для field/schema/alias/transform changes.
- Owner attestations о полноте реально используемых representations и aliases.

**Независимое verification evidence**

- Independent inventory comparison с реальными source schemas и поддерживаемыми representations.
- Negative unknown-field/unknown-alias/unknown-transform verification: serialization запрещается.
- Проверка, что derived field наследует полную source lineage и ограничения.
- Проверка, что registry revision change инвалидирует затронутые permits/FieldSetBindings.

**Closure schedules — DESIGN ONLY / NOT RUN**

- **Positive:** каждый сериализуемый field/alias/derived representation разрешается в approved immutable catalog revision; lineage, labels, transform и recipient/channel allowlists согласованы; serialization допускается только для exact FieldSetBinding.
- **Negative:** неизвестное поле/alias, вложенное restricted field, remapped alias или изменившаяся transform version после permit issuance; сериализация блокируется, старый binding/permit invalid.

**Зависимости и default no-go**

Логические зависимости: taint/transform enforcement P1-02, telemetry release fields P2-02, O38 observable representations P2-01 и exact FieldSetBinding. Неизвестное поле, alias, transform или lineage не считается NOT_APPLICABLE и запрещает serialization/release.

**Достаточное условие closure**

Фактический полный catalog owner-approved в пределах уже описанной R4 registry shape; independent verification сверяет его с source schemas и реальными representations; unknown-field/alias/transform negative cases блокируются; migration/invalidation receipts подтверждают управление revision changes. Неполная owner inventory оставляет finding OPEN.

**R5:** **NO — для closure в пределах уже определённой R4 registry shape достаточно owner evidence.** Дополнительное R5 изменение не является prerequisite, если все обязательные категории реально выражаются этой shape.

---

### 2.4 H1-R4-P2-04 — Canonical external error/fallback equivalence

**Severity/status:** P2 / OPEN / OWNER_UNKNOWN

**Точные anchors в R4:**
- §5.5; строки 269–275.
- §8.2; строки 473–480.
- §12.3, R4-A30; строка 693.
- §13; строки 739–749.

**Дефект / недоказанное предположение**

R4 требует versioned ExternalErrorEnvelope и перечисляет status/body/headers/size/cache/retry/pagination/timing. Однако exact public status classes, header allowlists, cache behavior, retry windows, size classes, cursor rules, fallback equivalence и recipient profiles не утверждены. Ссылка на будущий O38 profile оставляет observer-relative acceptance criterion открытым. Fallback также требует свежей admission, а не наследует stale Allow/cache/recipient.

**Что должно измениться в successor contract**

R5 MUST закрепить:
1. canonical mapping внутренних outcomes в утверждённые public error classes;
2. exact status/body/header allowlists, size classes, pagination/cursor rules, cache/retry/timing treatment;
3. recipient/channel-specific public envelope profile и equivalence receipt;
4. fallback semantics с fresh AdmissionBinding и exact recipient/channel permit;
5. запрет наследования stale Allow/cache/recipient при fallback;
6. связь envelope equivalence с approved O38 observer/public-input/leakage profile.

**Минимальное owner evidence**

- API/fallback/recipient owner-approved public error mapping и profile.
- Полный header/status/body/size/cache/retry/cursor/pagination mapping.
- Fresh fallback AdmissionBinding и exact recipient/channel permit evidence.
- Owner receipts channel/envelope version и profile revision.
- Подтверждение, что internal error details не просачиваются в public representation.

**Независимое verification evidence**

- Independent equivalence verification для разных internal outcomes, которые должны иметь одну public class.
- Paired-world checks для body/status/headers/size/timing/cache/retry/cursor differences.
- Negative fallback verification после recipient/scope/channel change: fresh admission требуется, stale permission не наследуется.
- Independent O38 evaluator подтверждает, что error/fallback channels входят в approved observable profile.

**Closure schedules — DESIGN ONLY / NOT RUN**

- **Positive:** internal outcomes, эквивалентные по approved public profile, отображаются в одну canonical public class; fallback повторно проходит admission для текущего recipient/channel; independent receipt подтверждает envelope equivalence.
- **Negative:** same body при разных headers/size/timing/cache, cursor reveals hidden cardinality, либо fallback после scope/recipient change; различие обнаруживается и отклоняется, stale binding не используется.

**Зависимости и default no-go**

Логические зависимости: approved O38 profile P2-01, field/representation catalog P2-03, final sink/recipient enforcement P1-02/P1-03. Без public mapping, profile или fresh fallback admission результат UNKNOWN и external response/fallback не допускается. Этот finding не закрывает O38 самостоятельно.

**Достаточное условие closure**

R5 закрепляет exact public mapping, channel semantics и fresh fallback lifecycle; owners предоставляют approved recipient/channel profiles и receipts; independent verification подтверждает equivalence всех observable channels и отсутствие stale fallback authority. Finding остаётся OPEN при неизвестном public class, channel или recipient profile.

**R5:** **YES — требуется изменение clause/policy.** R4 перечисляет каналы, но не задаёт принятые public mappings и fallback equivalence semantics.

---

## 3. Межфайндинговые зависимости и общие no-go правила

Следующие связи являются логической картой закрытия, выведенной из указанных R4 anchors; они не являются новыми TaskCtl dependency declarations и не назначают владельцев:

| Finding | Связанные findings | Причина зависимости |
|---|---|---|
| P1-01 | P1-02, P1-03 | Полнота authority snapshot должна сохраняться в taint/sink/permit/effect binding |
| P1-02 | P1-01, P1-03, P1-04, P2-03 | Join/enforcement зависит от authority, egress boundary, producer paths и field/representation lineage |
| P1-03 | P1-01, P1-02 | Send permit не должен обходить authority completeness или final sink/taint enforcement |
| P1-04 | P1-02, P1-06 | Producer inventory связан с реальными sink/copy paths и cache/retained copies |
| P1-05 | P1-02, P2-03 | ActualUse receipt требует trusted consumer boundary, lineage и допустимый representation |
| P1-06 | P1-01, P1-04, P2-01 | Hit/use зависит от current ACL/deletion authority, copy invalidation и observer-visible channels |
| P2-01 | P1-02, P1-06, P2-02, P2-03, P2-04 | O38 нуждается в полном channel/field/cache/telemetry/error surface |
| P2-02 | P2-01, P2-03 | Accountant должен учитывать audience/channel и реальные поля/queries |
| P2-03 | P1-02, P2-02, P2-04 | Field/alias/transform catalog питает taint, telemetry и public envelope controls |
| P2-04 | P1-02, P1-03, P2-01, P2-03 | Error/fallback должны проходить final sink, current recipient permit, O38 и field policy |

**Общее no-go:**
- UNKNOWN не равен NOT_APPLICABLE и не является разрешением.
- Неполная inventory не закрывается ссылкой на существование registry schema.
- Owner attestation не заменяет независимую проверку полноты.
- Immutable snapshot не доказывает полноту источника, из которого он был построен.
- Возможный egress не трактуется как NO_SUBMIT/NO_EFFECT без соответствующего owner receipt.
- Logical deletion не доказывает physical/cryptographic/backup/recipient erasure.
- Retrieval/context insertion/presentation/ACK не доказывают ActualUse.
- Cache fill compare-and-publish не доказывает atomicity hit/read-use.
- O38 остаётся NOT APPROVED до принятия observer/equivalence/channel/leakage profile и независимой оценки.
- Legacy reinforcement остаётся LEGACY_DISABLED до полного writer inventory и отдельного cutover decision.
- Все schedules остаются DESIGN ONLY / NOT RUN до фактического отдельного поручения и разрешённой среды исполнения.

## 4. Итоговый closure ledger

| Finding | Severity | R4 status | R5 clause change | Минимальный decisive evidence |
|---|---:|---|---|---|
| H1-R4-P1-01 | P1 | OPEN | YES | Independent complete candidate-universe receipt + per-candidate vector + revision-race verification |
| H1-R4-P1-02 | P1 | OPEN | YES | Total join/transform contract + real complete sink/producer inventories + independent final-boundary verification |
| H1-R4-P1-03 | P1 | OPEN | YES | One-use atomic EgressTicket/send proof + separate permit lifecycle receipts + recipient terminal effect/capacity evidence |
| H1-R4-P1-04 | P1 | OPEN | YES | Complete CopyProducer inventory + typed per-copy/per-outcome receipts + independent anti-resurrection/restore verification |
| H1-R4-P1-05 | P1 | OPEN | YES | Approved accepted-use predicates + independent causal action receipts + complete legacy writer inventory/fencing |
| H1-R4-P1-06 | P1 | OPEN | YES | Atomic hit/read-use fence contract + exact receipts + independent invalidation/concurrency/privacy verification |
| H1-R4-P2-01 | P2 | OPEN | YES | Approved observer/equivalence/channel/leakage profile + independent paired-world O38 evaluation |
| H1-R4-P2-02 | P2 | OPEN | YES | Approved privacy unit/adjacency/bounds/accountant/budget + independent cumulative composition verification |
| H1-R4-P2-03 | P2 | OPEN | NO | Complete owner-approved field/representation/alias catalog + independent completeness and unknown-field verification |
| H1-R4-P2-04 | P2 | OPEN | YES | Approved canonical public error/fallback profile + fresh admission receipts + independent channel-equivalence verification |

## 5. Итоговая позиция H1

Эта матрица не меняет исходный technical disposition. На основании единственного H1 R4 отчёта сохраняются:

- **P0=0 / P1=6 OPEN / P2=4 OPEN / P3=0.**
- **MODIFY / WITHHOLD — NOT ACCEPTED.**
- O38 — NOT APPROVED.
- Legacy reinforcement — LEGACY_DISABLED.
- Все 22 исходных adversarial schedules и все closure schedules этой матрицы — DESIGN ONLY / NOT RUN.
- H1 security signoff не выдан.
- Owner adoption/freeze и implementation authority не выданы.
- Gate 3 NOT PASSED; Stage B NO-GO; target NOT QUALIFIED; Stage C EXCLUDED.

Дальнейшее закрытие требует owner-approved semantics там, где R4 не определил контракт, фактических inventories/receipts от функциональных владельцев и независимой проверки полноты и отрицательных сценариев. Готовность матрицы не является доказательством технического закрытия findings.

# H1 — независимая проверка безопасности и приватности пакета R5 + R6 + R7

**TaskCtl:** AMAI-20261125-0210caf0  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Роль:** H1 — безопасность, приватность, tenant isolation, trust boundaries и red-team  
**Тип проверки:** независимая read-only проверка точных хешей интегрированного дизайн-контракта  
**Проверяемый пакет:** R5 + R6 + R7  
**Рекомендация H1:** **MODIFY / WITHHOLD**  
**Техническое принятие / security sign-off / adoption / freeze / implementation authority:** НЕ ПРЕДОСТАВЛЕНЫ

---

## 1. Итоговое решение

R5 + R6 + R7 существенно усиливают проектный контракт безопасности. В частности, пакет задаёт единое связывание операций с аутентифицированным субъектом, tenant/scope, consumer/purpose/recipient, lineage и текущими policy/deletion revisions; требует независимого доказательства полноты authority candidate universe; формализует общий порядок source-authority mutations, cache use и egress dispatch; вводит строгий fail-closed путь при неизвестном fencing/drain состоянии; и делает taint join и allocation lifecycle более однозначными.

H1 считает эти изменения полезным и необходимым продвижением контрактной модели. Однако они остаются **дизайн-текстом**, а не доказательством существующих issuer/owner механизмов, фактической полноты inventories, работающих источников currentness, защищённой доставки или deployed enforcement.

В основном интегрированном тексте остаются незакрытые области H1, которые нельзя считать устранёнными только потому, что связанные предложения находятся в приложениях-первоисточниках либо перечислены в owner-evidence docket. Наиболее существенные остатки: полный CopyProducer/remote-copy lifecycle и раздельные erasure receipts; ActualUse predicate и legacy-writer cutover; полный owner-approved field/representation/alias catalog; privacy-accountant semantics для telemetry; canonical public error/fallback envelope.

**Решение H1:** пакет R5+R6+R7 пригоден для дальнейшего рассмотрения после уточнения и доказательного закрытия перечисленных ниже областей, но не пригоден для технического принятия, security sign-off, freeze или реализации. Все исходные H1 findings сохраняют исходные severity и статус OPEN.

### 1.1 Сводный статус H1

| Реестр | Счёт | Состояние |
|---|---:|---|
| H1 proposal ledger | P0=0 / P1=6 / P2=4 / P3=0 | Все 10 findings OPEN |
| HIST-EG-P0 из DOD R2 / WMA R8 pre-audit | 1 исторический P0 | OPEN; в этой задаче не воспроизводился |
| H1 cross-review H2 R5 | P0=0 / P1=2 / P2=2 / P3=0 | Четыре самостоятельных документных уточнения; технически не закрыты |

Severity разных реестров не складываются. HIST-EG-P0 не переносится в новый H1 proposal P0 tally и не переоценивается этой документной проверкой.

Сохраняются: **O38 NOT APPROVED; legacy reinforcement LEGACY_DISABLED; ActualUse NOT IMPLEMENTED.** Protected Evidence Graph consumption остаётся заблокирован HIST-EG-P0. Protected payload fast-cache остаётся заблокирован до подтверждения currentness/use/deletion gates.

## 2. Точные входы и целостность чтения

Использованы исключительно три файла из allowlist TaskCtl. Их содержимое читалось последовательно, без пропусков, от первой физической строки до последней; для каждого файла выполнено отдельное чтение пустого EOF.

| Порядок | Файл | SHA-256 | Физические строки | Байты | Тип / mode | Идентичность файла |
|---|---|---|---:|---:|---|---|
| 1 | architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a | 4 060 | 383 215 | regular / 0600 | inode 111055841; device 66306; nlink 1 |
| 2 | architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40 | 709 | 63 986 | regular / 0600 | inode 111019254; device 66306; nlink 1 |
| 3 | architecture-renewal/88_GRAPH_CORE_MEMORY_WMA_CORRECTIVE_SUCCESSOR_R7_DRAFT_20261125.md | b26a559b17e065a63a381458fabe15bfdd4c1c674fb3b51724ed0c4cafd07d8f | 659 | 59 394 | regular / 0600 | inode 111019364; device 66306; nlink 1 |

Порядок чтения и EOF:
- R5: строки 1–4060; пустой EOF offset 4061.
- R6: строки 1–709; пустой EOF offset 710.
- R7: строки 1–659; пустой EOF offset 660.

Для каждого входа PRE pins совпали с точными TaskCtl/H0 pins до начала чтения. После завершения трёх чтений POST повторно проверен: SHA-256, физическое число строк, размер в байтах, тип файла, mode и inode/device identity совпали с PRE. Проверка также подтвердила прежний link count.

Официальные READ leases на три точных пути были получены до чтения. После совпадающего POST все три аренды освобождены через официальный release utility с текущей TaskCtl execution-сессией H1. Независимый locks census для каждого из трёх точных путей вернул отсутствие записей — ZERO_LOCK.

Единственный output path был проверен до создания и отсутствовал:
architecture-renewal/h1/88_R7_SECURITY_PRIVACY_REVIEW_H1_20261125.md

Иные документы не открывались. В частности, не читались R4 base, индивидуальные annex source files, H3 review outputs и Crosswalk R2 D2 lines 201–386 или их производные.

## 3. Область полномочий и ограничения проверки

Это независимая оценка текста трёх точных документов. Она не подтверждает deployed conformance и не является проверкой исходного кода.

Не выполнялись: исходный код/схемы/DDL/SQL, DB, тесты/fixtures, proof runner, model-check, build, benchmark, runtime, host/VM, network, restore, deployment, service или indexing операции. Ни один adversarial schedule не запускался. Не проверялись реальные principal/tenant/policy issuers, provider/recipient endpoints, sink topology, backup/replica inventory, storage erasure, production cache, dispatch worker или физические resource boundaries.

Поэтому в этом отчёте:
- нормативный пробел означает отсутствие либо недостаточную определённость контрактного правила;
- owner-evidence gap означает, что контракт требует авторитетного владельца/receipts/inventory, но сами доказательства в проверяемом пакете отсутствуют;
- runtime condition остаётся UNKNOWN, пока отдельное разрешённое воспроизведение не установит фактическое поведение.

Ни одна находка не описывается как воспроизведённый exploit, leakage incident, cross-tenant replay, unsafe ALLOW или production defect.

## 4. Подтверждённые положительные изменения

### 4.1 Канонический security context

R5 §4.1 и R6 §§2–3 задают canonical OperationBindingV1 с отдельными доменами principal, delegation, tenant, workspace/project/namespace/scope, operation/attempt/generation, snapshot cut, source/parent lineage, consumer, purpose, audience, recipient route, PolicyRevision, visibility manifest, privacy-deletion frontier и issuing authority. Канонический envelope, presence tags, reason codes, byte grammar, ordering, digest preimage и rejection rules делают структуру более проверяемой.

R7 §§2, 4 и 5 усиливают эту привязку общим currentness log и barrier для source-side mutations. Это важный барьер против ситуации, когда source authority уже изменила ACL/policy/deletion/source revision, а cache/dispatch view всё ещё принимает прежнее состояние.

### 4.2 Authority candidate completeness

R5 §4.2 и R6 §4 требуют authoritative root/snapshot, связанную последовательность страниц/cursors, terminal end-of-universe proof, per-candidate applicability и независимую реконструкцию. R6 также определяет revision-race invalidation. Это правильное отличие полноты источника от digest уже наблюдавшегося списка.

### 4.3 Egress и one-use dispatch

R5 §4.8, R6 §6 и R7 §§2 и 4 задают последовательность intent → reservation receipts → durable ticket → final DispatchAuthorizationCommit → possible-escape fence → physical send → owner terminal receipt. R7 требует, чтобы authority change, revoke, deletion, quarantine, cache use и dispatch commit были упорядочены одним AuthorityCurrentnessFenceLogV1. Если источник, issuer или dispatcher не умеет синхронно проверить и соблюдать общий log head, соответствующий protected path должен быть unavailable.

Это существенно лучше простого набора независимо подписанных receipts: последовательность должна охватывать не только записи общего журнала, но и момент, когда источник фактически делает изменение эффективным.

### 4.4 Cache validation-to-use

R5 §4.8, R6 §7 и R7 §5 привязывают CacheCurrentnessManifest/CacheHitUsePin к operation/attempt, binding digest, текущим authority revisions, ACL/policy/visibility/deletion, source/parent lineage и точному protected-use scope. R7 отдельно различает приобретение pin, use commit, завершение, abort и release. Release pin не закрывает отдельную очередь, payload copy или recipient effect.

### 4.5 Taint, allocation и state machines

R5 §4.4, R6 §9 и R7 §7 задают монотонный InstructionTaint и единый UNKNOWN_TOP. R7 запрещает превращать tainted data в tool authority, policy, task ownership или executable instruction.

R6 §10 и R7 §8 различают capacity partition и lifecycle charge; R7 задаёт закрытый CapacityAllocationStateV1, переходы и правила, запрещающие повторное использование terminal allocation identity.

R6 §8 и R7 §6 отделяют FENCE_UNKNOWN от QUARANTINED_NON_SERVING. Последнее допустимо только при действительном GlobalNonServingFenceReceiptV1 с полным scope/generation/process/host/worker/path inventory. DRAINED требует отсутствия LIVE, RESERVED, RETAINED, UNKNOWN, CONFLICT и missing blockers; retained obligation нельзя переименовать в drained.

### 4.6 ACL / disclosure и observer boundary

R5 §4.9 прямо отделяет resource permits и operational fence/quarantine/drain receipts от ACL, read, disclosure, trust, retention и restore permissions. Защищённое чтение, diagnostic, replay, restore и dispatch всё равно требуют собственного актуального principal-bound authorization и privacy-deletion checks.

R5 §4.10 формулирует observer boundary для fairness/resource/queue/topology/measurement telemetry: raw data относится к operator/audit plane; обычные потребители и другие tenant не должны получать cross-scope counts, timing, queue position, contention, topology, candidate existence или denial signals. Aggregation/redaction должны иметь защиту от differencing. Это правильное направление для O38, но не доказательство прохождения O38.

## 5. H1 P1 findings — все остаются OPEN

### H1-R5-P1-01 — Authority candidate universe completeness

**Статус:** P1 / OPEN.  
**Якоря:** R5 §4.2; R6 §4; R7 §2 и §4.

R5/R6 дают содержательную contract-модель полноты: authoritative immutable root, snapshot, page/cursor chain, explicit terminal proof, уникальность кандидатов, applicability result и independent reconstruction. R7 добавляет source-revision hold/barrier и общий currentness sequence, что поддерживает invalidation witness до protected use.

Остаётся owner-evidence dependency: authoritative registry/provider-set membership, incarnation/revision semantics, complete enumeration receipts и независимый verifier не назначены и не представлены. Candidate witness не даёт разрешения на чтение, не подавляет fallback сам по себе и не заменяет 0C admission.

### H1-R5-P1-02 — Total taint transfer и реальная полнота sinks/producers

**Статус:** P1 / OPEN.  
**Якоря:** R5 §4.4 и §5.1; R6 §9; R7 §7 и §10.

R6/R7 значительно усиливают taint algebra: один UNKNOWN_TOP, total join, versioned atom/transform semantics, monotonic propagation и запрет выполнять tainted content как control/tool instruction. Span loss требует консервативного объединения taints.

Но contract-level lattice не доказывает полноту реального producer/transform/sink inventory. Для закрытия нужны утверждённые registries с exact callsites/routes/representations, transfer rules для всех трансформаций и независимое сравнение с реальными outputs, logs, serialization, diagnostics, cache, replay, export и dispatch paths. Неизвестный transform или sink должен оставаться blocked.

### H1-R5-P1-03 — One-use disclosure permit, EgressTicket и final send authorization

**Статус:** P1 / OPEN.  
**Якоря:** R5 §4.8; R6 §6; R7 §§2 и 4.

Пакет задаёт durable intent/ticket, подготовленные permit receipts, final DispatchAuthorizationCommit, common log order и same-ticket terminal effect evidence. R7 закрывает важный класс stale-log race на уровне предлагаемой последовательности: source mutation не становится effective до global hold, а barrier снимается только после source-apply и participant acknowledgements.

Остаются два обязательных условия:
1. Реальные disclosure/recipient/policy/deletion/dispatch issuers должны быть назначены и обязаны применять тот же log authority/incarnation и monotonic sequence. При отсутствии хотя бы одного участника dispatch должен fail closed.
2. R6 задаёт closed OneUseRequirement enum, но фактическая owner-approved applicability policy должна доказать, что для каждого disclosure/dispatch permit выбрана требуемая reservation/consumption semantics. Значение NOT_REQUIRED не должно становиться выбором вызывающего кода или способом обойти one-use gate.

No-escape receipt, возможная отправка после commit и отсутствие retry под новым ticket должны оставаться отдельными и проверяемыми состояниями. Никакой runtime send defect здесь не воспроизведён.

### H1-R5-P1-04 — CopyProducer completeness, retained/remote copies и typed erasure

**Статус:** P1 / OPEN.  
**Якоря:** R5 §§4.3, 4.9, 5.1, 6 и 7; R7 §§6–8.

R5 правильно запрещает смешивать privacy-deletion frontier, serving/quarantine, drain, restore и reclaim. R7 делает DRAINED строже и требует включить copy/queue/recipient obligations в blocker census.

Однако основной normative core не даёт полного закрытого CopyProducerRegistry и полной per-copy typed disposition модели для всех retained/remote surfaces. Приложение H1 R5 содержит более подробное предложение, но оно обозначено как provenance appendix и не заменяет operative core. Для закрытия нужны: authoritative producer/target inventory, detached/in-flight producer census и отдельные owner receipts для logical deletion, serving disablement, physical purge, cryptographic erasure, backup/PITR expiry, recipient erasure и OS/storage reclaim. Одно событие не должно подменять другое.

### H1-R5-P1-05 — ActualUse predicate и legacy-writer cutover

**Статус:** P1 / OPEN.  
**Якоря:** R5 §4.4, §5.1, §7 и приложение A; R6 §§9 и 13; R7 §§7 и 10–12.

R5 сохраняет LEGACY_DISABLED и честно перечисляет ActualUse/legacy-writer inventory как открытый H1 вопрос. Но основной normative core не инстанцирует полный SemanticUsePredicate/ActualUseReceipt lifecycle, его causal action/outcome evidence, independent issuer/verifier separation и полный LegacyWriterRegistry с cutover fence. Taint propagation не заменяет доказательство accepted semantic use. Приложение A содержит предложение, но provenance appendix не равнозначен принятому нормативному разделу.

До отдельного полного consumer predicate, независимого causal receipt и inventory/fencing всех legacy writers reinforcement остаётся LEGACY_DISABLED; ActualUse остаётся NOT IMPLEMENTED.

### H1-R5-P1-06 — Cache hit/read-use race и currentness

**Статус:** P1 / OPEN.  
**Якоря:** R5 §4.8; R6 §7; R7 §§2 и 5.

R5/R6/R7 задают корректную форму pin/use protocol: source authority hold before mutation; same currentness log; full revision vector; exact cache entry and binding; compare-and-consume; operation-bound use; terminal use receipt; separate pin release and copy settlement. Старый manifest, missing acknowledgement, incomparable revision или unresolved hold должны приводить к UNKNOWN/reject.

Остаются отсутствие реальных currentness/change-log owners, подтверждений всех source issuers и reader/serving participants, а также независимой race verification. R7 прямо требует path unavailable, если участник не может синхронно проверить и соблюдать общий log head. Это правильный fail-closed проектный контракт, но не текущая runtime guarantee.

## 6. H1 P2 findings — все остаются OPEN

### H1-R5-P2-01 — O38 observer profile, public-input equivalence и channel inventory

**Статус:** P2 / OPEN; O38 NOT APPROVED.  
**Якоря:** R5 §4.10, §5.1, §6 и приложение A.

R5 задаёт значимую confidentiality/non-disclosure границу для raw telemetry и описывает повторные/differencing observations. Однако ObserverProfile, PublicInputEquivalence, complete ObservableChannelRegistry, owner-approved LeakagePolicy и независимый O38EvaluationReceipt остаются непредоставленными. Дизайн-текст о запрете утечки не доказывает эквивалентность фактически наблюдаемых channels.

### H1-R5-P2-02 — Telemetry privacy unit, adjacency и cumulative accountant

**Статус:** P2 / OPEN.  
**Якоря:** R5 §§4.10, 5.1, 6 и приложение A §9.

Observer authorization и redaction не заменяют privacy accounting. В основном normative core нет полного owner-approved privacy unit/adjacency, contribution bounds/sensitivity, canonical query/release identity, cumulative composition across consumers/recipients/channels, spend-before-release receipt и independent accountant reconstruction. Числовые параметры не должны выдумываться; неизвестные параметры блокируют telemetry disclosure.

### H1-R5-P2-03 — Полный field/representation/alias catalog

**Статус:** P2 / OPEN / OWNER_UNKNOWN.  
**Якоря:** R5 §§4.1, 5.1, 6 и приложение A §10; R6 §3.

OperationBindingV1 registry — это registry полей security-context binding. Он не равнозначен owner-approved каталогу всех data fields, aliases, nested/derived representations, transforms, lineage и recipient/channel/sink allowlists. R5 переносит существующий registry shape и оставляет P2-03 owner-evidence-only. Для закрытия нужен полный реальный каталог и независимое сравнение с поддерживаемыми schemas/representations; неизвестный field/alias/transform должен блокировать serialization.

### H1-R5-P2-04 — Canonical public error и fallback equivalence

**Статус:** P2 / OPEN.  
**Якоря:** R5 §§4.2, 4.10, 5.1, 6 и приложение A §11.

Общий observer/channel boundary не заменяет canonical ExternalErrorEnvelope mapping. В основном normative core остаётся недостаточно конкретным единый mapping internal outcome → public class для status/body/headers/size/cursor/cache/retry/timing и обязательная свежая AdmissionBinding для fallback после изменения recipient/scope/channel/authority. H1 proposal appendix содержит более детальный draft, но он не должен трактоваться как уже принятая operative clause. До owner-approved mapping и независимого O38 evaluation fallback не может наследовать старый permit или Allow.

## 7. Самостоятельные H1 cross-review уточнения H2 R5

Эти четыре пункта остаются отдельным H1-local ledger P1=2/P2=2; они не прибавляются к исходному H1 P1/P2 tally и не меняют H2 severity.

| H1-local item | Результат сопоставления с R5+R6+R7 | Статус |
|---|---|---|
| P1 — complete canonical subject/tenant/scope/consumer/recipient/source/policy/deletion binding | R5 §4.1 и R6 §§2–3 в основном отражают этот контекст; R7 §§2–5 добавляют currentness barrier | OPEN до issuer/registry evidence и independent verification |
| P1 — final current disclosure/recipient authorization at send boundary | R5 §4.8, R6 §6 и R7 §4 задают dispatch commit и общий source-change order | OPEN до реальных source/permit/recipient/dispatch owners и evidence |
| P2 — resource/fence/quarantine states не являются ACL/data permission | R5 §4.9 содержит прямой запрет substitution | OPEN до owner enforcement/evidence |
| P2 — fairness/resource/telemetry observer confidentiality | R5 §4.10 содержит raw observer boundary, aggregation/redaction и differencing protection | OPEN; O38 NOT APPROVED |

## 8. Проверка identity, N/A и cross-scope replay границ

R6 OperationBindingV1 заметно улучшает canonical binding, но несколько значений требуют owner-governed applicability proof, а не только syntactic validation:

1. N/A с reason NON_PROTECTED_DATA_OPERATION для policy/visibility/deletion fields должен происходить только из независимого operation/data classification rule, привязанного к issuer/revision. Сам caller не должен решать, что dispatch/read/restore перестал быть protected.
2. N/A consumer для RESOURCE допустим только для bookkeeping без data use. Эта граница должна быть доказана actual operation semantics и не может распространяться на hydration, diagnostic, cache-derived count, ranking или output.
3. OneUseRequirement NOT_REQUIRED не должен применяться к disclosure/dispatch без отдельного owner-approved permit policy и независимого issuer proof.
4. Workspace/project/namespace N/A не освобождает от обязательных tenant/scope/principal bindings. Каждый scope incarnation остаётся non-portable.
5. R7 common log должен покрывать все реальные source mutation, policy/deletion issuer, cache/dispatch consumer, fence и serving participant. Отсутствие participant acknowledgement оставляет hold active; no runtime path may bypass common currentness head.

Эти условия относятся к H1-P1-01 и H1-P1-03, а не создают отдельный severity finding. В проверенных документах нет воспроизведённого cross-tenant replay или unsafe ALLOW; это список условий, требующих owner evidence и независимой проверки.

## 9. Наследуемые ограничения и не-claims

- HIST-EG-P0 остаётся OPEN; в этой задаче не был повторно воспроизведён или переоценён.
- Protected Evidence Graph read, attachment, hydration, restore, continuity и Observe consumption остаются BLOCKED.
- Protected payload fast-cache remains BLOCKED pending its final admission/use/current deletion proof.
- Retained projection-backed WMA remains blocked pending owner/topology/replay/resource/restore/proof gates.
- O38 NOT APPROVED.
- Legacy reinforcement LEGACY_DISABLED.
- ActualUse NOT IMPLEMENTED.
- H3 F01–F11 remain OPEN. R7 marks contract responses as addressed at text/structure level only; A31–A41 remain DESIGN ONLY / NOT RUN / NOT AUTHORIZED.
- H2 R5 findings remain in their independent ledger P0=0/P1=4/P2=5/P3=1, all P1/P2 OPEN and P3 advisory/open. H2 pre-audit findings remain separate and open.
- Gate 3 NOT PASSED; Stage B NO-GO / NOT STARTED; disposable target NOT QUALIFIED; Stage C EXCLUDED.

Эта проверка не устанавливает runtime defect, exploit, leakage, unsafe ALLOW, unauthorized recipient, stale-cache incident, data deletion failure, failed quarantine или физически незавершённый drain. Всё это остаётся UNKNOWN до отдельных разрешённых проверок.

## 10. H1 заключение

Пакет R5+R6+R7 лучше и точнее определяет security context, candidate completeness, currentness/dispatch ordering, cache protected-use lifetime, taint, resource settlement и fence/drain states. Он остаётся fail-closed при недостатке issuer/owner evidence и не должен трактоваться как implementation-ready.

При этом полное CopyProducer/erasure lifecycle, ActualUse/legacy writer cutover, full field/representation catalog, privacy-accountant rules и canonical external error/fallback mapping не подтверждены как полностью интегрированные operative clauses. Эти области продолжают удерживать H1 findings OPEN.

**Финальная рекомендация H1: MODIFY / WITHHOLD.** Все H1 исходные findings остаются OPEN; самостоятельные H1 cross-review P1=2/P2=2 остаются отдельными документными требованиями. Технический sign-off, owner acceptance, adoption/freeze, implementation authority и Gate 3 passage не предоставляются.


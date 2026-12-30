# Stage B Gate 3 — H1 security/privacy closure matrix

**TaskCtl:** `AMAI-20261125-04ff5216`  
**Parent TaskCtl:** `AMAI-20261111-8091f46a`  
**Correlation ID:** `AMAI-STAGEB-H1-SECURITY-CLOSURE-20261125`  
**Роль:** H1 — безопасность, приватность, tenant isolation, trust boundaries и red-team  
**Тип артефакта:** подготовительная матрица доказательного закрытия security/privacy findings для Stage B Gate 3  
**Единственный источник:** `architecture-renewal/h1/88_R7_SECURITY_PRIVACY_REVIEW_H1_20261125.md`  
**SHA-256 источника:** `1e2ebdd4ec93d239649d671a6c860df08d2f65937e1d852f754c1167f32b019c`  
**Физические строки / байты источника:** 243 / 30 858  
**Результат:** подготовлены предлагаемые predicates и acceptance cases; ни одна находка не закрыта.

---

## 1. Назначение и пределы документа

Документ переводит зафиксированные в R7 H1 security/privacy findings в проверяемую матрицу условий закрытия для последующего Stage B Gate 3 review. Для каждой находки определены:

1. точное условие, которое должно быть доказано;
2. требуемые owner/issuer evidence и полнота охвата;
3. положительный acceptance case;
4. отрицательный acceptance case и обязательное fail-closed поведение;
5. граница, за которой H1 не признаёт finding закрытым.

Матрица является **H1 review artifact / Gate 3 preparation only**. Она не изменяет нормативные контракты R5/R6/R7, не заменяет owner-approved policy или evidence, не является реализацией механизма и не подтверждает его runtime conformance. Предлагаемые predicates требуют рассмотрения и явного принятия уполномоченным владельцем перед использованием как нормативного acceptance contract.

**Текущий статус Gate 3 не меняется:** Gate 3 NOT PASSED; Stage B NO-GO / NOT STARTED; disposable target NOT QUALIFIED; Stage C EXCLUDED. Текущий документ сам по себе не является доказательством прохождения Gate 3.

## 2. Исходная статусная ведомость — без переоценки severity

### 2.1 Основной H1 proposal ledger из R7

| Severity | Количество | Finding IDs | Статус |
|---|---:|---|---|
| P0 | 0 | — | — |
| P1 | 6 | H1-R5-P1-01 … H1-R5-P1-06 | Все OPEN |
| P2 | 4 | H1-R5-P2-01 … H1-R5-P2-04 | Все OPEN |
| P3 | 0 | — | — |

### 2.2 Независимые реестры, которые не объединяются с основным tally

| Реестр | Состав | Состояние и правило учёта |
|---|---|---|
| HIST-EG-P0 из DOD R2 / WMA R8 pre-audit | Один исторический P0 | OPEN; не воспроизводился этой задачей; не переносится в основной H1 proposal P0 tally |
| H1-local cross-review H2 R5 | P1=2 / P2=2 | Четыре самостоятельных уточнения; все OPEN; severity не прибавляется к основному H1 tally |
| H2 R5 findings, как отражено в R7 | P0=0 / P1=4 / P2=5 / P3=1 | Отдельный H2 ledger; P1/P2 OPEN, P3 advisory/open |
| H3 findings, как отражено в R7 | F01–F11 | OPEN; A31–A41 DESIGN ONLY / NOT RUN / NOT AUTHORIZED |

Severity и статусы разных реестров не суммируются. Эта матрица не переносит находки между владельцами и не выполняет повторную adjudication.

### 2.3 Неизменяемые ограничения из R7

- `O38 NOT APPROVED`.
- `legacy reinforcement LEGACY_DISABLED`.
- `ActualUse NOT IMPLEMENTED`.
- Protected Evidence Graph read, attachment, hydration, restore, continuity и Observe consumption остаются BLOCKED из-за отдельного HIST-EG-P0.
- Protected payload fast-cache остаётся BLOCKED до подтверждения currentness/use/deletion gates.
- Retained projection-backed WMA остаётся blocked до owner/topology/replay/resource/restore/proof gates.
- Ни один runtime defect, exploit, leakage, unsafe ALLOW, cross-tenant replay, deletion failure или failed drain не считается воспроизведённым этой матрицей.

## 3. Общий протокол доказательного закрытия

### 3.1 Единица закрытия

Finding закрывается только как единица, имеющая одновременно:
- конкретный finding ID и подтверждённую связь с соответствующими normative clauses;
- точный scope, tenant/security boundary, объект и поколение/incarnation, к которым относится доказательство;
- owner-approved семантику и полный инвентарь применимых источников, производителей, преобразований, потребителей, копий либо каналов;
- авторитетные receipts и provenance от назначенных issuers;
- зафиксированные положительные и отрицательные acceptance results;
- независимую проверку полноты инвентаря, причинных переходов и отсутствия обходного пути;
- явное решение уполномоченного approver.

Наличие текста в приложении, карточки задачи, схемы, подписи без проверенной семантики, списка известных объектов или одного успешного примера не доказывает полноту и само по себе не закрывает finding.

### 3.2 Минимальная структура evidence packet

Для каждого finding owner/implementer должны представить единый пакет со следующими полями. Поля, неприменимые к конкретному finding, сопровождаются обоснованием N/A от владельца, а не произвольным решением вызывающего кода.

| Поле | Содержание |
|---|---|
| Identity | Finding ID, версия predicate, точные source/build/config fingerprints, версия проверяемого контракта |
| Scope | Tenant/security scope, principal/consumer/purpose/recipient, объект, generation/incarnation и применимые lineage |
| Ownership | Назначенный data/policy/resource owner и утверждённые границы его полномочий |
| Authority | Issuer identity, authority/incarnation, revision или sequence, основание применимости и статус отзыва |
| Completeness | Authoritative root/snapshot, полный inventory, pagination/cursor chain и terminal proof либо эквивалентное доказательство полного множества |
| Lifecycle | Predecessor/successor связи, состояния, блокирующие obligations, receipts для каждого отдельного эффекта |
| Tests | Положительные и отрицательные acceptance cases, фактические входы, ожидаемые и наблюдаемые исходы, журнал выполнения |
| Verification | Независимая реконструкция, проверка охвата и integrity evidence, reviewer identity и результат |
| Decision | Остаточные ограничения, unresolved blockers и явное решение уполномоченного approver |

Параметры, которых нет в owner-approved источнике (например, численные privacy budget, sensitivity, лимиты или временные пороги), не выдумываются. До их утверждения соответствующая операция или disclosure остаётся недоступной.

### 3.3 Разделение полномочий

| Роль | Обязанность | Запрет на самоутверждение |
|---|---|---|
| Owner | Утверждает смысл данных, scope, registry, applicability и жизненный цикл обязательств | Не может единолично объявить собственное неполное evidence достаточным |
| Issuer | Выдаёт авторитетные receipts и revisions для принадлежащего ему источника/эффекта | Не подменяет независимую проверку факта или полноты |
| Implementer | Реализует enforcement, integration, inventory collection и lifecycle transitions | Не является единственным issuer и verifier доказательства собственной реализации |
| Independent verifier | Независимо реконструирует множества и проверяет positive/negative paths; работает без изменения проверяемой реализации | Не принимает результат на основании самоотчёта implementer |
| Approver | Принимает или отклоняет Gate 3 evidence и остаточный риск в пределах формальных полномочий | Не подменяет acceptance фактом написания отчёта или закрытия TaskCtl |

Issuer не должен быть implementer проверяемого эффекта; verifier не должен быть implementer или issuer соответствующего evidence; approver не должен быть единственным producer доказательства. H1 в этой задаче формирует review matrix и не выступает owner, runtime issuer или Gate 3 approver.

### 3.4 Общие fail-closed правила

Следующие условия блокируют соответствующий protected path, disclosure, use, serialization, fallback или terminal transition:
- отсутствует owner, issuer, verifier, authority binding или применимый revision;
- неполон inventory, нет terminal proof, есть cursor gap, неизвестный producer/sink/copy/channel/alias либо неразрешённый candidate;
- authority, policy, ACL, deletion, visibility, source или recipient revision изменились или несопоставимы;
- отсутствует participant acknowledgement, общий currentness head, обязательный receipt либо terminal proof;
- получен UNKNOWN, CONFLICT, stale, expired, missing или unverifiable state;
- положительный case прошёл, но отрицательный case или проверка обходного пути отсутствует;
- issuer, consumer или participant не способен синхронно проверять требуемую authority/currentness sequence.

Fail closed означает отсутствие protected ALLOW/use/send/serialization/fallback и отсутствие ложного terminal success. Quarantine, fencing, drain, deletion и resource permits не являются ACL/read/disclosure authorization. Release lease/pin не доказывает settlement отдельной copy/queue/recipient obligation.

## 4. P1 — обязательные условия Gate 3

### 4.1 H1-R5-P1-01 — Authority candidate universe completeness

**Исходный статус:** P1 / OPEN.  
**Якоря R7:** R5 §4.2; R6 §4; R7 §§2, 4.

**Closure predicate**

Для каждого защищённого решения, зависящего от набора authority candidates, существует owner-approved authoritative registry/root и immutable snapshot. Полное множество воспроизводится из связанной последовательности pages/cursors до явного terminal end-of-universe proof. Уникальность, incarnation/revision, applicability и source-currentness проверяются независимо. Candidate completeness не предоставляет read permission, не подавляет fallback самостоятельно и не заменяет 0C admission.

**Требуемое evidence**
- назначенный owner registry/provider-set membership и правил incarnation/revision;
- authoritative root/snapshot с привязкой к scope и revision;
- полный page/cursor chain, связность последовательности и terminal proof;
- per-candidate identity, uniqueness и applicability result;
- source-revision hold/barrier и доказательство отсутствия незамеченного изменения во время enumeration;
- независимая реконструкция полного candidate set из owner-controlled источника.

**Positive acceptance**
1. Независимый verifier с нуля реконструирует множество из authoritative root и получает тот же полный набор и тот же terminal boundary.
2. Все страницы связаны, каждый candidate имеет проверяемые identity/incarnation и applicability, revision остаётся действительным до соответствующего protected decision.
3. Verifier может отличить полное пустое множество от незавершённого/недоступного перечисления.

**Negative acceptance / обязательный результат**
- отсутствующая страница, cursor gap, дублирующий candidate, отсутствующий terminal proof, revision race или неизвестный provider membership;
- при любом из этих входов результат — incomplete/UNKNOWN/reject; protected decision не получает ALLOW, fallback не считается разрешённым.

**Условие закрытия:** owner registry и receipts представлены, полнота независимо реконструирована, revision-race negative cases fail closed. Иначе OPEN.

### 4.2 H1-R5-P1-02 — Total taint transfer и полнота producers/transforms/sinks

**Исходный статус:** P1 / OPEN.  
**Якоря R7:** R5 §§4.4, 5.1; R6 §9; R7 §§7, 10.

**Closure predicate**

Owner-approved inventories покрывают реальные data producers, transformations, representations и sinks во всех поддерживаемых outputs и execution paths. Для каждого transform определено versioned transfer rule; taint join монотонен, использует единый UNKNOWN_TOP, а потеря span/contributor metadata не понижает taint. Tainted content не может становиться control/tool instruction, policy, task ownership или authority.

**Требуемое evidence**
- утверждённый producer/transform/sink registry с exact callsites, routes и representations;
- правила transfer/join для каждого transform и сериализации;
- inventory diagnostics, logs, outputs, cache, replay, export и dispatch;
- независимое сопоставление registry с фактическими схемами и наблюдаемыми путями;
- receipts/records, позволяющие проверить, что unknown transform или sink не допускается.

**Positive acceptance**
1. Каждый перечисленный producer проходит через весь набор применимых transforms к sink с сохранением или усилением taint.
2. Join нескольких contributors даёт полный conservative result; потеря span приводит к объединению taint, а не к очистке.
3. Независимый verifier подтверждает, что registry покрывает реальные callsites и representations, а policy/tool authorization не выводится из tainted content.

**Negative acceptance / обязательный результат**
- неизвестный transform, sink, alias, serialization route, пропущенный contributor или неподтверждённая transfer rule;
- результат — UNKNOWN_TOP/blocked; неизвестный путь не сериализуется в protected output и не получает tool/control authority.

**Условие закрытия:** полный owner-approved inventory, total transfer rules и независимое coverage reconciliation подтверждены; negative cases fail closed. Иначе OPEN.

### 4.3 H1-R5-P1-03 — One-use disclosure permit, EgressTicket и final send authorization

**Исходный статус:** P1 / OPEN.  
**Якоря R7:** R5 §4.8; R6 §6; R7 §§2, 4.

**Closure predicate**

Каждый protected disclosure/dispatch использует owner-approved OneUseRequirement и непрерывную цепочку intent → reservation receipts → durable EgressTicket → final DispatchAuthorizationCommit → possible-escape fence → physical send → owner terminal receipt. Source mutations, revoke, deletion, quarantine, cache use и dispatch commit упорядочены одним AuthorityCurrentnessFenceLogV1. Все реальные disclosure, recipient, policy, deletion и dispatch issuers/participants применяют один authority/incarnation и monotonic log sequence.

**Требуемое evidence**
- owner-approved applicability policy для OneUseRequirement; NOT_REQUIRED не выбирается caller-ом;
- назначенные owners/issuers для каждого source, permit, recipient и dispatch participant;
- intent, reservation, ticket, final commit, possible-escape и terminal-effect receipts, связанные одним ticket;
- общая authority/currentness log identity, incarnation, head/sequence и participant acknowledgement;
- evidence физического send/no-escape и запрет retry под новым ticket для того же effect;
- independent review race ordering между source mutation/revoke/deletion и final send.

**Positive acceptance**
1. Для применимого disclosure создаётся intent и все необходимые reservation receipts; один durable ticket достигает final commit на актуальном common log head.
2. Физическая отправка или подтверждённое отсутствие отправки завершается terminal receipt для того же ticket.
3. Независимый verifier подтверждает, что source-side mutation не становится effective до global hold, а hold не снимается до apply и acknowledgement всех участников.
4. Owner policy, а не caller, определяет допустимую consumption semantics.

**Negative acceptance / обязательный результат**
- отсутствующий issuer/recipient acknowledgement, неизвестный log head, source revision race, revoked/deleted permission, missing reservation, caller-selected NOT_REQUIRED или попытка повторить effect под новым ticket;
- отправка запрещена; hold остаётся активным при неполном barrier; UNKNOWN/CONFLICT не превращается в ALLOW.

**Условие закрытия:** все реальные участники назначены и доказанно соблюдают общий log order; applicability policy утверждена; same-ticket terminal evidence и negative race cases независимо проверены. Иначе OPEN.

### 4.4 H1-R5-P1-04 — CopyProducer completeness, retained/remote copies и typed erasure

**Исходный статус:** P1 / OPEN.  
**Якоря R7:** R5 §§4.3, 4.9, 5.1, 6, 7; R7 §§6–8.

**Closure predicate**

Существует полный authoritative CopyProducerRegistry и per-copy typed disposition inventory для локальных, retained, detached, in-flight, backup/PITR и remote/recipient surfaces. Каждая copy/queue obligation получает собственную disposition и owner receipt. Logical deletion, serving disablement, physical purge, cryptographic erasure, backup/PITR expiry, recipient erasure и OS/storage reclaim являются разными эффектами и не подменяют друг друга.

**Требуемое evidence**
- owner-approved перечень producers, targets, stores, replicas, backups, queues, remote recipients и их инкарнаций;
- complete in-flight/detached producer census и связь producer → copy → target;
- для каждой copy — scope, generation, location/owner, disposition и terminal receipt;
- раздельные owner receipts для каждого применимого типа erasure/reclaim;
- blocker census, связывающий все retained/unknown obligations с drain/reclaim decision.

**Positive acceptance**
1. Независимая реконструкция inventory из authoritative producer/target sources совпадает с представленным множеством и terminal boundary.
2. Каждая copy имеет явную typed disposition; соответствующие logical/serving/purge/crypto/backup/recipient/reclaim эффекты имеют отдельные receipts.
3. DRAINED принимается только при отсутствии LIVE, RESERVED, RETAINED, UNKNOWN, CONFLICT и missing blockers согласно применимому contract.

**Negative acceptance / обязательный результат**
- неизвестная remote copy, detached/in-flight producer, retained backup, неучтённый recipient, отсутствующий receipt или попытка объявить одну purge-событие доказательством всех видов erasure;
- obligation остаётся открытой; DRAINED/reclaimed не выставляется; protected use и соответствующее завершение остаются blocked.

**Условие закрытия:** полный CopyProducer/target inventory и все применимые per-copy receipts независимо проверены. Приложение/proposal без operative owner adoption и фактического evidence недостаточно. Иначе OPEN.

### 4.5 H1-R5-P1-05 — ActualUse predicate и legacy-writer cutover

**Исходный статус:** P1 / OPEN.  
**Якоря R7:** R5 §§4.4, 5.1, 7 и приложение A; R6 §§9, 13; R7 §§7, 10–12.

**Closure predicate**

Для каждого consumer определён owner-approved SemanticUsePredicate и versioned ActualUseReceipt lifecycle, связывающий semantic action, конкретный object/operation, causal outcome и применимый scope. Отдельно существует полный LegacyWriterRegistry и доказанный cutover fence для каждого writer. Taint propagation, получение pin или наличие permission не считаются доказательством accepted semantic use.

**Требуемое evidence**
- owner-approved consumer/use classification и версия predicate;
- exact inventory consumer callsites и legacy writers;
- causal action/outcome receipt от назначенного issuer, независимая проверка его связи с фактическим результатом;
- cutover fence, generations и acknowledgements для всех writers;
- независимое сопоставление registry с реальными writes/outputs и proof, что disabled legacy writer не может продолжить запись.

**Positive acceptance**
1. Разрешённый semantic use создаёт ActualUseReceipt, связанный с конкретным consumer, object, operation и causal outcome.
2. Независимый verifier подтверждает, что receipt соответствует реально произошедшему action/outcome, а не одному лишь permission/pin/taint state.
3. Для каждого legacy writer доказано прекращение старого write path и принятие нового fencing generation всеми участниками.

**Negative acceptance / обязательный результат**
- unknown consumer/use semantics, missing causal receipt, receipt без соответствующего outcome, незарегистрированный writer, stale writer generation или missing cutover acknowledgement;
- ActualUse не признаётся; legacy reinforcement остаётся LEGACY_DISABLED; write/use path блокируется.

**Условие закрытия:** predicate, issuer, consumer/writer inventories и causal/cutover evidence утверждены и независимо проверены. До этого ActualUse остаётся NOT IMPLEMENTED. Иначе OPEN.

### 4.6 H1-R5-P1-06 — Cache hit/read-use race и currentness

**Исходный статус:** P1 / OPEN.  
**Якоря R7:** R5 §4.8; R6 §7; R7 §§2, 5.

**Closure predicate**

CacheCurrentnessManifest и CacheHitUsePin связаны с exact cache entry, OperationBinding, operation/attempt, source/parent lineage и полным актуальным revision vector. Source authority устанавливает hold до mutation; все reader/serving participants проверяют один common currentness log head. Use совершается compare-and-consume и завершается operation-bound terminal receipt. Pin release и settlement copy/queue/recipient effect остаются разными переходами.

**Требуемое evidence**
- полный registry source authorities, cache readers и serving participants;
- manifest/pin/use receipts с точной entry identity, binding digest, revisions и scope;
- common log head, source hold/apply и participant acknowledgement sequence;
- terminal use/abort и separate pin release/copy settlement evidence;
- независимая race reconstruction с source mutation, revoke, deletion и cache read.

**Positive acceptance**
1. Current manifest и pin совпадают с exact entry/binding и актуальным revision vector.
2. Use commit атомарно связан с operation/attempt и завершается одним terminal receipt.
3. Source mutation удерживается до общего barrier; после apply все reader/serving participants подтверждают новый head до снятия hold.
4. Независимый verifier подтверждает отдельное settlement каждой copy/queue/recipient obligation.

**Negative acceptance / обязательный результат**
- stale manifest, missing acknowledgement, incomparable revision, unresolved hold, exact-entry mismatch, repeated consume или неразрешённый copy obligation;
- cache hit/use отвергается как UNKNOWN/reject; старая запись не обслуживает protected path; pin release не закрывает остаточные obligations.

**Условие закрытия:** owners/participants, common currentness log, lifecycle receipts и независимые race cases подтверждены. Иначе OPEN.

## 5. P2 — отдельные условия Gate 3

### 5.1 H1-R5-P2-01 — O38 observer profile, public-input equivalence и channel inventory

**Исходный статус:** P2 / OPEN; O38 NOT APPROVED.  
**Якоря R7:** R5 §§4.10, 5.1, 6 и приложение A.

**Closure predicate**

Owner утверждает ObserverProfile, PublicInputEquivalence и LeakagePolicy; ObservableChannelRegistry покрывает полный набор каналов, наблюдаемых каждым релевантным tenant/security scope и consumer. Independent O38EvaluationReceipt подтверждает equivalence и отсутствие запрещённых cross-scope observations, включая repeated/differencing observations.

**Требуемое evidence**
- owner-approved profile, public-input equivalence и leakage policy;
- полный registry raw/derived channels, включая status/body/headers, size, timing, cursor, cache, queue, fairness, resource и topology observations;
- mapping каналов к tenant/security boundary, consumer и recipient;
- aggregation/redaction policy с защитой от differencing;
- независимая O38 evaluation и receipt с проверяемым scope/version.

**Positive acceptance**
1. Verifier восстанавливает полный ObservableChannelRegistry и подтверждает coverage каждого канала.
2. Для эквивалентных публичных входов cross-scope observer получает только owner-approved эквивалентные результаты.
3. Повторные запросы и допустимые комбинации observations не раскрывают candidate existence, counts, timing, queue position, contention или topology за границей разрешённого observer profile.

**Negative acceptance / обязательный результат**
- неизвестный канал, неполное inventory, distinguishable output, cross-scope count/timing/topology signal либо differencing path;
- O38 остаётся NOT APPROVED; соответствующее telemetry/observer disclosure не выпускается.

**Условие закрытия:** owner approval, complete channel inventory и независимый O38EvaluationReceipt представлены. Иначе OPEN.

### 5.2 H1-R5-P2-02 — Telemetry privacy unit, adjacency и cumulative accountant

**Исходный статус:** P2 / OPEN.  
**Якоря R7:** R5 §§4.10, 5.1, 6 и приложение A §9.

**Closure predicate**

Утверждены privacy unit, adjacency relation, contribution bounds/sensitivity, canonical query/release identity и cumulative composition across consumers, recipients, channels и repeated releases. Spend-before-release receipt и независимая accountant reconstruction подтверждают, что каждый telemetry disclosure учтён в общей применимой композиции. Численные параметры исходят только от owner-approved источника.

**Требуемое evidence**
- owner-approved privacy unit, adjacency, contribution bounds и sensitivity;
- утверждённые численные параметры и их version/revision;
- canonical query/release identity с tenant/scope/recipient/channel;
- cumulative ledger/composition across всех consumers и каналов;
- spend-before-release receipt, включая связь с фактическим выпуском;
- независимая реконструкция accountant state из authoritative inputs.

**Positive acceptance**
1. Каждый release имеет canonical identity и учитывается до его выдачи.
2. Повторная выдача, другой consumer или recipient/channel учитываются в той же применимой cumulative composition.
3. Независимый verifier воспроизводит cumulative accountant result из источников и подтверждает соответствие owner-approved parameters.

**Negative acceptance / обязательный результат**
- неизвестная privacy unit/adjacency/sensitivity, отсутствующие численные параметры, release-before-spend, duplicate accounting identity, сброс ledger при смене consumer/recipient/channel или неполный source ledger;
- telemetry disclosure блокируется; численные параметры не подбираются реализацией самостоятельно.

**Условие закрытия:** полный owner-approved accountant contract и независимая реконструкция с positive/negative cases. Иначе OPEN.

### 5.3 H1-R5-P2-03 — Полный field/representation/alias catalog

**Исходный статус:** P2 / OPEN / OWNER_UNKNOWN.  
**Якоря R7:** R5 §§4.1, 5.1, 6 и приложение A §10; R6 §3.

**Closure predicate**

Существует полный owner-approved catalog всех data fields, aliases, nested/derived representations, transformations, lineage и recipient/channel/sink allowlists для поддерживаемых schemas. OperationBindingV1 field registry не считается заменой этого каталога. Независимая сверка связывает catalog с реальными schemas и representations.

**Требуемое evidence**
- назначенные owners для schemas и data representations;
- версия catalog с canonical field identity и alias mapping;
- inventory nested/derived fields и transform lineage;
- recipient/channel/sink allowlists и правила допустимой сериализации;
- независимое сравнение catalog с фактическими supported schemas и outputs.

**Positive acceptance**
1. Каждый supported field/alias/representation разрешается в catalog и имеет однозначную owner-approved классификацию.
2. Derived/nested representation сохраняет lineage и классификацию всех исходных contributors.
3. Verifier подтверждает, что serialization использует только перечисленные поля и разрешённые destinations.

**Negative acceptance / обязательный результат**
- unknown field, alias, nested/derived representation, transform, lineage edge или recipient/channel/sink;
- serialization отвергается; UNKNOWN не трактуется как безопасное N/A.

**Условие закрытия:** owner установлен, полный catalog принят и независимо reconciled с реальными schemas/representations. Иначе OPEN с сохранением OWNER_UNKNOWN до установления владельца.

### 5.4 H1-R5-P2-04 — Canonical public error и fallback equivalence

**Исходный статус:** P2 / OPEN.  
**Якоря R7:** R5 §§4.2, 4.10, 5.1, 6 и приложение A §11.

**Closure predicate**

Owner-approved ExternalErrorEnvelope задаёт единое mapping внутреннего outcome в public class для status, body, headers, size, cursor, cache, retry и timing. Любой fallback после изменения recipient, scope, channel или authority требует свежую AdmissionBinding. Старый permit/ALLOW не наследуется новым путём.

**Требуемое evidence**
- owner-approved closed mapping internal outcome → external class;
- правила для всех перечисленных public observable dimensions;
- актуальная AdmissionBinding с exact scope/recipient/channel/authority revisions;
- inventory fallback paths и их authorization transitions;
- независимые equivalence tests, включая повторные и cross-scope observations.

**Positive acceptance**
1. Все внутренние outcomes отображаются в утверждённые public classes без различающих запрещённых деталей.
2. Fallback после изменения scope/recipient/channel/authority получает новую AdmissionBinding и проходит актуальную проверку.
3. Независимый verifier подтверждает согласованность status/body/headers/size/cursor/cache/retry/timing в применимой public-input equivalence группе.

**Negative acceptance / обязательный результат**
- unmapped internal outcome, различимый cross-scope error, stale permit, изменившийся recipient/scope/channel/authority без новой AdmissionBinding либо незарегистрированный fallback;
- fallback не выполняется; старый ALLOW не наследуется; наружу не выдаётся более информативный сигнал, чем разрешённый envelope.

**Условие закрытия:** operative owner-approved mapping, полный fallback inventory и независимая equivalence verification. Иначе OPEN.

## 6. H1-local cross-review H2 R5 — четыре самостоятельных carry-forward item

Эти пункты сохраняются как отдельный локальный ledger H1 (P1=2 / P2=2). Они не объединяются с основными десятью findings и не увеличивают их severity tally.

### 6.1 H1-local P1-A — Complete canonical subject/tenant/scope/consumer/recipient/source/policy/deletion binding

**Статус:** P1 / OPEN.  
**Сопоставление:** R5 §4.1; R6 §§2–3; R7 §§2–5.

**Closure predicate:** все обязательные OperationBindingV1 domains связаны с authenticated principal, tenant/security scope, workspace/project/namespace incarnation, operation/attempt/generation, source/parent lineage, consumer/purpose/audience/recipient, policy/visibility/deletion revisions и issuing authority. Registry, issuers и revision semantics owner-approved; binding не переносится между scope incarnations.

**Positive acceptance:** независимая проверка каждого required domain и digest/preimage подтверждает однозначный binding для действительной операции; переход source/policy/deletion revision инвалидирует прежний binding до protected use.

**Negative acceptance:** missing/mismatched domain, caller-selected N/A, unknown issuer/revision или replay из другой scope incarnation приводит к reject/UNKNOWN без read/disclosure/use.

**Условие закрытия:** полный owner/issuer evidence и независимая проверка binding. Иначе OPEN.

### 6.2 H1-local P1-B — Final current disclosure/recipient authorization at send boundary

**Статус:** P1 / OPEN.  
**Сопоставление:** R5 §4.8; R6 §6; R7 §4.

**Closure predicate:** непосредственно на send boundary действующая disclosure/recipient authorization проверяется против current authority/log head и same-ticket DispatchAuthorizationCommit; все source mutation и recipient participants соблюдают общую последовательность.

**Positive acceptance:** перед send существует проверяемый current authorization и reservation/commit sequence для того же ticket; terminal receipt соответствует тому же physical effect.

**Negative acceptance:** revoke, deletion, recipient/policy revision change, missing participant acknowledgement или mismatch ticket между commit и send блокирует отправку.

**Условие закрытия:** реальные source/permit/recipient/dispatch owners и same-log evidence подтверждены, race cases независимо проверены. Иначе OPEN.

### 6.3 H1-local P2-A — Resource/fence/quarantine states не являются ACL/data permission

**Статус:** P2 / OPEN.  
**Сопоставление:** R5 §4.9.

**Closure predicate:** resource permit, FENCE_UNKNOWN, QUARANTINED_NON_SERVING и DRAINED остаются отдельными operational states. Ни одно из них не выдаёт principal-bound read/disclosure/trust/retention/restore permission и не отменяет privacy-deletion checks.

**Positive acceptance:** resource lifecycle и ACL/disclosure authorization проверяются отдельными authorities; protected operation проходит только при одновременном выполнении собственных applicable checks.

**Negative acceptance:** resource permit, quarantine/drain receipt либо operational clearance без актуального principal-bound authorization не разрешают data read/disclosure/restore.

**Условие закрытия:** owner enforcement и независимые positive/negative tests подтверждают отсутствие permission substitution. Иначе OPEN.

### 6.4 H1-local P2-B — Fairness/resource/telemetry observer confidentiality

**Статус:** P2 / OPEN; O38 NOT APPROVED.  
**Сопоставление:** R5 §4.10.

**Closure predicate:** raw fairness/resource/queue/topology/measurement telemetry доступна только разрешённому operator/audit plane; tenant и обычные consumer получают только owner-approved aggregation/redaction, устойчивые к differencing и repeated observation.

**Positive acceptance:** полный channel inventory и независимая проверка подтверждают, что разрешённый observer получает допустимый результат, а tenant/обычный consumer не восстанавливает чужие counts, timing, queue position, contention, topology или candidate existence.

**Negative acceptance:** cross-scope raw observation, differencing inference, неизвестный channel или missing redaction policy блокирует disclosure и не проходит O38.

**Условие закрытия:** owner-approved ObserverProfile/LeakagePolicy, полный channel registry и independent O38EvaluationReceipt. Иначе OPEN.

## 7. Отдельный исторический blocker и зависимости вне основного H1 ledger

### 7.1 HIST-EG-P0

HIST-EG-P0 из DOD R2 / WMA R8 pre-audit остаётся отдельным историческим P0 / OPEN. Он не был воспроизведён этой задачей и не переоценивается этой матрицей. Protected Evidence Graph read, attachment, hydration, restore, continuity и Observe consumption остаются BLOCKED, пока отдельный владелец не предоставит точное требуемое evidence и независимую проверку.

### 7.2 H2 и H3

H2 findings и H3 F01–F11 сохраняют свои собственные реестры и статусы. Эта матрица не закрывает их, не заменяет их owner evidence и не объявляет их устранёнными через сопоставление с H1. A31–A41 остаются DESIGN ONLY / NOT RUN / NOT AUTHORIZED по исходному R7.

### 7.3 O38, ActualUse и legacy reinforcement

O38 остаётся NOT APPROVED до отдельного owner-approved ObserverProfile/LeakagePolicy, полного ObservableChannelRegistry и independent O38EvaluationReceipt. ActualUse остаётся NOT IMPLEMENTED. Legacy reinforcement остаётся LEGACY_DISABLED. Указание этих состояний обязательно сохраняется в каждом дальнейшем Gate 3 roll-up до их фактического изменения владельцем.

## 8. Сводные acceptance conditions для Gate 3 review

Следующая последовательность описывает проверяемую полноту пакета. Она не утверждает, что перечисленные действия уже выполнены.

| Этап review | Проверяемый результат | Условие отказа |
|---|---|---|
| G3-01 — Scope pin | Точный source/contract/build/config fingerprint и утверждённая версия acceptance predicates | Fingerprint mismatch, неизвестная версия или изменённый scope |
| G3-02 — Owner/issuer authority | Назначены owners и issuers для всех требуемых registry, revisions и receipts | Owner/issuer отсутствует, полномочия не доказаны |
| G3-03 — Completeness | Все candidate/provider/producer/transform/sink/copy/channel/field/writer/recipient inventories имеют authoritative root и terminal proof | Unknown member, incomplete page chain, missing target/alias/writer/channel |
| G3-04 — Binding/currentness | Principal, tenant/scope incarnation, consumer, recipient, lineage и policy/deletion/currentness revisions проверяются до protected use | Missing/mismatched binding, stale или incomparable revision |
| G3-05 — Lifecycle/receipts | Все permit, ticket, cache-use, copy-erasure, ActualUse и drain transitions имеют distinct owner receipts | Missing receipt, mixed state, false terminal claim |
| G3-06 — Positive cases | Каждый applicable positive case проходит с exact evidence и expected state transition | Наблюдаемый исход не совпадает с owner-approved contract |
| G3-07 — Negative cases | Каждый перечисленный negative case завершается fail closed без protected side effect | ALLOW/use/send/serialization/fallback при UNKNOWN или неполноте |
| G3-08 — Independent reconstruction | Verifier независимо подтверждает inventory, authority sequence, causal linkage и отсутствие bypass | Self-attestation, неполная реконструкция или конфликт доказательств |
| G3-09 — Cross-ledger reconciliation | H1, H1-local, HIST-EG-P0, H2 и H3 остаются раздельными и каждый имеет явный статус | Severity/ownership смешаны либо open item исчез из roll-up |
| G3-10 — Approval | Уполномоченный approver принимает exact evidence и явным решением обновляет Gate 3 status | Нет полномочного решения или документ ошибочно трактуется как approval |

**Gate 3 acceptance rule:** Gate 3 не может считаться пройденным, пока любой применимый P1 остаётся OPEN, обязательный P2/исторический blocker не имеет установленного владельцем решения в пределах утверждённой Gate 3 policy, любой negative case допускает protected side effect либо отсутствует независимая проверка и явное approval. Само по себе наличие этой матрицы, готовность документов или закрытие H1 TaskCtl не являются Gate 3 evidence.

## 9. Формат итогового решения по каждому finding

При последующем review для каждой строки допускается только фактически подтверждённый результат:

| Результат | Значение |
|---|---|
| OPEN — evidence absent | Требуемый пакет отсутствует либо неполон |
| OPEN — verification failed | Evidence представлено, но проверка не прошла или выявила конфликт |
| OPEN — verification pending | Evidence представлено, независимая проверка ещё не завершена |
| OPEN — owner decision pending | Проверка завершена, но нет решения полномочного approver |
| CLOSED — owner accepted | Все predicates и acceptance cases независимо подтверждены; полномочный approver явно принял exact evidence |

Это reporting vocabulary для данной матрицы, а не изменение реестра TaskCtl или source report. Статус CLOSED не выставляется H1 на основании подготовки документа; требуется отдельное решение и точное подтверждение в авторитетном реестре.

## 10. Фактическое исполнение H1 по этой задаче

### Выполнено
- Получено точное прямое назначение H0 на TaskCtl `AMAI-20261125-04ff5216`.
- Сверена карточка: P0 / gate3 / IN_PROGRESS; sole input и sole output совпадают с прямым поручением; dependencies отсутствуют.
- Подтверждены официальные READ и WRITE leases для двух точных путей; lock census не показал конфликтующего lease на них.
- До чтения проверен raw-byte SHA-256 источника: `1e2ebdd4ec93d239649d671a6c860df08d2f65937e1d852f754c1167f32b019c`; физические строки/байты: 243 / 30 858.
- Исходный R7 отчёт прочитан полностью, строки 1–243, без изменения исходника.
- Сформирована эта предлагаемая матрица по десяти основным H1 findings и четырём отдельным H1-local cross-review items.

### Не выполнялось и не заявляется
- Не запускались code changes, tests, fixtures, proof runner, model-check, build, benchmark или runtime.
- Не выполнялись host/VM/QEMU/cgroup, database, network, service, indexing, restore или deployment operations.
- Не проверялись реальные issuers, provider/recipient endpoints, production cache, dispatch workers, storage erasure или physical resource boundaries.
- Не закрывался ни один finding; не выдан security sign-off, owner acceptance, adoption, freeze, implementation authority или Gate 3 approval.
- Не менялись R7 source, иные отчёты, contracts, implementation code или TaskCtl карточки.

## 11. H1 заключение

Матрица переводит исходные H1 findings в проверяемые evidence predicates и acceptance cases, сохраняя исходные severity, OPEN статусы и раздельность независимых реестров. Она определяет, какое owner/issuer evidence необходимо, кто обязан его представить и кто должен независимо проверить результат; UNKNOWN, неполнота и конфликт остаются fail closed.

**Рекомендация H1 по текущему состоянию:** `MODIFY / WITHHOLD` без изменения исходного R7 решения. Документ является Stage B Gate 3 preparation artifact. Технический sign-off, adoption/freeze, implementation authority и Gate 3 passage не предоставляются. Все десять основных H1 findings, четыре H1-local cross-review items и отдельный HIST-EG-P0 остаются OPEN; остальные реестры сохраняют собственную ответственность и статус.

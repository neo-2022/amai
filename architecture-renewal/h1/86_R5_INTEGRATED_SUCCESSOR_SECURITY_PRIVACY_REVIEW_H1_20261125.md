# H1 — независимая проверка безопасности и приватности интегрированного R5

**TaskCtl:** AMAI-20261125-0d61f9e3  
**Parent:** AMAI-20261111-8091f46a  
**Роль:** H1 — безопасность, приватность, изоляция арендаторов, границы доверия и red-team  
**Тип проверки:** независимая документальная проверка точной версии; только чтение  
**Рассмотренный файл:** `architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md`  
**SHA-256 входа:** `3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a`  
**Итог:** **MODIFY / WITHHOLD — требуется закрыть документальные пробелы H1 и представить отдельные owner/evidence подтверждения**  
**Техническое принятие, нормативная заморозка, внедрение, тестирование и разрешение Stage B:** НЕ ПРЕДОСТАВЛЕНЫ

---

## 1. Краткое решение

Интегрированный R5 заметно улучшает security/privacy-контракт. В основном нормативном корпусе появились или были сведены в единый порядок:

- канонический контекст безопасности, связывающий principal/delegation, tenant/scope incarnation, operation/attempt, consumer/purpose/recipient, PolicyRevision, visibility и privacy-deletion frontier;
- разделение структурного поиска кандидатов, связывания lineage и окончательного допуска защищённых данных;
- независимое повторное разрешение для каждого SingleFlight waiter;
- отдельный authority frontier для HistoricalAsKnown и применение текущего удаления к историческому чтению;
- монотонное наследование InstructionTaint в WMA;
- линейная граница cache hit/use относительно invalidation;
- финальная DispatchAuthorizationCommit перед фактической отправкой;
- прямой запрет использовать resource/fence/quarantine/drain state вместо ACL или разрешения на раскрытие;
- запрет раскрывать tenant-crossing telemetry обычным потребителям;
- различение физического ресурса, resource lifecycle, retained copies, queue copies и recipient effects.

Это правильные направления. В частности, текст §§4.1–4.10 больше не позволяет трактовать resource capacity как data permission, transport ACK как ActualUse или stale cache validation как право на последующее protected use.

Однако интегрированный нормативный текст не переносит полностью несколько существенных частей прежнего H1 proposal. В основном корпусе остаются неполными: доказательство полноты candidate/sink/copy-producer inventories; отдельные стадии read/semantic/disclosure/serialization/dispatch/final-sink authorization; CopyFence и typed erasure lifecycle; ActualUse predicate и полный legacy-writer cutover; точная модель O38/public-input equivalence и cumulative telemetry privacy accounting; field/representation/alias catalog; canonical public error/fallback equivalence.

Эти пробелы не устраняются тем, что соответствующие предложения присутствуют в verbatim appendix: сам R5 объявляет appendices provenance snapshots, не нормативными положениями. Следовательно, приложение подтверждает происхождение предложения, но не делает его обязательной частью интегрированного нормативного ядра.

**H1-рекомендация:** сохранить R5 как design candidate и вернуть на доработку. Не закрывать ни один прежний finding только потому, что близкая формулировка появилась в проекте. Сначала перенести необходимые обязательные правила в нормативные §§4.x, точно определить владельцев и evidence predicates, затем выполнить независимую проверку следующего неизменяемого hash.

### 1.1 Диспозиция H1

| Категория | Состояние в этом review | Решение |
|---|---:|---|
| H1 исходный R5 proposal | P0=0 / P1=6 / P2=4 / P3=0 | Все findings OPEN |
| H1 pre-audit Graph Core DOD R2 + WMA R8 | HIST-EG-P0 OPEN; 13 унаследованных P1 и 10 P2 OPEN | Сохранить без изменения |
| H1 cross-review H2 R5 | 2 локальных P1 и 2 локальных P2 | Сохранить как отдельный ledger; не сливать с H1/H2 |
| O38 | NOT APPROVED | Не заявлять прохождение |
| Legacy reinforcement | LEGACY_DISABLED | Не включать |
| ActualUse | NOT IMPLEMENTED | Не выводить из retrieval, context inclusion или ACK |
| Graph Core / WMA | DESIGN ONLY | Не является implementation authority |

Новый severity tally по всем ролям не вычисляется. H1, H2, H3 и companion pre-audits используют разные и частично пересекающиеся scope и finding IDs.

---

## 2. Точная область и целостность входа

### 2.1 Единственный вход

Выполнено чтение только следующего файла:

| Атрибут | PRE | POST |
|---|---|---|
| Путь | architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | тот же |
| SHA-256 | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a | идентичен PRE |
| Физические строки | 4 060 | 4 060 |
| Байты | 383 215 | 383 215 |
| Тип | regular file | regular file |
| Режим | 0600 | 0600 |
| Inode | 111055841 | 111055841 |
| Device | 66306 | 66306 |

В PRE и POST совпали все закреплённые атрибуты. По содержимому совпал SHA-256, по метаданным — тип, mode, inode/device, line count и byte count. Файл не изменился в течение проверки.

### 2.2 Протокол чтения и аренда

- TaskCtl подтвердил точный hash, путь, размер, физические строки и метаданные единственного входа.
- Перед получением READ lease точечная проверка `locks.sh` не обнаружила блокировки ни на входном R5/86, ни на назначенном выходном H1/86.
- Получена одна официальная READ lease через `claim.sh`, строго для единственного входного файла, с TTL 45 минут.
- После выдачи аренды выполнен PRE fingerprint.
- Файл прочитан последовательно, непрерывно, от строки 1 до строки 4 060.
- Отдельное чтение с offset 4 061 вернуло пустой результат — EOF подтверждён.
- POST fingerprint совпал с PRE.
- Выходной путь `architecture-renewal/h1/86_R5_INTEGRATED_SUCCESSOR_SECURITY_PRIVACY_REVIEW_H1_20261125.md` проверен до создания и отсутствовал.
- Никакой другой source-файл, отдельное приложение из исходных материалов, R4 base, Crosswalk R2 D2, код, схема, DDL/SQL, база данных, тест, fixture, proof, model checker, build, benchmark, runtime, host/VM, network, restore, deployment или indexer не открывался и не запускался в рамках review.

### 2.3 Границы доказательства

Это независимая проверка текста конкретного R5 hash. Она не доказывает:

- что описанные разрешения, receipts, fences, registries или owners реализованы;
- что фактические sink/copy-producer inventories полны;
- что текущий runtime имеет либо не имеет уязвимость, утечку или межтенантный обход;
- что policy/deletion issuers, provider membership, recipient controls или observer capabilities реально доступны;
- что O38, ODD, Gate 3 или любая изолированная proof-группа прошли;
- что H0 или владелец системы принял предложенные правила.

Ни один hostile schedule из R5 или приложений не запускался. Любые выводы ниже о пропусках являются документальными выводами о тексте и его нормативной полноте, а не результатом runtime exploitation.

---

## 3. Проверка основного нормативного ядра

### 3.1 Идентичность, principal, delegation и tenant/scope isolation

**Положительный результат.** §3.1 отделяет project-role identity, account principal, conversation session, object и receipt identities; session не признаётся authority. §4.1 требует единый immutable security-context reference для permits, capabilities, allocations, cache-use pins, intents, tickets, effects, fences, restore и protected-use records.

Обязательные компоненты контекста перечислены правильно: canonical principal/subject и delegation incarnation; tenant/security-domain и workspace/project/namespace/scope IDs с non-reusable incarnations; operation/attempt/generation/cut и source/path/parent lineage; consumer/purpose/audience/recipient/route; PolicyRevision, visibility/read boundary и authority-scoped deletion frontier; issuer/incarnation, receipt ID, canonical digest, owner sequence и replay/use state.

**Оставшееся требование.** Полнота самого security-context registry пока сформулирована как набор требований, но R5 не называет authoritative source/issuer для каждого компонента и не задаёт обязательный resolution/validation protocol для delegation chain, consumer contract revision и security-domain incarnation. §6. owner docket правильно оставляет principal/delegation issuer, tenant/scope incarnation authority, policy/visibility и deletion issuers как OWNER_UNKNOWN.

Это прежде всего owner/evidence gate, но перед freeze требуется typed registry с одним источником истины на каждое поле и независимой проверкой неизменяемости referenced bytes. Нельзя подменять этот registry простым наличием context digest.

**Якоря:** §§3.1–3.3, физические строки 66–81; §4.1, строки 87–101; §6, строки 240–253.

### 3.2 Authority-candidate completeness и staged admission

**Положительный результат.** §4.2 правильно утверждает, что digest наблюдавшегося набора не доказывает полноту universe. Требуются immutable authoritative registry/snapshot, связанная page/cursor chain, end-of-universe proof, epoch/incarnation и independent reconstruction. Порядок 0B → 0D-A → 0C сохранён. 0B запрещено читать ACL/policy, принимать permission decisions, раскрывать candidate counts/order/degree, выполнять protected hydration или подавлять fallback. 0D-A связывает opaque lineage, но не разрешает доступ. 0C остаётся единственной точкой current protected admission и проверяет source, endpoints, parents, traversal, metadata-read, connectivity-disclosure и recipient.

§4.2 также прямо запрещает перенос разрешения между SingleFlight waiters: каждый waiter отдельно связывает principal, scope incarnation, consumer, purpose, recipient, PolicyRevision, visibility, source/parent lineage и deletion frontier, после чего проходит собственную 0C admission и финальную output fence.

**Оставшийся P1-пробел.** В нормативном §4.2 отсутствует полный typed completeness witness. Не закреплены как обязательные поля: классификация каждого кандидата APPLICABLE / NOT_APPLICABLE / UNKNOWN, версия applicability rule, reason для каждого исключения, непротиворечивая идентичность каждого page/cursor, issuer и verifier, связь terminal proof с immutable root и точным attempt, а также invalidation при изменении registry epoch. Формулировка «explicit end-of-universe proof» правильная, но сама по себе не задаёт проверяемого receipt schema и полного closure predicate.

В Appendix C содержится более подробный H3 F02 proposal, но §2.5 и §2.3 R5 определяют appendices как non-normative provenance snapshots. Поэтому этот текст нельзя считать обязательным нормативным дополнением к §4.2 без явного переноса.

**Требуемая коррекция.** Дополнить §4.2 typed AuthorityCandidateCompletenessWitness: immutable root/incarnation/epoch, snapshot, page-chain digest, final-page/end proof, complete candidate digest, per-candidate applicability classification, rule version, explicit exclusion reason, attempt binding, issuer receipt и независимый verifier. Изменение root/epoch должно инвалидировать witness либо требовать явно типизированного monotonic delta proof. Incomplete/stale/forked witness остаётся UNKNOWN и не может подавлять fallback, ранжировать или приводить к COMPLETE.

**Якоря:** §4.2, строки 103–113; §5.1, строки 201–210; описание non-normative appendices — §8, строки 267–271.

### 3.3 Историческое чтение и privacy deletion

**Положительный результат.** §4.3 однозначно разделяет historical fact time и current authorization. HistoricalAsValid и HistoricalAsKnown остаются различными режимами. HistoricalAsKnown требует typed immutable authority-frontier/cut handle, полный authority-scoped commit-order vector, cut-manifest identity и closure digest. Caller-supplied scalar или отсутствие frontier недопустимы. Исторический read всё равно проверяет current principal, scope, PolicyRevision, source/parent authorization, recipient и текущую privacy deletion. Разные deletion, semantic-use, dispatch, quarantine и reclaim frontiers не сводятся к одному scalar max.

**Companion pre-audit:** прежняя documentary неоднозначность о каноническом расположении HistoricalAsKnown authority frontier текстуально устранена. Это не закрывает унаследованные source/evidence findings и не подтверждает фактическую работу deletion issuers/sinks.

**Якоря:** §4.3, строки 115–119; §5.1, строки 205–210; §6, строки 242–251.

### 3.4 WMA, InstructionTaint и Top-K

**Положительный результат.** §4.4 определяет WMA как bounded ephemeral set уже допущенных references/scores. WMA не меняет durable memory, не создаёт task state, не является источником truth/trust/permission и не переносит прежний authorization Boolean либо protected payload между turns. Reference-only carryover подлежит новой admission.

InstructionTaint переносится монотонно через source/parent derivation, relations, summarization, embedding, ranking, activation, score/association changes и carryover. Для derived artifact требуется union всех contributing taints; при потере span attribution наследуется полный union. Tainted text остаётся data, не authority и не tool instruction.

Top-K COMPLETE допускается только после доказательства, что каждый unvisited eligible candidate не может обойти Kth retained candidate под pinned scoring/profile/operator/tie contract. Требуются conservative operator-specific bounds и CompletionProof с universe, profile, frontier, bounds, tie frontier, lineage/support и owner/debit evidence; независимый verifier пересчитывает closure.

**Оставшийся P1-пробел.** В нормативном §4.4 не перечислены все output/metadata influence surfaces и не закреплена обязательная связка taint/transform registry с каждым фактическим sink и copy producer. В частности, не названы derived identifiers, counts, ordering, cursor/frontier, error metadata, cache keys и timing-relevant branches как обязательные taint-bearing outputs; не закреплены field/alias/representation transfer rules и отдельный declassification permit. Основной корпус требует taint propagation, но не устанавливает проверяемый registry всех transforms, sinks и producers и completeness receipt для их инвентарей.

Эти правила подробно присутствуют в Appendix A H1 proposal, однако appendix в R5 не нормативен. До переноса в основной текст H1-R4-P1-02 остаётся OPEN.

**Якоря:** §4.4, строки 121–127; §5.1, строки 203–208; appendices status — §8, строки 267–271.

### 3.5 Resource state не заменяет data authorization

**Положительный результат.** §4.9 ясно запрещает использовать capacity, resource/fence, quiesce, quarantine, drain или non-serving state как ACL, data-read, disclosure, trust, retention или restore grant. Capacity permit разрешает только своё named resource operation. Защищённые reads, diagnostics, replay, restore и dispatch требуют отдельного principal-bound authorization и текущей privacy-deletion проверки. Operator inspection имеет отдельную observer capability.

Quarantine не является DRAINED и не освобождает неизвестные/удержанные claims. DRAINED требует exact-scope/generation blocker census и terminal owner receipts. Утрата актуальности fence receipt немедленно переводит систему в FENCE_UNKNOWN / SERVING_UNKNOWN. Restore/rollback state machine объявлен total; до publication failures остаются non-serving.

Это полностью соответствует четырём уточнениям H1 cross-review H2 R5 на уровне общего запрета подмены. Фактическая полнота enforcement paths и owner receipts не проверялась.

**Якоря:** §4.6, строки 146–156; §4.9, строки 177–183; §5.3, строки 218–226; §7, строки 255–265.

### 3.6 Cache hit/use и invalidation

**Положительный результат.** §4.8 требует линейной сериализации protected cache hit validation с invalidation через CacheHitUsePin или эквивалентный compare-and-use guard. Guard связывается с cache key/entry digest, generation/currentness token, ACL/policy/deletion frontier, consumer operation, attempt и scope. Если invalidation побеждает — hit отвергается. Если exact pin побеждает — protected use ограничен закреплённым scope и учитывается до consumption и release. Третьего пути для stale serve нет.

Это закрывает основную нормативную неопределённость validate-then-use в рассматриваемом тексте. Сам факт написания требования не подтверждает наличие pin primitive, правильное упорядочение с invalidation в runtime или независимые owner receipts. Поэтому прежний H1 finding о cache read-use invalidation остаётся OPEN до evidence и exact-revision closure.

**Якорь:** §4.8, строки 164–166.

### 3.7 Финальная egress authorization и recipient revocation

**Положительный результат.** §4.8 требует durable EgressIntent, consume one-use disclosure/provider-capacity permits, persist EgressTicket/submit-intent/possible-escape state до dispatch и выполнить финальный DispatchAuthorizationCommit непосредственно перед фактической отправкой. Последняя проверка включает principal, scope incarnation, consumer/purpose, конкретного recipient/route, source/parent lineage, PolicyRevision, visibility, deletion frontier и permit revocation/expiry/one-use state. Она должна атомарно упорядочиваться с revoke/delete/quarantine и possible-escape fence. Если возможная отправка уже произошла и terminal owner evidence нет, результат остаётся COMMIT_UNKNOWN/POSSIBLY_ESCAPED; charge не освобождается и replacement attempt не создаётся.

**Оставшийся P1-пробел.** §4.8 не переносит раздельную модель permission stages из H1 proposal: AuthorizedReadPermit, Lsemantic, DisclosurePermit, serialization permit, Ldispatch и Lsink должны быть разными immutable bindings и иметь собственные owner lifecycle/evidence. В основном корпусе упомянуты disclosure и provider-capacity permits, затем финальный dispatch commit, но не установлена полнота authorization chain от source read до final sink. Не определено, какой конкретный owner выдаёт и независимо проверяет каждый stage permit, как downstream permit инвалидируется при смене representation/schema/field-set/route и где расположен отдельный final sink enforcement boundary.

Final DispatchAuthorizationCommit — важное необходимое звено, но он не должен поглощать или подразумевать остальные разрешения.

**Требуемая коррекция.** В §4.8 перечислить stage-specific permit types и привязать каждый к source/object, operation/attempt, representation/schema, field set, payload digest, recipient/channel/sink и текущему fence/policy/deletion revision. Переход между стадиями не наследует Allow; любой downstream context change инвалидирует затронутые разрешения. Final sink owner подтверждает разрешение на фактической boundary.

**Якорь:** §4.8, строки 164–175; §6, строки 248–250.

### 3.8 Retained/remote copies, CopyProducer completeness и erasure outcomes

**Положительный результат.** §4.6 правильно отделяет capacity partition от lifecycle obligations и запрещает одним receipt закрывать разные ресурсные классы. Он перечисляет DB sessions/snapshots, builder reservations, active/retired generations, reader pins, cache entries, WMA activation, hydrated payloads, serialized/queued copies, dispatch attempts, outbox events и tombstones. UNKNOWN и RETAINED остаются charged. §4.7 и §4.9 определяют replay/recovery и restore/non-serving boundaries.

**Оставшийся P1-пробел.** В нормативном ядре отсутствует обязательный owner-attested CopyProducerRegistry и независимое доказательство его полноты. Не перечислены как обязательные inventory classes все retained generations, backups/PITR, replicas, archived snapshots, recipient-held copies, off-host restore, detached copy/replay/repair workers и admin exports. Не заданы отдельные terminal receipt types для logical deletion, serving disablement, physical purge, cryptographic erasure, backup/PITR expiry, recipient erasure и OS/storage reclaim. Generic resource lifecycle matrix из §4.6 не заменяет anti-resurrection CopyFence для каждого удалённого protected copy.

Прежнее приложение H1 предлагает CopyFence state machine и такие типы receipts, но приложение не нормативно по §8.

**Требуемая коррекция.** Перенести в основной текст CopyProducerRegistry, owner-controlled source inventory, independent in-flight/detached census, monotonic CopyFence/high-water, per-target/per-copy disposition vector, distinct erasure outcome receipts и обязательный restore high-water verification before serving. Неизвестный producer/copy/target/restore frontier означает NON_SERVING_UNKNOWN; deletion completion запрещено до закрытия каждого требуемого outcome.

**Якоря:** §4.6, строки 146–156; §4.7, строки 158–162; §4.9, строки 177–183; §6, строки 244–251.

### 3.9 ActualUse и legacy writer cutover

**Оставшийся P1-пробел.** В нормативных §§4.1–4.10 нет определения finite owner-approved SemanticUsePredicate, позитивных/негативных consumer cases, ActualUseReceipt, независимого action/outcome evidence и отдельного verifier. Также нет LegacyWriterRegistry с полным discovery scope, доказательством полноты writer inventory, fencing каждого writer до включения новой модели и отдельным project-owner cutover decision.

§5.1 сообщает, что H1 исходный ledger сохраняется, ActualUse/legacy writer inventory остаётся областью P1, а §7 сохраняет общий no-go. Это правильное сохранение состояния, но не нормативная спецификация механизма.

Retrieval, activation, ranking, cache hit, context inclusion, presentation, delivery, generated repetition, tool-argument inclusion и transport ACK не могут сами считаться ActualUse. В R5 это правило необходимо закрепить прямо, потому что без него downstream reinforcement может опереться на сам факт попадания memory в контекст или на событие доставки.

**Требуемая коррекция.** Добавить отдельную норму ActualUse predicate/receipt с exact source revision, parent lineage, consumer/purpose, accepted action, immutable outcome и независимым verifier. Отдельно добавить LegacyWriterRegistry, completeness proof, fence receipts и явный cutover decision. До этого LEGACY_DISABLED и ActualUse NOT IMPLEMENTED остаются обязательным состоянием.

**Якоря:** §5.1, строки 201–210; §7, строки 255–265; §6, строки 242–251.

### 3.10 Observer/O38, telemetry privacy и non-disclosure

**Положительный результат.** §4.10 классифицирует raw per-request/per-scope resource, queue, cohort, topology, generation, receipt и measurement data как operator/audit-only при наличии current observer capability. Обычные потребители и другие tenants не должны получать cross-scope counts, timing, queue position, contention, topology, remaining capacity, candidate existence или denial reason. Redaction/aggregation требуют owner approval и защиты от differencing. Raw evidence references требуют повторной авторизации observer и exact tenant/scope. O38 coverage должна включать absent-vs-present-but-denied, capacity hit/miss, queue delay, contention, retries, telemetry, logs, dashboards, manifests и repeated/differencing queries.

**Оставшиеся P2-пробелы.**

1. §4.10 не задаёт обязательный versioned ObserverProfile: observer classes, adversary capabilities, public inputs, trust/environment assumptions, observable channels и observation window. Не задаёт точный PublicInputEquivalence, без которого нельзя определить, какие paired worlds должны быть неразличимы и какие различия разрешены. ObservableChannelRegistry также не закреплён как полный owner-attested перечень.
2. §4.10 требует aggregation resistance к differencing, но не задаёт privacy unit, adjacency relation, contribution/sensitivity bound, release mechanism, numeric cumulative budget, budget epoch/reset policy, atomic spend-before-release receipt и composition ledger across query families, consumers, recipients and channels. Все numeric policy values должны оставаться UNKNOWN до owner approval; однако schema и accounting protocol должны быть нормативно определены прежде, чем можно заявлять privacy-budget compliance.
3. O38 остаётся NOT APPROVED — это прямо подтверждает §7.

**Требуемая коррекция.** Вынести в нормативный раздел versioned ObserverProfile/PublicInputEquivalence/ObservableChannelRegistry и отдельный cumulative telemetry privacy accountant с owner-approved privacy unit/adjacency/mechanism/budget. Возможный release должен резервировать spend до раскрытия; unknown overlap or possible release остаётся charged/UNKNOWN. O38 approval требует независимой оценки точного profile и всех observable channels.

**Якоря:** §4.10, строки 185–189; §5.1, строки 203–210; §6, строки 248–250; §7, строки 255–265.

### 3.11 Field/representation/alias catalog и public error/fallback equivalence

**Оставшиеся P2-пробелы.**

- §4.1 OperationBindingV1 определяет field registry для канонического codec и identity-bearing binding. Это не то же самое, что полный content-field/representation catalog: source schema, field labels, aliases, alias equivalence, nested/derived representations, transform mappings, purpose/consumer/recipient/channel/sink allowlists и migration/invalidation receipts. Этот каталог упоминается в §5.1 как открытый H1 finding, но в основном ядре R5 не сформулирован как обязательный registry.
- В основном ядре нет canonical public error/result envelope, связывающего internal outcome с approved recipient/channel class и определяющего status/body/headers/size/pagination/cursor/cache/retry/timing/fallback. §4.10 запрещает утечки, но не задаёт проверяемую эквивалентность внешних ошибок. Fallback должен получать новую AdmissionBinding и fresh permits для своей операции, recipient, purpose, channel, sink и current field/cache state; прежний Allow/permit/cache/cursor не переносится.

Соответствующие предложения есть в verbatim Appendix A, но они не включены в нормативные §§4.1–4.10.

**Требуемая коррекция.** Перенести field/representation/alias catalog и versioned invalidation rules в нормативный раздел; отдельно ввести canonical ExternalErrorEnvelope/PublicErrorClass profile и правило fresh fallback admission, привязанное к ObserverProfile/PublicInputEquivalence/ObservableChannelRegistry.

**Якоря:** §4.1, строки 87–101; §4.10, строки 185–189; §5.1, строки 203–208; §8, строки 267–271.

---

## 4. Сопоставление с прежними H1 ledgers

### 4.1 H1 исходный R5 security/privacy proposal

| Finding | Содержание | Результат в интегрированном R5 | Состояние |
|---|---|---|---|
| H1-R4-P1-01 | Authority candidate completeness | §4.2 задаёт общую модель, но не полный typed witness/classification/invalidation | OPEN |
| H1-R4-P1-02 | Total taint, sink/producer enforcement | §4.4 задаёт taint propagation, но нет обязательных sink/producer registries, completeness receipts и полного transform/declassification mapping | OPEN |
| H1-R4-P1-03 | One-use EgressTicket and permit stages | §4.8 задаёт финальный send fence, но не закрепляет независимые stage permits read/semantic/disclosure/serialization/dispatch/sink | OPEN |
| H1-R4-P1-04 | CopyFence, retained/remote copies, erasure | §4.6/4.7/4.9 задают общую resource/recovery рамку, но не CopyProducer completeness и per-outcome erasure receipts | OPEN |
| H1-R4-P1-05 | ActualUse and legacy writers | Общего ActualUse predicate/receipt и LegacyWriterRegistry в нормативном ядре нет | OPEN |
| H1-R4-P1-06 | Cache read-use invalidation | §4.8 содержит соответствующий linearized pin/compare-and-use contract; owner/runtime proof отсутствует | OPEN |

P0=0 / P1=6 / P2=4 / P3=0 сохранены. Все десять findings остаются OPEN. Наличие предложенной нормы в одном пункте не является причиной менять formal status без точного closure evidence и H0 disposition.

### 4.2 H1 R2/WMA R8 security/privacy pre-audit

**HIST-EG-P0 остаётся OPEN.** В §5.1 R5 прямо переносит блокировку protected Evidence Graph reads, attachments, hydration, restore, continuity и Observe consumption до прохождения source/parent admission, snapshot sanitization/invalidation, current owner/grant/source/full-parent checks, owner approval, isolated negative A/B, rollback/recovery proof и independent implementation review. Этот P0 в данном review не воспроизводился и не закрывался.

Три прежних documentary clarifications текстуально учтены:

- HistoricalAsKnown authority frontier — §4.3;
- per-waiter SingleFlight с отдельной 0C admission — §4.2;
- monotonic InstructionTaint в WMA activation/score/carryover — §4.4.

Их формулировка не закрывает 13 унаследованных P1 и 10 P2 source/evidence findings, сохранённых открытыми.

### 4.3 H1 cross-review H2 R5

§5.3 R5 переносит четыре H1-local уточнения: canonical security context; final current egress authorization; запрет resource/fence/quarantine/drain state подменять data permission; observer/telemetry confidentiality and differencing protection. В целом они отражены в §§4.1, 4.8, 4.9 и 4.10.

Сам R5 указывает, что эти clarifications остаются documentary requirements и что runtime defect/exploit/leakage/cross-scope replay не был воспроизведён. Сохраняются H1 cross-review local P1=2/P2=2; их нельзя объединять с исходным H1 R5 ledger или с H2 severity tally.

---

## 5. Owner evidence и gate register

Даже после исправления нормативного текста следующие доказательства должны оставаться отдельными от самого контракта. §6 R5 правильно оставляет их OWNER_UNKNOWN / OPEN:

1. canonical principal/delegation issuer, tenant/scope incarnation authority, PolicyRevision/visibility issuer и privacy-deletion issuer;
2. complete source/parent registry, provider-set membership, serving-sink inventory, CopyProducer inventory, in-flight/detached worker census и recipient/external-copy evidence;
3. owner и exact enforcement boundary для AuthorizedRead, Lsemantic, DisclosurePermit, serialization, Ldispatch, Lsink, capacity, final egress и observer capabilities;
4. independent verifier identity и receipts для каждого owner-controlled fact;
5. field/representation/alias/transform registry и migration/invalidation evidence;
6. ActualUse predicate owners, independent action/outcome records, LegacyWriterRegistry и fencing evidence;
7. O32 fairness policy/actual shared-bottleneck owners; O38 ObserverProfile, public equivalence, observable channels, approved statistical/equivalence method and privacy-accounting parameters;
8. restore/deletion/retention owners, high-water sources, per-copy terminal outcomes, backup/PITR and recipient erasure receipts;
9. scalar oracle schemas, state/event registries, fixtures, fault cuts, proofs и independent verifier output.

Ни один owner, numeric threshold, budget, clock, unit, physical boundary, scheduler algorithm, SLO, deletion horizon, privacy mechanism или issuer не назначался и не выдумывался в этом review.

---

## 6. No-go и implementation boundary

Сохраняется состояние R5:

- Graph Core и WMA — DESIGN ONLY / NOT IMPLEMENTATION AUTHORIZED.
- HIST-EG-P0 — OPEN; protected Evidence Graph consumption — BLOCKED.
- Protected payload fast-cache — BLOCKED до fresh final admission/use и privacy-deletion proof.
- Retained 0D-B / projection-backed WMA — BLOCKED до event/snapshot/resource/topology/replay/restore/ODD/proof gates.
- SQL-only per-turn working set — отдельная ветвь; не наследует права projection-backed режима.
- O32 — UNKNOWN до inventory shared bottlenecks, owners и измеримого fairness contract.
- O38 — NOT APPROVED до observer/noninterference gates.
- H1/H2/H3 и companion pre-audit findings — OPEN.
- Gate 3 — NOT PASSED.
- Stage B — NO-GO / NOT STARTED.
- Disposable target — NOT QUALIFIED.
- Stage C — EXCLUDED.

Ни один вывод о техническом принятии или внедрении не следует из отчётного review либо report-quality PASS.

---

## 7. Фактические действия и результаты

| Действие | Результат |
|---|---|
| Проверка текущего Amai binding, H1 role и задачи #0d | Подтверждены |
| Проверка точного TaskCtl input pin, parent и dependencies | Все назначенные dependencies DONE; exact input hash подтверждён |
| Проверка ZERO_LOCK перед READ lease | По exact input/output paths записей блокировки не найдено |
| Получение официальной READ lease | Успешно, только на sole input R5/86, TTL 45 min |
| PRE fingerprint | Совпал с pinned TaskCtl fingerprint |
| Последовательное чтение input | Строки 1–4060 прочитаны |
| Проверка EOF | Offset 4061 вернул пустой результат |
| POST fingerprint | Полностью совпал с PRE |
| Чтение других проектных документов или исходников | Не выполнялось |
| Code/DB/test/fixture/proof/build/benchmark/runtime/network/restore/deploy | Не выполнялись |
| Изменение R5 | Не выполнялось |
| Создание H1 output | Этот единственный назначенный отчёт |

### 7.1 Фактический command/protocol record

Команды и операции в пределах назначенного review:

- `taskctl.sh show AMAI-20261125-0d61f9e3` — подтвердил точный scope, pinned input, sole output и все зависимости;
- `locks.sh` — точечная проверка блокировок назначенных input/output paths;
- `claim.sh` — официальная READ lease только для R5/86;
- `stat`, `wc`, `sha256sum`, `file` — PRE/POST fingerprint;
- последовательные bounded reads единственного input, затем отдельный EOF read;
- `nl -ba` — точная фиксация физических строк основных разделов для citations.

Итоговый входной fingerprint:

- SHA-256: `3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a`
- lines: `4060`
- bytes: `383215`
- type/mode: `regular / 0600`
- device/inode: `66306 / 111055841`

### 7.2 Ограничения результата

Это статический documentary review. Ни один тест не запускался; ни один proof не получен; ни одна implementation или runtime property не проверена. Статические пробелы не называются эксплуатационной уязвимостью. Запись requirement в R5 не называется тестовым доказательством его исполнения.

---

## 8. Итоговая рекомендация H1

**MODIFY / WITHHOLD.** Перед нормативной заморозкой интегрированный R5 должен включить в основной обязательный корпус:

1. полный typed authority-candidate completeness witness и правила invalidation;
2. taint/transform/field/representation registry, полный sink и CopyProducer inventory с completeness receipts и final-boundary checks;
3. раздельные immutable permits для source read, semantic use, disclosure, serialization, dispatch и final sink;
4. CopyFence и distinct erasure receipts для каждого retained/remote copy outcome, включая restore high-water;
5. ActualUse predicate/receipt, независимое action/outcome evidence и LegacyWriterRegistry/cutover protocol;
6. формальный ObserverProfile, PublicInputEquivalence, ObservableChannelRegistry, O38 acceptance protocol и cumulative telemetry privacy accountant;
7. canonical public error/fallback envelope с fresh fallback admission.

Каждый пункт требует после корректировки отдельного owner evidence и независимого verifier. До этого все предыдущие H1 findings остаются OPEN; HIST-EG-P0 продолжает блокировать protected Evidence Graph consumers; O38 остаётся NOT APPROVED; legacy reinforcement остаётся LEGACY_DISABLED; ActualUse остаётся NOT IMPLEMENTED.

**H1 не обнаружил и не заявляет в этом документальном review runtime exploit, фактическую утечку, обход ACL, межтенантное чтение или неправильную работу deployed service.** Для таких утверждений отсутствовала разрешённая runtime/source проверка, и она не выполнялась.

---

## 9. Точные anchors основного R5

Все ссылки ниже — физические строки единственного проверенного входа:

| Область | R5 anchor |
|---|---|
| Каноническая authority и identity | §§3.1–3.3, строки 66–81 |
| Security context и OperationBindingV1 | §4.1, строки 87–101 |
| Candidate completeness, staged admission, SingleFlight | §4.2, строки 103–113 |
| HistoricalAsKnown и deletion frontier | §4.3, строки 115–119 |
| WMA, InstructionTaint, Top-K | §4.4, строки 121–127 |
| Resource authority/admission/lock ordering | §4.5, строки 129–144 |
| Resource allocation/retention/settlement | §4.6, строки 146–156 |
| Publication/replay/recovery | §4.7, строки 158–162 |
| Cache hit/use и final egress | §4.8, строки 164–175 |
| Operational fences, quarantine, restore | §4.9, строки 177–183 |
| Fairness, telemetry privacy, observer | §4.10, строки 185–189 |
| Scalar oracle | §4.11, строки 191–197 |
| H1 ledgers и historical P0 | §5.1, строки 201–210 |
| H1 cross-review H2 R5 | §5.3, строки 218–226 |
| Historical decision carry-forward | §5.5, строки 232–238 |
| Owner evidence | §6, строки 240–253 |
| No-go/implementation boundary | §7, строки 255–265 |
| Review protocol и статус appendices | §8, строки 267–271 |

---

**Конец H1 review.**  
**Единственный output:** `architecture-renewal/h1/86_R5_INTEGRATED_SUCCESSOR_SECURITY_PRIVACY_REVIEW_H1_20261125.md`

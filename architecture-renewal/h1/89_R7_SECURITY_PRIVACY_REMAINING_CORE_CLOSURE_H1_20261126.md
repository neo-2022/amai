# H1 — Остаточные security/privacy требования к нормативному ядру R5 + R6 + R7

**TaskCtl:** AMAI-20261126-0be599af  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Роль:** H1 — безопасность, приватность, tenant isolation, trust boundaries, retention  
**Тип документа:** additive immutable DESIGN-ONLY closure overlay  
**Проверяемый пакет:** R5 + R6 + R7 и предыдущий H1 exact-hash review  
**Рекомендация H1:** MODIFY / WITHHOLD  
**Техническое принятие / security sign-off / adoption / freeze / implementation authority:** НЕ ПРЕДОСТАВЛЕНЫ

---

## 0. Решение и границы

### 0.1 Назначение

Этот документ дополняет normative core R5 + R6 + R7 четырьмя остаточными контрактными областями H1:

1. **H1-R5-P1-04** — полный CopyProducer inventory, immutable identity и custody каждого экземпляра копии, отдельные доказательства её удаления/очистки.
2. **H1-R5-P1-05** — конечный ActualUsePredicate, причинно связанный ActualUseReceipt, независимая проверка и полный fence/cutover legacy reinforcement writers.
3. **H1-R5-P2-01..04** — O38 observer/public-input equivalence, telemetry privacy accountant, полнота field/representation catalog, canonical external error/fallback contract.

Цель — определить нормативные структуры, обязательные owner evidence, независимые closure checks и точные fail-closed результаты. Документ не утверждает, что перечисленные реестры, владельцы, producers, writers, receipts, budgets, sinks или verifier существуют в реализации.

### 0.2 Целостность артефакта и основание текущей попытки

Предыдущая попытка передачи этого же sole output была возвращена H0 с результатом **NO VERDICT** из-за изменения файла после TaskCtl submission. Предыдущий fingerprint SHA-256 960f96c2bbc27cda5d7fd57b7aff3e7842e9e309ba6a67a9fd60d352f91ef64d (1168 строк / 88641 байт) не восстанавливается и не объявляется каноническим.

H0 разрешил новую попытку той же карточки, прямо указав использовать текущую 766-строчную версию только как неподтверждённый draft. До повторного чтения в попытке №4 этот draft имел SHA-256 584026c9fceb91f064d646cf00befeea73d7c95a31a56a6ed1ce47fb4a678833, 766 строк / 69852 байта, regular file, mode 0600, device 66306, inode 111057103, nlink 1. Этот fingerprint описывает исходное состояние draft до единственной финальной записи в текущей попытке; он не является итоговым fingerprint настоящего файла.

Текущая попытка использует новую execution-сессию и официальный атомарный claim всех четырёх READ inputs и единственного WRITE output. Предыдущая submission не считается принятой. Итоговый fingerprint этого документа будет указан только после его единственной финальной записи и полного readback.

### 0.3 Статус предложения

Это additive overlay. Он не редактирует R5, R6, R7 или предыдущий H1 review, не заменяет их приложения и не пересматривает findings других ролей. Предлагаемые MUST/MUST NOT становятся нормативными только после отдельного решения H0 и соответствующих владельцев. До такого решения они являются предложением H1.

Документ не является:
- аудитом исходного кода или runtime;
- доказательством реальной полноты producer/writer/field/channel inventories;
- доказательством физического, криптографического, backup или recipient-side erasure;
- доказательством ActualUse или работающего reinforcement path;
- O38 acceptance, privacy-budget approval или owner appointment;
- закрытием любого H1/H2/H3 finding;
- разрешением тестирования, proof/model-check, DB/runtime, deployment или реализации.

Все adversarial schedules и closure predicates ниже имеют статус DESIGN ONLY / NOT RUN / NOT AUTHORIZED. Проверки копий, удалений, получателей, telemetry, disclosure или legacy writer в runtime не выполнялись.

### 0.4 Нормативная сила

Термины MUST, MUST NOT, SHOULD и MAY описывают предлагаемое правило. Они не означают, что правило уже принято или действует в системе. Названия объектов и состояний являются контрактными кандидатами; их наличие в документе не доказывает наличие соответствующего runtime-компонента.

---

## 1. Точные входы и custody

Использованы только четыре файла из allowlist TaskCtl AMAI-20261126-0be599af.

| № | Вход | SHA-256 | Строки | Байты | Тип / mode | Device / inode / nlink |
|---:|---|---|---:|---:|---|---|
| 1 | architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a | 4060 | 383215 | regular / 0600 | 66306 / 111055841 / 1 |
| 2 | architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40 | 709 | 63986 | regular / 0600 | 66306 / 111019254 / 1 |
| 3 | architecture-renewal/88_GRAPH_CORE_MEMORY_WMA_CORRECTIVE_SUCCESSOR_R7_DRAFT_20261125.md | b26a559b17e065a63a381458fabe15bfdd4c1c674fb3b51724ed0c4cafd07d8f | 659 | 59394 | regular / 0600 | 66306 / 111019364 / 1 |
| 4 | architecture-renewal/h1/88_R7_SECURITY_PRIVACY_REVIEW_H1_20261125.md | 1e2ebdd4ec93d239649d671a6c860df08d2f65937e1d852f754c1167f32b019c | 243 | 30858 | regular / 0600 | 66306 / 111019647 / 1 |

Официальный атомарный claim охватил четыре READ пути и один WRITE путь — единственный output этого TaskCtl. В попытке №4 PRE совпал с закреплёнными TaskCtl pins. Каждый вход был прочитан последовательно от первой физической строки до последней; пустой EOF подтверждён на offsets 4061, 710, 660 и 244 соответственно.

POST повторно совпал с PRE по SHA-256, физическому числу строк, размеру в байтах, типу файла, mode, device, inode и link count для каждого из четырёх входов. Дрейфа не обнаружено.

До создания этого документа H0 независимо подтвердил отсутствие активных аренд по пяти exact paths. В попытке №4 H1 получил все четыре READ-аренды и единственную WRITE-аренду. Непосредственно перед финальной записью live TaskCtl и lock census подтвердили, что карточка находится IN_PROGRESS у H1 и все пять аренд принадлежат текущей execution-сессии.

Другие файлы, приложения-источники, R4 base, H2/H3 reports, peer outputs, Crosswalk R2 D2 и его производные, source/code/schema/DDL/SQL/DB/tests/fixtures/proofs/model-check/build/benchmark/runtime/host/VM/network/service/deploy/indexer и Chat2Agent source/runtime не читались и не использовались.

Единственный output:
architecture-renewal/h1/89_R7_SECURITY_PRIVACY_REMAINING_CORE_CLOSURE_H1_20261126.md.

---

## 2. Сохранение решений и отдельных severity-ledgers

### 2.1 Основной H1 proposal ledger

Сохраняется без пересмотра:

| Severity | Количество | Статус |
|---|---:|---|
| P0 | 0 | — |
| P1 | 6 | OPEN |
| P2 | 4 | OPEN |
| P3 | 0 | — |

P1-04 и P1-05 остаются частью этих шести P1. P2-01…P2-04 остаются четырьмя P2. Данный документ не добавляет, не удаляет, не объединяет, не переоценивает и не закрывает findings.

### 2.2 Независимый H1 cross-review ledger

H1 cross-review H2 R5 остаётся отдельным реестром:

| Severity | Количество | Статус |
|---|---:|---|
| P0 | 0 | — |
| P1 | 2 | OPEN |
| P2 | 2 | OPEN |
| P3 | 0 | — |

Эти четыре H1-local уточнения не прибавляются к основному H1 proposal ledger и не меняют severity H2.

### 2.3 Наследуемые ограничения

- HIST-EG-P0 — OPEN; эта задача не воспроизводила и не переоценивала историческую находку.
- O38 — NOT APPROVED.
- Legacy reinforcement — LEGACY_DISABLED.
- ActualUse — NOT IMPLEMENTED.
- Protected Evidence Graph consumption — BLOCKED.
- Protected payload fast-cache — BLOCKED до подтверждения currentness/use/deletion gates.
- Retained projection-backed WMA — BLOCKED до прохождения event, snapshot, resource, topology, replay, restore, ODD и proof gates.
- H1 security sign-off — NOT GRANTED.
- H0 owner adoption/freeze — NOT GRANTED.
- Implementation authority — NONE.
- Gate 3 — NOT PASSED.
- Stage B — NOT STARTED / NO-GO.
- Disposable target — NOT QUALIFIED.
- Stage C — EXCLUDED.
- R17.1 technical disposition остаётся MODIFY/WITHHOLD / NOT ACCEPTED; этот документ не переоценивает R17.1.

### 2.4 Леджеры других ролей

H2 R5: P0=0/P1=4/P2=5/P3=1; P1/P2 OPEN, P3 ADVISORY/OPEN FOR MEASUREMENT PLANNING. H2 pre-audit P0=0/P1=2/P2=3/P3=0 remains a separate OPEN register. H3 R6 F01–F11 remain OPEN; H3 severity P0=0/P1=6/P2=5/P3=0 remains its own ledger. Ни один леджер другой роли не изменяется. Общий синтетический severity total не вычисляется.

---

## 3. Общие security/evidence правила overlay

### 3.1 Каноническая привязка

Каждый объект, receipt и проверка, относящиеся к защищённым данным или их копиям, MUST ссылаться на точный immutable OperationBindingV1 digest и его schema/codec revision.

Для каждого соответствующего объекта должны быть разрешимы:
- canonical authenticated principal и delegation incarnation;
- tenant/security-domain и scope IDs с их incarnation;
- operation/attempt и generation/cut;
- точный object/copy identity и source/parent lineage;
- consumer, purpose, audience и concrete recipient/route, когда они применимы;
- актуальные PolicyRevision, visibility/read boundary и privacy-deletion frontier для protected-data effects;
- issuer AuthorityRefV1, receipt identity, preimage digest, monotonic owner sequence и replay state.

Контекст может переноситься через immutable reference, но verifier MUST разрешать reference в точную canonical version. Caller-supplied summary не заменяет исходный binding. Missing, stale, partial, incomparable, conflicting или cross-incarnation context MUST yield UNKNOWN/deny.

### 3.2 Разделение факта, разрешения и доказательства

Для каждого closure claim отдельно требуются:
1. normative contract;
2. owner-issued source evidence;
3. независимое подтверждение полноты/проверяемого результата;
4. execution evidence только в отдельной будущей задаче с отдельным разрешением.

Наличие записи в registry, неизменяемый digest, owner attestation, подпись issuer, TaskCtl claim или report-quality PASS сами по себе не доказывают полноту источника, независимость verifier или факт выполнения действия.

DESIGN ONLY text не превращается в OWNER_EVIDENCE. Owner receipt не превращается автоматически в INDEPENDENT_VERIFICATION.

### 3.3 UNKNOWN и NOT_APPLICABLE

UNKNOWN, отсутствие записи, пустой ответ, неизвестный producer/writer, неразрешённый owner, незавершённый remote receipt и неподтверждённая retention horizon не являются отсутствием копии, нулевым числом writers, успешным deletion или NOT_APPLICABLE.

NOT_APPLICABLE допускается только по точному owner-approved applicability rule с immutable revision и evidence digest. Для реестров копий NO_COPY_CONFIRMED допустим только при полной authoritative source census и независимой проверке для точно названной области. Неполная инвентаризация не может выдавать NO_COPY_CONFIRMED.

### 3.4 Раздельные доказательства терминальности

Logical deletion, serving disablement, physical purge, cryptographic erasure, backup/PITR expiry, recipient-side erasure и OS/filesystem/storage reclaim являются разными outcome classes. Ни одна запись или receipt одного класса не удовлетворяет предикату другого класса.

Quarantine/non-serving fence подтверждает только заявленное операционное containment. Он не доказывает удаление копии, прекращение retention, освобождение физической памяти/диска, уничтожение ключа или завершение remote recipient erasure.

DRAINED допустим только в точной области, где полный census подтверждает отсутствие LIVE, RESERVED, RETAINED, UNKNOWN, CONFLICT и отсутствующих blockers и каждый применимый owner выдал свой terminal receipt. Любая удерживаемая копия или неразрешённый outcome блокирует DRAINED для области, включающей эту копию.

### 3.5 Отсутствие полномочий по умолчанию

Ни один тип, schema, receipt или pass predicate из этого overlay сам по себе не назначает owner, issuer, verifier, recipient, clock, retention horizon, privacy budget, physical boundary, numeric limit или allow policy. Все такие значения остаются OWNER_UNKNOWN / UNKNOWN до внешнего authoritative evidence и отдельного решения.

---

## 4. H1-R5-P1-04 — CopyProducerRegistryV1 и раздельный lifecycle каждой копии

**Статус:** P1 / OPEN.  
**Исходные якоря:** R5 §§4.3, 4.9, 5.1, 6 и 7; R6 §§7–8, 10; R7 §§2, 6–8; H1 review R5+R6+R7 §5.  
**Цель:** сделать producer/copy inventory, ownership transfer, serving state и каждый вид erasure проверяемыми независимо.

### 4.1 Конечный набор ProducerClassV1

Предлагается единый версионируемый CopyProducerRegistryV1. Registry описывает классы producers и их фактические экземпляры. Закрытый набор классов поиска:

| ProducerClassV1 | Область инвентаризации |
|---|---|
| DIRECT_WRITE | Прямое создание и запись исходного либо производного объекта |
| TRANSFORM_DERIVATION | Преобразование, агрегирование, embedding, summarization и создание derivative |
| CACHE_MATERIALIZATION | Cache, projection и иные материализованные serving copies |
| SERIALIZATION_EXPORT | Serialization, spool, export и подготовленные payload copies |
| QUEUE_TRANSPORT | Queue, outbox, broker, delivery/retry и промежуточная транспортная копия |
| REMOTE_RECIPIENT | Копия или удержание на стороне recipient/provider |
| REPLICA | Replica, mirror и иная репликация |
| SNAPSHOT_BACKUP_PITR | Snapshot, backup, archive и point-in-time recovery chain |
| RESTORE_REPLAY_REPAIR | Restore, replay, repair, rebuild и recovery producer |
| OS_FILESYSTEM_STORAGE | Файловая система, allocator, block/object storage и иная physical storage materialization |

Таблица определяет классы поиска, а не утверждает, что каждый класс реализован в Amai. Реальные producer IDs, paths, services, hosts, targets и owners здесь не назначаются и остаются UNKNOWN до authoritative inventory evidence.

### 4.2 CopyProducerRegistryRootV1

Registry root MUST содержать:
- schema и registry revision;
- issuer AuthorityRefV1 и incarnation;
- точный tenant/scope/object universe;
- authoritative source-set references и revision vector;
- discovery/query/filter scope;
- все producer class entries и фактические producer identities, найденные в источниках;
- явные исключения и owner-approved reason для каждого исключения;
- in-flight, detached, retrying и remote-pending census cut;
- candidate/entry count и digest;
- end-of-universe receipt;
- independent verifier identity, scope, result и evidence digest.

Completeness не устанавливается подписью владельца или digest локального списка. Independent verifier MUST сопоставить registry с независимыми authoritative discovery sources и фактическими producer/target/call-route inventories, проверить полноту in-flight/detached census и подтвердить terminal end-of-universe. Непроверяемая область остаётся UNKNOWN.

Registry revision MUST быть immutable. Обнаружение нового producer, target, detached worker, backup/PITR branch или remote recipient после заявленного closure invalidates completeness для затронутой области и открывает новую revision; оно не дополняет старую revision задним числом.

### 4.3 CopyProducerEntryV1

Каждая запись producer MUST bind:
- producer ID и non-reusable incarnation;
- ProducerClassV1 и producer registry revision;
- owner AuthorityRefV1 и его authority boundary;
- точный creation/write callsite или owner-controlled route identity;
- входные object/source revisions и полный parent lineage;
- output object type, representation/schema revision и transform revision;
- target/copy class и target identity/incarnation;
- tenant/security-domain/scope incarnation;
- recipient/audience/route, когда копия может покинуть текущую trust boundary;
- operation/attempt и OperationBindingV1 digest;
- retention-policy reference и deletion/copy-fence revision;
- producer lifecycle state, outstanding work identity и monotonic owner sequence.

Одноимённые producer IDs с разными incarnation не являются одной записью. Повторное использование ID не переносит старые permits, lineage, receipts или terminal state.

### 4.4 CopyIdentityV1 и custody

Каждый фактически созданный экземпляр получает отдельный immutable CopyIdentityV1:
- copy ID/incarnation;
- source object ID/incarnation/revision/digest;
- ordered parent/lineage digest;
- producer ID/incarnation и creation operation/attempt;
- exact target/storage/recipient identity и incarnation;
- representation/schema/transform revision;
- tenant/scope/security-domain binding;
- owner/custodian AuthorityRefV1;
- retention/deletion policy revision;
- creation sequence и current CopyFence/deletion frontier.

CopyCustodyRecordV1 фиксирует transfer lifecycle. Передача владельца допустима только при парных receipts: прежний owner подтверждает передачу точной CopyIdentityV1 и текущего obligation vector; новый owner подтверждает принятие того же copy digest, scope, retention/deletion state и outstanding obligations. До совпадения обе стороны остаются в census; timeout, handoff intent или изменение owner registry не завершают передачу.

Одна физическая или логическая копия не может исчезнуть из custody inventory между старым и новым владельцем. Parent generation, source object и derived copy имеют независимые copy identities.

### 4.5 Независимые producer и copy states

ProducerLifecycleV1:
- INVENTORY_OPEN;
- VERIFIED_COMPLETE;
- ACTIVE;
- FENCE_PENDING;
- FENCED;
- DRAIN_PENDING;
- TERMINAL;
- UNKNOWN;
- CONFLICT.

CopyCustodyStateV1:
- CREATED;
- OWNED;
- TRANSFER_PENDING;
- REMOTE_PENDING;
- RETAINED;
- TERMINAL_FOR_DECLARED_SCOPE;
- UNKNOWN;
- CONFLICT.

TERMINAL_FOR_DECLARED_SCOPE не является универсальным подтверждением физического или криптографического удаления. Для него всегда указывается, какие отдельные lifecycle obligations завершены, какие не входят в область и на каком основании.

Detached worker, delayed callback, retry queue, replay, restore builder и remote recipient сохраняются как отдельные in-flight/owner obligations до точного terminal receipt. Потеря heartbeat, TTL, process exit, broker ACK, отсутствие callback или coordinator timeout не завершают producer/copy state.

### 4.6 Семь независимых disposition receipts

Для одного CopyIdentityV1 создаются отдельные receipts с общим binding envelope, но с разными типами, issuer predicates и evidence. Закрытый registry outcome classes:

| Receipt type | Что именно подтверждает | Что не подтверждает |
|---|---|---|
| LogicalDeletionReceiptV1 | Canonical logical deletion/tombstone применён к точной object/copy identity | Физический purge, crypto erase, backup expiry, recipient erasure, OS reclaim |
| ServingDisablementReceiptV1 | Точная копия исключена из serving/read/cache/traversal paths в заявленной области | Logical deletion или физическое уничтожение |
| PhysicalPurgeReceiptV1 | Точный physical target подтверждает purge копии в пределах определённого storage boundary | Удаление других replicas/backups/recipient copies или crypto erase |
| CryptographicErasureReceiptV1 | Точная криптографическая область подтверждает уничтожение/непригодность ключевого материала, необходимого для расшифрования заявленной копии | Physical overwrite/reclaim или отсутствие plaintext copies вне указанной области |
| BackupPITRExpiryReceiptV1 | Указанный backup/PITR generation и replay horizon вышли из применимого restore range по owner rule | Удаление иных backup generations, snapshots или live replicas |
| RecipientErasureReceiptV1 | Точный remote recipient подтверждает erasure/disablement для названного recipient-side copy и scope | Удаление у других recipients/providers или локальное физическое reclaim |
| OSStorageReclaimReceiptV1 | Точный OS/filesystem/storage allocator подтверждает reclaim выделенного resource/allocation identity | Удаление логической записи или remote copies |

Каждый receipt MUST содержать:
- точный receipt type/schema revision;
- CopyIdentityV1 digest;
- object/source/parent lineage digest;
- target identity/incarnation и owner/issuer AuthorityRefV1;
- tenant/scope/security-domain binding;
- OperationBindingV1 digest, operation/attempt и fence/deletion epoch;
- exact outcome, evidence references/digests и monotonic owner sequence;
- declared scope, excluded targets и применимый completeness reference;
- retention/horizon reference с owner-defined semantics;
- verifier result и verifier identity, отделённые от issuer.

Receipt issuer MUST владеть соответствующим physical/logical boundary. Owner attestation не может заменить независимую проверку. Общий deletion receipt не может выступать alias всех семи типов.

### 4.7 CopyDispositionVectorV1

CopyDispositionVectorV1 содержит одну запись для каждого CopyIdentityV1 и отдельный typed result по каждой применимой outcome category. Домен:
- CONFIRMED;
- PENDING;
- NOT_APPLICABLE с owner-approved rule и evidence;
- UNKNOWN;
- CONFLICT.

Вектор различает отсутствие копии, неоконченный процесс, retained copy, non-serving copy и доказанное завершение каждого вида удаления. Для отсутствующего target допускается NO_COPY_CONFIRMED только при полной inventory witness для точного target class, scope и snapshot revision.

Вектор не может схлопывать независимые результаты в один флаг DELETED или ERASED. В частности:
- logical deletion + serving disablement не означает physical purge;
- physical purge одной replica не означает backup/PITR expiry;
- cryptographic erasure одного key domain не означает purge plaintext export;
- recipient ACK не означает RecipientErasureReceiptV1;
- освобождение allocator capacity не доказывает logical deletion;
- DRAINED не доказывает криптографическое уничтожение копии за пределами его declared census scope.

### 4.8 Producer/copy terminality и DRAINED

DRAINED для области, включающей копии, требует:
1. complete CopyProducerRegistryRootV1 для exact scope/revision;
2. complete producer/target/copy census, включая in-flight, detached, remote-pending, backup/PITR и retry/replay branches;
3. полный custody chain для каждого CopyIdentityV1;
4. owner-specific terminal receipts по каждому applicable copy outcome;
5. отсутствие LIVE, RETAINED, UNKNOWN, CONFLICT и missing obligations в scope;
6. independent verifier reconstruction полного census и terminal vector.

Retained copy может оставаться в отдельной non-serving retention/quarantine области, но не позволяет объявить DRAINED для исходной области, если копия входит в её scope.

### 4.9 Closure package для P1-04

Обязательные owner evidence:
- complete CopyProducerRegistryV1 с authoritative root, source set, revision vector, producer/target entries, exclusions и end-of-universe receipt;
- независимый in-flight/detached/retry/remote-pending producer census;
- immutable CopyIdentityV1 и custody lineage для каждой копии;
- paired ownership transfer receipts для каждой смены владельца;
- exact per-copy receipts для каждого заявленного logical/serving/physical/crypto/backup/recipient/OS outcome;
- restore/PITR inventory и high-water/fence evidence, запрещающие resurrection старой копии;
- complete per-copy outcome vector и verifier reconstruction.

Независимая проверка MUST подтвердить, что producer universe и target universe полны, каждый copy ID принадлежит ровно одному custody chain на каждой revision, in-flight/detached copies остаются blockers, ownership handoff не теряет obligation и каждый erasure claim опирается на receipt того же outcome class и того же target/incarnation.

**Pass predicate:** для exact registry revision и scope independent verifier реконструирует полный producer/copy/target set; каждая копия имеет непротиворечивый immutable custody lineage; все требуемые outcome categories имеют точные owner receipts либо валидное owner-approved NOT_APPLICABLE; отсутствуют UNKNOWN/CONFLICT и скрытые in-flight/remote/retained copies в заявленной terminal scope.

**Fail predicate:** хотя бы один неучтённый producer/target/copy, detached writer, ownership gap, missing/stale receipt, неполный backup/recipient census, неизвестный retention horizon или конфликт оставляет P1-04 OPEN. Затронутая область остаётся non-serving/UNKNOWN; DRAINED и erasure claim не разрешаются.

**Статус:** P1-04 остаётся OPEN. Реальные producer IDs, storage targets, retention horizons, issuers, verifier и receipts не представлены. Deletion/erasure/reclaim execution не выполнялось.

---

## 5. H1-R5-P1-05 — ActualUsePredicateV1, ActualUseReceiptV1 и legacy-writer cutover

**Статус:** P1 / OPEN.  
**Исходные якоря:** R5 §§4.4, 5.1, 7 и приложение A; R6 §§9, 13; R7 §§7, 10–12; H1 review R5+R6+R7 §5.  
**Цель:** отделить фактическое принятое семантическое действие от retrieval/activation/presentation и не включать reinforcement до доказанного legacy-writer fence.

### 5.1 SemanticUsePredicateRegistryV1

Каждый consumer, который претендует на ActualUse, MUST быть зарегистрирован в SemanticUsePredicateRegistryV1. Реестр является конечным для конкретной версии и operation classes. Registry record содержит:
- predicate ID и immutable revision;
- consumer AuthorityRefV1 и incarnation;
- OperationBindingV1 operation class и exact operation/attempt semantics;
- purpose/audience и allowed recipient boundary;
- точный object class и требуемую source-version granularity;
- формальное описание accepted action и observable outcome;
- positive acceptance predicate;
- negative/non-acceptance predicates;
- обязательный causal evidence schema;
- issuer identity и отдельный independent verifier identity/class;
- source/currentness/deletion dependencies;
- replay, duplicate, revoke и invalidation rules;
- registry owner approval и evidence digest.

Predicate MUST быть конечным и операционно проверяемым. Свободное описание «память была полезна» не является predicate. Consumer без зарегистрированного, owner-approved и independently verifiable predicate не может выдавать ACCEPTED ActualUse.

### 5.2 Явные отрицательные критерии

Каждое из следующих событий, по отдельности или в совокупности без зарегистрированного accepted action/outcome predicate и его causal evidence, MUST трактоваться как NOT_ACTUAL_USE:

- retrieval или candidate discovery;
- activation, inclusion в working set или context;
- embedding, indexing, summarization или transformation;
- ranking, score, salience, association или reinforcement candidate;
- cache hit, read, hydration или serialization;
- display, presentation, delivery или mention текста в ответе;
- inclusion memory text в prompt или tool arguments;
- transport/broker/provider ACK;
- log entry, metric, trace, access event или generated self-report;
- простое повторение model output текста из memory item.

Consumer-specific predicate может определить реальное действие, которое наступает после этих этапов, но само наличие одного из них не является доказательством фактического использования.

### 5.3 ActualUsePredicateV1 и ActualUseReceiptV1

ActualUsePredicateV1 задаёт:
- predicate ID/revision;
- exact consumer identity/incarnation;
- action ID/type и formal acceptance condition;
- object class и required immutable version;
- permitted purpose/audience/recipient;
- required outcome and causal chain;
- positive and negative cases;
- evidence freshness/ordering and replay rules.

ActualUseReceiptV1 MUST привязывать:
- receipt ID/type/schema revision;
- OperationBindingV1 digest и exact operation/attempt;
- canonical subject/delegation, tenant/scope incarnation;
- exact MemoryItem/MemoryCard/object ID, incarnation, version/revision и content digest;
- complete source and parent lineage digest;
- consumer ID/incarnation, predicate ID/revision, purpose/audience и recipient;
- concrete accepted action identity и action sequence;
- action input/outcome digest и immutable owner evidence references;
- causal evidence graph, который связывает exact object version с accepted action;
- current policy/visibility/deletion frontier на момент действия;
- issuer AuthorityRefV1/sequence;
- independent verifier identity, verification scope, result and evidence digest.

Causal evidence MUST доказывать, что именно указанная версия объекта внесла вклад в зарегистрированное действие по predicate. Совпадение строки, score correlation, retrieval order, prompt inclusion или последующее утверждение consumer не создают такую causal link автоматически.

Issuer MAY быть уполномоченным consumer evidence authority, но MUST быть отделён от независимого verifier. Retriever, ranker, cache, context composer, generator, transport handler или reinforcement writer не может сам подтвердить независимость собственного вывода. Verifier MUST получать source evidence, action/outcome evidence и lineage независимо от summary issuer.

### 5.4 ActualUse lifecycle

| State | Значение | Допустимый переход |
|---|---|---|
| CLAIMED | Предъявлена exact claim с object/version/predicate/operation binding | EVIDENCE_PENDING или REJECTED |
| EVIDENCE_PENDING | Сверяются action, outcome, causal chain и source lineage | ACCEPTED_VERIFIED, REJECTED или UNKNOWN |
| ACCEPTED_VERIFIED | Independent verifier подтвердил точный accepted predicate и causal evidence | Только в отдельно авторизованный downstream workflow |
| REJECTED | Predicate не выполнен, action отсутствует или evidence contradicted/invalid | Terminal для этой claim |
| UNKNOWN | Evidence неполно, owner/verifier отсутствует, lineage или порядок неясны | No reinforcement; остаётся UNKNOWN |
| INVALIDATED | До action изменились binding/source/predicate/authority revisions либо найден conflict/revocation | No acceptance для этого attempt; требуется новая допустимая claim |

Каждый receipt относится к одной operation/attempt, exact source revision и predicate revision. Повтор той же claim и того же evidence digest идемпотентен. Тот же receipt ID с другим digest — CONFLICT. Изменённый source version, parent lineage, predicate revision, recipient, action outcome или attempt не наследует ACCEPTED_VERIFIED от предыдущего receipt.

Ревокация/deletion до accepted action не допускает использование старой authority. Если deletion или revocation наступили после совершённого действия, historical receipt не превращается в право дальнейшего чтения, reinforcement или повторного использования содержимого. Pending downstream processing блокируется до проверки текущей deletion/retention policy. Сам receipt хранится только в пределах отдельной owner-approved evidence retention policy; срок в этом предложении не задаётся.

### 5.5 LegacyWriterRegistryV1

До любого reinforcement cutover требуется полный LegacyWriterRegistryV1. Это конечный реестр обнаруженных writer instances и их write routes для заданной registry revision. Закрытые категории discovery:
- synchronous application writers;
- background/async workers и child tasks;
- retry, replay, recovery и repair writers;
- import, backfill, migration и administrative writers;
- cache/projection/derived-feedback writers;
- delayed callback, queue consumer и detached writer paths;
- иные owner-discovered write authorities, если их наличие подтверждено authoritative source set.

Категории задают discovery scope, а не утверждают, что каждый класс реально присутствует.

Каждая LegacyWriterEntryV1 MUST содержать:
- writer ID/incarnation и owner AuthorityRefV1;
- exact callsite/route/entrypoint identity;
- source object and parent lineage scope;
- write destination/namespace/table/object class как owner-supplied typed references, без выдумывания реальных имён;
- representation/schema/transform revision;
- authority/purpose/consumer context;
- process/worker/queue/replay identity и detached child relation;
- allowed write mode и текущий fence/cutover epoch;
- credential/permit identity class, без раскрытия секретов;
- in-flight and delayed-work census reference;
- registry revision, source digest и owner evidence.

Completeness receipt MUST перечислять authoritative discovery sources, revision vector, in-scope writer instances, excluded candidates с причиной, write targets, in-flight/detached/retry census и independent verifier. Самодекларация текущего reinforcement service не подтверждает отсутствие других writers.

### 5.6 LegacyWriterFenceV1 и cutover protocol

Предлагается отдельная последовательность cutover, не включающая самовольное enablement:

1. INVENTORY_OPEN — собирается полный LegacyWriterRegistryV1.
2. INVENTORY_VERIFIED — независимый verifier подтвердил полноту источников, writer instances и destinations.
3. CUTOVER_INTENT — уполномоченный owner создаёт immutable cutover intent с точным scope и target fence epoch.
4. WRITE_ADMISSION_CLOSED — каждый writer owner закрывает создание новых legacy writes на точной source/destination boundary и выдаёт LegacyWriterFenceReceiptV1.
5. IN_FLIGHT_RECONCILING — все уже начатые операции, detached children, queued/retry/replay callbacks и delayed messages связываются с исходным attempt.
6. LEGACY_WRITERS_DRAINED — каждый writer и destination выдали exact terminal no-further-write receipt; owner census не содержит активных или неизвестных writers.
7. INDEPENDENTLY_VERIFIED — verifier независимо подтверждает registry completeness, все fence receipts, отсутствие допустимого legacy write path и завершение старых in-flight writes.
8. CUTOVER_ELIGIBLE — пакет доказательств передан H0 и owners для отдельного решения о cutover. Это состояние не включает writer и не предоставляет implementation authority.
9. CUTOVER_AUTHORIZED — отдельное явное решение уполномоченного проектного органа и owners; без него reinforcement остаётся выключенным.

Любой неизвестный writer, destination, credential/authority, detached task, delayed callback, retry path или receipt оставляет cutover в UNKNOWN/RECONCILING. Fence request или shutdown сигнал не доказывает, что writer больше не способен изменить destination. Cutover receipt MUST быть привязан к точным registry revision, scope, destination set и fence epoch.

### 5.7 Closure package для P1-05

Обязательные owner evidence:
- complete SemanticUsePredicateRegistryV1;
- positive/negative consumer vectors;
- exact action/outcome evidence;
- exact source/parent lineage;
- issuer/verifier separation;
- replay/conflict/revocation cases;
- LegacyWriterRegistryV1 completeness witness;
- per-writer fence/drain receipts;
- independent final cutover assessment;
- отдельное explicit cutover decision H0/authorized owner.

**Pass predicate:** независимый verifier подтверждает конечный набор реальных consumers и predicates, causal mapping каждого accepted receipt к точному объекту/версии/действию, отсутствие self-attestation, replay safety, а также полную инвентаризацию и fencing каждого legacy writer/destination. H0/authorized owner separately records cutover decision. До выполнения всего предиката глобальный статус остаётся LEGACY_DISABLED / ActualUse NOT IMPLEMENTED.

**Fail predicate:** consumer/predicate вне registry, causal gap, owner/verifier overlap, duplicate/conflict, source drift, unknown writer/target, missing fence/drain receipt или отсутствие отдельного cutover decision сохраняют P1-05 OPEN и reinforcement DISABLED.

**Статус:** P1-05 остаётся OPEN. Реальные consumer predicates, accepted-action evidence, writer inventory и cutover receipts отсутствуют. ActualUse и legacy cutover не запускались.

---

## 6. H1-R5-P2-01 — O38 ObserverProfile и PublicInputEquivalence

**Статус:** P2 / OPEN; O38 NOT APPROVED.  
**Исходные якоря:** R5 §4.10, §5.1, §6 и Appendix A §8; R7 §§2, 6 и 10; H1 review R5+R6+R7 §6.

### 6.1 ObserverProfileV1

Каждая O38 claim MUST ссылаться на immutable ObserverProfileV1:
- profile ID/revision;
- observer class и capability set;
- разрешённые public inputs и trust/environment assumptions;
- operation/request scope и observation window;
- tenant/scope relation under comparison;
- channel registry revision;
- repeated/adaptive query composition scope;
- explicit exclusions и причины;
- owner issuer и independent evaluator.

PublicInputEquivalenceV1 MUST определять, какие именно пары состояний считаются эквивалентными для данного observer и profile. Эквивалентность нельзя выводить из одинакового request payload, если различаются public input, environment, caller capabilities или observation history.

### 6.2 ObservableChannelRegistryV1

Registry MUST покрывать все каналы, доступные указанному observer в declared scope. Минимальные классы:
- response body, status, headers и response size;
- candidate existence, counts, ordering, ranking, score visibility, pagination, cursor и frontier;
- cache hit/miss, freshness, retry и fallback behavior;
- latency/timing, queue wait, resource contention и availability;
- error class, timeout, denial and partial/unavailable outcomes;
- fairness cohort, progress and terminal denominator where observable;
- telemetry, logs, dashboard exports, raw receipt/manifest references;
- recipient/provider response and acknowledgement where exposed.

Этот список задаёт минимальные категории анализа, а не факт существования каждой поверхности. Каждая категория получает одно из двух доказуемых решений: in-scope with owner evidence, либо NOT_APPLICABLE under an approved observer profile. Отсутствие inventory evidence — UNKNOWN, не пустой channel set.

### 6.3 O38 paired-world evaluation

O38 paired-world evaluation MUST:
1. pin exact ObserverProfileV1, PublicInputEquivalenceV1 and channel registry revision;
2. define controlled environment and the complete pair of worlds;
3. prove that public inputs and approved environment are equivalent;
4. vary only the protected/private fact under examination;
5. collect the joint observable vector from every in-scope channel;
6. include repeated and adaptive queries across the declared composition window;
7. include error, fallback, retry, cache, queue, telemetry and recovery paths in declared scope;
8. evaluate approved LeakagePolicy and cumulative observation history;
9. produce immutable evaluation receipt and unresolved-exception list;
10. undergo independent channel inventory review and independent recomputation.

Отдельная body/status equality не закрывает joint channel equivalence. Отсутствующая channel evidence, incomplete observer capability, incomparable public inputs или неизвестная composition rule приводят к UNKNOWN.

### 6.4 O38EvaluationReceiptV1 и closure

Receipt MUST bind profile, equivalence relation, channel registry, environment revision, paired-world inputs, observation vectors, query history, analysis method, owner-approved leakage policy, evaluator identity и evidence digest.

**Pass predicate:** независимый evaluator подтверждает полноту observer/channel/profile для exact scope, equivalence исходных public inputs, reproducibility observed vector и соответствие owner-approved leakage policy для одиночных и повторных/adaptive запросов.

**Fail predicate:** неизвестный observer, channel, public input, environment, repeated-query interaction, unresolved exception или отсутствие независимой оценки означает O38 NOT APPROVED и P2-01 OPEN. Числовые threshold/leakage bounds здесь не назначаются.

---

## 7. H1-R5-P2-02 — TelemetryPrivacyUnit, adjacency и cumulative release accountant

**Статус:** P2 / OPEN.  
**Исходные якоря:** R5 §§5.1, 6 и Appendix A §9; R7 §10; H1 review R5+R6+R7 §6.

### 7.1 PrivacyReleasePolicyV1

До любого telemetry disclosure владелец MUST определить и зафиксировать:
- privacy-unit identity/type;
- adjacency relation для точного data/release class;
- contribution bound и sensitivity semantics;
- mechanism identity/revision и все его обязательные параметры;
- canonical query/release family;
- approved audience/recipient/channel;
- composition domain и accounting epoch/reset rule;
- release owner/issuer и separate accountant verifier.

Ни единица privacy, ни adjacency, contribution bound, sensitivity, mechanism parameters, budget, reset period или numeric threshold не назначаются этим документом.

### 7.2 CanonicalTelemetryReleaseIdentityV1

Release identity MUST учитывать семантически эквивалентные, пересекающиеся и adaptively related queries независимо от invocation ID, consumer, recipient и channel. Binding MUST включать:
- metric/schema revision;
- query/filter/projection и dimension set;
- cohort/privacy-unit set и declared contribution window;
- consumer/purpose/audience/recipient/channel;
- observation window/epoch;
- mechanism revision;
- public output/envelope revision;
- predecessor/overlap lineage to prior releases.

Изменение request ID, recipient label или transport channel не сбрасывает cumulative composition. Неизвестное overlap считается UNKNOWN и блокирует release.

### 7.3 Reservation и durable release ledger

Каждый release MUST получить atomic reservation/spend в owner-controlled accountant до первой возможной внешней disclosure. Receipt binds canonical release identity, privacy-unit set, mechanism, audience/channel, budget epoch, prior-release lineage и reserved/spent amount в owner-defined unit.

Если release мог пересечь disclosure boundary, timeout, crash, lost response, retry, replay или отсутствие ACK не возвращают budget. Состояние остаётся RELEASE_MAY_HAVE_OCCURRED / RELEASE_UNKNOWN и сохраняет conservatively charged amount до exact owner terminal evidence. Refund допускается только по receipt ответственного release boundary, который доказывает NO_RELEASE для того же release identity.

Cumulative accountant MUST учитывать все применимые previous releases, включая другой consumer, recipient, channel и equivalent/adaptive query family. Budget reservation и release ledger должны быть durable, replay-safe и non-overwriting; same identity/same digest — idempotent, changed digest — conflict/quarantine.

### 7.4 Independent accounting и closure

Independent accountant verifier MUST реконструировать privacy-unit/adjacency scope, complete release inventory, overlap lineage и cumulative spend из authoritative ledger, а не повторять расчёт issuer. Он проверяет equivalent query IDs, changed invocation IDs, cross-channel release, overlapping cohorts, adaptive sequence, crash after spend and before response, late release receipt and replay.

**Pass predicate:** owner-approved unit/adjacency/mechanism/bounds/budget semantics exist for exact release class; canonical release inventory is complete; cumulative accountant independently reproduces all prior and current spends; reservation precedes disclosure; unresolved release remains charged/UNKNOWN.

**Fail predicate:** unknown privacy unit/adjacency, sensitivity, mechanism, budget, query overlap, missing release, stale accountant, uncertain disclosure outcome or issuer/verifier self-review blocks telemetry disclosure. P2-02 remains OPEN. O38 and observer access controls remain separate; passing accountant cannot approve all-channel noninterference.

---

## 8. H1-R5-P2-03 — Field/alias/representation/transform completeness catalog

**Статус:** P2 / OPEN / OWNER_UNKNOWN.  
**Исходные якоря:** R5 §§5.1 и 10, Appendix A §10; R6 §3; H1 review R5+R6+R7 §6.

### 8.1 Сохранение существующего registry contract

R5 предлагает сохранить форму R4 field/representation registry и закрыть P2-03 через owner evidence, если этот shape способен выразить фактические obligations. Этот overlay сохраняет такое решение: он не вводит новые поля данных, реальные имена, allowlists или владельцев и не объявляет registry заполненным.

OperationBindingV1 в R6 — canonical security-context binding registry. Он не является заменой полного каталога самих data fields, aliases, nested/derived representations, transforms и их lineage.

### 8.2 Required DataRepresentationCatalog evidence

Владелец данных/schema/consumer MUST предоставить complete catalog для объявленных supported schemas/representations с:
- canonical field identity и immutable schema/field revision;
- source object/schema и exact source lineage;
- labels/InstructionTaint и provenance semantics;
- all aliases, normalization/equivalence rules и alias revisions;
- nested, flattened, aggregated, derived и serialized representations;
- transform identity/revision и input/output mapping;
- field omission/renaming/default/coercion rules;
- purpose/consumer/recipient/channel/sink allowlists;
- migration, invalidation и compatibility receipts;
- полный scope supported consumers and output paths;
- authoritative source set и completeness receipt.

Каждая transform/alias/schema revision должна иметь explicit mapping для каждой supported output representation. Unknown transform, alias, field, lineage или revision не может сериализоваться в protected output.

### 8.3 Independent completeness check

Verifier MUST сравнить каталог с authoritative schema registry, supported consumer/output inventories и реальными owner-supplied representation maps; проверить все nested/derived relations; подтвердить отсутствие неучтённого alias/transform/output; и воспроизвести invalidation behavior при revision drift.

**Pass predicate:** независимая реконструкция подтверждает, что каждый поддерживаемый field/alias/representation/transform в exact catalog revision присутствует, имеет complete lineage и explicit policy/taint transfer, а unknown entry блокирует output.

**Fail predicate:** missing schema/owner, incomplete representation universe, absent alias map, unknown transform, unexplained field omission, lineage gap или unverifiable migration leaves P2-03 OPEN / OWNER_UNKNOWN.

Если actual required data нельзя выразить существующей R4 registry shape, это отдельное решение H0 о successor amendment. Этот документ не предполагает наличие такого дефекта.

---

## 9. H1-R5-P2-04 — Canonical external error envelope и fresh fallback admission

**Статус:** P2 / OPEN.  
**Исходные якоря:** R5 §§4.2, 4.10, 5.1, 6 и Appendix A §11; R7 §§2, 4, 6; H1 review R5+R6+R7 §6.

### 9.1 ExternalErrorEnvelopeProfileV1

Для каждого approved recipient/channel profile владелец MUST определить versioned mapping внутреннего исхода в canonical public outcome class. Profile MUST bind:
- profile/schema revision;
- recipient, audience, channel и route incarnation;
- ObserverProfileV1 и PublicInputEquivalence revision;
- internal outcome category → public class mapping;
- допустимые public status/body/header field classes;
- response size class;
- pagination/cursor/frontier semantics;
- cache, retry and timing behavior;
- error, unavailable, partial and fallback behavior;
- policy/visibility/deletion/currentness dependencies;
- issuer and independent verifier references.

Внутренние authority IDs, tenant identities, source topology, candidate existence/count, private reason codes, owner receipts и hidden resource/fairness signals не выходят в public envelope, если точное поле/канал не включено в отдельное owner-approved disclosure rule и текущий disclosure permit.

### 9.2 FallbackAdmissionBindingV1

Fallback — новая protected operation и требует fresh admission. FallbackAdmissionBindingV1 MUST bind:
- new exact operation/attempt and OperationBindingV1 digest;
- canonical subject/delegation, tenant/scope incarnation;
- consumer/purpose/audience и concrete recipient/route/channel;
- current PolicyRevision, visibility/read boundary, source/parent lineage and deletion frontier;
- exact fallback operation and allowed output schema;
- current observer/error-envelope profile revision;
- one-use disclosure/dispatch permit and currentness fence;
- fresh owner admission and monotonic commit sequence.

Fallback MUST NOT inherit failed operation's Allow, candidate set, cached payload, cursor, recipient, channel, permit, ticket, policy/deletion snapshot or resource success. Any changed recipient, scope, purpose, route, payload, field set or currentness revision requires new admission and new downstream permit/dispatch commit.

If fallback uses an external send, the final DispatchAuthorizationCommit and AuthorityCurrentnessFenceLogV1 protocol from R6/R7 apply. If the required currentness or observer profile cannot be checked, external fallback is denied or returns only the previously approved fail-closed public class.

### 9.3 Error/fallback equivalence и closure

Paired-world O38 evaluation MUST cover internal outcomes that should map to the same public class, including absent versus present-but-denied resources, authority unknown, stale revision, capacity denial, quarantine/fence uncertainty, timeout, retry, cache miss/hit and fallback. It must compare the joint observable vector across body/status/headers/size/cursor/cache/retry/timing/error class and any other declared channel.

**Pass predicate:** for exact recipient/channel/profile revision, owner-approved canonical mapping and fallback admission are complete; every fallback obtains fresh authorization; independent evaluator confirms required public equivalence across all observer channels and repeated queries.

**Fail predicate:** missing public class/channel mapping, leaked internal reason/identity/count, fallback reuse of stale permission, absent final recipient/currentness check или unresolved O38 exception leaves P2-04 OPEN and affected external fallback unavailable.

---

## 10. Cross-finding dependencies и closure ordering

Ни один раздел не закрывается изолированно там, где он зависит от другого H1 control:

| Область | Required dependency |
|---|---|
| CopyProducerRegistry completeness | Canonical OperationBinding/security context, immutable source/parent lineage, exact owner/target identity, independent enumeration root |
| Copy deletion/erasure | Current privacy-deletion frontier, CopyFence, per-target owner authority, recipient/backup/restore boundary, distinct outcome receipts |
| ActualUse | Exact admitted source version, current deletion/ACL, finite consumer predicate, causal action proof, independent verifier |
| Legacy writer cutover | Complete LegacyWriterRegistry, exact destination inventory, per-writer fence, in-flight/detached drain, separate explicit cutover authority |
| O38 | Complete observable channel inventory, approved observer profile, public-input equivalence, repeated/adaptive composition |
| Telemetry accountant | Approved privacy unit/adjacency, complete release identities, mechanism/bounds, durable spend ledger, independent recomputation |
| Field/representation catalog | Complete schema/alias/transform lineage, taint transfer, consumer and sink coverage |
| Error/fallback | Canonical envelope, fresh admission, final dispatch authorization, O38 evaluation |

Предлагаемый порядок:
1. Complete canonical context and authoritative source registries.
2. Verify producer/copy/writer/field/channel/release universes.
3. Establish exact currentness, deletion, ownership and fence receipts.
4. Validate per-copy outcome vectors and ActualUse causal receipts.
5. Reconcile telemetry query/release inventory and cumulative accounting before disclosure.
6. Enforce canonical public error mapping and fresh fallback admission.
7. Have independent verifiers reproduce each relevant closure predicate.
8. Submit exact artifact/evidence set for H0 decision; no report itself grants adoption or cutover.

A missing prerequisite keeps the dependent claim UNKNOWN/OPEN; it does not become NOT_APPLICABLE through ordering.

---

## 11. Consolidated closure matrix

| Finding | Required operative contract/evidence | Independent closure test | Fail-closed state | Status |
|---|---|---|---|---|
| P1-04 | Complete CopyProducerRegistryV1, CopyIdentity/Custody, transfer receipts, seven distinct copy disposition receipt classes, complete remote/in-flight/backup/restore census | Reconstruct exact producer/copy/target universe and verify each outcome against its owner and target | UNKNOWN / non-serving / retained; no DRAINED or erasure claim | OPEN |
| P1-05 | SemanticUsePredicateRegistryV1, ActualUsePredicateV1/ReceiptV1, causal action/outcome chain, independent verifier, complete LegacyWriterRegistryV1 and per-writer fence/drain | Reconstruct accepted action to exact object/version; enumerate and fence every legacy writer/destination | No ACCEPTED ActualUse; LEGACY_DISABLED | OPEN |
| P2-01 | ObserverProfileV1, PublicInputEquivalenceV1, complete ObservableChannelRegistryV1 and O38EvaluationReceiptV1 | Paired-world joint-channel and repeated/adaptive evaluation | O38 NOT APPROVED | OPEN |
| P2-02 | PrivacyReleasePolicyV1, privacy unit/adjacency, canonical release identity, complete spend ledger and accountant verifier | Independent cumulative composition and crash/replay/no-release reconstruction | No telemetry release for unknown scope/accounting | OPEN |
| P2-03 | Complete DataRepresentationCatalog and owner-approved completeness/lineage/transform evidence | Compare supported schemas, aliases, derived representations and consumers independently | Block unknown field/alias/transform serialization | OPEN |
| P2-04 | ExternalErrorEnvelopeProfileV1, FallbackAdmissionBindingV1, final recipient/currentness fence and O38 mapping | Paired-world public envelope/fallback parity over all declared channels | Deny stale/unknown fallback; no internal-reason disclosure | OPEN |

### 11.1 Evidence maturity

Предлагаются только следующие отдельные evidence classes:
- CONTRACT — нормативный тип, state, transition, guard and predicate;
- OWNER_EVIDENCE — receipt/inventory/registry от реального владельца;
- INDEPENDENT_VERIFICATION — отдельная reconstruction/recomputation;
- EXECUTED — результат отдельного разрешённого execution task;
- VERIFIED — independent verifier подтверждает exact evidence package;
- UNKNOWN — prerequisite не доказан.

DESIGN ONLY proposal не переводится в OWNER_EVIDENCE. Owner receipt не переводится автоматически в INDEPENDENT_VERIFICATION. Документный quality PASS не меняет ни один технический статус.

---

## 12. Hostile schedules — дизайн, не исполнение

Все сценарии ниже являются будущими requirements и остаются DESIGN ONLY / NOT AUTHORIZED / NOT RUN:

1. Producer omission: удалить один producer/target из derived inventory, сохранив hash; независимая сверка должна обнаружить неполноту.
2. Detached producer: закрыть основной writer, оставив detached callback/retry/replay worker; отсутствие heartbeat не должно давать terminal receipt.
3. Ownership handoff gap: старый owner сообщает transfer-out, новый не подтверждает тот же copy digest; obligation остаётся у обоих до reconciliation.
4. Outcome substitution: logical deletion receipt предъявляется как physical purge, crypto erase или backup expiry; verifier обязан отклонить type mismatch.
5. Remote recipient uncertainty: recipient ACK присутствует, recipient erasure receipt отсутствует; copy остаётся REMOTE_PENDING/UNKNOWN.
6. Restore resurrection: backup/PITR snapshot до deletion применяется после нового deletion high-water; serving запрещён до current fence и owner receipts.
7. ActualUse false positive: retrieval, rank, embedding, cache hit, context inclusion, display, tool-argument inclusion, ACK или generated self-report без accepted action/outcome; receipt не принимается.
8. ActualUse source drift: source version/parent lineage или predicate revision меняется между action и verification; old receipt не применяется к новой версии.
9. ActualUse replay/conflict: same receipt/digest replay idempotent; same receipt ID/different digest или другой attempt — conflict/UNKNOWN.
10. Legacy writer omission: один offline/import/replay/repair/detached writer не попал в inventory; cutover не может перейти в CUTOVER_ELIGIBLE.
11. Legacy late write: старый writer отправляет late callback после fence; write должен быть отклонён, а obligation оставлен до exact owner terminal proof.
12. Cross-tenant ActualUse: receipt с одинаковым object label, но другим principal/scope incarnation не может быть перенесён.
13. Observer absent/denied pair: absent vs present-but-denied states сравниваются по всем channel dimensions; необъяснённое отличие блокирует O38.
14. Adaptive telemetry query: эквивалентные/overlapping queries с разными invocation IDs, consumers и recipients учитываются одним cumulative accountant.
15. Possible telemetry release: crash после spend reservation и до response; budget не возвращается без authoritative NO_RELEASE receipt.
16. Representation omission: nested alias/derived output отсутствует в catalog; serialization блокируется.
17. Fallback stale permit: initial recipient/policy/deletion changes before fallback; fresh binding required, old Allow/permit rejected.
18. Error side-channel: разные internal outcomes mapped to same required public class; size/cursor/cache/timing/retry differences включены в O38 analysis.

Никакие fixtures, test harness, proof runner, model checker, database, network call, recipient interaction, deletion, erasure или restore operation в этой задаче не выполнялись.

---

## 13. Explicit non-claims и запреты на promotion

Этот overlay не устанавливает:
- фактический список producers, copies, recipients, backups, replicas, writers, consumers, fields, aliases, transforms или observable channels;
- реальные issuer/owner/verifier identities, credentials, signing keys или authority roots;
- retention horizons, backup/PITR windows, deletion deadlines или physical reclaim times;
- privacy unit, adjacency, mechanism, numeric budget, sensitivity, contribution bound или O38 threshold;
- фактический accepted ActualUse, работающий semantic reinforcement или успешный legacy-writer cutover;
- runtime erasure, no-resurrection, no-leakage, complete DRAINED или serving guarantee.

Owner values и numeric limits остаются OWNER_UNKNOWN/TBD до независимого authoritative evidence. Никакие числовые параметры, конкретные owner names, producer IDs, destination names, service names, timing thresholds или allow policies не выдуманы.

P1-04/P1-05/P2-01/P2-02/P2-03/P2-04 остаются OPEN. H1 proposal ledger и независимый H1 cross-review ledger остаются раздельными. HIST-EG-P0 остаётся OPEN; O38 остаётся NOT APPROVED; LEGACY_DISABLED и ActualUse NOT IMPLEMENTED сохраняются. H2/H3 findings и их severities не меняются.

Ни одна часть этого текста не является security sign-off, technical acceptance, owner adoption, normative freeze, Gate 3 passage, Stage B readiness или implementation authority.

---

## 14. Итоговое заключение H1

R5 + R6 + R7 дают существенную основу для OperationBinding, currentness barrier, dispatch authorization, cache use, taint, allocation и fence/drain semantics. Тем не менее без встроенного и проверяемого CopyProducer/copy-outcome lifecycle, ActualUse/legacy-writer contract, O38/accounting evidence, full data representation catalog и canonical error/fallback contract оставшиеся H1 obligations нельзя считать закрытыми.

Предложенный overlay определяет эти недостающие нормативные структуры и evidence predicates, не утверждая наличие реализаций или владельцев. Он должен пройти отдельное решение H0 и owner review; затем отдельные independent verification и execution tasks с собственными разрешениями.

**Финальная рекомендация H1: MODIFY / WITHHOLD.** Все шесть исходных H1 P1 и четыре H1 P2 остаются OPEN. Cross-review P1=2/P2=2 остаётся отдельным OPEN ledger. HIST-EG-P0 остаётся OPEN. O38 NOT APPROVED. Legacy reinforcement LEGACY_DISABLED. ActualUse NOT IMPLEMENTED.

**Итоговый статус документа:** DESIGN ONLY / NOT ACCEPTED / NOT ADOPTED / NOT FROZEN.  
**Implementation / test / proof / model-check / benchmark / runtime authority:** NOT GRANTED.

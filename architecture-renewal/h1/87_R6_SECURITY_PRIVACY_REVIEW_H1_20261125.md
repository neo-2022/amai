# H1 — независимая security/privacy-проверка интегрированного R5 + формального R6

**Document ID:** AMAI-H1-R5-R6-SECURITY-PRIVACY-REVIEW-20261127  
**TaskCtl:** AMAI-20261125-c7c2acfc  
**TaskCtl session:** 4c03c2c9-6ab1-451d-bcda-80b4be05e0b0  
**Role:** H1 — безопасность, приватность, tenant isolation и trust boundaries  
**Parent metadata:** AMAI-20261111-8091f46a  
**Результат проверки:** MODIFY / WITHHOLD — NOT ACCEPTED  
**Тип проверки:** независимая статическая документарная проверка точных R5/R6 артефактов  
**Единственный выход:** architecture-renewal/h1/87_R6_SECURITY_PRIVACY_REVIEW_H1_20261125.md  
**Доказательства исполнения:** TESTS / PROOFS / MODEL CHECK / BUILD / RUNTIME NOT RUN

---

## 1. Итоговое заключение

R5 и R6 существенно укрепляют security/privacy-контракт. R5 формулирует сквозную привязку операции, независимую admission-проверку каждого waiter, отдельную историческую authority frontier, монотонное наследование taint, one-use EgressTicket, финальную проверку перед egress, запрет подмены ACL/disclosure/restore разрешениями на resource/fence state и требования к наблюдательской приватности. R6 придаёт этим требованиям конкретную структуру: OperationBindingV1, закрытый формат полей и присутствия, witness полноты candidate universe, total settlement algebra, ticket-before-consume protocol, serialized dispatch fence, cache-use pin, total restore transition function, taint lattice и scalar-oracle traceability.

Особенно важное исправление R6 — явная замена старого порядка R5, в котором one-use permits потреблялись до сохранения EgressTicket. R6 требует сначала сохранить ticket, затем выполнить финальный DispatchAuthorizationCommit, и только после него разрешать физическую отправку. Этот порядок является правильным направлением нормативного исправления и должен остаться единственным действующим порядком в следующем интегрированном successor.

Однако документарная полнота пока не равна доказанной полноте authority и реализации. По результатам этой проверки остаются четыре группы незакрытых security/privacy-требований:

1. **P1 — каноническая security identity и полнота source/parent/authority frontier.** Формальная структура R6 значительно точнее R5, но точная семантика отдельного security namespace, доказательство полноты всех parent/source references и полноты authority revision vector остаются зависимыми от owner-backed источников и независимого доказательства полноты.
2. **P1 — фактическая сериализация dispatch/revocation/deletion и owner consumption.** R6 задаёт последовательность и общий fence log, но реальные issuer/provider owners, обязательное следование единому порядку всеми участниками и терминальные доказательства физического send/no-send не представлены.
3. **P2 — O38, observer surface и телеметрия.** Нормативные запреты и область наблюдаемости перечислены, но фактическая инвентаризация каналов/полей/читателей/сроков и количественная защита от differencing отсутствуют. O38 остаётся NOT APPROVED.
4. **P2 — доказуемость N/A, field catalog и permission boundary.** R6 делает NOT_APPLICABLE типизированным и ограниченным registry, но одного digest поля недостаточно для независимой проверки фактического issuer/source/predicate; реальные field/transform/sink и public-error/fallback matrices не предъявлены. Запрет подмены ACL/disclosure/restore operational состояниями сформулирован, но его фактические enforcement points не подтверждены.

Это документарные остаточные требования и пробелы owner evidence. **Не установлено**, что в Amai существует runtime-эксплуатация, межтенантная утечка, unsafe ALLOW, повторная отправка или обход ACL. Такие утверждения потребовали бы отдельного разрешённого воспроизведения и execution evidence; в этой задаче оно запрещено и не выполнялось.

### 1.1 Disposition

| Объект | Результат |
|---|---|
| R5 + R6 combined contract | **MODIFY / WITHHOLD — NOT ACCEPTED** |
| H1 security/privacy review | Завершена как документарная проверка разрешённых R5/R6 источников |
| H1 R5 P0/P1/P2/P3 ledger | P0=0 / P1=6 / P2=4 / P3=0; все findings OPEN |
| H1 R5 cross-review of H2 R5 | Локальные P1=2 / P2=2 остаются открытыми документарными требованиями |
| H1 R2/WMA HIST-EG-P0 | OPEN; в рамках этой задачи не воспроизводился заново |
| H1 inherited findings | OPEN |
| H2 R5 ledger | P0=0 / P1=4 / P2=5 / P3=1; без изменения |
| H3 F01–F11 | P0=0 / P1=6 / P2=5 / P3=0; все OPEN |
| O38 | NOT APPROVED |
| O32 | UNKNOWN |
| ActualUse | NOT IMPLEMENTED |
| Legacy reinforcement | LEGACY_DISABLED |
| Gate 3 | NOT PASSED |
| Security sign-off / owner adoption / architecture freeze | NOT GRANTED |
| Stage B implementation | NOT AUTHORIZED |
| Stage C | EXCLUDED |

Severity ledgers H1, H2, H3 и companion pre-audits имеют пересекающиеся исходные области. Их нельзя суммировать в единый искусственный severity total. Настоящая проверка не закрывает, не объединяет, не перенумеровывает и не снижает severity исходных findings.

---

## 2. Точная доказательная база и метод

### 2.1 Разрешённые входы

| Вход | SHA-256 | Физические строки | Байты | File metadata | Пустой EOF |
|---|---|---:|---:|---|---:|
| architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a | 4 060 | 383 215 | regular; mode 0600; inode 111055841; device 66306; nlink 1 | 4061 |
| architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40 | 709 | 63 986 | regular; mode 0600; inode 111019254; device 66306; nlink 1 | 710 |

Обе версии были зафиксированы TaskCtl-карточкой #c7. Для обоих файлов PRE fingerprint снят после получения официальных READ leases и до чтения. Каждый файл последовательно прочитан от строки 1 до пустого EOF. POST fingerprint снят после чтения. SHA-256, line count, byte count, type, mode, inode, device и nlink в PRE/POST совпали с карточкой и друг с другом.

R5 был прочитан последовательными диапазонами до пустого EOF 4061. При ограничении размера одного read-result инструмент вернул диапазон 1401–1756; отсутствовавший диапазон 1757–1800 был прочитан отдельным вызовом до продолжения чтения. Повторного чтения уже подтверждённых диапазонов для восстановления текста не выполнялось.

R6 был прочитан последовательными диапазонами до пустого EOF 710. Ни один из двух источников не изменялся.

### 2.2 Единственные разрешённые файловые аренды

Одним атомарным вызовом были получены ровно три аренды:
- READ — R5/86;
- READ — R6/87;
- WRITE — единственный выход H1/87.

Независимый tools/locks.sh census подтвердил три активные записи под текущими H1 account/role и TaskCtl session audit. Повторная проверка перед созданием этого отчёта подтвердила все три аренды. На выходной путь до создания была выполнена проверка отсутствия.

### 2.3 Фактически выполненные операции и ограничения

Выполнено:
1. Принято явное назначение H0 на существующую TaskCtl-задачу #c7.
2. Создана свежая H1 TaskCtl session; проверены exact card, parent metadata и три завершённые зависимости.
3. Claim выполнен только для AMAI-20261125-c7c2acfc.
4. Получены только две READ и одна WRITE аренды, указанные в карточке.
5. Выполнены PRE, полное последовательное чтение R5/R6 до пустого EOF и POST.
6. Выполнена статическая проверка разделов, перечисленных в §3 настоящего отчёта.

Первый PRE-вызов был запущен в workbench workspace, где repository path отсутствует; stat вернул ENOENT. Команда не прочитала и не изменила source. PRE немедленно повторён в project workspace; именно этот успешный PRE является доказательной точкой, а все последующие reads выполнялись в project workspace.

В этой задаче не выполнялись тесты, proofs, model-check, builds, benchmarks, fixtures, runtime, host/cgroup, VM/QEMU, DB, SQL, network, restore, deployment, service или indexing операции. Не открывались R4 base, H3 review artifact, individual annex source files, R4/R5/R6 другие версии, Crosswalk R2 D2 201–386 и производные, Chat2Agent source/runtime либо другие проектные документы.

---

## 3. Область проверки и точные anchors

Основная оценка R5 охватывала:
- §§3.1–3.3 — canonical authority/identity, evidence maturity и fail-closed composition (строки 66–81);
- §4.1 — security-context binding и OperationBindingV1 (строка 87);
- §4.2 — candidate completeness, staged admission и per-waiter SingleFlight (строка 103);
- §4.3 — HistoricalAsKnown и privacy-deletion frontier (строка 115);
- §4.4 — WMA lifecycle, taint и Top-K completeness (строка 121);
- §4.8 — cache use pin и final egress authorization (строка 164);
- §4.9 — operational fences/quarantine/restore (строка 177);
- §4.10 — fairness, telemetry privacy и observer boundary (строка 185);
- §§5.1, 5.3, 5.5 — H1 ledger, H1 cross-review H2 R5 и historical decision carry-forward (строки 201, 218, 232);
- §§6–7 — owner evidence/gates и no-go/implementation boundary (строки 240–255).

Основная оценка R6 охватывала:
- §§2–3 — canonical primitives, presence, OperationBindingV1 registry/grammar (строки 63–213);
- §4 — F02 candidate completeness witness (строка 214);
- §6 — F04 EgressIntent/EgressTicket/EffectState crash composition (строка 330);
- §7 — F05 CacheCurrentnessManifest/CacheHitUsePin (строка 394);
- §§8–9 — F06 total restore transition function и F07 taint lattice (строки 421–522);
- §11 — F09 CompletionProof/Top-K closure (строка 552);
- §§12–14 — fairness, scalar oracle и finding reconciliation (строки 599–691);
- §15 — review protocol (строка 692).

---

## 4. Положительные результаты: требования, которые R5/R6 включили

### 4.1 Canonical identity и отдельные authority dimensions

R5 §4.1 связывает permits, capabilities, cache-use pins, resource claims, disclosure intent, EgressTicket, effect receipts и protected-use completion с одним неизменяемым security-context reference. R6 F01 формализует его как OperationBindingV1 с versioned field registry, точным порядком field IDs, presence tags, длинами, фиксированными primitive encodings, duplicate rejection, domain prefix и SHA-256 digest.

Полезные элементы R6:
- PrincipalRefV1 — canonical authenticated account principal плюс issuing identity domain;
- отдельные поля tenant, workspace, project, namespace и scope;
- отдельные operation, attempt и generation;
- source/parent lineage;
- consumer, purpose, audience и recipient route;
- policy revision, visibility manifest и privacy deletion frontier;
- issuing authority, one-use requirement и preallocated resource/effect intent.

Это закрывает значительную часть структурной неоднозначности R5. Но структура поля не доказывает, что authority действительно является источником истины или что reference разрешается в правильный объект; соответствующие остатки приведены в §5.1.

### 4.2 Независимое admission и защита от скрытого fallback suppression

R5 §4.2 правильно разделяет 0B и 0C:
- 0B — ограниченное структурное candidate work без ACL/policy body reads, protected hydration, permission decision или suppression fallback;
- 0D-A — только opaque lineage binding;
- 0C — полное admission, включая principal, scope, endpoint, source, все parent, traversal, metadata reads, connectivity disclosure и recipient.

SingleFlight/coalesced structural work не переносит между waiter-ами permit, payload, activation score, count, denial reason, authorization state или protected timing signal. Каждый waiter должен независимо связать principal, scope, consumer, purpose, recipient, policy, visibility, lineage и deletion frontier и пройти собственное актуальное 0C.

R6 F02 усиливает completeness witness: единая revision vector, contiguous page chain, previous digest, cursor continuity, terminal-page proof, unique candidate IDs, per-candidate applicability и независимая реконструкция. Witness не может подавлять fallback или превращаться в authorization.

Остаток — доказать полноту фактической parent lineage и всех authority domains, а не только каноничность списка, который предъявил caller; это вынесено в §5.1.

### 4.3 HistoricalAsKnown и deletion precedence

R5 §4.3 устанавливает важное правило: historical fact time не равен historical authorization. HistoricalAsKnown должен использовать immutable authority-frontier/cut handle с complete authority-scoped commit-order vector, cut-manifest identity и closure digest. Текущие principal, scope, recipient, policy и privacy deletion продолжают проверяться даже при чтении исторического состояния.

R6 даёт RevisionVectorV1, запрещает scalar max и требует считать vector UNKNOWN при missing member, incomparable issuer или stale incarnation. Это поддерживает векторную, а не скалярную модель currentness.

Остаток полноты expected authority set и самого cut manifest описан в §5.1. H1 R2/WMA HIST-EG-P0 остаётся OPEN и в этой задаче не воспроизводился заново.

### 4.4 Taint, Top-K и turn carryover

R5 §4.4 требует монотонной передачи provenance/instruction taint через derivation, relation, summary, embedding, ranking, activation, serialization и turn carryover. WMA переносит только ссылку и taint; authorization и protected payload повторно не используются в следующем turn. Top-K COMPLETE допустим только при доказанном upper bound каждого unvisited candidate.

R6 F07 даёт формальную lattice-модель InstructionTaintV1: canonical union, completeness COMPLETE/UNKNOWN, UNKNOWN доминирует, обычный transform не может уменьшить taint или превратить UNKNOWN в COMPLETE. R6 F09 вводит total candidate ordering (score, candidate identity, incarnation) и CompletionProofV1, привязанный к universe, profile, frontier, bounds, tie boundary и owner/debit evidence.

Эти правила являются design requirements, а не подтверждением реального producer inventory, текущих transfer rules или выполненной Top-K проверки.

### 4.5 Cache-use и egress boundary

R5 §4.8 запрещает stale-serving третьим путём: либо invalidation linearizes first и hit отклоняется, либо exact use pin выигрывает и разрешает одну конкретную операцию. Egress отдельно требует intent, ticket, current authorization и final boundary check.

R6 F05 делает CacheHitUsePinV1 и CacheUseFenceAuthority сравнивающими pin с полным currentness vector. R6 F04 явно исправляет R5 ordering: сначала EgressIntent, затем reservation, затем persist EgressTicket, затем DispatchAuthorizationCommit и только после него физический send. R6 также требует один durable DispatchFenceLogV1, который упорядочивает prepared receipts, revocation, deletion, quarantine и COMMIT/ABORT.

Это существенное нормативное улучшение. Но реальная согласованность между independent issuers и физическим send boundary по-прежнему требует owner-backed evidence и отдельной verification; см. §5.2.

### 4.6 Operational state не заменяет разрешение

R5 §4.9 явно указывает, что QUIESCED, DRAINED, QUARANTINED_NON_SERVING, drain/fence и resource state не предоставляют ACL, data-read, disclosure, trust, retention или restore permission. R6 §§8.4–8.5 подкрепляют это: неизвестное состояние ведёт в quarantine/UNKNOWN, DRAINED требует полного blocker census и terminal owner receipts, а SERVING достижим только через guarded target-side publication commit.

Нормативное направление верное и остаётся обязательным. Остаток — фактическая матрица enforcement points и доказательство, что все read/diagnostic/restore/dispatch paths действительно используют независимые security permissions; это включено в §5.4.

---

## 5. Остаточные findings и доказательные пробелы

Следующие четыре позиции сохраняются внутри существующих H1 severity families и cross-review ledgers. Они не являются разрешением создавать дополнительные severity counts.

### 5.1 P1 — Security identity, parent lineage и authority-frontier completeness

**Anchors:** R5 §§3.1, 4.1–4.3 (строки 66–117); R6 §§2.1–2.3, 3.1–3.4, 4.1–4.3 (строки 67–269).

**Что уже определено:**
- R5 различает principal, tenant/security domain, workspace/project/namespace/scope, consumer/purpose/recipient и current policy/visibility/deletion authority.
- R6 F01 включает principal, tenant, namespace, scope, sourceLineage, parentLineage, consumer, purpose, recipientRoute, policyRevision, visibilityManifest и privacyDeletionFrontier.
- R6 PrincipalRefV1 отделяет canonical account principal от project-role assistant ID, chat/session и OAuth client ID.
- RevisionVectorV1 сортируется, запрещает duplicate authorities и не сводится к scalar maximum.
- R6 F02 задаёт page/cursor/end-of-universe witness для authority candidate set.

**Остаток A — отдельная семантика security namespace.** В OperationBindingV1 присутствует поле namespace (field 6), но его нормативное значение не определено как отдельная security namespace authority, независимая от tenant, project, ledger/data namespace и operation scope. PrincipalRefV1 указывает issuing identity domain, но issuing identity domain не равен автоматически security namespace. Successor должен либо определить точную семантику namespace как immutable security namespace с собственным owner/source/incarnation/lifecycle, либо включить отдельное typed security-namespace поле. Подмена tenant/project/data namespace этим полем не должна считаться эквивалентной без owner-approved invariant.

**Остаток B — структурно канонический parent list не доказывает полноту parent list.** sourceLineage и parentLineage — упорядоченные duplicate-free списки. Это обеспечивает детерминированное представление уже перечисленных ссылок, но само по себе не доказывает, что caller перечислил каждый фактически влияющий source/parent. Аналогично RevisionVectorV1 проверяет структуру представленных members, но не содержит отдельного expected-authority-set witness, доказывающего, что ни один applicable issuer/authority не пропущен. R6 F02 доказывает полноту конкретного candidate enumeration; в тексте не установлено, что тот же witness закрывает полноту каждого graph parent, historical cut member и каждого currentness authority vector во всех cache/history/replay/restore paths.

**Остаток C — доказательство NOT_APPLICABLE.** R6 §2.2 кодирует N/A как reasonCode + evidenceDigest, с закрытым reason-code registry и operation-class applicability matrix. Это лучше, чем implicit default. Но digest не идентифицирует сам по себе authority, source object/revision, issuing owner, exact predicate, binding scope и independent verification receipt. Особое внимание требуется к NON_PROTECTED_DATA_OPERATION, NO_SNAPSHOT_READ, NON_NAMESPACED, OUTSIDE_PROJECT и NO_RECIPIENT: ни один из них не должен быть самодекларируемым способом исключить защищённую проверку.

**Required owner evidence:**
1. Canonical issuer/source and lifecycle for account principal, delegation, tenant, security namespace, data namespace, scope, workspace/project, policy, visibility, deletion and recipient.
2. Owner-approved distinct identity semantics and canonical field binding across read, traversal, semantic use, dispatch, cache, history, replay and restore.
3. Complete source/parent registry or witness that proves every actual parent/source is represented, with source/parent revisions and derivation lineage.
4. Expected authority-set/registry witness for each RevisionVectorV1, including the complete issuer list, incarnations and closure proof for HistoricalAsKnown/current deletion frontier.
5. N/A proof record resolvable to exact issuer, source object/revision, field, operation class, predicate, scope and independent verifier; digest alone is not sufficient evidence.
6. Negative-case evidence for omitted parent, missing authority vector member, scope substitution, wrong security namespace, revoked incarnation, malformed/forged N/A and N/A that hides a protected read.

**Disposition:** P1 remains OPEN. Это owner-authority и completeness-evidence gap с остаточной нормативной неоднозначностью в семантике namespace. Это не воспроизведённый cross-tenant exploit или unsafe ALLOW.

### 5.2 P1 — DispatchFence coordination, permit consumption и physical send evidence

**Anchors:** R5 §§4.1, 4.8–4.9 (строки 87, 164–183); R6 §§6.1–6.5 (строки 334–388).

**Что уже определено:**
- R5 связывает EgressTicket с exact operation/attempt, effect, payload/field-set digest, recipient, route incarnation и sink; запрещает повторное использование и retargeting.
- R6 явно supersedes конфликтующий R5 ordering: persist EgressIntent → reserve permits → persist EgressTicket → final DispatchAuthorizationCommit → physical send once → exact terminal evidence.
- R6 требует DispatchFenceAuthority/DispatchFenceLogV1, один monotonically ordered log, owner-set digest, prepared permit receipts и COMMIT/ABORT.
- R6 запрещает send, если все participating issuers не могут обращаться к тому же fence-log order и соблюдать его.
- Crash cuts после ticket persistence, после commit и во время physical send различаются; unresolved possible escape остаётся COMMIT_UNKNOWN, а не NO_SUBMIT.
- Локальный timeout/process exit/absent callback/broker ACK не доказывает no send. Exact no-escape receipt должен исходить от actual egress boundary.

**Остаток:** это сильная protocol proposal, но отсутствуют actual owner appointments and independent evidence for:
1. every disclosure/capacity/policy/deletion/quarantine issuer participating in the same serialization order;
2. how each issuer prevents independent consume/revoke/commit from bypassing the fence log;
3. how PREPARED_ALL and final COMMIT are applied and acknowledged by each owner without a partial state where one issuer consumed while another did not;
4. identity/incarnation and fencing of the actual dispatcher/provider route, not merely the logical role;
5. terminal send/no-send evidence from the physical boundary and same-attempt settlement after crash/restart;
6. actual recovery/reconciliation authority and owner-side compensation of reservations after ABORT or COMMIT_UNKNOWN.

R6 задаёт требуемую координацию, но не идентифицирует реальный набор issuer-ов, владельца log, физическую provider boundary, implementation protocol владельцев или durable per-owner receipts. Сам R6 оставляет такие identity/authority значения UNKNOWN.

**Required owner evidence:**
- appointed DispatchFenceAuthority and exact log contract/issuer/incarnation;
- full participating permit/authority owner set and proof each consults/honors log order;
- owner receipts for PREPARE/COMMIT/ABORT and per-owner terminal settlement;
- actual provider/dispatcher identity, route incarnation, send-call boundary and exact NO_ESCAPE/COMMIT terminal evidence schema;
- separately authorized crash-cut, concurrent revoke/delete, duplicate consume, lost-ACK and recovery verification.

**Disposition:** P1 remains OPEN. R6 fixes the normative order conflict; remaining issue is owner-backed cross-authority serialization and physical boundary evidence. No send race or duplicate send was executed/reproduced in this task.

### 5.3 P2 — O38, observer boundary и telemetry differencing

**Anchors:** R5 §4.10, §§5.1/5.3/6 (строки 185–252); R6 §§12–14 (строки 599–691).

R5 устанавливает подходящую confidentiality policy для raw per-request/per-scope resource, queue, cohort, topology, generation, receipt и measurement data. Он требует explicit observer capability, purpose-bound evidence, redaction/aggregation и differencing protection. Область R5 включает logs, diagnostics, metrics, dashboards, raw manifests, repeated queries и cross-scope contention signals. Constant-time claim не делается.

Но ни R5, ни R6 не предоставляют фактическую owner-backed inventory, необходимую для подтверждения политики:
- every emitted telemetry field, event, sink, derivative and retained analytics copy;
- every writer, reader, operator, exporter, dashboard and query capability;
- exact tenant/security-scope partition and permitted cross-scope aggregation;
- data classification, redaction and public-equivalence predicates;
- retention, deletion and restore rules for raw telemetry and derived aggregates;
- approved privacy unit, adjacency definition, cumulative budget/accountant and thresholds for differencing;
- test/measurement evidence that absence vs present-but-denied work, cache hit/miss, retries, queue delay, error class and repeated queries do not disclose protected activity.

R5 §6 explicitly retains O38 and telemetry evidence as owner gates; R6 §14 still records O38 NOT APPROVED and O32 UNKNOWN. A normative inventory requirement is not proof that all real telemetry paths are covered.

**Disposition:** P2 remains OPEN; O38 remains NOT APPROVED. No actual side-channel leakage was measured or claimed.

### 5.4 P2 — Permission boundaries, N/A evidence и public-error/fallback equivalence

**Anchors:** R5 §§3.2–3.3, 4.2, 4.9–4.10, 6–7 (строки 73–81, 103–114, 177–252); R6 §§2.2–2.3, 3.3, 8.4–8.5, 13–14 (строки 83–107, 191–213, 467–492, 628–691).

**Положительное:** operational/resource/fence/quarantine states явно не заменяют ACL, data-read, disclosure, trust, retention или restore permission. 0B не может читать ACL/policy bodies или suppress fallback; 0C перепроверяет exact current operation и каждого parent до protected hydration/output; unknown/missing/conflicting state fails closed. R6 отклоняет unknown/malformed fields и invalid N/A/enum values вместо permissive fallback.

**Остаток:** field presence типизирован, но actual field/representation/alias registry и все output/error/fallback paths не представлены как owner-backed inventory. N/A evidence digest нуждается в resolvable verification contract (§5.1). Кроме того, нормативное правило о том, что resource/quarantine/drain state не разрешает protected access, требует actual per-operation enforcement map: где именно вызываются ACL, disclosure и restore checks, в том числе для diagnostic/observer/repair/restore и final send. Public error/fallback equivalence требует проверки absent, inaccessible, denied, stale, unknown и incomplete candidate states без раскрытия candidate existence, counts, ordering или denial reasons.

**Required owner evidence:**
- complete field/representation/alias/transform registry and currentness source;
- public error mapping and fallback matrix with explicit outcome equivalence and exclusions;
- actual enforcement-point inventory for ACL/data read, disclosure, restore, observer and diagnostic access;
- N/A proof references and independent verifier predicates;
- later separately authorized negative cases for absent-vs-denied, malformed fields, unknown transform, unauthorized diagnostic access, stale deletion and fallback suppression.

**Disposition:** P2 remains OPEN. Направление контракта приемлемо; implementation/enforcement inventory и независимые доказательства отсутствуют.

---

## 6. Crosswalk к существующим finding families без повторного счёта

| Существующее семейство | H1 review result |
|---|---|
| H1 R5 P1 — authority candidate completeness / identity / historical frontier | OPEN; уточнение в §5.1 |
| H1 R5 P1 — taint, sink/producer enforcement | OPEN; нормативные transfer requirements присутствуют, реальный registry/sink inventory не доказан |
| H1 R5 P1 — EgressTicket/permit stages/send boundary | OPEN; R6 корректирует ordering, owner-backed cross-authority/physical-send proof отсутствует |
| H1 R5 P1 — CopyProducer/retained copies/deletion | OPEN; не проверялись отдельные Annex/source inventories по запрету; owner evidence required |
| H1 R5 P1 — ActualUse and legacy writers | OPEN; ActualUse NOT IMPLEMENTED; no proof or runtime run |
| H1 R5 P1 — cache hit/read-use invalidation | OPEN; F05 defines design pin, but owner-issued currentness frontier and race proof are absent |
| H1 R5 P2 — O38 observer/equivalence/channels | OPEN; O38 NOT APPROVED |
| H1 R5 P2 — telemetry privacy accountant | OPEN; actual privacy unit, adjacency, budget and accountant UNKNOWN |
| H1 R5 P2 — field/representation catalog | OPEN; OperationBinding registry is not a complete data-field/alias/sink inventory |
| H1 R5 P2 — public error/fallback equivalence | OPEN; no full public mapping/fallback evidence |
| H1 R5 cross-review of H2 R5 | local P1=2/P2=2 remain documented/open; no new aggregate count |
| H1 R2/WMA HIST-EG-P0 | OPEN; not freshly reproduced |
| H1 inherited findings | OPEN |
| H2 R5 and companion pre-audit findings | OPEN; not re-audited outside the stated H1 scope |
| H3 F01–F11 | OPEN; no formal proof or execution review performed |

R5 §5.6 явно запрещает combined severity tally, так как source scopes overlap. Настоящий отчёт сохраняет это правило.

---

## 7. Обязательные owner decisions и evidence package

До предложения R5+R6 к normative adoption H0/owners должны предоставить, а независимый verifier — подтвердить:

1. **Identity authority package:** principal, delegation, tenant, security namespace, data namespace, scope, workspace/project, consumer, purpose, audience, recipient и issuing authorities; exact source, incarnation, lifecycle, revocation, currentness and cross-field mapping.
2. **Lineage/authority completeness package:** complete parent/source inventory, proof of every parent, expected authority-set registry, full RevisionVector closure witness and HistoricalAsKnown cut manifest; source/parent mutation invalidation rules.
3. **Applicability/N/A package:** exact source object, predicate, issuer, revision, field, operation class, reason, scope and independent verifier for every permitted N/A reason.
4. **Candidate completeness package:** issuer registry, immutable query scope, exact source set, full page/cursor chain, terminal end-of-universe receipt, exclusion reasons and independent candidate reconstruction.
5. **Dispatch/egress package:** named fence/log authority, participating issuers, provider/dispatcher route owner, prepare/commit/abort receipt protocol, per-owner sequencing and consumption evidence, terminal physical send/no-send evidence, crash recovery and same-ticket reconciliation.
6. **Cache-currentness package:** complete issuer/member set for ACL, policy, visibility, source/parents, deletion, scope and cache generation; exact update propagation and single serialization owner.
7. **Taint/sink package:** complete transform/alias/producer/sink inventory, schema versions, transfer functions, nested metadata and declassification authorities.
8. **O38/telemetry package:** channel/field/reader/writer/exporter/retention/deletion/restore inventory; privacy unit, adjacency, cumulative accountant and approved differencing/equivalence thresholds.
9. **Permission-boundary package:** actual enforcement-point map for protected read, hydration, semantic use, disclosure, dispatch, restore, diagnostic, observer, replay and fallback.
10. **Independent verification package:** source-backed evidence and separately authorized tests/proofs for each boundary; no author-only attestation, report-quality pass or artifact hash may be substituted for security verification.

До появления соответствующего owner/source значение остаётся UNKNOWN / OWNER EVIDENCE REQUIRED.

---

## 8. Required negative cases для будущей отдельно разрешённой verification

Все сценарии ниже — DESIGN ONLY / NOT RUN. Эта задача не исполняла их.

| ID | Mutation / race | Required rejection or evidence |
|---|---|---|
| H1-R56-NEG-01 | Same non-scope OperationBinding fields, different principal, tenant, security namespace, namespace or scope incarnation | Different identity; no cross-scope cache/result/receipt/replay reuse |
| H1-R56-NEG-02 | namespace refers to project/data namespace while the protected operation belongs to another security namespace | Reject substitution; require separately verified security namespace semantics |
| H1-R56-NEG-03 | Parent/source list omits one actual contributing parent or uses stale parent incarnation | Incomplete lineage; no protected use or historical COMPLETE result |
| H1-R56-NEG-04 | RevisionVector omits an applicable authority, contains stale/incarnated issuer or cannot be compared | UNKNOWN; no historical/cache/disclosure/restore use |
| H1-R56-NEG-05 | NOT_APPLICABLE uses allowed reason code but references missing, stale, wrong-scope or unverifiable evidence digest | Reject; cannot downgrade UNKNOWN to N/A |
| H1-R56-NEG-06 | Candidate page omitted, duplicated, forked, cursor skipped, terminal receipt falsified, or revision changes before use | Witness UNKNOWN/INVALIDATED; fallback not suppressed |
| H1-R56-NEG-07 | Two SingleFlight waiters differ by principal/recipient/purpose/policy/deletion frontier | Each waiter independently admits; no permit/payload/count/timing reuse |
| H1-R56-NEG-08 | HistoricalAsKnown timestamp is fixed while current principal/ACL/deletion/recipient changes | Current denial/revocation wins; no historical authorization resurrection |
| H1-R56-NEG-09 | Revocation/deletion/quarantine races with dispatch PREPARE/COMMIT | One global order; revocation before commit denies send, after commit remains possible escape until ticket terminal evidence |
| H1-R56-NEG-10 | One participating issuer does not honor DispatchFenceLog sequence, or one prepared permit has no owner receipt | No COMMIT/send; RECONCILING_UNKNOWN with reservations retained |
| H1-R56-NEG-11 | Crash after EgressTicket persistence, after commit, during physical send, or before external receipt | Same-ticket recovery only; no replacement attempt until exact terminal/no-escape evidence |
| H1-R56-NEG-12 | Cache invalidation wins before compare-and-consume | Reject stale hit |
| H1-R56-NEG-13 | Cache pin wins first, then invalidation, while another waiter/recipient attempts reuse | One exact pinned use only; no pin transfer to other waiter/scope/turn |
| H1-R56-NEG-14 | Transform loses source span, taint atom, field mapping or parent lineage | Monotonic union or UNKNOWN; never downgrade to DATA_ONLY/COMPLETE |
| H1-R56-NEG-15 | Top-K has equal upper score but unresolved candidate identity/incarnation tie key | PARTIAL/UNKNOWN, not COMPLETE |
| H1-R56-NEG-16 | Observer repeats queries over absent vs present-but-denied candidates, cache hit/miss, queue contention, retry or cross-tenant scope | Enforce approved equivalence/differencing policy; no counts, existence, topology or denial signal leak |
| H1-R56-NEG-17 | Resource/quarantine/drain/fence state is supplied as the sole justification for ACL, diagnostic read, disclosure, restore or serving | Deny; exact current permission required |
| H1-R56-NEG-18 | Error/fallback path differs observably between absent, denied, unknown, stale and partial candidate states | Reject public-equivalence claim; owner-approved mapping and side-channel evidence required |

---

## 9. Проверка исполнения и непроверенные границы

### 9.1 Входные fingerprints и EOF

R5 PRE=POST:
- SHA-256 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a
- 4 060 lines / 383 215 bytes
- regular0600 / inode111055841 / device66306 / nlink1
- empty EOF offset 4061.

R6 PRE=POST:
- SHA-256 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40
- 709 lines / 63 986 bytes
- regular0600 / inode111019254 / device66306 / nlink1
- empty EOF offset 710.

Ни один вход не менялся во время проверки.

### 9.2 Операции, которые не выполнялись

- No source/code/schema/DDL/SQL/database modifications.
- No unit, integration, security, parity, concurrency, crash/recovery, resource or negative tests.
- No formal proof, theorem/model check or scalar-oracle execution.
- No build, benchmark, fixture or offline reproducibility test.
- No runtime/host/VM/QEMU/cgroup/network/restore/deployment/service/indexing activity.
- No Crosswalk R2 D2 lines 201–386 or derivatives.
- No H3 review artifact, R4 base or individual annex source file was opened.
- No exploit, data leakage, unsafe ALLOW or tenant-isolation bypass was reproduced.

Все указанные negative cases остались DESIGN ONLY / NOT RUN.

---

## 10. Итоговая рекомендация H1

H1 рекомендует сохранить R5/R6 как **MODIFY / WITHHOLD — NOT ACCEPTED**, не переходить к adoption/freeze/implementation. Для нового immutable successor требуется:

1. Явно определить security namespace как distinct owner-backed identity domain (или документировать точную эквивалентность существующего namespace field) и связать его с principal, tenant, delegation, scope, consumer и recipient.
2. Добавить проверяемое доказательство полноты parent/source lineage и expected authority set, которое используется одинаково для HistoricalAsKnown, 0C, cache, replay, semantic use, restore и egress.
3. Определить и проверить source-backed NOT_APPLICABLE evidence, не полагаясь на один opaque digest без issuer/object/revision/predicate/currentness proof.
4. Закрепить R6 §6 как единственный порядок Egress: ticket persistence до consumption, затем общий commit/fence, затем физический send; согласовать его с владельцами каждого issuer и реального provider boundary.
5. Получить реальную телеметрическую/observer inventory и O38/privacy-accounting evidence, прежде чем заявлять нераскрывающую наблюдаемость.
6. Предъявить actual enforcement-point maps для ACL, read, disclosure, restore, diagnostic, observer, replay и fallback paths.
7. Провести отдельную owner-authorized независимую проверку и выполнение negative cases; до этого не повышать документарный статус до EXECUTED или VERIFIED.

**Финальное состояние:** все H1 R5 P1/P2, H1 cross-review P1/P2, H1 R2/WMA HIST-EG-P0, inherited H1 findings и H3 F01–F11 остаются OPEN. O38 NOT APPROVED; O32 UNKNOWN; ActualUse NOT IMPLEMENTED; Gate 3 NOT PASSED; Stage B implementation NOT AUTHORIZED; Stage C EXCLUDED. Настоящий отчёт не является security sign-off и не предоставляет implementation authority.

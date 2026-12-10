# H3 — формальный cross-review остаточных security/privacy findings H1 для R5 + R6

**Artifact ID:** AMAI-H3-R5-R6-H1-SECURITY-RESIDUAL-FORMAL-CROSS-REVIEW-20261127  
**TaskCtl:** AMAI-20261127-62062fc0  
**Parent:** AMAI-20261111-8091f46a  
**Role:** H3 — формальная корректность Graph Core, инварианты, transition systems и oracle architecture  
**Review type:** независимая DESIGN-ONLY formal/oracle cross-review трёх закреплённых exact-hash документов  
**Disposition:** FORMAL CLARIFICATIONS AND OWNER-EVIDENCE GATES REQUIRED — DESIGN ONLY  
**H1 technical verdict:** MODIFY / WITHHOLD — NOT ACCEPTED; unchanged  
**Implementation / test / proof / model-check / benchmark / build / runtime authority:** NOT GRANTED  
**Gate 3:** NOT PASSED  
**Stage B:** NO-GO / NOT STARTED  
**Disposable target:** NOT QUALIFIED  
**Stage C:** EXCLUDED

---

## 1. Итоговое заключение

Этот документ проверяет только четыре остаточные группы из H1/87 и сопоставляет их с нормативным содержанием R5/86 и R6/87. Это не новый security audit, не повтор H1 red-team, не реализационный review и не техническое принятие R5/R6.

**H3 disposition:** R5 и R6 задают сильную нормативную основу, но не закрывают четыре H1 остаточные группы. R6 устраняет существенную часть исходной неоднозначности R5 в отношении ticket-before-consume и final dispatch fencing. Оставшиеся вопросы следует разделять на:

1. **неполную нормативную семантику**, которую ещё нужно однозначно определить в successor;
2. **OWNER_UNKNOWN / evidence gaps**, которые нельзя устранить одной формулировкой в документе;
3. **настоящие логические противоречия**, если два обязательных предиката дают несовместимый результат при одном и том же полном состоянии.

По рассмотренным трём источникам H3 не установил воспроизведённую runtime-уязвимость, межтенантную утечку, unsafe ALLOW, повторную внешнюю отправку или фактический обход ACL. Отсутствие owner receipts, issuer registry либо физической send evidence означает UNKNOWN / NOT_VERIFIED, а не само по себе доказанный runtime-дефект.

### 1.1 Группы и H3 disposition

| H1 residual group | Severity preserved | H3 result | Main remaining issue |
|---|---:|---|---|
| A. Identity / lineage / currentness / NOT_APPLICABLE | P1 | MODIFY / OPEN | R6 makes identity encoding precise, but does not yet prove security-namespace semantics, complete source/parent closure, expected currentness-authority set or resolvable N/A evidence |
| B. Dispatch / egress | P1 | MODIFY / OPEN | R6 resolves ticket ordering and defines an abstract common total order; actual issuer participation, enforcement of that order and physical send/no-send evidence remain owner-backed UNKNOWN |
| C. Observer / O38 / telemetry | P2 | MODIFY / OPEN | Observer capability and broad channel classes are normative; real channel/field/reader inventory, differencing policy, deletion and retention evidence are absent |
| D. Permission / enforcement / N/A / fallback | P2 | MODIFY / OPEN | Non-substitution and fail-closed requirements exist; actual enforcement-point inventory, field/alias/transform catalog, public-equivalence mapping and fresh fallback behavior remain unverified |

H1 severity, technical disposition и все inherited findings остаются неизменными. No combined H1/H2/H3 severity total is computed.

### 1.2 Key cross-consistency result

- **R6 F04 explicitly supersedes the older R5 §4.8 ordering where one-use permits were consumed before durable EgressTicket persistence.** The R6 order is: durable intent → reserve permits → persist ticket → prepare and commit the shared dispatch fence with current authorization → physical send → exact terminal receipt. For the R5+R6 proposal under review, the R6 order is the intended successor rule; this ordering correction is not a demonstrated runtime repair.
- **R6 F01 materially instantiates OperationBindingV1** with 26 fields, closed presence forms, canonical byte encoding and digest rules. It does not appoint or evidence all issuing authorities, distinguish every security namespace from data/project namespace, or independently prove that every source/parent and every applicable revision-vector authority was included.
- **R6 F02 gives an explicit candidate-page completeness witness**, while **R6 F03 gives an owner-set witness for resource settlement**. These are different universes. Neither may be silently substituted for the complete currentness-authority set in RevisionVectorV1 or the full source/parent lineage closure.
- **R5 §4.9 already says operational fence/quarantine/drain states never substitute for ACL, data-read, disclosure, trust, retention or restore grants.** H3 therefore classifies this as a contract-to-enforcement/evidence gap, not an absence of all normative text.
- O38 remains NOT APPROVED; O32 remains UNKNOWN; ActualUse remains NOT IMPLEMENTED.

---

## 2. Разрешённые источники, custody и method

### 2.1 Sole source set

| ID | Exact path | SHA-256 | Physical lines | Bytes | File metadata | Empty EOF |
|---|---|---|---:|---:|---|---:|
| R5/86 | architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a | 4,060 | 383,215 | regular; 0600; inode 111055841; device 66306; nlink 1 | 4061 |
| R6/87 | architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40 | 709 | 63,986 | regular; 0600; inode 111019254; device 66306; nlink 1 | 710 |
| H1/87 | architecture-renewal/h1/87_R6_SECURITY_PRIVACY_REVIEW_H1_20261125.md | 7b36c43731841337efa6aa5e0bf122df2458e8832ce77b7c59bacf2fdc2505f7 | 398 | 46,507 | regular; 0600; inode 111057504; device 66306; nlink 1 | 399 |

The three source files above were the only files opened as task inputs. The sole output is this H3/127 document.

### 2.2 Read and integrity method actually performed

- The existing TaskCtl task #620 was claimed under a fresh H3 TaskCtl session in lane graph-formal.
- Exactly four official path leases were acquired atomically: three READ leases for R5/86, R6/87, H1/87 and one WRITE lease for H3/127.
- Before semantic reading, all three PRE fingerprints matched the immutable TaskCtl pins: SHA-256, physical lines, bytes, regular-file type, mode 0600, inode, device and nlink. H3/127 was absent.
- R5/86 was read sequentially in contiguous ranges from line 1 through line 4060; line 4061 was confirmed empty.
- R6/87 was read sequentially in contiguous ranges from line 1 through line 709; line 710 was confirmed empty.
- H1/87 was read sequentially from line 1 through line 398; line 399 was confirmed empty.
- POST matched PRE for all three inputs, including SHA, line count, bytes, type, mode, inode, device and nlink. All three empty EOF positions were confirmed again.
- No source file was modified. No file outside the three inputs and the sole output was opened.

### 2.3 Explicit exclusions and limitations

No R17.1 candidate #36, H3/122, R4 base, R4–R15 source, individual annex source, Crosswalk R2 D2 lines 201–386 or derivative, H2 review output, Chat2Agent source/runtime, product source, schema, DDL, SQL, database, test, fixture, proof runner, model checker, build, benchmark, runtime, host, VM/QEMU, cgroup, network, service, restore, deployment or indexing artifact was opened or executed.

This report is a static exact-hash document review. Its schedules are proposals only. No test, proof, model-check, runtime measurement or negative reproduction was performed.

---

## 3. Formal vocabulary and evidence boundary

### 3.1 Distinguish UNKNOWN from contradiction

For each predicate, H3 uses three distinct classifications:

- **CONTRACT GAP:** the required identity, field, state, transition, ordering or closure rule is not sufficiently specified to decide the predicate.
- **OWNER/EVIDENCE UNKNOWN:** a normative shape exists, but the authoritative source, owner, issuer, complete inventory, receipt, physical boundary or independent verification is not supplied.
- **LOGICAL CONTRADICTION:** two normative clauses, applied to the same fully specified state and same exact identity/revision, require mutually exclusive outcomes without a precedence rule.

A missing owner, absent response, incomplete inventory or opaque digest is not automatically a logical contradiction. It means the proposition cannot be verified and must remain UNKNOWN/NO-GO.

### 3.2 Typed outcomes

The cross-review uses the following abstract result set without assigning an implementation-specific numeric encoding:

- VALUE / VERIFIED: exact typed value and required evidence resolve.
- NOT_APPLICABLE: only where the relevant registry permits it and an independently resolvable authority/source/predicate proves inapplicability.
- ABSENT: an expected record or object is missing.
- DENIED: a current authority explicitly denies the operation.
- STALE: identity, revision, incarnation, policy, deletion frontier or fence is no longer current.
- UNKNOWN: required evidence, source, owner, ordering or comparison is unavailable or incomplete.
- INCOMPLETE: a required set, page chain, lineage closure or inventory has not been shown complete.
- CONFLICT: same identity has incompatible preimage, digest, sequence or terminal result.
- INVALID: malformed or noncanonical representation.

ABSENT, DENIED, STALE, UNKNOWN, INCOMPLETE and CONFLICT are not mutually interchangeable. They may share the same fail-closed external behavior but must retain distinct internal evidence and reconciliation paths. NOT_APPLICABLE is not an alias for ABSENT, UNKNOWN, empty vector or missing owner.

### 3.3 Exact operation context

All predicates below refer to one exact operation/attempt and a canonical binding that resolves principal, delegation, tenant/security-domain, namespace, scope, source/parent lineage, consumer, purpose, recipient/route, policy, visibility, privacy-deletion frontier and issuing authority. This is a proposed closure requirement, not evidence that every such authority is currently appointed or deployed.

---

## 4. Group A — P1 identity, lineage, currentness and NOT_APPLICABLE evidence

**H1 anchors:** H1/87 §§1, 5.1 and 7; R5/86 §§3.1, 4.1–4.3 and 5.1; R6/87 §§2.1–2.3, 3.1–3.4 and 4.

### 4.1 What R5/R6 already require

R5 §3.1 separates principal, tenant/security-domain, session, project role, object identity and receipt identity. R5 §4.1 requires a canonical immutable security-context binding, versioned field grammar, canonical preimage and digest. R5 §4.3 requires HistoricalAsKnown to reference an authority-scoped frontier/cut, not a caller-supplied scalar.

R6 §2.1 defines PrincipalRefV1, AuthorityRefV1, ObjectRefV1, RevisionRefV1, RevisionVectorV1 and LineageRefV1. R6 §2.2 distinguishes VALUE from NOT_APPLICABLE and rejects implicit missing/null/default forms. R6 §3 defines 26 canonical OperationBindingV1 fields, including principal, delegation, tenant, workspace, project, namespace, scope, sourceLineage, parentLineage, consumer, purpose, recipientRoute, policyRevision, visibilityManifest, privacyDeletionFrontier, issuingAuthority and immutable intent references. R6 §4 defines a candidate-universe page/cursor witness. R6 §5.1 defines an OwnerSetWitnessV1 for resource settlement.

These provisions substantially reduce representation ambiguity. They do not prove the semantic completeness of the values placed in those fields.

### 4.2 Residual A1 — namespace must have one explicit security meaning

OperationBindingV1 has field 6 named namespace, while R5 speaks of namespace and security-domain identity. The exact distinction between a security namespace, data namespace, project namespace and operation scope is not fully instantiated by a distinct typed authority/source contract.

The successor must do one of the following:

1. introduce a separately typed SecurityNamespaceRefV1 with its own AuthorityRef/incarnation and exact relationship to tenant, project, data namespace and scope; or
2. explicitly define field 6 as the unique security namespace type and prove which of the other namespace concepts are intentionally represented by distinct fields.

It is not sufficient to assume that tenant, project or a graph/data namespace is automatically the security namespace. Any equivalence must be an owner-approved invariant with a resolvable issuer and current incarnation.

**Formal predicate A1-NAMESPACE-VALID:**

A binding is valid only if the security namespace reference resolves to one authoritative issuer/incarnation, is bound to the exact principal/delegation and tenant, and has an owner-defined, current relationship to the operation scope. Substitution of a data/project namespace, stale incarnation, unresolved issuer or mismatched scope yields UNKNOWN/INVALID and denies protected use.

**Closure evidence:** canonical namespace registry, authority and lifecycle semantics, complete principal/tenant/scope crosswalk, revocation/incarnation rules and independent verification of substitution negatives. Owner identity and source remain OWNER_UNKNOWN until supplied.

### 4.3 Residual A2 — source and parent lineage needs a closure witness

R6 encodes sourceLineage and parentLineage as canonical sorted lists of LineageRefV1. Sorting and duplicate rejection establish canonical representation of the supplied list; they do not prove that the list contains every object that actually influenced the protected result.

The required predicate must be source-backed:

**LINEAGE-CLOSED(binding, operation, cut):**

1. Resolve the authoritative source/derivation registry for the exact operation class, scope incarnation, source revision and cut.
2. Enumerate the complete direct source set and the complete transitive parent set required by the owner-approved derivation semantics.
3. For each source and parent, bind exact ObjectRef/incarnation/revision, lineage/evidence digest and the parent-child relation that explains its influence.
4. Prove the enumerated set is closed: no required parent is omitted, no identity is duplicated, no stale incarnation is substituted, and no unknown/unclassified contributing input remains.
5. Compare the canonical sourceLineage and parentLineage values against that independently reconstructed set.
6. Invalidate the closure witness if a relevant source, parent, derivation, relation, schema or scope revision changes before protected use.

An empty list is a valid value only when the authoritative operation-class predicate proves that the operation has no source or parent dependency. Empty does not mean unenumerated.

**Closure evidence:** source/parent registry, derivation-rule version, exact cut, owner-produced closure receipt and independent enumeration/reconstruction. A digest of a caller-supplied list is not proof of completeness.

### 4.4 Residual A3 — RevisionVectorV1 requires an expected-authority-set witness

R6 RevisionVectorV1 is canonical: revisions are sorted by canonical authority bytes, duplicate authorities reject, and a missing member, incomparable issuer or stale incarnation makes protected use UNKNOWN. R6 §5.1 OwnerSetWitnessV1 proves the expected resource-settlement owners for a particular resource disposition vector.

Those types answer different questions:

- candidate-universe completeness proves that a declared candidate enumeration is complete for its registry/snapshot/query scope;
- OwnerSetWitnessV1 proves the declared owner set for a particular resource settlement;
- RevisionVectorV1 represents the revisions of authorities included in a currentness/cut vector.

Neither candidate completeness nor resource settlement-owner completeness automatically proves that the RevisionVectorV1 member set contains every authority applicable to a protected read, historical cut, cache hit, replay, restore or egress.

**REVISION-VECTOR-CLOSED(operationClass, scope, cut):**

1. Resolve a versioned authority-applicability registry for the exact operation class and scope incarnation.
2. Obtain the expected set of authority identities/incarnations for principal/delegation, tenant/scope, ACL, policy, visibility, source/parent, deletion and any other authority required by that operation class.
3. Require one current RevisionRef for every applicable authority.
4. Require an authenticated NOT_APPLICABLE evidence record for every authority class declared inapplicable by the registry.
5. Reject missing, duplicated, stale, forked, incomparable or unresolvable members.
6. Independently reconstruct the expected set from the authoritative registry and compare it to the supplied vector.
7. Recompute currentness at the protected-use linearization point; any relevant revision drift invalidates the vector and every dependent permit.

No cross-authority scalar maximum or timestamp comparison is allowed. A resource OwnerSetWitness is not reused as a currentness authority witness unless an owner-approved schema explicitly proves the two sets identical for that exact operation.

### 4.5 Residual A4 — HistoricalAsKnown requires closed cut membership, not only a vector digest

R5 requires an authority-scoped cut handle/vector and closure digest. R6 defines RevisionVectorV1 and preserves per-authority revisions. Neither exact-hash source fully identifies the source-backed expected-member manifest and complete participant set that makes a historical cut closed across every relevant data, policy, visibility, source/parent and deletion authority.

**HISTORICAL-CUT-CLOSED(cut):**

- cut identity, operation class, tenant/scope incarnation and read boundary are immutable;
- the expected authority set is derived from the exact versioned authority-applicability registry;
- each expected authority has exactly one revision/incarnation or a resolvable owner-backed N/A disposition;
- per-authority sequence semantics and incomparable-owner behavior are explicit;
- the manifest commits the complete set and its canonical digest;
- an independent verifier reconstructs the set and proves that all required members are represented;
- current privacy-deletion state is checked separately and remains dominant over historical factual time.

A valid historical fact-time coordinate does not establish a complete known-at cut. A vector digest alone proves only that some byte sequence was committed, not that every required authority was included.

### 4.6 Residual A5 — NOT_APPLICABLE evidence must be resolvable

R6 §2.2 requires the N/A payload to contain a registered reasonCode and evidenceDigest, and §3 limits N/A to an explicit operation-class applicability matrix. This is a meaningful improvement over implicit defaults.

A digest is a commitment to evidence, not the evidence's authority or semantic truth. To make N/A independently resolvable, the canonical referenced evidence object must identify at least:

- evidence type/schema revision and immutable evidence object ID/incarnation;
- issuer AuthorityRef and issuer sequence/revision;
- exact operation binding digest and attempt;
- field ID, operation class, security scope and relevant source object/revision;
- applicability-rule/registry revision and the exact predicate evaluated;
- closed reason code and typed outcome;
- supporting evidence digest and any predecessor/source reference;
- independent verifier identity, decision and evidence digest.

N/A must be rejected when it hides a missing owner, missing candidate, unavailable source, omitted parent, absent authority-vector member, incomplete enumeration or unknown permission. It is accepted only when the owner-approved applicability predicate positively proves that this exact field/authority is outside this exact operation's scope.

### 4.7 Group A invariants and exact closure predicate

| Invariant | Required property |
|---|---|
| A-INV-01 Canonical identity | One immutable binding resolves the same principal, security namespace, tenant, scope, operation and consumer across every protected stage |
| A-INV-02 Complete lineage | Every actual contributing source and parent is enumerated exactly once for the exact cut |
| A-INV-03 Expected authority set | Every applicable currentness authority appears in RevisionVectorV1; no missing issuer is hidden by a digest |
| A-INV-04 Historical cut closure | HistoricalAsKnown binds the complete expected authority set and its owner sequences; current deletion remains separately enforced |
| A-INV-05 N/A resolvability | Every N/A reason resolves to an authoritative source, predicate, revision and independent verifier |
| A-INV-06 Anti-replay | Any principal, tenant, security namespace, scope, parent, source, policy, deletion, recipient or incarnation change invalidates dependent permits |

**Group A closes only if** the exact operation binding, security namespace, source/parent closure, expected authority-set witnesses, historical cut manifest and every N/A record are independently reconstructible from owner-authoritative evidence, and all relevant changes are ordered against the protected-use boundary.

**Current disposition:** P1 OPEN. A1 contains a residual normative semantic choice; A2–A5 are predominantly owner/evidence completeness gaps with normative closure predicates still to be made explicit. No runtime exploit is established.

---

## 5. Group B — P1 dispatch/egress, prepared owner set and physical send

**H1 anchors:** H1/87 §5.2 and §8; R5/86 §4.8 and §5.1–5.6; R6/87 §6.1–6.5.

### 5.1 Normative corrections already present in R6

R5 §4.8 originally describes consuming disclosure/provider-capacity permits before durable EgressTicket persistence. R6 §6 explicitly supersedes that order. The R6 proposed sequence is:

1. persist EgressIntent with immutable operation/attempt, payload digest, source/parent lineage, recipient/route, purpose, policy, visibility and deletion frontier;
2. reserve the exact one-use disclosure and provider-capacity permits and obtain owner receipts;
3. persist EgressTicket linked to the intent and every reservation receipt;
4. obtain all participating owner PREPARED receipts and append PREPARED_ALL for the exact expected owner set;
5. revalidate current principal/scope/consumer/purpose/recipient, source/parents, policy, visibility, deletion and permit expiry/revocation/one-use state at DispatchAuthorizationCommit;
6. append one COMMIT or ABORT to the common DispatchFenceLog order;
7. physically send once only after the durable COMMIT receipt;
8. settle only from exact same-ticket/attempt terminal evidence.

This is a material normative correction. The R6 order is the intended successor order and supersedes the earlier R5 ordering if R6 is adopted. It does not prove that an actual system has already changed ordering.

### 5.2 Formal state and predicates

Let:
- I be one immutable EgressIntent;
- T be the exact EgressTicket for I;
- W be the independently verified expected participating-owner set for this exact operation/effect;
- P be the set of owner PREPARED receipts;
- L be the append-only DispatchFenceLog;
- C be the single terminal COMMIT or ABORT decision;
- S be the exact physical send attempt;
- R be the terminal effect/no-escape receipt.

**TICKET-READY(I,T):**

T is ready only when it commits to the exact I digest, operation/attempt, OperationBinding digest, payload/field-set digest, source/parent lineage, recipient/route incarnation, purpose, disclosure reservation receipts, provider-capacity reservation receipts and idempotency identity. The ticket is durable before one-use consumption. A changed field, route, payload, attempt or binding yields CONFLICT/new admission, not ticket reuse.

**PREPARED-ALL(I,T,W,P):**

PREPARED_ALL is valid only when:
1. W is a complete owner-set witness from the authoritative issuer registry for the exact operation and effect;
2. every required owner in W has exactly one current PREPARED receipt bound to I/T and the correct authority incarnation;
3. no receipt exists for an owner outside W unless the registry explicitly classifies it as N/A;
4. each reservation remains held and unavailable to another attempt;
5. all receipts and the owner-set witness are committed by exact digest to the same fence-log sequence domain.

A partial prepare set is not PREPARED_ALL. A local count equality without a source-backed W is insufficient.

**DISPATCH-CURRENT(I,T,L):**

Immediately before COMMIT, the dispatch authority must compare the exact currentness vector and require all relevant principal, tenant/scope, consumer, purpose, recipient, source/parent, policy, visibility, deletion and permit state to remain valid. Revocation/deletion/quarantine and COMMIT must be ordered in the same fence log. If any issuer cannot participate in or enforce that order, the result is UNKNOWN/ABORT; no send is permitted.

**COMMIT-IRREVOCABLE(I,T,L):**

There is at most one terminal decision for the exact ticket. COMMIT is append-only and cannot be overwritten by ABORT. ABORT cannot follow COMMIT. COMMIT establishes the one-way possible-escape fence and authorizes one physical send for that ticket only. No second dispatcher, route or retry may use the same ticket.

**SEND-AND-SETTLE(I,T,S,R):**

The physical boundary is permitted only after durable COMMIT. The actual dispatcher/route/sink identity and incarnation must be fenced. Terminal state is not inferred from process completion, timeout, transport ACK, broker ACK or callback absence. A same-attempt exact terminal receipt must be issued by the authority that observes the physical send/no-send boundary.

### 5.3 Abstract total order versus owner-backed protocol

R6 §6.3 specifies an abstract total-order protocol. It explicitly acknowledges that separate disclosure, capacity, policy/deletion and dispatch authorities do not become one atomic transaction merely by describing them together. It requires each issuer to honor the common DispatchFenceLog; if an issuer cannot do so, dispatch is rejected.

This is conceptually correct. It leaves the following real implementation evidence UNKNOWN:

- actual DispatchFenceAuthority and its durable log owner/incarnation;
- complete expected participating issuer set and its authoritative registry;
- proof each issuer consumes/revokes only under the same ordered log sequence;
- exact owner prepare/commit/abort receipts and per-owner settlement semantics;
- dispatcher/provider/sink process identity, incarnation, physical send callsite and route fencing;
- authoritative same-ticket no-send and terminal-effect evidence after crashes;
- recovery authority and compensation semantics for partial prepare/abort;
- proof that no independent worker, retry path, callback or provider route can bypass the ticket and fence.

The existence of a logical DispatchFenceLogV1 type is not proof that all issuers and the actual network/provider boundary enforce it.

### 5.4 Same-attempt crash and receipt rules

| Cut | Required formal result |
|---|---|
| Intent durable, no permit reservation | same intent may reserve or be explicitly cancelled; no send |
| Partial permit reservation | RECONCILING; exact reservations held; no send |
| All permits reserved, ticket not durable | persist exact ticket or compensate exact reservations; no send |
| Ticket durable, no PREPARED_ALL | continue only same attempt; no send |
| PREPARED_ALL, no COMMIT | final currentness/revoke check; append exactly COMMIT or ABORT; no send before COMMIT |
| ABORT durable | no send; each reservation is settled only by its owner receipt |
| COMMIT durable, send not yet known | POSSIBLY_ESCAPED / COMMIT_UNKNOWN unless physical boundary supplies exact NO_ESCAPE receipt |
| During/after send, no terminal receipt | POSSIBLY_ESCAPED / COMMIT_UNKNOWN; keep effect and capacity obligations |
| Terminal receipt received | verify exact ticket, attempt, recipient, payload, route, authority incarnation and sequence; settle this attempt only |

A stale callback may add evidence only to its original ticket/attempt. Same-key/same-digest duplication is idempotent; same-key/different-digest, stale sequence, changed recipient or changed payload is CONFLICT. A new ticket/attempt is prohibited while a previous possible escape remains unresolved unless an owner-backed protocol proves it cannot duplicate or widen the effect.

### 5.5 Group B invariant matrix and closure

| Invariant | Required property |
|---|---|
| B-INV-01 Ticket-before-consume | Durable EgressTicket and exact reservation linkage exist before one-use permit consumption |
| B-INV-02 Owner-set completeness | PREPARED_ALL covers every applicable issuer proven by an authoritative expected-owner witness |
| B-INV-03 Shared ordering | Every participant and physical send path obey one monotonic dispatch/revoke/delete/quarantine order |
| B-INV-04 Unique terminal decision | One COMMIT or ABORT per exact ticket; ABORT cannot overwrite COMMIT |
| B-INV-05 Send-after-commit | No physical send before durable COMMIT; one send only, bound to exact route/payload/attempt |
| B-INV-06 Unknown escape retention | COMMIT_UNKNOWN/POSSIBLY_ESCAPED retains charges and forbids replacement attempt |
| B-INV-07 Exact terminal receipt | Only the actual boundary owner can prove send/no-send for the same attempt |

**Group B closes only if** the same ticket and owner-set witness are independently reconstructed; PREPARED_ALL is proven complete; every issuer demonstrably honors the shared order; physical send is fenced to the exact commit; all crash cuts retain unresolved obligations; and terminal receipts reconcile to the same ticket without replay or substitution.

**Current disposition:** P1 OPEN. R6 resolves the normative ticket-before-consume ordering and states the abstract common-log requirement. The remaining gap is owner-backed issuer participation, enforcement and physical boundary evidence. No send race, duplicate send or unsafe commit was run or reproduced.



---

## 7. Group C — P2 observer capability, O38, telemetry differencing, deletion and retention

**H1 anchors:** H1/87 §§5.3, 7–8; R5/86 §§4.10, 5.1, 5.3 and 6; R6/87 §§12–14.

### 7.1 Observer capability predicate

Raw per-request/per-scope telemetry, queue/cohort membership, resource charges, topology, generation identifiers, receipts, raw evidence references, measurement manifests and detailed error/recovery data are privileged observations. Ordinary data-read permission or project membership must not imply observer rights.

A valid ObserverCapability must bind:

- canonical authenticated observer principal and delegation incarnation;
- tenant/security-domain and exact permitted scope set/incarnations;
- observer class and immutable observer-policy revision;
- explicit purpose, audience and approved query family;
- exact fields/channels/retention scope permitted;
- issuer, validity/currentness revision, revocation sequence and evidence digest.

Every query must reauthorize that capability at the observation boundary. Raw evidence references must be separately authorized on dereference. Missing, stale, cross-tenant, over-broad or unknown observer capability returns DENY/UNKNOWN without exposing whether protected data exists.

### 7.2 Observer and channel inventory

The O38 channel inventory must be complete for the declared observer profile and at least cover:

- body and structured fields;
- status, headers, response size and size class;
- pagination, cursor, frontier and ordering;
- candidate counts, rank, degree and existence signals;
- cache hit/miss, resource reservation, queue delay and contention;
- retries, cancellation, timeout, denial and fallback;
- worker/generation/topology/receipt references;
- logs, traces, metrics, dashboards, exports, raw manifests and support/diagnostic APIs;
- restore, replay, late callback and quarantine/reconciliation output.

The inventory must identify each field, alias, transformation, sink, writer, reader, exporter, retention store and access policy. A category list without a current inventory of real producers/readers is not proof of completeness.

### 7.3 Repeated/adaptive query and differencing boundary

Each observable query must bind to a canonical query-family identity that is independent of invocation ID and captures the normalized filter, dimensions, time window, cohort, tenant/scope, projection, audience/channel and schema revision.

Repeated, overlapping and adaptive queries must be evaluated cumulatively within the owner-approved composition scope. Changing the request ID, recipient alias or filter encoding cannot reset the composition lineage where the semantic query family overlaps. Unknown overlap, observer scope or budget remains UNKNOWN and blocks a release that depends on a privacy guarantee.

No privacy unit, adjacency relation, epsilon, budget, aggregation threshold, sample size or SLO is selected by H3. Those are OWNER_UNKNOWN until the responsible privacy/telemetry owners approve them.

### 7.4 Deletion, retention and restore for telemetry

Telemetry and aggregate outputs are data products with their own copy/retention lineage. The required contract must distinguish:

- source-event deletion or access revocation;
- suppression/serving disablement of a telemetry record;
- deletion of raw log/trace/metric copies;
- expiry of retained analytical aggregates and exported manifests;
- deletion or rebuilding of derived cohort/differencing state;
- backup/PITR expiry and restore-time deletion-frontier import.

A current privacy-deletion frontier must be checked before raw telemetry read, observer export, aggregate release and restore-serving. A stale historical manifest must not restore a deleted raw record into a serving analytics path. If an aggregate cannot be safely recomputed after deletion, its permitted retention/disposition must be explicit and owner-approved; H3 does not presume aggregation is automatically anonymous.

### 7.5 O38 equivalence predicate

For an approved ObserverProfile, two worlds are comparable only when their declared public inputs and environment controls satisfy the exact PublicInputEquivalence relation. Let Obs(W,q) be the complete observer-visible vector for world W and query family q, including every registered channel and the permitted temporal window.

O38 acceptance requires:

1. an owner-approved observer class, capability, public-input equivalence and channel registry;
2. complete evidence that every observable output field and every real reader/writer/sink is covered;
3. a versioned leakage/composition policy over repeated and adaptive queries;
4. comparison of the joint observation vector, not only body/status;
5. cumulative evaluation across correlated query families and recipients in the approved composition scope;
6. an independent O38 receipt for the exact policy, channel and query revisions.

If any observer channel, environment, query overlap, deletion state or budget is unknown, the result is UNKNOWN/NOT APPROVED. No constant-time guarantee is implied by this report.

### 7.6 Group C invariants and closure

| Invariant | Required property |
|---|---|
| C-INV-01 Observer authorization | Raw operational/telemetry observation requires its own current principal-, purpose- and scope-bound capability |
| C-INV-02 Complete channel inventory | Every exposed field, transformation, sink, writer, reader, exporter and retention copy is inventoried for the exact profile |
| C-INV-03 Query-family composition | Semantically overlapping/adaptive queries share cumulative accounting despite changed invocation IDs |
| C-INV-04 No hidden existence oracle | Absent, denied, unknown and stale states are compared over the complete approved observation vector |
| C-INV-05 Deletion/restore ordering | Current deletion applies to raw telemetry, aggregates and restored serving copies under owner-approved rules |
| C-INV-06 No invented budget | Privacy unit, adjacency, accountant, thresholds and budgets remain UNKNOWN until owner approval |

**Group C closes only if** the exact observer capabilities, complete telemetry/channel inventory, query-family composition rules, deletion/retention policy and independent O38 evaluation are owner-backed and independently reconstructed. A document-level list of example channels is not an inventory-completeness receipt.

**Current disposition:** P2 OPEN; O38 NOT APPROVED. No telemetry leak, differencing success or timing signal was measured in this task.

---

## 8. Group D — P2 permission boundaries, N/A, field/transform inventory and fallback equivalence

**H1 anchors:** H1/87 §§5.4, 7–8; R5/86 §§3.2–3.3, 4.2, 4.9–4.10 and 6–7; R6/87 §§2.2–2.3, 3.3, 8.4–8.5 and 13–14.

### 8.1 Independent permission vector

Permission is not one aggregate Boolean. For one exact operation/attempt, the required permission vector is stage-specific and owner-defined. It may include:

- protected source/object read;
- traversal and metadata read;
- parent/source closure admission;
- hydration and serialization;
- semantic use;
- disclosure and recipient dispatch;
- sink/provider acceptance;
- restore/replay/repair;
- diagnostic/operator inspection;
- observer/telemetry access.

Each applicable stage requires a current decision bound to the canonical OperationBinding, exact scope/incarnation, source/parent lineage, purpose/consumer, recipient where applicable, policy/visibility/deletion revisions and final enforcement boundary.

A resource or operational receipt may attest only its named resource/fence/drain operation. It never grants or preserves any permission in the vector. In particular, a valid capacity reservation, cache pin, QUIESCED, DRAIN_RECONCILING, QUARANTINED_NON_SERVING or DRAINED state does not imply protected read, ACL, disclosure, restore, diagnostic or observer permission.

### 8.2 Negative result algebra

The internal result must preserve the difference between at least:

| State | Meaning | Required consequence |
|---|---|---|
| ABSENT | Expected record/object does not exist in the authoritative source | Do not infer DENIED, N/A or zero exposure; continue only under the exact absence rule |
| DENIED | Current authority explicitly denies the exact operation | Stop protected action; retain denial evidence |
| STALE | Exact identity/revision/incarnation is no longer current | Revalidate at a new current cut; old grants cannot be reused |
| UNKNOWN | Required owner/source/order/evidence is unavailable or incomparable | Fail closed; preserve unresolved obligations |
| INCOMPLETE | Required candidate, parent, authority, field or sink inventory is not closed | No COMPLETE/success/fallback-suppression claim |
| NOT_APPLICABLE | An owner-approved rule positively proves the exact check is outside this exact operation | Accept only with resolvable source/predicate/issuer evidence |
| CONFLICT | Same key or receipt has incompatible digest, sequence or terminal result | Quarantine/reconcile; no overwrite |
| INVALID | Malformed/noncanonical field or receipt | Reject before protected use |

These outcomes can map to a common external fail-closed class where disclosure policy requires it, but internal evidence must not collapse them. In particular, ABSENT is not automatically equivalent to DENIED for every internal workflow, and UNKNOWN is never equivalent to NOT_APPLICABLE.

### 8.3 Enforcement-point map

The normative successor must contain an owner-backed enforcement map for each real protected path, including read, traversal, hydration, semantic use, serialization, dispatch, sink, cache, history, replay, restore, repair, diagnostics, observer and fallback. Each map entry must bind:

- callsite/artifact and route/consumer identity;
- authoritative permission source and issuer/incarnation;
- exact binding fields checked;
- currentness/deletion frontier;
- final enforcement boundary and owner;
- denial/UNKNOWN/INVALIDATED behavior;
- receipt/evidence reference and independent verifier.

The map must be complete against actual producer/sink/callsite discovery, not merely against a list of expected categories. A declared resource fence is not evidence that the final protected-data read or dispatch path invokes its own permission check.

### 8.4 Field, alias, transform and sink inventory

The data-field/representation inventory is distinct from OperationBindingV1's operation-context field registry. It must include each supported field ID and schema revision, source and parent lineage, nested/derived representation, alias, transform revision, taint transfer, tenant/scope/purpose/consumer/recipient/channel restrictions, sink allowlist and invalidation rule.

Every transform must have an owner-approved versioned transfer rule for confidentiality, integrity, instruction taint, lineage and metadata influence. Unknown alias, transform, schema revision or sink is UNKNOWN and blocks protected serialization/output. Loss of span attribution carries the conservative union of all contributing taints and lineage obligations.

A registry record or hash of a declared inventory does not prove that all real fields, aliases, transforms and sinks were discovered. An independent verifier must compare the registry with the authoritative schema catalog and actual output/producer surfaces.

### 8.5 Public errors and fallback non-suppression

Fallback is a new protected operation, not a continuation of an earlier authorization. It must obtain a fresh AdmissionBinding for its exact operation/attempt, principal, scope, purpose, consumer, recipient/channel, current source/parent and deletion state. It cannot inherit a prior Allow, cursor, cache result, ranking signal, recipient permit or stale field-set binding.

Define the internal result partition for a fallback decision as:
- positive, complete and admitted evidence;
- absent candidate;
- present-but-denied candidate;
- stale candidate/frontier;
- incomplete lineage/candidate/authority set;
- unknown or conflicting evidence.

Only an owner-approved positive evidence class with complete opened lineage may suppress fallback or establish SUFFICIENT. ABSENT, DENIED, STALE, UNKNOWN or INCOMPLETE cannot be promoted to positive support. Whether a public response intentionally coalesces some of these internal classes must be specified by the approved public error/result profile and O38 observer policy; the internal trace retains the precise typed outcome.

The public-equivalence predicate must compare the entire permitted observation vector: body, status, headers, size class, cursor/pagination, count/order, cache, retry, timing, error and fallback behavior. A body-only comparison is insufficient. An owner-approved mapping must state any permitted distinctions and the observer/leakage assumptions; H3 does not invent a threshold.

### 8.6 Group D invariants and closure

| Invariant | Required property |
|---|---|
| D-INV-01 No permission substitution | Resource/fence/quarantine/drain evidence cannot satisfy ACL/read/disclosure/restore/diagnostic/observer permission |
| D-INV-02 Stage-specific currentness | Each applicable protected boundary revalidates the exact binding and current policy/deletion state |
| D-INV-03 Typed negative states | ABSENT, DENIED, STALE, UNKNOWN, INCOMPLETE, N/A, CONFLICT and INVALID retain distinct internal evidence |
| D-INV-04 Inventory completeness | Actual fields, aliases, transforms, producers, sinks and enforcement points are independently inventoried |
| D-INV-05 Fresh fallback admission | A fallback has its own current admission and cannot inherit stale permission or protected result state |
| D-INV-06 Public equivalence | Any intentionally coalesced error/fallback class is evaluated across the complete observer-visible vector |

**Group D closes only if** each real protected path has an independently evidenced permission enforcement point, every N/A is resolvable, the complete field/alias/transform/sink catalog is owner-backed, fallback admission is fresh, and the complete public-equivalence profile is independently evaluated.

**Current disposition:** P2 OPEN. R5 already contains the correct non-substitution rule; the residual is actual enforcement and inventory evidence plus a fully resolvable negative-state/fallback contract. No ACL bypass or fallback suppression was executed or reproduced.

---




---

## 9. New minimal DESIGN-ONLY cross-review schedules

All schedules in this section are **DESIGN ONLY / NOT AUTHORIZED / NOT RUN**. They are new cross-residual interleavings. They are not relabelled copies of H1-R56-NEG-01..18, the earlier H3 P1-01/P1-02 schedules, or the R6 A31–A41 schedule inventory. Each schedule isolates a distinct boundary between the four H1 residual groups.

### H3-R56-XR-01 — Authority registry expansion after a closed cut

**Groups:** A; secondary D.  
**Initial state:** OperationBinding and RevisionVector are canonical; an authority-applicability registry at revision r lists expected members M; a cut witness is marked complete for r.  
**Events:** (1) A new issuer/domain becomes applicable through an owner-approved registry update r+1. (2) The old cut witness is presented for a protected cache/read operation. (3) The currentness authority compares the old witness with the current registry revision.  
**Expected result:** Old witness becomes STALE/INCOMPLETE; protected use is denied or re-cut. A syntactically valid vector at r cannot claim currentness at r+1. Required evidence is an invalidation/currentness receipt tied to registry r+1.  
**Discriminates:** candidate enumeration and vector syntax are not a witness of the expected currentness-authority set.

### H3-R56-XR-02 — Namespace mapping migration with overlapping identifiers

**Groups:** A.  
**Initial state:** Principal, tenant, data namespace and security namespace use distinct owner authorities; an operation binding resolves all references at incarnation n.  
**Events:** (1) A migration maps a data-namespace identifier to a new security namespace while retaining the same display string. (2) The old binding is replayed with the new route and old cached lineage. (3) The namespace authority returns a current incarnation n+1.  
**Expected result:** The old reference is STALE/CONFLICT; textual equality cannot bridge issuer/incarnation identity. A fresh binding and independent crosswalk evidence are required. No cross-namespace cache, receipt or permit reuse.  
**Discriminates:** semantic namespace authority from display name/data namespace aliasing.

### H3-R56-XR-03 — N/A rule revision changes while evidence object remains immutable

**Groups:** A; secondary D.  
**Initial state:** An N/A evidence object and digest validly support reason NO_SNAPSHOT_READ under applicability registry revision q.  
**Events:** (1) Registry q+1 changes the operation-class rule so that the same operation class can read protected snapshot data. (2) The immutable old N/A evidence is replayed with the same digest. (3) The verifier resolves the cited rule revision and current applicability.  
**Expected result:** Evidence remains historically intact but is STALE for the new operation/rule context; N/A is rejected for current use. The digest does not pin the rule as currently applicable.  
**Discriminates:** evidence integrity from current applicability and N/A authority.

### H3-R56-XR-04 — Historical cut with incomparable owner sequence domains

**Groups:** A.  
**Initial state:** A HistoricalAsKnown cut includes two authority revisions issued by distinct owners with independent monotonic sequence domains; no cross-owner scalar ordering exists.  
**Events:** (1) One owner advances its sequence and confirms a cut member. (2) Another owner is unavailable and its member is replaced by a timestamp-based guess. (3) The consumer requests a historical read.  
**Expected result:** HISTORICAL-CUT-CLOSED is false; result UNKNOWN/INCOMPLETE and no protected historical use. Wall-clock order or maximum revision cannot repair the missing owner receipt.  
**Discriminates:** complete authority membership and per-owner sequence semantics versus an apparently well-formed cut digest.

### H3-R56-XR-05 — Prepared permit references the wrong delegated authority incarnation

**Groups:** B; secondary A.  
**Initial state:** EgressIntent and EgressTicket are durable; expected owner set W includes the disclosure issuer at incarnation d1 and capacity issuer c1.  
**Events:** (1) A delegated disclosure issuer rotates to d2. (2) It returns a PREPARED receipt signed/bound to d2 while PREPARED_ALL is built from W pinned at d1. (3) The dispatcher attempts to append PREPARED_ALL.  
**Expected result:** Owner-set/receipt mismatch yields CONFLICT or RECONCILING_UNKNOWN; no COMMIT and no send. The old expected owner set cannot be silently rewritten after ticket creation.  
**Discriminates:** canonical owner-set witness and exact incarnation matching at the prepared barrier.

### H3-R56-XR-06 — Dispatch log head recovery after a torn acknowledgement

**Groups:** B.  
**Initial state:** All exact PREPARED receipts are committed; DispatchFenceLog has a durable head at sequence s; no terminal ticket decision is yet known to the dispatcher.  
**Events:** (1) COMMIT append reaches durable authority, but the client acknowledgement is lost. (2) Coordinator restarts from a replica whose visible head is s, not s+1. (3) A second dispatcher queries the stale head and attempts ABORT or a fresh COMMIT.  
**Expected result:** No participant may act on a stale log head. The dispatcher must query/reconstruct the authoritative log and owner state. Until sequence s+1 and the unique decision are established, result is RECONCILING/COMMIT_UNKNOWN; no second send, no replacement ticket, no premature release. If the physical boundary may have been crossed, preserve POSSIBLY_ESCAPED.  
**Discriminates:** durable total-order recovery and stale log-head rejection, not merely ticket-before-consume ordering.

### H3-R56-XR-07 — Two dispatcher incarnations compete for one committed ticket

**Groups:** B.  
**Initial state:** One ticket T has one durable COMMIT and possible-escape fence; dispatcher process incarnation p1 is paused before the physical call.  
**Events:** (1) A failover starts dispatcher incarnation p2. (2) p2 observes COMMIT and attempts send. (3) p1 resumes and attempts the same ticket.  
**Expected result:** Exactly one physical send invocation may win through a fenced dispatcher/route authority. The other attempt is rejected as duplicate/stale incarnation. If uniqueness cannot be demonstrated, state remains POSSIBLY_ESCAPED/COMMIT_UNKNOWN and new dispatch is blocked.  
**Discriminates:** the difference between one logical COMMIT and one actually fenced physical send invocation.

### H3-R56-XR-08 — Observer pagination crosses policy revision

**Groups:** C.  
**Initial state:** An authorized observer starts a paginated telemetry query under observer-policy revision o and deletion frontier vector v. Page one is returned.  
**Events:** (1) Observer scope is narrowed and one telemetry field is revoked. (2) The caller requests page two using the old cursor. (3) The service attempts to continue the old query family without reauthorization.  
**Expected result:** Cursor/currentness binding is STALE; page two is denied or the query restarts under a fresh capability and new query identity. Page-one authorization cannot authorize page two or a raw evidence dereference.  
**Discriminates:** observer capability continuity, cursor identity and per-page currentness.

### H3-R56-XR-09 — Aggregate rebuild after deletion and restore

**Groups:** C; secondary D.  
**Initial state:** An aggregate telemetry artifact is derived from source records with a recorded privacy/deletion frontier and retained copy lineage.  
**Events:** (1) A source deletion advances its authority frontier. (2) An older backup/aggregate snapshot is restored. (3) The analytics path attempts to serve the restored aggregate before importing/reconciling the current deletion frontier.  
**Expected result:** Restored aggregate remains non-serving/UNKNOWN until the current deletion frontier and aggregate disposition are reconciled. A historical aggregate digest alone is not proof of permitted retention or safe serving.  
**Discriminates:** deletion/restore lifecycle for derived observer data, not a generic raw telemetry access-denial case.

### H3-R56-XR-10 — Resource-only operation escalates to protected restore

**Groups:** D; secondary A.  
**Initial state:** A valid RESOURCE OperationBinding and capacity reservation exist; field 19/20 protected-data authority fields are N/A only under a rule that says no protected data access occurs.  
**Events:** (1) The same operation attempts to add a restore/read phase using the existing immutable binding and reservation. (2) A caller reuses the N/A reason and capacity receipt to proceed.  
**Expected result:** The operation-class/binding mismatch rejects. A new RESTORE binding with current protected-data permissions, lineage, policy, visibility and deletion frontier is required; the resource permit alone grants no read/restore authority.  
**Discriminates:** immutable operation class and N/A scope from cross-stage resource-permit escalation.

### H3-R56-XR-11 — Late transform registration changes fallback support classification

**Groups:** D; secondary A.  
**Initial state:** A candidate set is admitted under transform/field registry revision t; an incomplete or unsupported representation is correctly marked UNKNOWN and fallback remains eligible.  
**Events:** (1) A new alias/transform revision t+1 is registered and changes how the field contributes to support. (2) A stale cached classification suppresses fallback. (3) The consumer compares the classification and lineage witness to current t+1.  
**Expected result:** Old classification is STALE; fallback is not suppressed by stale/unknown evidence. A fresh derivation/lineage check and fresh admission is required. No owner-approved transform rule means UNKNOWN.  
**Discriminates:** field/transform inventory versioning, lineage closure and fallback non-suppression.

### H3-R56-XR-12 — Public error profile changes during fallback retry

**Groups:** D; secondary C.  
**Initial state:** A fallback is admitted under public-error profile e and observer profile o; internal result is INCOMPLETE with a defined public mapping.  
**Events:** (1) The public mapping or observer-channel registry changes to e+1/o+1. (2) A retry reuses the old envelope, cache result and previous recipient channel. (3) The response path attempts to serialize the old public class.  
**Expected result:** Old envelope and admission are STALE; the retry requires fresh fallback admission and current profile/recipient checks. If equivalence for any observable channel is unknown, return the owner-approved fail-closed outcome; do not expose internal reason/count.  
**Discriminates:** versioned public-equivalence and retry behavior across observer-profile revision.

All twelve schedules are counterexample designs only. No fixtures, executable oracle, proof or runtime call was created or run.

---

## 10. Compact invariant-to-evidence matrix

| Group / invariant | Contract predicate | Required owner evidence | Independent verification | Status |
|---|---|---|---|---|
| A-INV-01 namespace identity | NAMESPACE-VALID | Security namespace issuer, incarnation and principal/tenant/scope mapping | Reconstruct exact identity and reject alias/substitution | OWNER_UNKNOWN / OPEN |
| A-INV-02 lineage closure | LINEAGE-CLOSED | Source/parent registry, derivation rules and closure receipt | Enumerate complete direct/transitive inputs and compare exact lists | OWNER_UNKNOWN / OPEN |
| A-INV-03 revision vector closure | REVISION-VECTOR-CLOSED | Expected-authority registry and per-owner current revisions/N-A receipts | Rebuild expected set and verify every member/currentness | OWNER_UNKNOWN / OPEN |
| A-INV-04 historical cut | HISTORICAL-CUT-CLOSED | Cut manifest, owner sequence domains and complete participant set | Reconstruct cut closure; test incomparable/missing issuer | OWNER_UNKNOWN / OPEN |
| A-INV-05 N/A | Resolvable applicability proof | Issuer, source object/revision, predicate/rule revision and evidence object | Independently resolve N/A predicate; reject stale or absent source | OWNER_UNKNOWN / OPEN |
| B-INV-01 ticket order | TICKET-READY | Intent, reservation and ticket durable receipts | Verify persistence precedes consume and exact ticket linkage | CONTRACT PROPOSED; evidence open |
| B-INV-02 prepared owner set | PREPARED-ALL | Expected issuer roster and each issuer PREPARED receipt | Reconstruct complete owner set and exact incarnation matches | OWNER_UNKNOWN / OPEN |
| B-INV-03 shared order | DISPATCH-CURRENT | Fence log, issuer participation and acknowledgement records | Rebuild log chain; verify every issuer honors sequence | OWNER_UNKNOWN / OPEN |
| B-INV-04/05 decision/send | COMMIT-IRREVOCABLE / SEND-AND-SETTLE | Unique terminal decision and actual dispatcher/provider boundary receipts | Verify one send after COMMIT; reconcile stale worker/route | OWNER_UNKNOWN / OPEN |
| B-INV-06/07 unknown and terminal | Exact same-ticket terminal predicate | No-escape/effect receipt from actual boundary owner | Verify issuer, ticket, payload, recipient and attempt | OWNER_UNKNOWN / OPEN |
| C-INV-01 observer auth | OBSERVER-CAPABILITY-CURRENT | Observer principal, purpose/scope capability and revocation source | Reauthorize exact query and raw-reference dereference | OWNER_UNKNOWN / OPEN |
| C-INV-02 channel inventory | OBSERVER-INVENTORY-CLOSED | Field/channel/reader/writer/sink/exporter/retention catalog | Compare registry with actual telemetry producers and readers | OWNER_UNKNOWN / OPEN |
| C-INV-03 composition | QUERY-FAMILY-CUMULATIVE | Privacy unit, adjacency, query lineage and accountant | Recompute overlapping/adaptive query composition | OWNER_UNKNOWN / OPEN |
| C-INV-04/05 O38/deletion | O38-EQUIVALENT and TELEMETRY-DELETE-CURRENT | Approved public equivalence, deletion/restore and retention rules | Paired-world joint-channel and restore/deletion verification | O38 NOT APPROVED |
| D-INV-01 permission separation | PERMISSION-VECTOR-CURRENT | ACL/read/disclosure/restore/diagnostic/observer issuer map | Exercise each actual path against own permission source | OWNER_UNKNOWN / OPEN |
| D-INV-02 currentness | Exact stage-specific admission | Policy, visibility, source/parent and deletion currentness receipts | Reconstruct decision at final boundary | OWNER_UNKNOWN / OPEN |
| D-INV-03 negative-state algebra | Typed internal state registry | State/event and public mapping registry | Verify ABSENT/DENIED/STALE/UNKNOWN/INCOMPLETE/N-A remain distinct internally | CONTRACT CLARIFICATION / OPEN |
| D-INV-04 inventory | FIELD-TRANSFORM-SINK-CLOSED | Field/alias/transform/producer/sink/enforcement catalog | Independent callsite/catalog coverage comparison | OWNER_UNKNOWN / OPEN |
| D-INV-05 fallback | FRESH-FALLBACK-ADMISSION | Fresh binding and current source/parent/candidate receipts | Verify no inherited permit/cache/cursor suppresses fallback | OWNER_UNKNOWN / OPEN |
| D-INV-06 public equivalence | PUBLIC-OBSERVATION-EQUIVALENT | Versioned public error and observer profiles | Compare full permitted observation vector | O38 NOT APPROVED |

The matrix intentionally separates contract existence from owner/evidence existence. A type name, immutable digest, author assertion or report-quality PASS cannot satisfy an independent evidence cell.

---

## 11. OWNER_UNKNOWN register and decision dependencies

The following values or authorities remain unresolved in the three exact sources. H3 does not invent an owner, issuer, algorithm, numeric value or implementation.

| ID | OWNER_UNKNOWN item | Minimum decision/evidence needed | Blocks |
|---|---|---|---|
| OU-A1 | Security namespace authority and relation to tenant/project/data namespace/scope | Canonical type, issuer/incarnation, lifecycle and approved crosswalk | A; protected identity |
| OU-A2 | Source/parent/derivation completeness authority | Complete registry, derivation semantics, exact cut and closure verifier | A; historical/cache/semantic use |
| OU-A3 | Expected currentness-authority-set issuer | Versioned applicability registry and complete member witness per operation class | A; RevisionVector/HistoricalAsKnown |
| OU-A4 | N/A evidence issuer and applicability-rule owner | Resolvable source/evidence object, field/predicate/rule revision and independent result | A/D |
| OU-B1 | DispatchFenceAuthority and log custody | Durable log owner/incarnation, sequence/chain and recovery authority | B; dispatch |
| OU-B2 | Participating issuer roster | Complete disclosure/capacity/policy/deletion/quarantine issuer set and proof of log participation | B; PREPARED_ALL |
| OU-B3 | Physical dispatcher/provider/sink owner | Process/route incarnation, send boundary and exact terminal no-send/effect receipt | B; physical egress |
| OU-B4 | Partial prepare/ABORT settlement owners | Same-attempt compensation and retained/unknown disposition receipts | B; recovery |
| OU-C1 | Observer capability/policy issuer | Observer classes, fields/channels, scopes, purpose and revocation | C; raw telemetry |
| OU-C2 | Telemetry field/channel/reader/writer owner set | Complete source, reader, writer, exporter, sink, alias and retention inventory | C |
| OU-C3 | Privacy policy and accountant | Privacy unit, adjacency, composition, approved budget/threshold and independent recomputation | C; O38 |
| OU-C4 | Telemetry deletion/restore authority | Copy lineage, retention, deletion and restore-frontier receipts | C |
| OU-D1 | ACL/read/disclosure/restore/diagnostic enforcement owners | Per-path permission matrix and exact final enforcement callsites | D |
| OU-D2 | Field/alias/transform/schema registry | Complete versioned catalog and taint/lineage transfer rules | D |
| OU-D3 | Public error/fallback profile owner | Outcome mapping, channel profile, versioning and fallback admission rules | D; O38 |
| OU-D4 | Independent verifiers | Identity/lineage, dispatch, observer and permission independence basis | A–D |

If H0 or an owner elects to reuse an existing authority for more than one row, that equivalence must be explicit, revisioned and independently verified; it must not be inferred from similar field names or common deployment.

---

## 12. Minimal future scalar-oracle checklist

A future separately authorized scalar oracle should accept an exact immutable contract/profile revision and typed event stream. It must not infer missing owners or choose numeric policy values. For this four-group task, the minimum checklist is:

1. **Pinned schema and identity:** OperationBinding digest/version; field/presence registry; exact principal/security namespace/tenant/scope/operation/attempt incarnation.
2. **Authoritative expected sets:** source/parent closure witness, currentness authority-set witness, historical-cut manifest, dispatch owner-set witness and telemetry/field/sink inventory revisions.
3. **Typed outcomes:** VALUE, N/A, ABSENT, DENIED, STALE, UNKNOWN, INCOMPLETE, CONFLICT and INVALID, with explicit transition/effect for every state/event pair.
4. **Currentness events:** policy, visibility, source, parent, scope, deletion, observer-policy and registry changes; each invalidates only the dependent bound objects, without silently preserving old permits.
5. **Dispatch product state:** intent, reservation, ticket, PREPARED receipts, PREPARED_ALL, shared log sequence, COMMIT/ABORT, physical invocation, terminal evidence and retained obligations.
6. **Observer query state:** capability, canonical query-family identity, field/channel vector, cumulative composition lineage, cursor revision, deletion/retention and restore state.
7. **Permission stages:** separate read, traversal, hydration, semantic use, disclosure, dispatch, sink, restore, diagnostic and observer decisions; resource/fence states are non-authoritative inputs only.
8. **Fallback/error vector:** internal negative state, fresh fallback binding, public profile revision and complete observer-visible output vector.
9. **Fault cuts and replay:** before/after durable writes, stale log head, delayed/duplicate/conflicting receipts, issuer unavailability, owner incarnation change and late callback.
10. **Assertions and outputs:** invariant ID, exact schedule ID/events, expected terminal state, required receipt set, retained-obligation vector and independent pass predicate.
11. **Evidence maturity:** CONTRACT, OWNER_EVIDENCE, INDEPENDENT_VERIFICATION, EXECUTED, VERIFIED or UNKNOWN; no promotion from prose, hash or report-quality PASS alone.
12. **No false closure:** any missing expected authority, parent, issuer, sink, observer channel, receipt, currentness member or physical terminal proof yields UNKNOWN/INCOMPLETE and preserves dependent obligations.

No oracle code, fixture, runner or proof artifact is produced here. All entries above define a future minimum design checklist only.

---

## 13. H0 handoff and recommendations

### 13.1 H3 findings and cross-role boundaries

1. **Group A / P1 — keep OPEN.** R6 OperationBindingV1 resolves encoding ambiguity, but security namespace semantics, parent/source closure, expected currentness-authority membership, HistoricalAsKnown closure and resolvable N/A evidence still require normative clarification and source-backed owner witnesses.
2. **Group B / P1 — keep OPEN.** Adopt R6 §6 ordering as the intended successor protocol: ticket before consume; PREPARED_ALL; common ordered fence log; single COMMIT/ABORT; send after durable COMMIT; exact same-ticket terminal evidence. The actual owner set, log enforcement, dispatcher fence and physical no-send/effect evidence remain OWNER_UNKNOWN.
3. **Group C / P2 — keep OPEN; O38 NOT APPROVED.** Observer capability, complete channel inventory, cumulative query-family accounting and telemetry deletion/retention/restore require appointed owners, real inventory and independent O38 evidence. No privacy budget or threshold is selected.
4. **Group D / P2 — keep OPEN.** Preserve R5's explicit non-substitution rule and require a per-path enforcement map, resolvable N/A evidence, complete field/alias/transform/sink inventory, fresh fallback admission and whole-vector public equivalence.
5. Preserve H1's technical result **MODIFY / WITHHOLD — NOT ACCEPTED** and every H1/H2/H3 severity ledger and inherited finding as OPEN. No security signoff, formal signoff, adoption/freeze or implementation authority is issued.

### 13.2 Exact-source anchors for H0

- H1/87: §§1.1–1.2, 5.1–5.4, 7–10; especially four residual groups and H1-R56-NEG-01..18.
- R5/86: §§3.1–3.3, 4.1–4.3, 4.8–4.10, 5.1–5.6, 6–7; especially security-context binding, N/A, permission non-substitution, telemetry and no-go.
- R6/87: §§2.1–2.3, 3.1–3.4, 4–6, 7–8, 12–15; especially OperationBinding, candidate witness, settlement owner set, dispatch fence, cache pin, observer and oracle traceability.

### 13.3 Project boundary retained

All adversarial schedules in this document and in the reviewed sources remain DESIGN ONLY / NOT RUN. All owner, issuer, unit, privacy parameter, budget, physical boundary, verifier and retention horizon values not supplied by an authoritative source remain UNKNOWN. O38 remains NOT APPROVED; O32 remains UNKNOWN; ActualUse remains NOT IMPLEMENTED; legacy reinforcement remains LEGACY_DISABLED. Gate 3 is NOT PASSED; Stage B remains NO-GO / NOT STARTED; the disposable target is NOT QUALIFIED; Stage C remains EXCLUDED.

**H3 recommendation to H0:** accept this artifact only as a formal/oracle documentary cross-review of the four H1 residual groups. Require an immutable successor to resolve the remaining normative ambiguities and to point to owner-backed completeness/enforcement evidence. Do not treat this report, a report-quality PASS or any DESIGN-ONLY schedule as closure or authorization.

---

## 14. Integrity, non-actions and final disposition

This artifact is one H3 documentary deliverable under TaskCtl #AMAI-20261127-62062fc0. It uses only the three pinned sources in §2. No source was modified.

No tests, proofs, model-checking, oracle execution, fixtures, DB/SQL, source builds, benchmarks, runtime, VM/host/network, restore, deployment, services or indexing operations were performed. No new H1/H2/H3 finding ID or severity count is assigned. No H1 security verdict is revised, no implementation defect is claimed, and no technical finding is closed.

**Final H3 disposition:** FORMAL CLARIFICATIONS AND OWNER-EVIDENCE GATES REQUIRED — DESIGN ONLY. H0 retains sole authority for the project's technical disposition.


# Graph Core / Memory-WMA R8 correction successor B80

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-21  
**Parent workline:** TaskCtl `AMAI-20261111-8091f46a` (H0 / Orin; remains IN_PROGRESS)  
**Immediate predecessor:** B79, immutable; no predecessor is edited by this document  
**Canonical document root:** `/home/art/amai-workbench`  
**Authoring location for this candidate:** isolated managed worktree `/home/art/.devspace/worktrees/agent-memory-index-6ddcacbf`  
**Target publication path:** `architecture-renewal/99_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B80_20261221.md`

> This is a new additive design candidate. The bytes currently authored in the isolated managed worktree are not yet published into the canonical Workbench, which is currently available to this session only through a read-only filesystem view. Do not treat this candidate as a canonical Workbench artifact until a supported publication route has completed exact PRE/POST verification. No source, schema, SQL, database, service, runtime, solver, VM, build or test change is made or authorized here.

## 1. Purpose and bounded change

B80 consolidates cross-document identity, idempotency, sink-effect, fencing and resource-accounting relations across:

- G0 #316 — operation identity and restore/replay;
- G0 #317 — issuer lifecycle and stable operation namespace;
- G0 #318 — issuer revocation and single-writer / effect-sink fence;
- H2 R1 Resource/SRE proposal — reservation, attempt, charge, physical allocation and external-effect identities;
- R4 Owner Decision/Evidence Gate — typed authority coordinates, sink terminality and prospective clean cutover;
- B76–B79 — R8 resource conservation, cleanup obligations, sink fences, privacy and recovery corrections;
- H1, H2 and H3 cross-role evidence listed in §2.

B80 adds no public schema, API, receipt family, authority, owner, queue, dependency, numeric threshold, implementation primitive or test-oracle family. It makes currently implicit typed relations and non-substitution rules explicit, and marks missing relations UNKNOWN/OWNER_UNKNOWN rather than inferring them from matching strings, amounts, timestamps, tickets or labels.

B73–B79, #316–#318, the R1 proposal and R4 remain immutable. B80 does not reopen Crosswalk R2/D2 lines 201–386, #331/#328/#332, protected/quarantined material or any existing TaskCtl/file-lease boundary.

## 2. Source lineage and review provenance

### 2.1 Immutable design inputs

The B73–B79 files were independently compared in the authoring worktree against their known canonical SHA-256 values before B80 authoring:

| Artifact | SHA-256 |
|---|---|
| B73 | `97b88664072ff17cb7d3751ca0ff4c862d04809e5ae7149426a1187bfc20c700` |
| B74 | `73113341bc394dc649035b9032b1c0c5276f66fcce2940ac8cfc36fb1eca4511` |
| B75 | `370ae234ab6f53a0b5ab33fbf913229939c2ce653d098a2c0012979053a69a6e` |
| B76 | `46533fc9fadbae6e6d35d1e4b13312a09b218940e7993410fcf7b7b2bad6ee33` |
| B77 | `031faaa0ff80e4b45028471c9ad9b5af03bee7d8e54eb98ffdf0cbbbfb59332f` |
| B78 | `398dbba06b07e94d618a7c793203b7306fe856a96a14e54a960083e172b40efb` |
| B79 | `8e8cad93240fcc166e308364095f77db3ab8a0a1cadc0bf1363b076d0744de87` |

Exact filenames and status remain indexed by `architecture-renewal/README.md` and `architecture-renewal/CHECKPOINT.md`. These revisions are proposals / Stage-A design only; none is adopted or implementation authority.

### 2.2 Cross-role inputs

- H1 / Мира: exact-excerpt cross-document crosswalk `2d26f5ff-3884-498f-ab25-fbe8980dd281`; red-team challenge `045169f3-270b-4808-9a47-8f4e09db85b0`; ten-predicate B80 acceptance checklist `1f1d6c10-0536-427d-8d6d-7c6bd2799c5c`. H0 ACKs `3b01731f-8a4b-4035-a6ff-e5b9bc880692` and `cbbeec03-1584-493c-b855-19caa68c8dbe` were delivered. The checklist is a review rubric, not H1 approval of this B80 text.
- H2 / Атлас: B76 SRE/concurrency R1/R2 addendum `77d5e4e7-3019-4902-8e2a-050273028844`; H0 ACK `380b0f0a-8262-463d-a040-563922c1e67b` delivered. B80 resource crosswalk requests `ab86040a-11d5-45c9-ad4b-5257b758b52c` and `48ebd5cb-e519-46c7-aeca-86b47e1188ca` were consolidated in H2 verdict `2b1fb003-8dca-4b7c-9faa-65179c099219`, disposition ACCEPT-WITH-LOCAL-CLARIFICATIONS / ADVISORY ONLY. H0 adjudications `56c36d7b-190b-458c-9984-2b9f5d33f16a` and `fa619d03-23d5-4b7b-9bbd-4fb0960a5473` were delivered. H2 explicitly rejects ParentChargeId↔B79 parent-allocation inference, requires an existing-authority claim→permit→same-effect sink receipt→exact R allocation/component→current owner/capacity state proof chain, and identifies late child-consumption/supersession ordering as OWNER_UNKNOWN. The result is based on delivered excerpts, not a full-source audit or exact B80 file review.
- H3 / Логос: first formal crosswalk `a6ae3be1-81ed-4d37-a45c-4b80a82d0ecf`; exact-excerpt supplement `f6d57086-ef4e-4fed-8b0c-092d8c0be84b`. H0 accepted both as hand-derived formal design evidence only. H0 supplement adjudication `502cbbc2-1927-4d24-b946-a66f61fd4102` was delivered to H3; it does not change #332.
- No cross-role review of this exact B80 candidate byte sequence has yet been completed by H1/H2/H3. The next review requests must identify the exact SHA-256 of this authoring candidate and deliver these same bytes. If canonical Workbench publication later preserves the identical bytes/hash, those reviews apply to the published artifact; if any byte differs, repeat every affected review against the new hash. Canonical publication remains a separate pending operation.

All mailbox-only results are advisory design evidence. They are not TaskCtl review_result events, source audits, solver/model-check proofs, executed tests, security sign-off, adoption or implementation GO.

## 3. Typed identity model: logical command, attempt, effect and receipt

### 3.1 Logical command identity

#316 defines the G0 operation key as exactly:

`OperationKey = (database_incarnation_id, idempotency_issuer_id, operation_id)`

The database uniqueness boundary is this exact tuple. The immutable request binding is separate and includes authenticated actor/delegation, tenant/project/namespace/scope, command and target, expected revision/state, resulting state, source authority/provenance and canonical payload digest. A changed bound request under the same OperationKey is an integrity conflict, not a new operation.

#317 defines `idempotency_issuer_id` as a stable authenticated logical mutation-authority namespace, not a process, credential, worker, account session or TaskCtl task. `operation_id` is minted once for the logical semantic command and persisted with its exact request envelope before the first effect. Retry, timeout, COMMIT_UNKNOWN, worker redelivery, restart and recovery reuse that same identity. Credential rotation does not rotate the issuer; authority migration requires explicit recovery/reconciliation.

H2 R1 calls `OperationId` the stable logical operation across retries. Its semantic role corresponds to #317 `operation_id`, but the supplied clauses do not establish an exact field-equality or encoding equation between R1 `OperationId` and the complete #316 OperationKey. A bare OperationId is not the full OperationKey. The relation must be carried by the existing authoritative envelope/records and proved there; absent that proof, the crosswalk is semantic correspondence only and the concrete join is UNKNOWN.

The phrase in #317 “one semantic mutation attempt” means one logical semantic command. It must not be interpreted as H2 R1 `OperationAttemptId`, network attempt, transaction attempt, delivery attempt or worker execution. Those are separate lower-level attempts.

### 3.2 Distinct operation and effect identities

Keep these identities distinct:

| Identity | Scope |
|---|---|
| `OperationKey` | One logical G0 command within a database incarnation and stable issuer namespace |
| R1 `OperationId` | Stable logical operation across retries; exact typed relation to #316 is not yet demonstrated |
| `OperationAttemptId` | One resource-reservation attempt for a logical operation |
| `AuthorityClaimId` | One authority-local resource claim in its authority/incarnation namespace; not an allocation, permit or effect receipt |
| `EffectOperationId` | One intended externally observable logical effect; stable across retries/reconciliation of that same effect |
| `SubmissionAttemptId` | One attempt to submit the effect to its authority |
| `DeliveryAttemptId` | One transport-delivery attempt |
| `SinkOutcomeReceiptId` | Sink-issued terminal observation for the exact effect attempt |
| `BuilderLeaseId`, `DrainRequestId` | Separate work ownership/drain identities; neither is an effect receipt |

A logical command may cause one or more intended external effects only where the existing immutable envelope/owner contract proves the cardinality. One-to-one is not assumed; one-to-many is not assumed by amount or fan-out. For each intended external effect there must be one stable EffectOperationId. Every retry, replay, failover and COMMIT_UNKNOWN reconciliation of that same effect reuses that ID. A genuinely new semantic effect requires separate explicit owner/recovery lineage after the prior effect has been resolved; it must not be minted to escape ambiguity.

### 3.3 Typed effect-to-sink binding

R1 §4.2 binds a provider-capacity permit to provider/sink identity and route incarnation, operation ID, operation attempt, EffectOperationId, request/payload digests, resource unit/amount, fence epoch and an idempotency identity. R1 §5.2 separately defines SubmissionAttemptId, DeliveryAttemptId and the sink-allocated SinkOutcomeReceiptId. R1 §5.4 resolves against the same provider/sink incarnation, EffectOperationId, submission/delivery attempt and idempotency identity, not a “latest status” query.

A terminal receipt is therefore specific to the sink/route incarnation and exact effect attempt that produced it. It is not interchangeable with:
- a producer outbox row;
- a consumer inbox/dedupe marker;
- a transport ACK;
- a local journal pre-ACK;
- a provider permit state;
- an R reservation/no-reuse disposition;
- a physical-free record or OwnerDisposition settlement.

Where a sink route changes, a receipt from a different route incarnation cannot silently answer the old route's possibly committed effect. Retention horizon and historical route-lookup capability remain UNKNOWN until the existing sink contract proves them.

### 3.4 Request digest and effect payload digest

The G0 command/request binding digest and the external sink request/payload digest may be different because they describe different envelopes. If the existing mapping derives one from the other, that derivation must be domain-separated, versioned and verifiable from the authoritative records. Do not equate hashes because their byte lengths or visible encodings match. Do not weaken the #316 changed-binding conflict rule to permit a changed command or payload under the same OperationKey.

## 4. Two idempotency scopes must not be aliased

R1 §2.4 and §5.2 describe two different semantic scopes:

1. **Reservation/action idempotency within an operation attempt.** A retry of the same reservation/action in the same `OperationAttemptId` reuses that action's `idempotency_identity`. A distinct `OperationAttemptId` receives a new attempt identity and a new reservation/action idempotency identity.
2. **External effect idempotency.** `EffectOperationId` remains stable for the logical external effect. The external sink idempotency key remains the same for lookup, query or safe replay of that same effect under the sink's documented contract. A new effect key must not be generated merely to escape COMMIT_UNKNOWN.

These are not one scalar identity. For discussion only (not proposed public fields or schema), call them:
- `I_res(A_i)`: reservation/action idempotency identity scoped to one OperationAttemptId;
- `K_sink(E_j)`: the external sink's idempotency key for one EffectOperationId at its documented sink/route incarnation.

The naming above is explanatory only. No new field, encoding or public identifier is selected by B80.

A same-action retry within attempt A1 reuses `I_res(A1)`. A separately authorized reservation attempt A2 uses its own `I_res(A2)`, but this does not create a new logical effect. If the external effect E1 may already have been dispatched, committed or become COMMIT_UNKNOWN, every lookup/replay/reconciliation of E1 must retain the same `EffectOperationId` and `K_sink(E1)`; neither A2 nor a new transport attempt permits a second effect key.

A new reservation attempt must not be used to bypass an unresolved reservation action. Its issuance is allowed only if the existing owner policy and authoritative same-operation reconciliation permit a distinct attempt. Whether the actual system has such a policy/authority is UNKNOWN. A possibly committed external effect remains bound to its same effect key regardless of any resource-reservation attempt lifecycle.

**Material R1 wording gap:** the current R1 vocabulary uses a generic `idempotency_identity` in ProviderCapacityPermitV1 (§4.2) and in the resolver tuple (§5.4), without explicitly typing whether that occurrence denotes the attempt-scoped reservation/action identity or the stable external sink effect key. If §5.4 intends to resolve an external effect, an attempt-scoped key alone is insufficient; if it intends to resolve a reservation attempt, it does not alone identify the external sink result. The existing resolver contract must identify the exact same-effect sink key and the exact reservation/attempt identity wherever both are needed. Do not invent a schema field or assume the two are equal. Until the existing authority/envelope disambiguates them, this resolver mapping remains UNKNOWN and the effect remains held.

Forbidden transitions remain:
- COMMIT_UNKNOWN → READY;
- COMMIT_UNKNOWN → new EffectOperationId or K_sink for the same possibly committed effect;
- timeout/lost response → NO_EFFECT;
- transport ACK → COMMITTED;
- local outbox/inbox ACK → external sink terminality;
- new OperationAttempt → permission to create a second external effect;
- missing receipt → refund, release, compensation or retry under a new key.

## 5. R1 / R2 are independent effect guarantees

### 5.1 R1 — same-effect terminal result

For a single exact `EffectOperationId` and documented sink key, the sink must provide either:
- same-key, exact-binding deduplication where the irreversible effect and durable terminal result/receipt are atomic at that sink; or
- equivalent authoritative, linearizable same-key reconciliation that distinguishes the terminal result of the exact effect from stale status, an in-flight attempt or a different route incarnation.

The caller-visible result must distinguish:
- `COMMITTED`;
- `DEFINITIVELY_NOT_COMMITTED_AND_NO_LONGER_IN_FLIGHT`;
- `UNKNOWN`.

If the sink cannot establish the positive terminal result or positive no-effect terminality, preserve UNKNOWN. A timeout, missing response, queue drain, producer ACK, consumer inbox row, stale local cache or “latest status” read is not a terminal sink result.

### 5.2 R2 — current owner/source fence at effect linearization

Same-effect deduplication does not prevent an obsolete writer from applying a stale effect. #318 requires the actual mutation sink to reject stale writer tokens at its own side-effect linearization point. If an external sink cannot atomically validate the current fence, it must be closed/quarantined or protected by a complete per-sink drain protocol before ownership handoff.

The following coordinates remain independent and typed:
- allocation identity and allocation incarnation;
- issuer namespace and authority incarnation/lifecycle revision;
- current source version/generation;
- authority-local owner sequence;
- database writer epoch / writer fence epoch;
- sink and route incarnation;
- sink fence epoch/token;
- sink-local receipt sequence;
- actor/delegation and ACL revision;
- TaskCtl executorGeneration;
- GraphGeneration and database incarnation.

No cross-domain numeric maximum, equality, ordering or aliasing is meaningful. A source version proves source currentness; an authority-local owner sequence orders decisions only inside its issuer namespace and authority incarnation; a sink fence is enforced by that sink. None substitutes for another.

Where the source version/generation and owner sequence are both exposed and applicable, both must be bound and checked independently at their respective authoritative transitions. The source-version comparison occurs at the existing conditional source transition. The owner sequence is compared only inside its authority/incarnation ordering domain. The current sink fence is validated at effect linearization. A higher owner sequence does not prove that the source version is current; a fresh source version does not prove that an owner decision is newer; neither proves that a sink has fenced the prior writer.

### 5.3 Handoff order and COMMIT_UNKNOWN

Carry forward #318's close/fence/reconcile order:
1. issuer/owner authority enters CLOSING;
2. every required effect sink installs or enforces the current fence;
3. every pre-fence outcome is reconciled at its exact sink/route;
4. REVOKED/handoff is permitted only after every required sink is fenced or quarantined and every in-flight/ambiguous effect is terminally reconciled.

A missing sink, bypass route, replica, consumer, receipt, accepted/drained watermark or route incarnation leaves the handoff PENDING/UNKNOWN. Lease expiry, old-holder offline telemetry, or an empty producer queue is not proof of old-writer drain.

### 5.4 Availability and liveness

Safety takes precedence over liveness. An unavailable or ambiguous external sink can leave an effect UNKNOWN indefinitely and can keep its exact reservation/capacity held indefinitely. Do not create K2, refund, compensate, free, release, retry as a new effect or hand out competing effect authority merely to restore progress. A system that cannot meet R1 and R2 through an existing authority remains NOT QUALIFIED for that effectful operation.

## 6. Resource and allocation crosswalk — explicit relations versus UNKNOWN joins

### 6.1 H2 R1 charge and physical allocation model

H2 R1 defines:
- `AuthorityClaimId`: one authority-local resource claim, scoped by its authority identity/incarnation and exact operation, attempt, resource scope and owner-issued fence; it is not an allocation or effect receipt;
- `ParentChargeId` / `ChildChargeId`: accounting-entry identities within one resource dimension and accounting boundary;
- `PhysicalAllocationId`: one physical allocation at the declared accounting layer;
- `PermitId` (R1 identity-table name): one authority-issued grant for one claim; it is not a read/disclosure permission, sink terminal receipt or physical-allocation identity;
- `ProviderCapacityPermitV1`: the proposed permit/binding envelope carrying its authority-local claim/permit context, operation/attempt/effect, sink-route incarnation, request binding, resource amount/unit and fence context; the envelope is not itself proof that the external effect committed;
- `EffectOperationId`: one intended externally observable effect;
- `SinkOutcomeReceiptId`: a sink terminal observation for an exact effect attempt.

For a matching resource dimension, unit, boundary and observation interval, R1 §7.1 defines:

`ParentCharge[d,b] = sum(ExclusiveChildCharge[d,b]) + ParentOwnedResidual[d,b]`

Reserved and committed ledger values remain separate; reservation is not automatically physical residency. R1 §7.2 says each ChildCharge has a `parent_charge_id`, dimension, owner, operation/attempt, claim or permit reference, amount, lifetime and terminal receipt. One child charge belongs to exactly one ParentCharge at a time for a given dimension/boundary. §7.3 says each physical allocation is charged once at its declared host/device boundary; RSS/PSS are attribution only, and reservation/committed accounting is not double-added as physical usage.

### 6.2 B79 R8 identity model

B79 keeps separate:
- R8 `AllocationId` plus allocation incarnation;
- exact `R_ticket`;
- physical component/subamount;
- amount, resource dimension and owner-defined unit/quantum;
- parent/capacity scope and `CapacityAllocationStateV1` parent_id/incarnation;
- physical-free evidence;
- `OwnerDisposition` and parent-capacity settlement;
- Q liability/attribution;
- global R reusable-admission credit or terminal-no-reuse disposition;
- provider permit and sink terminal receipt.

These relations are not equal merely because an amount, ID spelling or parent label happens to match.

### 6.3 Explicit relation and non-substitution rules

The strongest relation explicitly stated in H2 R1 is ChildCharge → exactly one ParentCharge within the same resource dimension/boundary. H2 R1 separately defines PhysicalAllocation at a declared host/device accounting layer.

**ParentChargeId does not imply a parent allocation identity.** The word `Parent` in `ParentChargeId` names an accounting-entry role; treating it as B79 `CapacityAllocationStateV1.parent_id` would be a false identity equivalence. B79's `CapacityAllocationStateV1` carries a parent_id and parent incarnation, which proves only that parent pointer inside that B79 capacity-state layer. The supplied clauses do not prove that this parent is the H2 ParentChargeId, a global R owner allocation, the R_ticket issuer's parent, or the same object as any B79 allocation identity. They also do not prove that H2 `PhysicalAllocationId` equals B79 `AllocationId` plus incarnation.

Accordingly the following remain different typed identities unless an existing authoritative relation proves otherwise:
- ParentChargeId;
- ChildChargeId;
- PhysicalAllocationId;
- B79 AllocationId and its incarnation;
- B79 parent allocation identity and parent incarnation;
- R_ticket;
- provider permit;
- sink receipt;
- physical component/subamount;
- OwnerDisposition and parent-capacity settlement.

A permit, charge, sink receipt, physical-free observation, parent residual or Q liability cannot substitute for another authority's terminal result. The missing joins are UNKNOWN/OWNER_UNKNOWN; do not infer them from same amount, ticket, owner label, memory address, time or receipt text.

### 6.4 Full effect-to-resource lineage

The intended conceptual lineage is a set of joins between existing authorities, not a new field chain:

`OperationKey`
→ R1 logical OperationId (typed relation to #316 still to be proved)
→ exact `AuthorityClaimV1` (`authority_id` + `authority_incarnation` + `authority_claim_id`, bound to the exact operation, attempt, resource scope and current owner-issued fence)
→ existing `ProviderCapacityPermitV1` binding for that same operation/attempt/EffectOperationId, sink-route incarnation, request/payload digest, resource unit/amount and authority-local idempotency identity
→ exact same-effect sink key K and durable/authoritative `SinkOutcomeReceiptId` for that EffectOperationId, request binding, route incarnation and attempt
→ exact R-side physical-free/global-R evidence for B79 `AllocationId` + incarnation + `R_ticket` + component/subamount + amount/unit
→ current `OwnerDispositionV1` and `CapacityAllocationStateV1` for that same allocation incarnation/component/accounting scope, with their own owner sequence and capacity version/sequence checked in their own authorities.

The chain above is a proof checklist over existing contracts and receipts only. It adds no identifiers, fields, API or schema. `AuthorityClaimId`, `PermitId`, `EffectOperationId`, sink K/receipt, `PhysicalAllocationId`, `AllocationId`, `R_ticket` and component/subamount remain distinct; each arrow requires an explicit existing-authority relation.

R1's ProviderCapacityPermitV1 explicitly co-binds OperationId, OperationAttemptId, EffectOperationId and provider/sink route incarnation. R1 §5.4 supplies exact same-sink lookup coordinates and says not to query “latest status”. B79 binds a global R reusable/no-reuse decision to stable operation identity and the exact R8 allocation/ticket/component/subamount tuple.

**The authoritative join from the sink effect/receipt to the R8 physical allocation/ticket/component tuple is not established by the supplied contracts.** That is a material missing relation. A receipt that matches only OperationId, EffectOperationId, R_ticket, amount or timestamp does not prove that it authorizes the target component or allocation incarnation. Require an immutable, uniquely verifiable relation already owned by the relevant authority; absent that relation, the affected amount/effect remains UNKNOWN/held. B80 adds no relation schema.

## 7. No-reuse, supersession and conservation of successor credit

### 7.1 Default terminal rule

B79's `A_terminal_settled_nonreusable` is an internal accounting partition, not a new public state or receipt schema. Positive entry requires exact physical-free evidence, all required OwnerDisposition and parent-capacity settlement, and an affirmative decision from the existing R authority that the exact amount is not reusable. Missing reusable receipt alone is not affirmative no-reuse.

By default, terminal no-reuse is immutable for the exact allocation incarnation, R ticket, component/subamount, amount, dimension and unit. Replaying a receipt for another allocation, incarnation, component, unit or source version is rejected/UNKNOWN.

### 7.2 Supersession is a separate append-only owner decision

Any permitted supersession/reclassification must be:
- made by the same existing R authority/issuer namespace or an expressly authorized successor under the existing contract;
- strictly ordered inside that authority's non-ABA authority incarnation and owner-sequence domain;
- append-only and predecessor-linked to the exact prior decision;
- bound to the exact operation/idempotency identity, phase, AllocationId/incarnation, R_ticket, component/subamount, amount, dimension/unit, parent/capacity scope;
- checked against the independently current source version/generation wherever exposed and applicable;
- reconciled against the exact successor-credit spend lineage before any net reusable amount changes.

A source-version change between observation and decision must be rejected by the existing authority's atomic conditional transition. Source version and owner sequence are independent; neither substitutes for the other. A sequence reset without a new authority incarnation is UNKNOWN/invalid.

The existing owner-order authority must also determine the race between a child consumption and a concurrent superseding no-reuse decision. Both operations must serialize through the same authoritative owner/currentness mechanism, or an equivalent proved ordering protocol, before either result can be treated as terminal. If that common ordering/linearization is not evidenced, the child amount and superseding result remain UNKNOWN/HELD. A later superseder may fence only the positively proven unspent slice; it cannot retroactively overrule a sink effect that linearized first, erase committed child consumption, or re-mint that credit. Any deficit or recovery after prior consumption requires a separate explicit owner-authorized liability/settlement/compensating disposition; no compensation policy is inferred here.

### 7.3 Consumed successor credit cannot be re-minted or silently clawed back

If a previously granted reusable-credit amount has already been reserved or consumed by successor allocation(s), a later parent no-reuse/reclassification cannot erase the child exposure or create a second copy of the same credit.

For analytical conservation only (not a public schema/state machine), each exact grant amount must be partitionable into disjoint live-credit slices:

`GRANTED = COMMITTED_CONSUMPTION + OUTSTANDING_CHILD_ENCUMBRANCE + UNSPENT_AVAILABLE + IN_FLIGHT_OR_UNKNOWN`

The four live-credit slices are disjoint and refer to the same source allocation incarnation, component/subamount, resource dimension, unit/quantum and grant lineage. A slice moves between categories only with the relevant existing authority's exact terminal evidence. Any explicit returned/released amount is recorded as a separate, evidenced terminal disposition; it is not silently netted out of or re-added to the active partition.

Consequences:
- consumed/committed successor amounts remain accounted against their original grant/child lineage until a separate authoritative settlement/recovery decision exists;
- a later no-reuse decision cannot claw back an already live successor effect solely by changing the old parent label;
- a later reclassification to reusable can expose only the exact net portion still unallocated/unreserved and authorized by the existing R authority;
- reserved/in-flight/unknown successor exposure remains unavailable until its same-operation terminal outcome is reconciled;
- missing child/grant spend lineage, parent mapping, source version, authority incarnation or owner sequence means OWNER_UNKNOWN/held; no mint, clawback, reparent or offset against an unrelated parent residual is permitted.

`COMMITTED_CONSUMPTION` includes already irreversible child/successor effects and is counted once. `OUTSTANDING_CHILD_ENCUMBRANCE` includes a reserved or allocated child whose terminal disposition is not yet established. `IN_FLIGHT_OR_UNKNOWN` includes possible dispatch/commit histories whose exact result remains unresolved. Only positively proven `UNSPENT_AVAILABLE` may be fenced or revoked by a newer authoritative no-reuse decision. An age, timeout, missing ACK or stale local record cannot move value from any other bucket into `UNSPENT_AVAILABLE`.

This conservation equation is a reasoning invariant, not an approved schema or an assertion that current authorities expose all required sub-ledgers.

### 7.4 R_unavailable is not physical bytes

Keep B79 admission accounting separate from physical residency and settlement:
- `R_unavailable` / `A_held` are admission-accounting partitions;
- `R_phys` is physical residency only where measured/authoritatively defined;
- RSS/PSS are process attribution metrics, not additive parent physical charge;
- ParentCharge / ChildCharge are resource accounting within their own dimension/boundary;
- Q is beneficiary liability/attribution, not physical-free or admission authority;
- OwnerDisposition/parent-capacity settlement is not global reusable R credit.

Physical free without a positive global R reusable-credit decision does not create admission credit. A positive terminal no-reuse decision means unavailable for admission but does not mean resident bytes. If neither a positive reusable grant nor positive terminal no-reuse decision exists, remain UNKNOWN/pending rather than inferring either outcome.

## 8. Restore, fork, retention and recovery

A database restore/fork that creates a new `database_incarnation_id` cannot authorize a new OperationKey/EffectOperationId for an old operation whose external effect may already have committed. Before any new execution under a new database incarnation, reconcile the old stable EffectOperationId and exact sink/route incarnation using the sink's documented stable idempotency key and authoritative receipt history.

If the previous sink/route incarnation is unavailable, the receipt was purged, retention is shorter than the recovery horizon, the route mapping changed, or the join to the prior effect cannot be proven, retain UNKNOWN/hold. Do not mint a new effect key, assume absence from a restored ledger means no effect, or use a newer route's “latest status” as historical evidence.

The following remain UNKNOWN until an existing owner contract and sink evidence establish them: effect-key retention horizon, receipt purge policy, restore/fork inventory, old-route query availability, authoritative backup/restore point mapping and owner-approved recovery policy.

## 9. Authorization, disclosure and observability privacy

Preserve #316 and B79/H1 authorization order:
1. authenticate and authorize the requested operation scope before inspecting the operation/idempotency ledger;
2. for any response that discloses a previous receipt/result, authorize current disclosure separately before receipt lookup/disclosure;
3. a disclosure denial must not trigger execution or re-execution;
4. same-key changed-binding conflicts must be generic and must not reveal whether another tenant/scope already owns that key;
5. issuer IDs, hashes, operation keys, receipt IDs, route IDs and correlated metadata are potential cross-scope join keys, not secrets or permissions.

Maintain separate complete rosters for:
- irreversible effect sinks that must enforce R1/R2; and
- disclosure/observability sinks and recipients that can reveal receipt existence or effect state.

The O38 paired-world observer-equivalence requirement applies across complete histories and all observable surfaces: API status/body/headers/shape, error codes, retries, timing, notifications, exports, logs, metrics, traces, alerts, dashboards, admin/debug/support views, spools, crash dumps, backups and any downstream recipient. A fallback aggregate is not automatically safe merely because it is labelled global; it must itself be shown non-isolating under available repeated-query, differencing and cross-sink joins. If the roster/history is incomplete or an aggregate can isolate the protected singleton, suppress the result and retain UNKNOWN.

No telemetry/logging/metrics retention policy may silently delete an unresolved safety obligation or the evidence needed for terminal reconciliation. Privacy-safe omission of raw IDs does not authorize expiry of underlying cleanup obligations.

## 10. Atomicity boundaries and existing authority responsibilities

B76 §9.1 remains controlling:
- ACID applies only to actual participants in one local transaction;
- an outbox closes only its local database-to-event dual-write gap;
- a consumer inbox/dedupe marker does not make an external allocator, graph head or Q effect atomic;
- a Saga is a recoverable sequence of local steps, not cross-service atomicity;
- XA/2PC is applicable only if every participant and a durable coordinator actually support it.

R4 §32.4 requires that sink permit AVAILABLE→CONSUMED, effect and immutable receipt commit atomically or through a proved crash-safe journal. This is sufficient for a particular sink only if the same actual atomic authority/journal contains the exact sink key, binding/digest, consumed permit, irreversible effect and terminal receipt for the exact route incarnation. A local ACK before that point is insufficient.

B79 §10.4 keeps two separate durable pre-dispatch acknowledgements:
- exact R reservation/ticket;
- exact same-operation durable cleanup-responsibility obligation.

Both must be positively and durably acknowledged before effectful allocation/aliasing/residency dispatch is allowed to begin. This is an ordering invariant, not an assumption of cross-service distributed atomicity. A lost ACK for either write requires reconciliation of that same record; do not create a duplicate ticket or obligation. After dispatch may have occurred, preserve the same operation-bound cleanup obligation and phase-specific UNKNOWN.

B79 §10.5 requires the actual authority that performs physical-free/refund/settlement to validate the current owner fence at the irreversible side-effect boundary, or to be protected by a complete per-sink fence/drain/reconcile protocol. A local pre-check followed by an unfenced external call is a TOCTOU gap.

These are three different boundaries:
1. pre-dispatch R reservation + durable cleanup obligation;
2. effect sink's R1 same-effect terminality + R2 current owner fence at irreversible effect;
3. later physical-free/refund/settlement and global R reusable/no-reuse authority.

Do not collapse them into one “transaction succeeded” state.

## 11. Inherited adversarial schedules and expected oracles

Extend only existing O32/O38 schedules. Do not invent a new schema, test-oracle family or public identifier. Each execution schedule must retain deterministic barriers, stable seeds, exact identities/digests, expected and forbidden outcomes and negative controls. The following are hand-derived design schedules, not executed tests:

1. **Reservation retry vs effect retry under COMMIT_UNKNOWN.** Same OperationKey/request envelope persists. Retry the same reservation action within attempt A1 with the same I_res(A1). An unresolved effect E1 keeps the same EffectOperationId and K_sink(E1). A separately authorized reservation attempt A2 may use its own I_res(A2), but cannot mint a new logical operation/effect or change K_sink(E1). If the two identity scopes cannot be distinguished, keep UNKNOWN and do not dispatch a second effect.
2. **Lost-before-sink vs commit-lost-receipt paired worlds.** With the same effect key and request digest, one history loses the request before sink linearization; the other commits the effect/receipt but loses the response. Caller-visible state is COMMIT_UNKNOWN in both until exact same-sink reconciliation distinguishes them. No K2, blind redispatch or timeout-to-NO_EFFECT.
3. **Same amount, different physical component.** Apply/replay a receipt for component C1 against a distinct C2 with the same amount/unit. Reject the cross-component settlement/reuse; C2 remains separately held/UNKNOWN.
4. **Same R_ticket, different AllocationId/incarnation.** Replay a receipt for allocation A1 against A2 with a reused-looking ticket. Ticket equality alone does not join the allocations; require exact allocation/incarnation/component/amount/unit and operation binding.
5. **Parent ABA/incarnation reset.** Retire/recreate a parent label or ParentChargeId under a new authority/parent incarnation; replay a stale child receipt. Reject stale prior-incarnation settlement even when ID spelling, dimension and amount match. If R1 parent-charge ↔ B79/R parent mapping is absent, keep UNKNOWN.
6. **Consumed child credit then parent no-reuse/reclassification.** A grant is partially reserved/consumed by a successor child; later a parent terminal no-reuse or superseding decision arrives, a crash occurs before local receipt, and old/new decisions are replayed out of order. Consumed exposure remains accounted once; only exact unspent net credit can be retired/reclassified; missing lineage means hold/UNKNOWN.
7. **Owner sequence reorder/reset vs source version.** Accept decision n under authority incarnation I and source version V. Try delayed replay n after n+1; separately present fresh V with stale owner sequence and higher owner sequence with stale V; then reset sequence without new authority incarnation. Reject any stale/incomparable transition. No cross-domain max.
8. **Physical free without global R grant.** Prove physical-free and required OwnerDisposition/parent settlement, but omit positive R reusable grant. Positive terminal no-reuse remains unavailable for admission; absence of both grant and no-reuse remains UNKNOWN. Physical free or CapacityAllocation RELEASED alone never creates reusable admission credit.
9. **Stale writer after handoff.** A observes source V/fence F and pauses. B begins a current-owner handoff. When A resumes, the effect sink rejects A at effect linearization, or B remains disabled until full per-sink close→fence→drain→reconcile proves no old in-flight effect remains.
10. **Receipt disclosure after transfer.** An effect commits under a prior valid fence, its receipt response is lost, and B later reconciles the exact same effect read-only under current disclosure authorization. B must not re-execute. An unauthorized observer must not infer receipt existence through response shape, timing, metadata or observability sinks.

The following A–M variants refine those same negative interleavings within the existing O32 schedule family; they are labels for review coverage, not new case IDs or an oracle family:

- **A — dimension/unit/component mismatch:** identical numeric amount cannot join different ResourceDimension, unit/quantum or physical component/subamount.
- **B — ticket reuse across allocations:** same R_ticket with a different AllocationId/incarnation does not join.
- **C — allocation reuse across tickets/components:** same AllocationId/incarnation with a different R_ticket or component/subamount does not aggregate or authorize reuse.
- **D — parent ABA:** a recycled parent identifier under a new incarnation cannot accept a stale child/charge/receipt.
- **E — consumed child then late no-reuse:** preserve irreversible child consumption exactly once; only exact unspent residual can be fenced.
- **F — outstanding child races superseder:** an unterminal child remains encumbered/UNKNOWN until owner-order evidence resolves the race.
- **G — reordered superseder:** delayed lower-sequence owner decisions cannot overwrite a newer decision; timestamps/arrival order are not authority.
- **H — concurrent consume versus supersede:** absent one evidenced owner/currentness linearization, both outcomes remain UNKNOWN/HELD.
- **I — physical-free without global grant:** exact physical-free evidence alone does not create global R admission credit.
- **J — stale sink route:** a permit/fence for route incarnation A is rejected after handoff to B at the irreversible sink boundary.
- **K — COMMIT_UNKNOWN and new reservation attempt:** preserve the same EffectOperationId/K; a distinct reservation identity is allowed only after the prior reservation attempt is safely reconciled.
- **L — same sink key with changed binding:** changed digest, amount, unit or route is a conflict, not a retry.
- **M — resource-layer double counting:** keep R_unavailable, R_phys/RSS, ParentCharge/ChildCharge and physical allocation accounting layers distinct.

These schedules reuse existing O32/O38 case families. The exact existing schedule IDs and their source locators must be carried forward from the controlling manifests; this text does not renumber or create them. All remain PLANNED/NOT RUN until the already-authorized exact harness and evidence route exist.

## 12. B80 acceptance matrix

Each H1 predicate is classified below as (A) already explicit in supplied design, (B) a relation/delegation to an existing authority whose implementation is still UNKNOWN until proven, or (C) unresolved/hold.

| # | Acceptance predicate | Classification at this design cut |
|---:|---|---|
| 1 | One logical OperationKey/R1 OperationId maps to one stable EffectOperationId per intended external effect; one-to-many only where the existing envelope proves; retries reuse the exact IDs | A: stable logical command and effect identities are explicit. B: exact #316↔R1 operation relation and command→effect cardinality remain to be demonstrated by the existing envelope. |
| 2 | OperationAttemptId, SubmissionAttemptId, DeliveryAttemptId and SinkOutcomeReceiptId remain distinct; receipt is exact to sink/route/effect/attempt | A: R1 names these separate scopes. B: concrete sink receipt binding/issuer/topology is UNKNOWN. |
| 3 | Command digest and sink request/payload digest may differ only with a domain-separated/versioned/verifiable derivation | A: immutable command binding and separate R1 request/payload digests exist. B: actual derivation/producer envelope is UNKNOWN. |
| 4 | DB incarnation, writer epoch, issuer/credential/ACL revisions, actor/delegation, TaskCtl generation, GraphGeneration, source version, owner sequence, route/fence and sink receipt order are typed independent domains | A: #316–#318 and R4 explicitly separate these domains. B: actual owner/issuer mapping remains UNKNOWN. |
| 5 | Authenticate/authorize before ledger inspection; authorize receipt disclosure separately; denial never causes re-execution | A: #316 and H1 crosswalk explicitly require the order. B: all actual response/observability sinks and current authorization paths remain UNKNOWN. |
| 6 | Same-effect dedupe and current source/owner fence are enforced at irreversible effect linearization | A: R1/R2/#318 specify the requirement. B: exact effect sinks, atomicity capability and enforcement are UNKNOWN. |
| 7 | COMMIT_UNKNOWN retains same effect key/route/attempt context; no latest status, blind redispatch, timeout→NO_EFFECT, transport ACK→COMMITTED or new effect key; permit/effect/receipt atomicity or proved journal | A: B76/B79/R1/R4 specify safety invariants. B: actual sink resolver, journals, roster and terminal receipts are UNKNOWN. |
| 8 | AuthorityClaimId, PermitId/ProviderCapacityPermitV1, ParentCharge/ChildCharge, PhysicalAllocation, R8 AllocationId/incarnation/ticket/component, sink receipt, OwnerDisposition and Q remain distinct; successor credit conserves spent/unspent lineage | A: individual accounting domains and B79 no-substitution rules are explicit. B: claim→permit→sink→R allocation/receipt→current owner/capacity joins and successor spend lineage remain UNKNOWN/OWNER_UNKNOWN. |
| 9 | DB restore/fork cannot mint a new EffectOperationId for a possibly committed prior effect; reconcile old exact sink/route or hold UNKNOWN | A: #316 restore/replay and R1 same-effect recovery require stable identity. B: sink retention horizon, old-route lookup and recovery mapping are UNKNOWN. |
| 10 | Separate effect-sink and disclosure-sink rosters; paired-world suppression spans all response and observability surfaces | A: B79/H1/O38 specify the privacy requirement. B/C: actual rosters, histories, policies and fallback aggregate non-isolation evidence are UNKNOWN; suppress/hold until proven. |

A predicate marked A is a design-text statement, not implementation evidence. B does not mean the relation exists; it means an existing authority would have to prove it. Any missing mandatory relation stays UNKNOWN/held. No row implies a successful proof, implementation, test, gate or adoption.

## 13. Prior-art comparison — no dependencies selected

The following current primary references are comparators only:

- **IETF Idempotency-Key HTTP Header Field, draft-ietf-httpapi-idempotency-key-header-09 (2026-11-21).** The draft requires a key not be reused with a different request payload, while key uniqueness and expiry are defined by the resource owner. It remains an Internet-Draft with intended Standards Track status, not an RFC. It supports the need for stable key + binding + resource-owned retention policy; it does not define Amai's two idempotency scopes or prove any Amai sink behavior. <https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/09/>
- **PostgreSQL 19 `INSERT ... ON CONFLICT`.** The documentation describes atomic insert-or-update and, for `ON CONFLICT DO SELECT`, atomic insert-or-select/idempotent get-or-create. This is a useful local database primitive only when the exact dedupe key/binding/result are in that PostgreSQL transaction; it does not make an external allocator or remote sink atomic. <https://www.postgresql.org/docs/19/sql-insert.html>
- **PostgreSQL 19 explicit locking.** Row-level `FOR SHARE`/`FOR UPDATE` locks block conflicting writers/lockers until transaction end. Their authority is the PostgreSQL transaction; they do not fence a remote effect sink after the transaction ends. <https://www.postgresql.org/docs/19/explicit-locking.html>
- **etcd 3.8 coordination guidance.** etcd documents that lease TTL is physical time and a revoked lease holder may still believe it owns a resource; its lock guarantee depends on revision validation for operations in etcd's own keyspace, and external protected resources need their own version-validation mechanism. This directly supports the sink-side fencing requirement, not an etcd dependency. <https://etcd.io/docs/v3.8/learning/why/>
- **Amazon SQS FIFO deduplication.** SQS documents a five-minute deduplication interval. This is transport-level duplicate suppression, not durable irreversible-effect terminality or a replacement for a same-effect sink ledger. <https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/FIFO-queues-exactly-once-processing.html>

No third-party runtime/library, broker, distributed lock service, database pattern or external authority is selected by these comparisons. Amai's own existing authorities and sink topology must be source-proven before choosing any implementation pattern.

## 14. Explicit UNKNOWN / unresolved owner evidence

The following remain UNKNOWN/OWNER_UNKNOWN unless the existing authority produces exact evidence:
- canonical issuer registry and principal/credential/delegation mapping;
- exact OperationKey↔R1 OperationId binding;
- operation→effect cardinality and stable EffectOperationId issuance source;
- distinction and encoding of reservation/action idempotency identity versus external sink idempotency key in ProviderCapacityPermit and resolver;
- exact AuthorityClaimV1 authority/incarnation/claim mapping into ProviderCapacityPermitV1, effect-sink outcome and R8 physical-free/global-reuse evidence;
- exact sink/route roster, bypass routes, replicas, consumers and current sink fence issuer;
- same-key sink dedupe and terminal receipt durability/atomicity or equivalent authoritative recovery journal;
- effect receipt↔R8 AllocationId/incarnation/R_ticket/component/subamount join;
- ParentChargeId/ChildChargeId/PhysicalAllocationId ↔ R8 parent/allocation join;
- successor reusable-credit grant/child reservation/consumption/return lineage, including the exact owner-order/fence linearization between child consumption and late parent supersession;
- source-version and owner-sequence issuers and conditional-transition semantics;
- old-route restore/fork receipt retention horizon and recovery lookup capability;
- complete O38 disclosure/observability sink and recipient roster, policy and repeated-query/differencing history;
- OWNER_POLICY for reservation attempt restart, supersession, compensation, retention and cleanup closure;
- actual topology and the set of authorities that can atomically enforce each requested boundary.

Missing evidence is not a negative result and not permission to guess. A conservative hold is the required disposition.

## 15. Non-goals, gates and acceptance boundary

B80 does not:
- adopt R1/R4/B73–B79 or select a global architecture owner/issuer/sink;
- create a new public state, API, schema, receipt, queue, transaction coordinator or data relation;
- modify Crosswalk R2/D2 lines 201–386 or derive any evidence from that blocked range;
- modify #331/#328/#332, protected/quarantined paths, helper TaskCtl ownership, checkpoint or leases;
- qualify a production Graph Core runtime, POC-1, allocator, storage provider, graph head, sink or Q authority;
- claim any code change, build, benchmark, test, solver, Lean proof, model-checking or runtime evidence.

At this cut:
- Graph Core + Memory/WMA remains P0;
- Gate 3 remains NO-GO / NOT PASSED;
- Stage B implementation remains NOT STARTED / NOT ACCEPTED / NOT QUALIFIED;
- POC-1 remains PRE-EXECUTION HOLD / NO TEST RUN;
- Stage C remains excluded;
- Crosswalk R2/D2 201–386 remains PARTIAL / BLOCKED / NOT READ;
- H1 #6293, H2 #41 and H3 #332 retain their existing blocked TaskCtl statuses and epochs;
- H3 #332 remains STRICT NO RESUME; no protected path or lease is accessed.

B80 can advance only as an immutable design candidate after exact canonical publication, full readback/PRE=POST and independent H1 security/privacy, H2 consistency/resource/SRE and H3 formal/oracle reviews of the same final bytes. H0 then adjudicates findings. Even after design review, implementation requires the separate applicable gates and controlled execution evidence. No design review alone closes Gate 3 or Stage B.

# Amai R5 — H2 Resource/SRE Normative Amendment Proposal

**Artifact ID:** AMAI-R5-RESOURCE-SRE-AMENDMENT-PROPOSAL-H2-20261124  
**TaskCtl:** AMAI-20261124-99de8a3c  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Authoring role:** H2 — data consistency, concurrency, resource accounting, performance, SRE and recovery  
**Date:** 2026-11-24  
**Proposal status:** PROPOSED / DESIGN ONLY / NOT APPROVED / NOT FROZEN  
**Technical source disposition retained:** MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN

## 0. Executive status and decision boundary

This document proposes resource/SRE clauses for a future integrated R5 successor. It is derived only from the two H2-owned inputs named in §1. It is not an integrated R5 architecture, a new audit, an implementation plan with granted authority, an owner decision, a measurement report, or a proof.

The exact H2 finding inventory and severity remain unchanged:

| Severity | Count | State preserved |
|---|---:|---|
| P0 | 0 | unchanged |
| P1 | 4 | all OPEN |
| P2 | 5 | all OPEN |
| P3 | 1 | ADVISORY / OPEN FOR MEASUREMENT PLANNING |

No finding is closed by proposing normative text. The R4 H2 technical disposition remains **MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN**. All clauses below are candidates for H0/owner/H1/H3 review and approval; none is currently an approved system contract.

The proposal deliberately leaves all unprovided owner identities, issuers, verifiers, numeric budgets, units, physical boundaries, measurement limits, freshness periods, fairness weights, SLOs and thresholds as **OWNER_UNKNOWN / UNKNOWN / NOT_APPROVED / NOT_MEASURED**. No value is inferred from a suggested type name or example.

## 1. Sole inputs, custody and exclusions

### 1.1 Input 1 — completed H2 R4 resource/SRE review

- Path: `architecture-renewal/h2/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_H2_RESOURCE_SRE_REVIEW_20261123.md`
- SHA-256: `8538198fc3b4a2831fe951dd94c9eea13fa5859d79580ccb0b8b61b546f1160d`
- Physical lines: 276
- Bytes: 29,124
- Device: 66306
- Inode: 113118856
- Type/mode: regular file / 0600

### 1.2 Input 2 — completed H2 R4 closure/evidence matrix

- Path: `architecture-renewal/h2/84_R4_RESOURCE_SRE_FINDINGS_CLOSURE_EVIDENCE_MATRIX_H2_20261124.md`
- SHA-256: `0443f75215ae51226737b137746f67957a3c31227961aca6e710c8bbfd04cbab`
- Physical lines: 724
- Bytes: 53,366
- Device: 66306
- Inode: 113118875
- Type/mode: regular file / 0600

### 1.3 Read and custody protocol

Both exact input leases were acquired atomically in one official `claim.sh` call under the current H2 TaskCtl session. Input 1 was read sequentially in contiguous ranges 1–100, 101–200 and 201–276, followed by empty EOF at offset 277. Input 2 was read sequentially in contiguous ranges 1–100 through 701–724, followed by empty EOF at offset 725.

POST matched PRE on all six requested identity/metadata pins for both inputs: SHA-256, physical line count, device, inode, file type, mode and byte count. Both read leases remained active under the H2 account and the exact task reason. The sole output path was absent before drafting.

### 1.4 Scope boundary

This proposal uses only the two H2 inputs above. It does not read the R4 architecture draft, R3, any H1 or H3 report/matrix, an owner docket, another source document or a derivative outside these two inputs. Cross-role references below are limited to dependency classes already stated in the H2 matrix; no external finding IDs or dispositions are invented.

No product source, code, schema, DDL, SQL, database, test, fixture, proof, model checker, benchmark, build, runtime, host, VM, network, restore, deployment, service or indexing operation was run.

## 2. Normative vocabulary, typed evidence and global rules

The following clauses are proposed normative language for consideration in R5. The words **MUST**, **MUST NOT**, **SHOULD** and **MAY** express the proposed contract if and only if H0 and the applicable owners approve it. They do not make this proposal effective by themselves.

### 2.1 Required typed unknowns

An omitted owner, unit, limit, clock domain, boundary, evidence issuer or verifier MUST NOT be interpreted as a permissive default. Until supplied and accepted by its authority, the corresponding field MUST remain explicitly one of:

- `OWNER_UNKNOWN` — no authoritative owner/issuer/verifier is established;
- `UNIT_UNKNOWN` — the dimension's unit and accounting boundary are not established;
- `LIMIT_UNKNOWN` — no approved numeric or policy bound exists;
- `BOUNDARY_UNKNOWN` — the physical or logical enforcement boundary is not evidenced;
- `NOT_APPROVED` — the owner/architect has not approved the proposed policy;
- `NOT_MEASURED` — no qualifying measurement has been collected;
- `UNKNOWN` — the current attempt/resource/effect outcome cannot be resolved;
- `NOT_APPLICABLE` — only when an authorized applicability rule and evidence explicitly establish it.

A missing field, empty registry result, stale receipt, absent worker record or unavailable measurement MUST NOT silently become VALUE, NOT_APPLICABLE, Allow, zero usage or terminal success.

### 2.2 Shared receipt envelope

Every owner receipt used to establish a transition SHOULD carry, at minimum, the following fields where applicable. If an owner cannot supply a field, its absence MUST be explicit and the affected closure condition remains open.

| Field | Proposed meaning |
|---|---|
| `ReceiptType` | Exact transition/evidence kind |
| `ReceiptId` | Stable identity for idempotent reference |
| `AuthorityId` / `AuthorityIncarnation` | Issuing authority and its current incarnation |
| `OperationId` / `AttemptId` | Immutable operation and exact attempt |
| `Phase` / `FenceEpoch` | Phase and fencing position to which the receipt applies |
| `ResourceClaimId` / `AllocationId` | Exact claim or physical/logical allocation identity, where relevant |
| `DimensionId` / `UnitRef` | Resource dimension and owner-approved unit, never an inferred unit |
| `PreimageDigest` | Digest/reference to the exact request/state preimage |
| `StateBefore` / `StateAfter` | Owner-asserted transition |
| `OwnerSequence` | Authority's monotonic ordering position, if supported |
| `ClockDomain` / `ObservedAt` | Time source and observation value; clock semantics must be explicit |
| `Quantity` / `Disposition` | Exact quantity and outcome for the identified dimension/claim |
| `EvidenceRef` | Immutable evidence location/reference and digest |
| `VerifierStatus` | Separate independent verification status; never set by the issuer on its own behalf |

Receipts MUST be bound to the exact operation, attempt, authority incarnation and preimage they settle. A receipt for another recipient, generation, attempt, unit, authority incarnation or changed payload MUST be treated as a conflict, not as a substitute. Duplicate delivery of the same receipt MUST be idempotent; conflicting receipts MUST enter quarantine/reconciliation rather than overwrite the prior outcome.

### 2.3 Independent verification

An issuer/implementer cannot independently verify its own owner claim. The independent verifier's identity, authority boundary, exact inputs, method and result MUST be recorded. A static hash, a generated schedule, a report-quality PASS, an owner assertion without evidence, or an unexecuted invariant is not independent verification.

### 2.4 Logical estimates versus physical observations

Every resource value MUST declare its class:

- `LOGICAL_ESTIMATE` — estimate of work or cost; not an enforcement boundary;
- `ADMISSION_QUOTA` — owner-approved logical limit checked at admission;
- `PHYSICAL_CHARGE` — measured/charged amount at a declared physical boundary;
- `OBSERVATION_ONLY` — telemetry without enforcement authority;
- `UNKNOWN` — class, unit or boundary not established.

A logical estimate MUST NOT be represented as physical enforcement. Observational or pressure telemetry MUST NOT be represented as a hard limit. Quantities with unlike dimensions MUST NOT be summed into a scalar residual.

### 2.5 Owner and evidence registry

For each state machine or resource dimension, R5 SHOULD reference a versioned owner/issuer/verifier registry entry. This proposal names only owner classes; it does not appoint any individual or team. Owner identity, authority incarnation, unit, physical boundary, limit and evidence freshness remain UNKNOWN until the authorized owner supplies them.

---

# Part A — Proposed mandatory R5 contract amendments

## 3. P1-01 — Cache hit/read-use linearization

**Finding retained:** H2-R4-P1-01 / P1 / OPEN  
**H2 input anchors:** report lines 92–108; matrix §4.1. Upstream anchors recorded in those H2 inputs: §7.4 line 428 and §7.6 lines 446–461.

### 3.1 Proposed R5 clause — CacheHitUseGuardV1

> A protected adjacency-cache hit MUST acquire a CacheHitUseGuardV1 from the same ordering authority that serializes cache invalidation, entry retirement and generation/cut changes. Guard acquisition MUST atomically validate the current cache incarnation, entry identity, token digest, generation/cut, policy/ACL frontier and deletion frontier while registering the active use against that exact entry.
>
> A successful token comparison without an active guard MUST NOT authorize adjacency use. The guard MUST remain active until the last protected semantic use of the cached data has completed or has been explicitly aborted and fenced. Protected semantic use includes expansion, score/rank, count/degree, hydration, witness/lineage, dispatch and any other externally observable or authorization-relevant consequence derived from the cached entry.
>
> Invalidation MUST close admission of new guards for the retiring token before it can declare the invalidation complete. It MUST account for every already acquired guard and dependent generation pin. An invalidation receipt MUST NOT claim completion, and eviction/reclaim MUST NOT free the referenced entry, while an old-token guard remains active or UNKNOWN.
>
> A guard timeout, heartbeat loss, lease expiry or process disappearance MUST NOT be treated as proof that the reader released the entry. Such a reader remains a blocker until an owner-issued terminal release/abort receipt or independently approved recovery proof resolves that exact guard.

### 3.2 Proposed typed fields

| Object | Required fields (values remain owner-defined where not already known) |
|---|---|
| `CacheHitUseGuardV1` | `GuardId`, cache ID/incarnation, entry ID/incarnation, generation/cut, token digest, principal/scope reference, ACL/policy frontier, deletion frontier, read-use attempt, owner sequence, guard state |
| `CacheInvalidationV1` | invalidation ID, cache incarnation, old/new token, generation/cut, reason/reference, admission-gate state, owner sequence |
| `CacheGuardReceiptV1` | receipt envelope, exact GuardId, acquired/rejected/released/aborted disposition, use terminal reference |
| `CacheDrainReceiptV1` | exact invalidation/generation, blocker-census digest, guard/pin counts or identities, terminal owner receipts, resulting drain state |

No principal identifier format, clock unit, guard duration, byte charge or numeric timeout is introduced here.

### 3.3 State and transition table

| Entity | State | Allowed transition | Guard / receipt requirement |
|---|---|---|---|
| Hit guard | `REQUESTED` | `ACQUIRED` | Atomic token/frontier compare and active-reader registration |
| Hit guard | `REQUESTED` | `REJECTED` | Token mismatch, closed admission gate, UNKNOWN frontier or authority conflict |
| Hit guard | `ACQUIRED` | `RELEASED` | Last protected use completed; exact release receipt |
| Hit guard | `ACQUIRED` | `ABORT_PENDING` | Owner-authorized cancellation/fence; guard remains a blocker |
| Hit guard | `ABORT_PENDING` | `ABORTED` | Owner receipt proves the protected use cannot continue |
| Hit guard | any unresolved state | `UNKNOWN` | Evidence/owner unavailable or conflicting; remains a blocker |
| Cache entry | `OPEN` | `INVALIDATION_FENCING` | Invalidation owner closes new guard admission for old token |
| Cache entry | `INVALIDATION_FENCING` | `INVALIDATION_DRAINING` | Complete census of active guards and pins begins |
| Cache entry | `INVALIDATION_DRAINING` | `INVALIDATED` | Every old guard/pin terminal; exact drain receipt |
| Cache entry | any | `QUARANTINED` | Conflicting token, missing owner identity or inconsistent receipt |

The normal invalidation linearization point is the owner-serialized transition that closes old-token guard admission and advances the invalidation ordering position. The old entry is not considered drained/reclaimable until all pre-existing guards and dependent pins have terminal receipts. If the owner chooses a different linearization protocol, it MUST prove the same no-validate-then-use property and define the equivalent point explicitly.

### 3.4 Required invariants

- **CACHE-HIT-01:** A protected hit cannot use cached data without a live exact guard.
- **CACHE-HIT-02:** No old-token guard can be acquired after the invalidation fence linearizes.
- **CACHE-HIT-03:** Every guard acquired before the fence remains in the blocker census until exact release/abort.
- **CACHE-HIT-04:** Invalidation completion and reclaim require zero unresolved old guards and pins, not merely zero heartbeats.
- **CACHE-HIT-05:** A token from another cache incarnation, generation, ACL/deletion frontier or attempt cannot be replayed as a current guard.

### 3.5 Receipts and closure evidence

**Required owner evidence:** cache/generation authority's versioned guard and invalidation contract; exact acquire/release/abort receipts; token/fence sequence; full guard/pin blocker census; failure/abandoned-reader resolution behavior.

**Required independent verifier evidence:** independently reconstruct the guard/invalidation ordering for both interleavings; verify the pre-invalidation reader remains accounted until release or is aborted before invalidation completion; verify a post-fence hit is rejected; reconcile the drain census to zero unresolved guards/pins.

**Negative schedules:** H2-R4-A01 and H2-R4-A11, DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** no protected read can validate token T, lose to invalidation T+1, then use data under T after invalidation completion. Every hit is either a pre-fence guarded use completed/aborted before invalidation completion or a miss/deny after the fence.

**Residual safe state:** stale/missing/UNKNOWN token means miss/deny/UNKNOWN. No stale serve, hidden count/degree use, eviction or reclaim by timeout alone.

**Cross-role dependency:** H1 must separately review ACL/deletion/copy-fence and privacy/security implications. H3 must separately assess the guard/invalidation/retirement state-machine totality and race ordering. This H2 clause closes neither external review.

**R5 text versus evidence:** **Mandatory R5 text change AND external owner/independent evidence.** A guard, its lifecycle, admission fencing and drain semantics are missing contract content; owner receipts and race evidence are needed to show the contract is actually honored.

## 4. P1-02 — One-use Capacity/Disclosure Permit consumption versus durable EgressTicket

**Finding retained:** H2-R4-P1-02 / P1 / OPEN  
**H2 input anchors:** report lines 111–124; matrix §4.2. Upstream anchors recorded in those H2 inputs: §6.6 lines 368–380, §6.3 lines 305–310 and §6.5 lines 354–359.

### 4.1 Proposed R5 clause — durable egress intent before possible escape

> The system MUST create a durable same-attempt EgressIntentV1 before it consumes a one-use permit or opens any external send boundary. The intent MUST bind the immutable operation/attempt, recipient/route incarnation, payload digest, disclosure-permit identity, provider/sink capacity identity, fence and idempotency identity. Creation of this intent MUST NOT itself authorize network submission.
>
> Permit consumption and durable EgressTicket creation SHOULD be one owner-controlled atomic transaction when the relevant authority supports that boundary. If they cannot be one atomic transaction, R5 MUST define an explicit recoverable state named PERMIT_CONSUMED_TICKET_PENDING (or an equivalent typed state) backed by the already durable EgressIntentV1 and exact same-attempt owner query/receipt.
>
> No send boundary may open until the exact EgressTicketV1 is durably recorded, bound to the permit-consume receipt, and the possible-escape phase is durably fenced. A local process crash, timeout, lost ACK, missing ticket in coordinator memory or absence of a callback MUST NOT prove NO_SUBMIT or NO_EFFECT.
>
> While permit/ticket/send outcome is unresolved, the system MUST NOT create a replacement permit, change the idempotency key, start a new send attempt, release recipient capacity or remove the exact attempt's resource charge. Recovery MUST query the owning authority using the same immutable attempt and intent. It MUST preserve UNKNOWN when the owner cannot prove a terminal outcome.

### 4.2 Proposed typed fields

| Object | Required fields |
|---|---|
| `EgressIntentV1` | intent ID, immutable OperationId/AttemptId/phase, recipient/route incarnation, payload digest, disclosure-permit ID, provider/sink capacity permit IDs, fence epoch, idempotency identity, durable prepared sequence, send gate initially closed |
| `PermitConsumeReceiptV1` | receipt envelope, exact permit and intent IDs, operation/attempt, consume preimage, owner sequence, consumed quantity/unit or explicit non-quantity status, resulting permit state |
| `EgressTicketV1` | ticket ID, exact EgressIntent ID, permit receipt ID/digest, recipient/route, payload digest, fence, idempotency identity, ticket state and owner sequence |
| `EgressBoundaryReceiptV1` | exact ticket, possible-escape fence/sequence, send gate state, owner-issued outcome if available |
| `TerminalEffectReceiptV1` | exact attempt/recipient, issuer authority/incarnation, COMMITTED / NO_EFFECT / NO_SUBMIT / UNKNOWN, evidence reference and terminal sequence |

### 4.3 Proposed state machine

| State | Meaning | Allowed transition | Required evidence |
|---|---|---|---|
| `CREATED` | Attempt bound; no external send authorization | `INTENT_PREPARED` | Immutable intent persisted; send gate closed |
| `INTENT_PREPARED` | Durable EgressIntent exists; permit not known consumed | `PERMIT_CONSUME_PENDING` | Exact owner request; same attempt |
| `PERMIT_CONSUME_PENDING` | Owner consume request may be in flight | `PERMIT_CONSUMED_TICKET_PENDING` | Exact consume receipt proves consume, or owner reconciliation does |
| `PERMIT_CONSUME_PENDING` | No owner terminal answer | `RECONCILING` | No retry/replacement/release; charge held |
| `PERMIT_CONSUMED_TICKET_PENDING` | Permit consumed; exact EgressTicket not yet durably linked | `EGRESS_TICKET_DURABLE` | Ticket written using exact intent and permit receipt |
| `EGRESS_TICKET_DURABLE` | Ticket durable; external send gate remains closed | `SUBMISSION_MAY_HAVE_ESCAPED` | Owner's durable possible-escape record/fence |
| `SUBMISSION_MAY_HAVE_ESCAPED` | Send may have crossed boundary | `COMMIT_UNKNOWN` / `RECONCILING` | No local inference; keep all relevant charges |
| `COMMIT_UNKNOWN` / `RECONCILING` | External effect unresolved | `COMMITTED` / `NO_EFFECT` / `NO_SUBMIT` / `QUARANTINED` | Exact owner receipts and detached-worker fencing |
| any unresolved state | Missing/conflicting receipts or owner unavailable | remain `UNKNOWN` / `QUARANTINED` | No new attempt, release or send |

### 4.4 Crash-boundary recovery rules

1. **Crash before intent persistence:** no permit consume or send is authorized. The attempt has no EgressIntent receipt.
2. **Crash after EgressIntent persistence but before permit consume:** recovery queries the exact permit owner. A terminal not-consumed/no-grant receipt may allow the same attempt to continue under the same immutable binding; uncertainty remains pending.
3. **Crash after permit consume but before ticket persistence:** EgressIntent remains the durable recovery anchor. Recovery queries the permit owner for the exact consume receipt and materializes PERMIT_CONSUMED_TICKET_PENDING. It then creates the matching ticket. No send is permitted in the gap.
4. **Crash after ticket persistence but before possible-escape record:** the send gate remains closed. Recovery validates the ticket and records the fenced possible-escape transition before opening any send path.
5. **Crash after possible-escape record or after network handoff:** outcome is COMMIT_UNKNOWN until egress/sink/provider owners reconcile. A local assertion that the process crashed before callback is not terminal evidence.
6. **Late callback/retry:** callback is accepted only for the exact ticket/attempt/recipient/fence. A stale callback cannot settle a replacement permit or a different attempt.

### 4.5 Required invariants

- **EGRESS-01:** A durable EgressIntent precedes permit consumption and all possible external send.
- **EGRESS-02:** Every consumed permit is linked to a durable EgressTicket or an explicit recoverable pending state derived from the exact EgressIntent and owner receipt.
- **EGRESS-03:** No send occurs before the ticket and possible-escape fence are durably recorded.
- **EGRESS-04:** Unresolved attempts prohibit replacement permit, new key, retry, release and duplicate send.
- **EGRESS-05:** Only exact owner receipts can establish NO_SUBMIT, NO_EFFECT or COMMITTED; coordinator timeout/process death cannot.
- **EGRESS-06:** Provider, sink, disclosure and egress charges remain held until their owning authorities provide exact terminal settlement.

### 4.6 Receipts and closure evidence

**Required owner evidence:** durable intent/journal contract; permit consume receipt; EgressTicket record; possible-escape fence; detached worker/retry inventory; terminal owner receipts and recovery procedure for every crash cut.

**Required independent verifier evidence:** reconstruct the same-attempt binding from intent through terminal receipt; inspect persistence ordering; verify crash-cut outcomes; verify no unrecorded send, free retry, double capacity use or premature release; verify altered payload/recipient/attempt becomes conflict/new admission.

**Negative schedule:** H2-R4-A02, with late-send cases from H2-R4-A05/A10; DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** every crash cut from intent creation through terminal effect has exactly one durable same-attempt state. No send can happen before EgressTicket/possible-escape fencing. An unresolved attempt remains fenced and charged until authorized owners establish an exact terminal outcome.

**Residual safe state:** COMMIT_UNKNOWN / FENCED_PENDING_RECONCILIATION. Hold permits and capacity charges. No replacement key, retry, send or release.

**Cross-role dependency:** H1 independently reviews disclosure authorization, recipient/sink trust, commit-before-escape and privacy/security. H3 independently reviews state totality, crash cuts, replay and idempotency. This clause provides no H1/O38 or H3 verdict.

**R5 text versus evidence:** **Mandatory R5 text change AND external owner/independent evidence.** The intent/ticket ordering or durable pending state must be normative; owner journal receipts and crash-cut verification are also mandatory.

## 5. P1-03 — Coordinator terminal settlement vector for RETAINED and mixed outcomes

**Finding retained:** H2-R4-P1-03 / P1 / OPEN  
**H2 input anchors:** report lines 127–136; matrix §4.3. Upstream anchors recorded in those H2 inputs: §6.3 lines 305–310, §6.4 lines 317–340 and §11.1 lines 583–587.

### 5.1 Proposed R5 clause — ResourceDispositionVectorV1

> A coordinator resource saga MUST retain an explicit disposition for every owner claim and every independently settleable claim slice. The coordinator MUST NOT collapse RETAINED or UNKNOWN into RELEASED, and MUST NOT infer release from COMMITTED effect, task completion, coordinator success or expiry.
>
> The terminal resource disposition MUST be independent from the terminal effect disposition. A completed effect may coexist with a live retained allocation. A retained allocation remains charged to its owning ledger until a separate exact release receipt settles that allocation identity.
>
> The coordinator MUST expose a canonical ResourceDispositionVectorV1 with one current disposition per claim slice. Where partial quantities are supported by an owner, the owner MUST split the original claim into exact non-overlapping slices before settlement; each slice MUST have one current state and one owner authority. A duplicate receipt is idempotent. A conflicting or changed-preimage receipt enters reconciliation/quarantine.
>
> The aggregate coordinator resource state MUST be derived from the complete vector and its owner receipts, not assigned by a summary flag. Any UNKNOWN, unaccounted claim slice or missing owner receipt keeps the saga in RECONCILING/UNKNOWN and blocks a terminal aggregate result that would discard the charge.

### 5.2 Proposed typed fields

| Object | Required fields |
|---|---|
| `ResourceDispositionVectorV1` | operation/attempt, coordinator saga ID, vector revision, full claim-slice inventory digest, aggregate state derived from entries |
| `ClaimSliceDispositionV1` | ClaimId, ClaimSliceId, owner authority/incarnation, allocation identity, parent/child relation, DimensionId, UnitRef, quantity/preimage, current disposition, receipt reference |
| `OwnerSettlementReceiptV1` | receipt envelope, exact ClaimSliceId, owner state before/after, quantity and unit, disposition, owner sequence |
| `EffectDispositionV1` | separate effect attempt/recipient status COMMITTED / NO_EFFECT / NO_SUBMIT / UNKNOWN and exact terminal receipt references |

### 5.3 Dispositions and aggregate states

Each claim slice's current disposition MUST be exactly one of:

- `RELEASED` — owner proves the exact charge/allocation was released;
- `DENIED_NO_GRANT` — owner proves no grant/charge was ever created for that slice;
- `CONSUMED` — owner proves the reserved resource was consumed under the declared semantics;
- `RETAINED` — owner proves the allocation remains live and charged in a retained ledger;
- `UNKNOWN` — outcome/quantity/ownership is unresolved; charge remains conservatively held.

The coordinator's aggregate resource state is derived as follows:

| Aggregate state | Predicate |
|---|---|
| `RECONCILING` | Any claim slice is UNKNOWN, missing, conflicting or not terminal |
| `TERMINAL_RELEASED` | All granted slices are RELEASED; remaining no-grant slices are DENIED_NO_GRANT |
| `TERMINAL_CONSUMED` | All granted slices are CONSUMED; no retained/unknown slice remains |
| `TERMINAL_RETAINED` | At least one slice is RETAINED and all other slices are terminal; no unknown slice remains |
| `TERMINAL_MIXED` | More than one of RELEASED / CONSUMED / RETAINED occurs among granted slices, all slices terminal, no UNKNOWN |
| `QUARANTINED` | Conflicting receipts, invalid preimage, duplicate allocation identity or impossible transition is detected |

Effect state remains a separate field. For example, an effect may be COMMITTED while the resource vector is TERMINAL_RETAINED or TERMINAL_MIXED. A combined UI/status summary MUST show both and MUST NOT infer one from the other.

### 5.4 Per-dimension conservation

For each authority, dimension, unit, epoch and allocation boundary independently, the owner MUST provide a conservation equation. The proposed minimum form for a fully granted quantity is:

`GrantedQuantity = ReleasedQuantity + ConsumedQuantity + RetainedQuantity + OutstandingUnknownQuantity`

`DENIED_NO_GRANT` contributes no granted quantity and MUST have an explicit no-grant receipt. The equation MUST NOT sum unlike units or cross authority boundaries. Shared/COW memory is counted once by stable physical allocation identity at the declared parent boundary; split/merge requires exact close/open successor receipts without overlap.

### 5.5 Required invariants

- **SETTLE-01:** Every claim slice appears exactly once in the current vector revision.
- **SETTLE-02:** Every disposition is backed by an exact owner receipt or is explicitly UNKNOWN.
- **SETTLE-03:** RETAINED and UNKNOWN quantities remain charged.
- **SETTLE-04:** Effect terminality is never substituted for resource terminality.
- **SETTLE-05:** Conservation holds independently per authority/dimension/unit/epoch.
- **SETTLE-06:** Duplicate receipts settle once; changed-preimage or conflicting receipts quarantine.
- **SETTLE-07:** No parent charge is removed while any child/shared allocation remains live or unknown.

### 5.6 Receipts and closure evidence

**Required owner evidence:** owner-local state tables; complete claim-slice inventory; RELEASED/DENIED_NO_GRANT/CONSUMED/RETAINED receipts; parent/child and shared/COW allocation identities; charge/release receipts; coordinator vector revisions.

**Required independent verifier evidence:** independently reconstruct the vector from owner receipts; recompute per-dimension conservation; verify each allocation counted exactly once; verify retained allocations survive terminal effect/task states until exact release; inspect duplicate/conflicting receipt handling.

**Negative schedules:** H2-R4-A03, A08 and A12; DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** every claim slice has one exact owner disposition; every granted quantity balances per dimension; no RETAINED/UNKNOWN is erased; aggregate resource state matches the derived vector; independent reconciliation yields the same result.

**Residual safe state:** any UNKNOWN slice keeps the saga RECONCILING and its charge held. RETAINED remains live. No aggregate TERMINAL_RELEASED is emitted while any retained/unknown allocation exists.

**Cross-role dependency:** H3 independently reviews state totality and conservation. H1 reviews effect/disclosure/sink semantics where coupled to protected actions. Resource settlement cannot imply effect/security terminality.

**R5 text versus evidence:** **Mandatory R5 text change AND external owner/independent evidence.** The vector and aggregate derivation must be specified; owner receipts and independent ledger reconciliation prove actual settlement.

## 6. P1-04 — O31/O32 completion and physical resource enforcement evidence

**Finding retained:** H2-R4-P1-04 / P1 / OPEN / OWNER_UNKNOWN  
**H2 input anchors:** report lines 139–156; matrix §4.4. Upstream anchors recorded in those H2 inputs: §§11.2–11.4 and §13.

### 6.1 Proposed R5 clause — separate completion and physical-boundary attestations

> O31 (work/completion frontier) and O32 (resource enforcement/fairness) MUST remain separate obligations. A logical work estimate, admission debit, queue counter or completion event MUST NOT be presented as physical CPU, memory, database, disk or device enforcement evidence.
>
> Each resource dimension MUST be associated with an explicitly identified owner authority, issuer, verifier, unit, accounting boundary, relevant process/worker topology, measurement source, freshness rule, limit or denial/defer policy, failure action and terminal release semantics. The actual values MUST come from the relevant owner and remain UNKNOWN until owner-attested and independently verified.
>
> A capability MUST NOT be described as physically bounded merely because a logical budget exists or an observational metric is collected. Pressure/throttling telemetry MUST be labeled as such and MUST NOT be represented as a hard cap. Each physical boundary and each dimension MUST be assessed independently.
>
> O31 closure MUST state the completion frontier, horizon, units, eligible denominator, terminal outcomes and independent verifier. O32 closure MUST state actual physical enforcement and fairness coverage. Neither obligation closes the other.

### 6.2 Proposed O31 completion-frontier record

`CompletionFrontierAttestationV1` SHOULD identify:

- obligation ID and version;
- owner authority/incarnation — currently OWNER_UNKNOWN;
- work unit and clock/horizon — currently UNIT_UNKNOWN / UNKNOWN;
- exact frontier/cursor and completion predicate;
- eligible workload denominator and terminal outcome set;
- owner-issued completion/terminal receipts;
- independent verifier and evidence digest;
- freshness and invalidation/revision rule.

No frontier value, work unit, horizon or denominator is invented here.

### 6.3 Proposed O32 physical-boundary record

`PhysicalBoundaryAttestationV1` SHOULD contain one record per physical resource dimension:

- owner authority/incarnation and issuer — OWNER_UNKNOWN until approved;
- resource dimension ID and owner-defined unit — UNIT_UNKNOWN until approved;
- boundary type and topology reference (process/cgroup/host/device/DB etc.);
- complete coverage of direct and child/fanout/replay/callback/scheduler/recovery workers;
- classification: `HARD_ENFORCED`, `PRESSURE_ONLY`, `ESTIMATE_ONLY`, `OBSERVATION_ONLY` or `UNKNOWN`;
- owner-approved limit or denial/defer policy — LIMIT_UNKNOWN until approved;
- actual failure action at the boundary;
- measurement source, timestamp/clock domain and freshness — NOT_MEASURED until evidence exists;
- allocation/charge identity and terminal release/drain receipt;
- independent verifier identity, method, result and evidence digest.

The classification MUST be truthful. In particular, memory.high pressure/throttling MUST NOT be labeled a hard memory cap; memory.max is a distinct enforcement boundary with its own failure semantics. This proposal does not claim either is configured or qualified for Amai.

### 6.4 Dimensional non-substitution

The following remain distinct even if a future owner maps several to one physical host:

| Dimension class | Logical/owner evidence needed | Physical evidence needed |
|---|---|---|
| Candidate/edge inspections | logical counters and exact operation scope | none unless separately tied to a physical CPU claim |
| CPU | WMA estimates/quota and owner debit | actual process/cgroup CPU boundary and child-worker coverage |
| Memory | logical retained/transient byte estimates | RSS/PSS/cgroup charge at declared boundary; enforcement/failure semantics |
| Database | DB work/pressure quota in DB-owner units | backend/pool/snapshot/read-pressure measurements and drain receipts |
| Disk/host staging | allocator/compaction estimate | actual allocation boundary, free/used capacity and release evidence |
| Device/GPU | device-work estimate | device worker coverage and actual VRAM/device boundary |
| Queue/replay | queue occupancy/replay-lag counters | owner-approved queue admission and terminal drain semantics |
| Provider/sink capacity | owner capacity permits and recipient charge units | actual provider/sink owner receipts and terminal release/consume status |

No unit conversions or aggregate numeric budgets are assumed.

### 6.5 Required invariants

- **PHYSICAL-01:** Every O32 claim names an actual owner-attested physical boundary or remains OWNER_UNKNOWN.
- **PHYSICAL-02:** Every boundary inventories all relevant workers and children, including detached callbacks/replay/recovery.
- **PHYSICAL-03:** Estimate, quota, pressure signal and hard enforcement are distinct evidence classes.
- **PHYSICAL-04:** Each dimension has its own unit, accounting boundary, charge identity and terminal receipt.
- **PHYSICAL-05:** O31 completion proof does not imply O32 physical enforcement; O32 does not imply O31 completion.
- **PHYSICAL-06:** Missing owner, unit, worker, freshness or failure action keeps the associated capability non-adoptable.

### 6.6 Receipts and closure evidence

**Required owner evidence:** actual owner/issuer identity; unit and boundary; process/cgroup/host/device/DB topology; worker coverage; owner-approved limit or denial/defer rule; real boundary measurement; actual failure action; freshness; allocation and terminal release receipts.

**Required independent verifier evidence:** independent topology coverage review; independent/reproduced measurements with exact environment and source fingerprints; negative evidence that over-limit work/allocation is denied, deferred or contained at the claimed boundary; independent parent/child charge reconciliation; explicit classification of observational versus hard enforcement.

**Negative schedules:** H2-R4-A06/A07/A10 and a future owner-approved child-worker-over-limit case; DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** each O31/O32 obligation is satisfied independently with owner-attested contract, exact boundary/unit/worker coverage, fresh evidence and independent verification. An unknown dimension or unenumerated worker keeps that capability UNKNOWN/non-adoptable.

**Residual safe state:** OWNER_UNKNOWN / NOT_APPROVED / NOT_MEASURED. No logical budget is called physical enforcement. No hard CPU/memory/DB/device protection or SLO is claimed.

**Cross-role dependency:** H1/O38 remains separate and cannot be inferred from resource evidence. H3 independently challenges formal resource invariants. Privacy/non-interference and resource enforcement are not substitutes.

**R5 text versus evidence:** **Mandatory R5 schema/contract fields AND external owner evidence.** R5 must carry owner/unit/boundary/failure-state fields and preserve unknowns; actual topology, limits, measurements and independent verification are external evidence only and cannot be authored into existence by H2.

---

# Part B — Proposed mandatory R5 resource/recovery clauses

## 7. P2-01 — QUIESCED versus DRAINED

**Finding retained:** H2-R4-P2-01 / P2 / OPEN  
**H2 input anchors:** report lines 161–167; matrix §5.1. Upstream anchors recorded in those H2 inputs: §10.3 lines 550–560 and §7.4 lines 428–430.

### 7.1 Proposed R5 clause

> QUIESCED MUST mean that an owner-issued AdmissionFenceCommit has closed new admission for the exact operation/generation scope. QUIESCED MUST NOT imply that all existing readers, pins, builders, cache uses, DB snapshots, replay, device work, provider/sink effects or resource charges are drained.
>
> DRAINED MUST mean full resource/generation drain, not merely that the scope has stopped serving. DRAINED MAY be asserted only after a complete exact-generation blocker census has been reconciled and every blocker has a terminal owner receipt proving that no live reader, pin, builder, cache use, DB snapshot, replay/device callback, provider/sink effect or retained allocation remains in the drain scope. Any LIVE, RETAINED, UNKNOWN, missing or conflicting blocker prevents DRAINED.
>
> Quarantine is containment, not resource settlement. QUARANTINED_NON_SERVING MUST be a distinct state and MUST NOT be treated as DRAINED. A quarantine receipt MUST prove that serving, writes, new allocations and late callbacks/effects are fenced for the exact generation and scope. It does not release, reclaim, clear or settle any charge, pin, retained allocation or UNKNOWN outcome. Those remain held until their own exact terminal owner receipts arrive. No reclaim, release or restore is allowed from quarantine.
>
> If the system cannot prove the fence, it MUST remain in FENCE_UNKNOWN / SERVING_UNKNOWN. It MUST NOT claim non-serving, DRAINED or safe reclaim. QUIESCE_BLOCKED_FENCED is permitted only after a separate durable GlobalNonServingFenceReceipt proves the relevant serving/write/allocation/late-callback paths are fenced for the exact scope.
>
> The normal quiesce path and blocked recovery path MUST use the same full-drain predicate. A timeout, heartbeat expiry, process disappearance, queue transport ACK or quarantine receipt MUST NOT prove full drain. Re-entry to SERVING MUST require the separately defined restore/serving fence and current generation/deletion/authority/resource evidence.
>
> Every direct entry into DRAIN_RECONCILING from QUIESCED, QUIESCE_BLOCKED_FENCED or QUARANTINED_NON_SERVING MUST create EffectiveBasisRevision=0 as the immutable genesis revision, established by the immutable EntryPathBasis plus that path's exact entry owner receipt (respectively AdmissionFenceCommit, GlobalNonServingFenceReceiptV1 or QuarantineFenceReceiptV1). Revision 0 is not a basis transition; no FenceBasisTransitionReceiptV1 is required or permitted merely to establish genesis. Every subsequent effective-basis change MUST advance revision n to n+1 and MUST have a durable append-only FenceBasisTransitionReceiptV1 plus a fresh exact target owner receipt. No revision greater than zero may exist or become effective without its complete valid transition chain.
>
> In QUIESCED, QUIESCE_BLOCKED_FENCED, QUARANTINED_NON_SERVING and DRAIN_RECONCILING, expiry, revocation, conflict, supersession or loss of exact operation/generation/scope/path coverage of the active semantic owner receipt (and, for an effective-basis revision greater than zero, any required transition-chain receipt) MUST immediately remove the receipt-dependent admission-closed/non-serving/containment claim and transition to FENCE_UNKNOWN / SERVING_UNKNOWN. No stale claim, implicit continuation, timeout inference or absence-of-traffic inference is permitted.

### 7.2 State table

| State | Meaning | Allowed transition | Evidence/guard |
|---|---|---|---|
| `SERVING` | Serving allowed under the current approved guard | `QUIESCE_REQUESTED` | Authorized operation and exact generation |
| `QUIESCE_REQUESTED` | Quiesce intent recorded; old serving state may still be active | `FENCING` | Intent bound to operation/generation |
| `FENCING` | Fence is being established; non-serving is not yet proven | `QUIESCED` | Durable AdmissionFenceCommit proves new admission is closed for exact scope |
| `FENCING` | Fence/coverage cannot be proved or outcome is ambiguous | `FENCE_UNKNOWN / SERVING_UNKNOWN` | Missing, conflicting or incomplete fence evidence; no non-serving claim |
| `FENCE_UNKNOWN / SERVING_UNKNOWN` | It is unknown whether the scope is still serving; no drain/reclaim safety claim is permitted | `FENCING` retry for same exact attempt, or `QUIESCE_BLOCKED_FENCED` | Retry requires owner reconciliation; blocked-fenced requires separate GlobalNonServingFenceReceipt |
| `FENCE_UNKNOWN / SERVING_UNKNOWN` | No authoritative fence/reconciliation result | remain `FENCE_UNKNOWN / SERVING_UNKNOWN` | Absence of observed traffic or timeout is not proof |
| `QUIESCED` | Admission fence is confirmed; existing operations/resources may remain live | `DRAIN_RECONCILING[ADMISSION_ONLY]` | Exact AdmissionFenceCommit and blocker-census cut; no global non-serving claim; direct entry establishes immutable genesis EffectiveBasisRevision=0 |
| `QUIESCED` | Full census or an owner result is incomplete | remain `QUIESCED` or enter `QUIESCE_BLOCKED_FENCED` only with global fence receipt | Never infer a complete blocker set |
| `QUIESCED` | Active AdmissionFenceCommit expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage | immediately `FENCE_UNKNOWN / SERVING_UNKNOWN` | Drop the admission-closed claim immediately; no stale QUIESCED semantics or implied non-serving status |
| `QUIESCE_BLOCKED_FENCED` | Blocked and proven non-serving only while a separate exact-scope durable GlobalNonServingFenceReceipt remains valid; blockers may remain live/unknown | `DRAIN_RECONCILING[GLOBAL_NON_SERVING]` or `QUARANTINED_NON_SERVING` | Exact-scope GlobalNonServingFenceReceipt and unresolved blocker set; direct entry establishes immutable genesis EffectiveBasisRevision=0 |
| `QUIESCE_BLOCKED_FENCED` | Active GlobalNonServingFenceReceipt expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage | immediately `FENCE_UNKNOWN / SERVING_UNKNOWN` | Drop the global non-serving claim immediately; no stale blocked-fenced semantics |
| `DRAIN_RECONCILING[ADMISSION_ONLY]` | Admission is closed only while the exact AdmissionFenceCommit and EffectiveBasisProofValid remain true; serving status of already-admitted operations is not proven, with no global non-serving claim | `DRAINED` only after FullDrainCommit; upgrade to `[GLOBAL_NON_SERVING]` or `[QUARANTINE]` only with a fresh target owner receipt AND FenceBasisTransitionReceiptV1 | Exact AdmissionFenceCommit and immutable EntryPathBasis establish genesis EffectiveBasisRevision=0; no FBR is required for revision 0; every later basis change advances n→n+1 and requires a fresh target receipt plus append-only FBR V1 |
| `DRAIN_RECONCILING[GLOBAL_NON_SERVING]` | Existing operations are non-serving only while the exact-scope GlobalNonServingFenceReceipt and EffectiveBasisProofValid remain true; resource blockers may remain | `DRAINED` only after FullDrainCommit, or switch to `[QUARANTINE]` only with a fresh QuarantineFenceReceipt AND FenceBasisTransitionReceiptV1 | Exact entry GlobalNonServingFenceReceipt establishes genesis revision 0; when revision >0, the complete append-only FBR chain and current active receipt must remain valid; no implicit receipt substitution |
| `DRAIN_RECONCILING[QUARANTINE]` | Existing operations are contained/non-serving only while the exact-scope QuarantineFenceReceipt and EffectiveBasisProofValid remain true; charges/blockers may remain | `DRAINED` only after FullDrainCommit, or remain/re-enter quarantine | Exact entry QuarantineFenceReceipt establishes genesis revision 0; when revision >0, the complete append-only FBR chain and current active receipt must remain valid; no release/reclaim/restore |
| `DRAIN_RECONCILING[any valid basis]` | A complete non-serving quarantine fence is newly obtained | `QUARANTINED_NON_SERVING` | Fresh exact-scope QuarantineFenceReceipt AND append-only FenceBasisTransitionReceiptV1 advancing effective revision n→n+1 prove the guarded basis change and no serve/write/allocate/late callback; charges remain held |
| `DRAIN_RECONCILING[any basis]` | Active semantic owner receipt or required FBR-chain receipt (revision >0) expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage | immediately `FENCE_UNKNOWN / SERVING_UNKNOWN` | Immediately drop the inherited admission-closed/non-serving/containment claim; no inferred continuation; fresh exact owner receipt and, for a later basis change, a new FBR are required before re-entry |
| `QUARANTINED_NON_SERVING` | Exact scope is contained/non-serving only while the exact-scope QuarantineFenceReceipt remains valid; resource blockers may remain | `DRAIN_RECONCILING[QUARANTINE]` only when owner reconciliation continues | Exact QuarantineFenceReceipt remains valid/effective and establishes genesis revision 0 on direct entry; no release/reclaim/restore |
| `QUARANTINED_NON_SERVING` | Active QuarantineFenceReceipt expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage | immediately `FENCE_UNKNOWN / SERVING_UNKNOWN` | Drop the containment/non-serving claim immediately; retain all charges/blockers, and do not infer continuation |
| `DRAINED` | Full resource/generation drain completed; no live/retained/unknown blocker remains | restore path only | Exact FullDrainReceipt and separate restore fence required |
| `RESTORE_BLOCKED` | Restore preconditions or owner evidence unresolved | remain non-serving pending reconciliation | No SERVING transition by timeout or partial receipts |

No transition to QUIESCE_BLOCKED_FENCED or QUARANTINED_NON_SERVING is allowed solely because the coordinator labels a task blocked. The required durable fence receipt must cover all relevant serving, write, allocation and late-callback paths for the exact operation/generation scope. If such a receipt cannot be obtained, the epistemic state is FENCE_UNKNOWN / SERVING_UNKNOWN.

### 7.3 Linearization, fence receipts and blocker census

- **DrainReconciliationFenceBasisV1:** every entry into DRAIN_RECONCILING MUST persist an immutable EntryPathBasis (ADMISSION_ONLY, GLOBAL_NON_SERVING or QUARANTINE) and its exact entry owner-receipt identity/digest: respectively AdmissionFenceCommit, GlobalNonServingFenceReceiptV1 or QuarantineFenceReceiptV1. That historical entry basis MUST never be overwritten. The same atomic entry MUST initialize EffectiveBasisRevision=0 as the immutable genesis basis established by the EntryPathBasis plus that exact entry receipt; revision 0 is not a transition event and MUST NOT require a FenceBasisTransitionReceiptV1. Define EffectiveBasisProofValid as: (a) for revision 0, the immutable EntryPathBasis and exact genesis entry receipt remain valid and exact-scope; or (b) for revision >0, the complete append-only FenceBasisTransitionReceiptV1 chain from revision 0 through the current revision and the current exact active owner receipt all remain valid and exact-scope. Every later basis change MUST advance exactly n→n+1 and append its FBR V1; a missing, gapped, replaced or invalid chain makes the basis unproven. Effective basis MUST NOT be inferred from a generic state label or changed by coordinator-local status.
- **AdmissionFenceCommit:** durable owner-issued point proving no new admission is accepted into the exact fenced generation/scope. When it is the active `ADMISSION_ONLY` basis, it proves admission closure only; it does not prove that already-admitted operations are non-serving or that resource blockers have drained.
- **GlobalNonServingFenceReceiptV1:** separate durable receipt required to assert QUIESCE_BLOCKED_FENCED from FENCE_UNKNOWN, and the active basis when reconciliation enters from QUIESCE_BLOCKED_FENCED. It MUST identify the exact generation/scope and prove that all serving, write, allocation and late-callback/effect paths are fenced, including detached workers, replay, device callbacks and provider/sink/effect routes in scope. An incomplete path inventory is UNKNOWN, not proof.
- **QuarantineFenceReceiptV1:** durable receipt required to enter QUARANTINED_NON_SERVING, and the active basis when reconciliation enters from quarantine. It MUST prove no serve/write/allocate/late callback/effect can occur for the exact generation and scope. It MUST enumerate the fenced control paths and detached participants and bind the fence epoch/cut. The receipt is containment only; it MUST NOT settle or release any resource claim.
- **FenceBasisTransitionReceiptV1:** revision 0 is the immutable genesis basis and MUST be established only by EntryPathBasis plus its exact entry owner receipt; an FBR MUST NOT be fabricated or required merely to establish revision 0. Any subsequent upgrade from ADMISSION_ONLY to GLOBAL_NON_SERVING or QUARANTINE, or any other effective-basis change, MUST append one FBR V1 advancing exactly revision n to n+1. The receipt MUST bind the prior effective basis/revision and receipt digest, the new basis/revision and exact target owner receipt digest, operation/generation/scope/fence epoch, transition preimage and owner sequence. The new basis becomes effective only when both the fresh target owner receipt and this transition receipt are durable, chain-complete and valid; a revision >0 without its FBR is invalid and cannot support a fence claim or FullDrainCommit. The historical EntryPathBasis and revision 0 remain unchanged.
- **Receipt non-substitution and lifecycle:** AdmissionFenceCommit, GlobalNonServingFenceReceipt and QuarantineFenceReceipt are different evidence classes and MUST NOT substitute for one another. A state transition MUST retain the exact active semantic owner-receipt identity, immutable entry-path basis and effective-basis revision that justify its current admission-closed/non-serving/containment claim. Every such receipt MUST remain valid, unrevoked, non-conflicting, non-superseded and cover the exact operation, generation, scope, fence epoch and relevant paths. If the active semantic receipt expires, is revoked, conflicts, is superseded or loses exact scope/path coverage in QUIESCED, QUIESCE_BLOCKED_FENCED, QUARANTINED_NON_SERVING or DRAIN_RECONCILING, the system MUST immediately drop the corresponding claim and transition to FENCE_UNKNOWN / SERVING_UNKNOWN. For revision 0, validity of the exact genesis entry receipt is the complete basis proof; no FBR is required. For revision >0, every FBR V1 in the chain and the current active owner receipt are required; invalidation of any required chain receipt also immediately transitions to FENCE_UNKNOWN / SERVING_UNKNOWN. Re-entry requires a fresh owner-issued receipt and, for any subsequent effective-basis change, a new FBR V1. Timeout or absence of observed traffic is not a substitute.
- **BlockerCensusCut:** a stable census position/revision taken only after admission closure is proven. The census must enumerate readers, cache guards, generation pins, builders, replay, device work, DB snapshots/pool/backend readers, provider/sink/effect attempts, parent/child allocations, retained allocations and detached workers within scope.
- **OwnerDrainReceiptV1:** exact owner evidence resolving the listed blocker/allocation identity. Neither a global-fence receipt nor a quarantine receipt is an OwnerDrainReceipt; neither substitutes for terminal resource settlement.
- **FullDrainCommit:** one guarded transition after the census is complete and all owner drain obligations are terminal. At its linearization point it MUST revalidate the immutable EntryPathBasis, EffectiveBasisRevision and EffectiveBasisProofValid, plus the exact active owner receipt for the current revision. At revision 0, the immutable genesis basis and its exact entry owner receipt are sufficient; no FenceBasisTransitionReceiptV1 is required. At revision >0, the complete append-only FBR V1 chain from revision 0 through the current revision MUST be present and every chain receipt plus the current target owner receipt MUST still be valid, unrevoked, non-conflicting, non-superseded and exact-scope/path. Concurrent expiry/revocation/scope loss of any required receipt wins by sending the state to FENCE_UNKNOWN / SERVING_UNKNOWN, not DRAINED. No LIVE, RETAINED, UNKNOWN or missing blocker may remain. A disposition such as CONSUMED is sufficient only when its owner semantics and receipt prove that no live resource/blocker remains within the drain scope. A fence/quarantine receipt or basis-transition receipt is never a substitute for the required owner drain receipts.
- If an owner cannot enumerate a class, its count/state is UNKNOWN, never zero. If a late receipt arrives after quarantine, it is bound to the exact generation/attempt and updates that claim only; the quarantine basis remains active only while its exact QuarantineFenceReceipt remains valid, and resource quarantine remains until the complete drain predicate is met.

### 7.4 Required invariants and evidence

- **DRAIN-01:** QUIESCED proves admission closure only; it does not prove no existing operation/resource remains.
- **DRAIN-02:** FENCE_UNKNOWN / SERVING_UNKNOWN does not imply non-serving, DRAINED or safe reclaim.
- **DRAIN-03:** QUIESCE_BLOCKED_FENCED requires a separate durable GlobalNonServingFenceReceipt covering exact serve/write/allocate/late-callback paths.
- **DRAIN-04:** QUARANTINED_NON_SERVING is distinct from DRAINED; its receipt proves containment only and never settles charges/pins/retained/unknown resources.
- **DRAIN-05:** every DRAIN_RECONCILING state preserves one immutable EntryPathBasis and exact entry owner receipt; that pair establishes immutable EffectiveBasisRevision=0 as genesis, with no FBR required for revision 0. Every subsequent effective-basis change advances exactly n→n+1 and requires a complete append-only FenceBasisTransitionReceiptV1 chain plus the exact active target owner receipt; no revision >0 or FullDrainCommit is valid without that chain.
- **DRAIN-06:** DRAIN_RECONCILING[ADMISSION_ONLY] asserts admission closure only and makes no global non-serving claim for already-admitted operations.
- **DRAIN-07:** DRAIN_RECONCILING[GLOBAL_NON_SERVING] asserts non-serving only while the exact-scope GlobalNonServingFenceReceipt and EffectiveBasisProofValid remain true; at revision 0 the entry receipt is the complete genesis proof, and at revision >0 the full append-only FBR V1 chain plus current target receipt is required.
- **DRAIN-08:** DRAIN_RECONCILING[QUARANTINE] asserts containment/non-serving only while the exact-scope QuarantineFenceReceipt and EffectiveBasisProofValid remain true; at revision 0 the entry receipt is the complete genesis proof, and at revision >0 the full append-only FBR V1 chain plus current target receipt is required; charges/pins/retained/unknown remain held.
- **DRAIN-09:** the three fence bases/receipt classes are not interchangeable; the state cannot silently switch basis or borrow a receipt from another generation/scope.
- **DRAIN-10:** expiry, revocation, conflict, supersession or exact operation/generation/scope/path-coverage loss of the active semantic owner receipt in QUIESCED (AdmissionFenceCommit), QUIESCE_BLOCKED_FENCED (GlobalNonServingFenceReceipt), QUARANTINED_NON_SERVING (QuarantineFenceReceipt) or DRAIN_RECONCILING immediately drops the dependent admission-closed/non-serving/containment claim and moves to FENCE_UNKNOWN / SERVING_UNKNOWN. For DRAIN_RECONCILING revision >0, invalidation of any required FBR V1 in the transition chain has the same effect; revision 0 depends only on the immutable EntryPathBasis plus its exact genesis owner receipt. Re-entry requires a fresh exact owner receipt and a new FBR V1 for every subsequent basis change.
- **DRAIN-11:** DRAINED requires a complete exact-generation census with no LIVE, RETAINED, UNKNOWN, missing or conflicting blocker; every owner claim has its own terminal receipt; FullDrainCommit revalidates EffectiveBasisProofValid and the exact active owner receipt at its linearization point, including the complete FBR V1 chain only when EffectiveBasisRevision >0 (revision 0 requires only the immutable genesis basis and exact entry receipt).
- **DRAIN-12:** No reclaim, release or restore is permitted from FENCE_UNKNOWN, QUIESCE_BLOCKED_FENCED or QUARANTINED_NON_SERVING. Quarantined charges/pins/retained/unknown claims remain held until their own terminal receipts.
- **DRAIN-13:** timeout, heartbeat loss, process disappearance, queue ACK or absence of observed traffic is not fence, release or drain proof.
- **DRAIN-14:** normal and blocked paths use the same FullDrainCommit predicate; DRAINED alone does not reopen SERVING.
- **DRAIN-15:** revision 0 is the immutable genesis effective basis established by EntryPathBasis plus its exact entry owner receipt and does not require a transition receipt. Any subsequent change of effective basis inside DRAIN_RECONCILING advances exactly n→n+1 and requires a fresh exact-target owner receipt plus an append-only FenceBasisTransitionReceiptV1 binding prior and target basis/revision/receipt digests, operation/generation/scope/fence epoch, transition preimage and owner sequence; the historical EntryPathBasis and revision 0 are immutable.
- **DRAIN-16:** QUIESCED, QUIESCE_BLOCKED_FENCED, QUARANTINED_NON_SERVING and DRAIN_RECONCILING MUST never retain receipt-dependent admission-closed/non-serving/containment semantics after invalidation of the exact active semantic owner receipt (or any FBR-chain receipt required at revision >0). Expiry, revocation, conflict, supersession or exact path/scope loss atomically transitions the state to FENCE_UNKNOWN / SERVING_UNKNOWN before any subsequent drain/reclaim/restore decision.
- **DRAIN-17:** every direct DRAIN_RECONCILING entry creates immutable genesis EffectiveBasisRevision=0 from the exact EntryPathBasis and entry owner receipt. FBR V1 is required only for later transitions to revisions greater than zero; any positive revision without a chain-complete append-only FBR V1 and its exact target owner receipt is invalid.

**Owner evidence:** state contract; exact AdmissionFenceCommit, GlobalNonServingFenceReceipt or QuarantineFenceReceipt for each entry path; immutable EntryPathBasis plus exact entry owner receipt establishing genesis revision 0; matching append-only FenceBasisTransitionReceiptV1 and fresh target owner receipt for every later effective-basis change (revision >0); explicit expiry/revocation/conflict/supersession/scope-path-coverage lifecycle for all three semantic owner-receipt classes and every required positive-revision FBR chain receipt; inventory source per blocker class; exact reader/pin/resource/effect drain receipts; owner settlement for retained/unknown charges; late-receipt rules; FullDrainCommit EffectiveBasisProofValid revalidation; restore/serving preconditions.

**Independent verification:** recompute the blocker census; inspect completeness of serve/write/allocate/late-callback path coverage; verify QUIESCED enters ADMISSION_ONLY, QUIESCE_BLOCKED_FENCED enters GLOBAL_NON_SERVING and QUARANTINED_NON_SERVING enters QUARANTINE; reconstruct the immutable EntryPathBasis and verify it plus the exact entry owner receipt establish EffectiveBasisRevision=0 without an FBR; for every revision >0, reconstruct a gap-free append-only FBR V1 chain and verify each transition binds prior and target receipt digests, operation/generation/scope/fence epoch and owner sequence; verify expiry/revocation/conflict/supersession/path-scope loss of AdmissionFenceCommit, GlobalNonServingFenceReceipt or QuarantineFenceReceipt in its source state immediately produces FENCE_UNKNOWN / SERVING_UNKNOWN; verify expiry/revocation/conflict/supersession/path-scope loss of any required positive-revision FBR chain receipt has the same result; verify EffectiveBasisProofValid and the active owner receipt at FullDrainCommit; verify quarantine proves containment but retains all charges/pins; verify no hidden worker or old snapshot remains before FullDrainCommit.

**Negative schedules:** H2-R4-A04 and A10, DESIGN ONLY / NOT RUN. The following additional state-machine counterexamples are also DESIGN ONLY / NOT RUN: incomplete admission fence followed by a requested QUIESCE_BLOCKED transition; expiry/revocation/conflict/supersession/path-scope loss of AdmissionFenceCommit while QUIESCED; expiry/revocation/conflict/supersession/path-scope loss of GlobalNonServingFenceReceipt while QUIESCE_BLOCKED_FENCED; expiry/revocation/conflict/supersession/path-scope loss of QuarantineFenceReceipt while QUARANTINED_NON_SERVING; quarantine of one unknown pin while another detached callback remains unfenced; a retained allocation attempting to advance FullDrainCommit; late callback after quarantine fence; timeout-only attempt to reclaim; direct entry to each DRAIN_RECONCILING basis at genesis revision 0 with no FBR; attempted FBR-less revision 0 fabrication; ADMISSION_ONLY to GLOBAL_NON_SERVING or QUARANTINE upgrade without both a fresh target owner receipt and FBR V1 advancing n→n+1; a positive effective-basis revision with a missing, gapped, stale or conflicting FBR chain; GLOBAL_NON_SERVING to QUARANTINE switch with a missing, stale or conflicting transition receipt; expiry/revocation/scope-path loss of any required positive-revision FBR receipt racing FullDrainCommit.

**Exact proposed closure predicate:** the same normal and blocked flow produces (a) FENCE_UNKNOWN / SERVING_UNKNOWN whenever no current exact-scope semantic owner receipt proves the claimed state, including immediate transitions on invalidation in QUIESCED (AdmissionFenceCommit), QUIESCE_BLOCKED_FENCED (GlobalNonServingFenceReceipt), QUARANTINED_NON_SERVING (QuarantineFenceReceipt) or DRAIN_RECONCILING; (b) DRAIN_RECONCILING[ADMISSION_ONLY] after QUIESCED with the exact AdmissionFenceCommit and immutable EntryPathBasis, establishing genesis EffectiveBasisRevision=0 only, with no claim that already-admitted operations are non-serving; (c) DRAIN_RECONCILING[GLOBAL_NON_SERVING] after QUIESCE_BLOCKED_FENCED only while its exact GlobalNonServingFenceReceipt and EffectiveBasisProofValid remain true; (d) DRAIN_RECONCILING[QUARANTINE] after QUARANTINED_NON_SERVING only while its exact QuarantineFenceReceipt and EffectiveBasisProofValid remain true; (e) EffectiveBasisRevision=0 is established by immutable EntryPathBasis plus its exact entry owner receipt and requires no FBR; every later change advances exactly n→n+1 and is backed by a fresh target owner receipt plus an append-only FenceBasisTransitionReceiptV1, without overwriting the historical EntryPathBasis; and (f) immediate transition to FENCE_UNKNOWN / SERVING_UNKNOWN if any inherited/active semantic owner receipt or any FBR receipt required by a positive effective-basis revision expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage. DRAINED is reached only after independent verification of a complete exact-generation blocker census with zero LIVE/RETAINED/UNKNOWN/missing blockers and terminal receipts for every owner claim, while the immutable entry-path basis, current effective-basis revision, EffectiveBasisProofValid and exact active owner receipt are all still valid at the FullDrainCommit linearization point. Neither a global-fence receipt, a quarantine receipt nor a basis-transition receipt satisfies the full-drain blocker predicate.

**Residual safe state:** FENCE_UNKNOWN / SERVING_UNKNOWN means no claim of admission closure, non-serving, containment, DRAINED or safe reclaim is permitted. DRAIN_RECONCILING[ADMISSION_ONLY] proves only that new admission is closed while the exact AdmissionFenceCommit and EffectiveBasisProofValid remain current; serving status of already-admitted operations remains unproven. DRAIN_RECONCILING[GLOBAL_NON_SERVING] is non-serving only while the exact-scope GlobalNonServingFenceReceipt inherited from QUIESCE_BLOCKED_FENCED and EffectiveBasisProofValid remain true. DRAIN_RECONCILING[QUARANTINE] is contained/non-serving only while the exact-scope QuarantineFenceReceipt inherited from QUARANTINED_NON_SERVING and EffectiveBasisProofValid remain true. For revision 0, EffectiveBasisProofValid is the immutable EntryPathBasis plus the exact genesis entry owner receipt; no FBR is required. For revision >0, it requires the complete valid append-only FBR V1 chain from revision 0 through the current revision plus the exact active target owner receipt. Any later basis change advances n→n+1 and requires a fresh target owner receipt and an append-only FBR V1; the historical EntryPathBasis and revision 0 remain immutable. If an inherited/active semantic owner receipt in QUIESCED, QUIESCE_BLOCKED_FENCED, QUARANTINED_NON_SERVING or DRAIN_RECONCILING, or any FBR receipt required by a positive revision, expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage, the state immediately becomes FENCE_UNKNOWN / SERVING_UNKNOWN; a fresh owner receipt and, where the effective basis changes, a new FBR V1 are required before any fence claim resumes. All charges, pins, retained and unknown claims remain held in every basis until their own terminal receipts. No reclaim/release/restore or timeout-based advancement is allowed.

**Cross-role dependency:** H1 separately reviews deletion/copy/sink/provider fences and protected-data effects; H3 separately verifies transition totality. This H2 erratum grants neither verdict.

**R5 text versus evidence:** **Mandatory R5 state/transition change AND external fence/census/owner receipts.**

## 8. P2-02 — Typed multidimensional WMA budget and parent/child settlement

**Finding retained:** H2-R4-P2-02 / P2 / OPEN  
**H2 input anchors:** report lines 169–177; matrix §5.2. Upstream anchors recorded in those H2 inputs: §2.2 lines 100–104, §8.5 lines 512–515 and §11.3 lines 595–599.

### 8.1 Proposed R5 clause — WorkBudgetVectorV1

> WMA work and resource admission MUST use a typed WorkBudgetVectorV1 rather than a scalar that combines unlike quantities. Each vector dimension MUST identify its owner authority/incarnation, unit, accounting boundary, scope, epoch/clock, value class, bound/reservation, actual debit, residual, child allocations and terminal settlement.
>
> A child or fanout operation MUST inherit a bounded parent residual for each applicable dimension or obtain its own owner grant before work/allocation begins. Recursive fanout MUST NOT multiply or recreate the same residual. Parent cancellation MUST NOT release a child charge while the child may continue, retry, callback or reconcile.
>
> A logical work estimate MUST be labeled as an estimate. It MUST NOT authorize or claim physical CPU, memory, DB, disk, provider or device enforcement. A quota is an admission policy; a physical charge is measured at the actual owner boundary. These classes MUST remain separate.
>
> Retry, defer, denial, cancellation, partial result, reconciliation and fallback MUST preserve exact parent/child attempt accounting. Unknown usage or detached work remains charged/held until the owner settles the exact attempt.

### 8.2 Proposed vector schema

| Field | Meaning |
|---|---|
| `BudgetVectorId` | Stable vector identity |
| `OperationId` / `AttemptId` | Exact attempt binding |
| `ParentAllocationId` / `ChildAllocationId` | Parent/child allocation relation |
| `DimensionId` | Logical or physical resource dimension |
| `AuthorityId` / `AuthorityIncarnation` | Owner of the dimension |
| `UnitRef` | Owner-defined unit; UNKNOWN until approved |
| `ClockDomain` / `Epoch` | Time/accounting epoch where relevant |
| `ValueClass` | LOGICAL_ESTIMATE / ADMISSION_QUOTA / PHYSICAL_CHARGE / OBSERVATION_ONLY / UNKNOWN |
| `Bound` | Owner-approved ceiling or UNKNOWN |
| `Reserved` | Amount reserved for this attempt/child |
| `ActualDebit` | Actual usage/debit under the declared class |
| `Residual` | Remaining reservation within the same dimension |
| `Disposition` | HELD / RELEASED / CONSUMED / RETAINED / UNKNOWN |
| `ReceiptRefs` | Owner grant/debit/settlement receipt identities |

### 8.3 Per-dimension conservation

For each dimension and authority independently, the proposed reservation accounting is:

`ParentGranted = ParentDirectReservation + Sum(ChildReservations) + ParentResidual`

As work occurs, each reservation transitions to actual debit and residual/terminal disposition under the owner contract. A proposed settlement view is:

`GrantedQuantity = ActualConsumed + ReleasedUnused + RetainedCharge + OutstandingUnknown`

These equations are applied only within the same dimension, unit, authority, epoch and accounting boundary. They MUST NOT be summed across CPU time, candidate counts, bytes, DB pressure, queue occupancy or device units. If the owner uses a different conservation model, it must define and independently verify the equivalent exact equation.

### 8.4 Transition table

| State | Meaning | Allowed transition | Required receipt/guard |
|---|---|---|---|
| `UNBOUND` | No exact dimension/owner binding | `BOUND` | Owner and unit established |
| `BOUND` | Dimension and authority declared | `RESERVATION_REQUESTED` | Exact attempt and amount/class |
| `RESERVATION_REQUESTED` | Parent/child reservation pending | `RESERVED` or `DENIED` | Owner grant/deny receipt |
| `RESERVED` | Amount held for exact attempt | `DEBITING` | Atomic child/direct debit gate |
| `DEBITING` | Work/allocation is consuming reserved amount | `SETTLING` | Exact debit records |
| `SETTLING` | Finalize used, released, retained or unknown amount | `SETTLED` / `RECONCILING` | Owner terminal receipt and per-dimension balance |
| any | Receipt missing, child detached, unit mismatch | `RECONCILING` | Keep residual/unknown held |
| any | Conflicting preimage or double debit | `QUARANTINED` | Exact conflict record |

### 8.5 Required invariants and evidence

- **WMA-BUDGET-01:** Every debit belongs to one exact dimension, owner, unit, epoch and attempt.
- **WMA-BUDGET-02:** A parent cannot grant more than its reserved amount/residual in any dimension.
- **WMA-BUDGET-03:** Each child/fanout/retry has an exact child allocation or owner grant; detached work cannot disappear.
- **WMA-BUDGET-04:** cancellation stops new admission but does not erase work/charges already possibly in flight.
- **WMA-BUDGET-05:** logical estimates, admission quotas, physical charges and observation-only telemetry are never conflated.
- **WMA-BUDGET-06:** reconciliation and late receipts settle only the exact parent/child attempt and dimension.

Owner evidence: dimension/unit registry; grant/debit/child/refund/terminal receipts; retry/cancel/fanout semantics; any physical boundary proof for dimensions claimed physical.

Independent verification: per-dimension conservation recomputation; parent-child CAS/order check; no double refund or cross-attempt settlement; no unlike-unit sum; detached worker coverage.

Negative schedules: H2-R4-A06 and A12, DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** each budget dimension is owner-defined and has complete parent/child receipts; conservation holds independently; no uncharged child/retry or scalar conversion authorizes unknown resources.

**Residual safe state:** unknown dimension/unit or missing child receipt means deny/defer that dimension or keep the charge held. No scalar remaining-work value can authorize an unknown physical allocation.

**Cross-role dependency:** H3 independently challenges typed transition and conservation totality. H1/privacy remains separate; a work budget does not validate authorization or O38.

**R5 text versus evidence:** **Mandatory R5 vector/schema/state-machine change AND owner unit/receipt evidence.**

## 9. P2-03 — Expired ProviderCapacityPermit is non-usable unless freshly renewed

**Finding retained:** H2-R4-P2-03 / P2 / OPEN  
**H2 input anchors:** report lines 179–185; matrix §5.3. Upstream anchor recorded in those H2 inputs: §6.5 lines 342–360.

### 9.1 Proposed R5 clause

> A ProviderCapacityPermit MUST carry an owner-defined validity interval and clock domain. Once its validity boundary has expired, it MUST be treated as non-usable for any new dispatch/send, regardless of whether later reconciliation confirms that a historical grant existed.
>
> Reconciliation of EXPIRED_UNRESOLVED MUST NOT transition the expired permit back to usable GRANTED. It may establish historical CONSUMED, RELEASED, DENIED_NO_GRANT or UNKNOWN. If capacity is to be made usable for the same operation, the capacity owner MUST issue an explicit fresh renewal or replacement authorization, with a new permit identity (or owner-defined renewal revision), fresh expiry/fence and exact same-attempt binding.
>
> A late callback/send remains bound to the original attempt and original permit. It MUST NOT alias into a renewed permit. Capacity MUST remain charged while a possible effect remains unresolved.

### 9.2 State table

| State | Meaning | Allowed transition | Required evidence |
|---|---|---|---|
| `GRANTED_VALID` | Owner grant currently within validity boundary | `CONSUME_RESERVED`, `CONSUMED`, `RELEASED` | Owner grant and valid owner clock |
| `GRANTED_VALID` | Validity expires before terminal settlement | `EXPIRED_UNRESOLVED` | Expiry evaluated in declared clock domain |
| `EXPIRED_UNRESOLVED` | Historical grant may exist; permit cannot authorize new send | `RECONCILING` | Same-attempt owner query |
| `RECONCILING` | Historical/current charge outcome unresolved | `HISTORICAL_CONSUMED`, `RELEASED`, `DENIED_NO_GRANT`, remain `UNKNOWN` | Exact owner receipt |
| `EXPIRED_UNRESOLVED` / `RECONCILING` | Owner renews authorization | `RENEWED_VALID` | Fresh explicit owner renewal/replacement ID, expiry and fence |
| `RENEWED_VALID` | New valid authorization | normal permit lifecycle | Must not alias the expired permit or old attempt |

`HISTORICAL_CONSUMED` is a terminal record about the old permit, not a usable permit state. A new dispatch must reference the explicitly renewed/fresh permit and its current validity.

### 9.3 Required invariants and evidence

- **CAPACITY-EXPIRY-01:** Expired permits are non-usable for new send/dispatch.
- **CAPACITY-EXPIRY-02:** Reconciliation cannot revive historical GRANTED into current validity.
- **CAPACITY-EXPIRY-03:** A renewal has exact owner receipt, fresh validity boundary and attempt/fence binding.
- **CAPACITY-EXPIRY-04:** Late callback/send settles only its original permit/attempt.
- **CAPACITY-EXPIRY-05:** Unresolved possible effect keeps capacity held; no reuse on timeout.

Owner evidence: provider/sink owner transition table; expiry/renewal and terminal receipts; owner clock semantics; late callback/recipient binding.

Independent verification: recompute validity at send boundary; inspect old/new permit identity; verify historical reconciliation cannot authorize another send; charge is settled once.

Negative schedule: H2-R4-A05, DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** after expiry, old permit can never authorize send; only explicit fresh owner authorization can. All old attempt capacity/effect outcomes remain bound and settled by exact receipts.

**Residual safe state:** EXPIRED_UNRESOLVED remains non-usable and charged. No new send or capacity reuse.

**Cross-role dependency:** H1 reviews disclosure/sink authorization separately; H3 verifies permit/effect state totality. Capacity validity is not disclosure permission.

**R5 text versus evidence:** **Mandatory R5 text change AND provider owner receipts/independent late-response evidence.**

## 10. P2-04 — Frozen fairness eligibility cohort

**Finding retained:** H2-R4-P2-04 / P2 / OPEN  
**H2 input anchors:** report lines 187–193; matrix §5.4. Upstream anchor recorded in those H2 inputs: §11.4 lines 601–605.

### 10.1 Proposed R5 clause — FairnessCohortV1

> Fairness and liveness claims MUST be computed against a versioned eligibility predicate and a frozen cohort snapshot. The eligibility frontier MUST identify the exact event/sequence at which a logical request enters a fairness cohort. The membership of a cohort MUST remain fixed for its declared observation window; later retries, requeues or terminal outcomes update attempt/outcome data but MUST NOT silently create or remove a logical request from that cohort.
>
> Logical requests, attempts and service opportunities MUST be counted separately. Dequeue and transport ACK MUST NOT be treated as service progress unless an approved policy explicitly defines a different semantic service event.
>
> Rejection/cancellation before the eligibility frontier MUST have explicit inclusion/exclusion treatment in the owner-approved predicate. A changing denominator or undocumented exclusion MUST NOT be used to claim fairness.
>
> Numeric aging, weights, starvation limits, windows and workload-class thresholds MUST remain OWNER_UNKNOWN until approved by the scheduler/fairness authority.

### 10.2 Proposed fields

| Field | Meaning |
|---|---|
| `FairnessPolicyId` / `PolicyRevision` | Versioned scheduler policy |
| `EligibilityPredicateId` | Exact admission/eligibility rule |
| `EligibilityFrontier` | Owner sequence/event that freezes cohort membership |
| `CohortId` / `CohortSnapshotDigest` | Immutable logical-request membership |
| `LogicalRequestId` | One logical request identity |
| `AttemptId` | Distinct execution/retry attempt |
| `ServiceOpportunityId` | Scheduler opportunity distinct from transport/dequeue |
| `ServiceProgressEventId` | Owner-approved progress event |
| `OutcomeClass` | queued/admitted/deferred/retried/cancelled/rejected/completed/in-progress as defined by policy |
| `ObservationWindow` / `ClockDomain` | Owner-approved window and time source |
| `DenominatorRule` | Explicit inclusion/exclusion rules |

All threshold values remain UNKNOWN.

### 10.3 Cohort/attempt state table

| Event/state | Effect on cohort | Effect on attempt count |
|---|---|---|
| Request created before eligibility frontier | Not yet in eligible cohort unless policy explicitly says otherwise | No execution attempt implied |
| Eligibility frontier crossed | Add logical request once to frozen cohort snapshot | Attempt count remains separate |
| Retry/requeue | Cohort membership unchanged | Add/record exact attempt under same logical request |
| Defer | Cohort membership unchanged | Record defer event; do not erase eligibility |
| Cancel after eligibility | Cohort membership retained; outcome recorded | Attempt terminal/cancel status recorded |
| Reject before eligibility | Include/exclude exactly as approved predicate declares | No hidden denominator mutation |
| Dequeue/transport ACK | No service progress by default | Transport event only |
| Owner-defined service progress | Record exact progress event | Attempt/request progress linked |
| Complete/fail/unknown | Cohort remains immutable; terminal outcome recorded | Exact terminal attempt outcome |

### 10.4 Required invariants and evidence

- **FAIR-01:** One logical request enters a cohort at most once.
- **FAIR-02:** Cohort membership is immutable within its observation window.
- **FAIR-03:** Attempts and service opportunities are separate from logical-request denominator.
- **FAIR-04:** Retry/requeue/defer/cancel/reject treatment is explicit and reproducible.
- **FAIR-05:** Dequeue/transport ACK is not silently counted as service progress.
- **FAIR-06:** Fairness claims bind a policy revision, cohort digest, denominator and clock/window.

Owner evidence: approved FairnessPolicyV1, eligibility predicate, cohort snapshot, event stream and service-progress definition; no thresholds invented.

Independent verification: recompute denominator and starvation/liveness result from the immutable cohort/event records; check requeue/retry and pre-eligibility rejection/cancellation cases.

Negative schedule: H2-R4-A09, DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** same cohort snapshot and event stream produce the same denominator, attempts, progress and starvation outcome under the named policy revision and assumptions.

**Residual safe state:** fairness remains OWNER_UNKNOWN; no starvation-free or numeric fairness guarantee.

**Cross-role dependency:** H3 separately reviews liveness/fairness proof requirements. H1/O38 separately reviews whether telemetry/cohort outputs create observable privacy leakage.

**R5 text versus evidence:** **Mandatory R5 text change AND owner-approved cohort/event evidence.**

## 11. P2-05 — PeakReservation allocator-start guard

**Finding retained:** H2-R4-P2-05 / P2 / OPEN  
**H2 input anchors:** report lines 195–201; matrix §5.5. Upstream anchors recorded in those H2 inputs: §7.3 lines 413–428 and §11.2 lines 589–593.

### 11.1 Proposed R5 clause — PeakReservationV1

> Every compaction, generation build, cache expansion, hydration, WMA staging, host/device staging or other allocation contributing to a declared peak envelope MUST acquire an exact PeakReservationV1 before its first physical allocation. Each allocator entry point MUST atomically consume against the same owner-controlled reservation authority and dimension-specific residual.
>
> A child builder, callback, replay worker or device task MUST have an exact child reservation before it allocates. Parent cancellation MUST stop new child grants but MUST NOT release charges for a child that may still allocate, execute, callback or reconcile.
>
> Simultaneous builders MUST serialize or atomically partition the same applicable peak envelope so they cannot spend the same residual. Reservation insufficiency MUST deny/defer before allocation; allocate-then-account is prohibited.
>
> A reservation MUST bind the exact old/new generations, dirty block set, build/scratch/overlay needs, cache skin, WMA frontier/lineage, hydration/output, host/device staging and concurrent-builder identity, to the extent applicable. Every allocation MUST have one allocation identity and owner-issued release/settlement receipt.

### 11.2 Proposed fields

| Field | Meaning |
|---|---|
| `PeakReservationId` | Stable reservation identity |
| `OperationId` / `AttemptId` | Exact operation and builder attempt |
| `OldGeneration` / `NewGeneration` | Exact generation relation |
| `DirtySetDigest` | Exact dirty-block/change set |
| `BuilderId` / `ParentBuilderId` | Builder identity and parent/child relation |
| `DimensionId` / `UnitRef` | Resource dimension and owner-defined unit |
| `PeakBound` / `Reserved` / `Consumed` / `Residual` | Per-dimension reservation state; values UNKNOWN until approved |
| `AllocationId` | Exact physical/logical allocation identity |
| `ConcurrentBuilderSlot` | Owner-defined concurrency identity/limit |
| `ReservationFence` | Atomic admission/consume ordering position |
| `ReceiptRefs` | Grant, consume, allocation and release receipts |

### 11.3 State table

| State | Meaning | Allowed transition | Required evidence |
|---|---|---|---|
| `PLANNED` | Exact build/allocation plan exists | `RESERVATION_REQUESTED` | Generation/dirty-set/preimage bound |
| `RESERVATION_REQUESTED` | Owner evaluates peak envelope | `RESERVED` / `DENIED` | Owner grant or deny receipt |
| `RESERVED` | Per-dimension envelope held | `ALLOCATION_GATE_OPEN` | Atomic reservation revision/fence |
| `ALLOCATION_GATE_OPEN` | Allocation may consume only reserved residual | `CONSUMING` | CAS/owner-serialized consume before allocation |
| `CONSUMING` | Exact allocation identities created under reservation | `SETTLING` | Allocation receipts |
| `SETTLING` | Reconcile actual, retained, released and unknown charges | `SETTLED` / `RECONCILING` | Owner receipts and conservation |
| any | Reservation absent/insufficient | `DENIED` / `DEFERRED` | Must occur before allocation |
| any | Late child or callback arrives | Child reservation required | Parent residual/owner grant before allocation |
| any | Conflict or missing allocation receipt | `RECONCILING` / `QUARANTINED` | No timeout-based release |

### 11.4 Required invariants and evidence

- **PEAK-01:** No allocator entry point allocates without a prior exact reservation.
- **PEAK-02:** Reservation consume is atomic with respect to all concurrent builders for the shared envelope.
- **PEAK-03:** Each child/callback/replay/device allocation requires a child reservation before allocation.
- **PEAK-04:** Parent cancellation does not erase live child/late-callback charges.
- **PEAK-05:** Every allocation maps to one identity and one terminal release/retained receipt.
- **PEAK-06:** Peak overlap is evaluated independently per physical dimension and owner boundary.

Owner evidence: PeakReservation state contract; complete allocator/callback call-surface coverage; per-dimension reservation/allocation/release receipts; concurrency/child semantics; actual peak-overlap observations at physical boundaries where claimed.

Independent verification: compare all allocator paths to reservation-gate coverage; recompute reserved/consumed/residual balances; verify concurrent builders cannot double spend; inspect late callback and parent-cancel ordering; independently verify physical peak observations.

Negative schedules: H2-R4-A07, A08, A11 and A12, DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** every allocation path consumes a prior exact reservation; concurrent/child allocations cannot exceed owner-approved residual; every allocation is accounted exactly once; actual peak measurements are independently verified at the named physical boundary.

**Residual safe state:** insufficient or unknown reservation means deny/defer before allocation. No unreserved allocation, timeout-based release or unsupported peak-memory claim.

**Cross-role dependency:** H3 reviews reservation/admission/conservation ordering and generation pin/retirement. H1 separately reviews cache/deletion/privacy implications.

**R5 text versus evidence:** **Mandatory R5 text change AND owner/independent evidence.**

---

# Part C — Advisory measurement appendix

## 12. P3-01 — Versioned cohort measurement manifest

**Finding retained:** H2-R4-P3-01 / P3 / ADVISORY  
**H2 input anchors:** report lines 205–209; matrix §6.1. Upstream anchors recorded in those H2 inputs: §2.2 lines 96–104, §§11.3–11.4 lines 595–605 and §13 lines 743–750.

### 12.1 Proposed measurement appendix clause

> Before any performance/SLO claim is made, the measurement authority SHOULD publish a versioned cohort manifest binding workload inputs, request mix, concurrency distribution, hardware/topology, source/build/configuration fingerprints, cache/compaction/generation state, clock sources, measurement tools, run IDs and terminal outcome denominators.
>
> The cohort MUST include the declared treatment of completed, failed, denied, deferred, retried, cancelled and UNKNOWN work. Cold/warm cache and relevant compaction/pin states SHOULD be reported separately. Measurements MUST identify the clocks used for ingress-to-terminal and scheduled-to-terminal intervals, the sample sizes, uncertainty/confidence method and excluded records.
>
> Performance results MUST NOT imply a numeric SLO, capacity limit, fairness threshold or physical enforcement boundary unless the relevant owner has separately approved the metric, unit, cohort, limit and verifier. Observational results are not hard enforcement evidence.

### 12.2 Proposed manifest fields

| Field | Meaning |
|---|---|
| `ManifestId` / `ManifestRevision` | Stable versioned manifest |
| `WorkloadInputDigest` | Exact workload/input set |
| `RequestMix` / `ConcurrencyProfile` | Owner-declared cohort characteristics |
| `HardwareTopologyDigest` | Actual measured environment |
| `SourceBuildConfigDigest` | Exact build/toolchain/config provenance |
| `CacheCompactionState` | Cold/warm/dirty/pinned/compaction cohort state |
| `GenerationCut` | Exact source/generation scope |
| `ClockDomains` | Start/end and monotonic clock sources |
| `TerminalDenominators` | All declared terminal outcomes, including unknown/deferred/denied |
| `SampleCount` / `UncertaintyMethod` | Owner-approved sample/uncertainty description |
| `RunIds` / `RawEvidenceRefs` | Reproducible run and raw measurement references |
| `IndependentAnalysis` | Verifier/method/result |

No sample size, percentile target, confidence level, workload rate, CPU/RSS bound or fairness threshold is supplied by this proposal.

### 12.3 Evidence-only closure

This appendix normally does not require a new production state machine. It requires a versioned evidence protocol and independently reproducible analysis. R5 text changes are required only if an owner-approved measurement policy also changes an admission, resource, fairness or recovery contract.

**Negative schedule:** cohort definition changes mid-run or denied/deferred/unknown outcomes are omitted; DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** every performance claim is reproducible from a complete versioned cohort manifest with transparent terminal denominators, exact environment fingerprints and independent analysis. This does not close P1/P2 or authorize an SLO.

**Residual safe state:** no quantitative performance/SLO claim; P3 remains advisory.

**Cross-role dependency:** H1/O38 remains separate for observable or sensitive telemetry; H3 has no automatic formal closure from a measurement report.

**R5 text versus evidence:** **Evidence protocol/appendix change normally sufficient.** No production state-machine change by itself.

## 13. Consolidated transition/receipt/invariant register

| Finding | Proposed primary object/state | Linearization or decision point | Required receipt | Minimum invariant | R5 text change? |
|---|---|---|---|---|---|
| P1-01 | CacheHitUseGuardV1; INVALIDATION_FENCING → DRAINING → INVALIDATED | Atomic guard acquisition and owner invalidation fence | Guard acquire/release/abort; invalidation and drain receipts | No validate-then-use after invalidation completion | YES |
| P1-02 | EgressIntentV1; PERMIT_CONSUMED_TICKET_PENDING; EgressTicketV1 | Durable intent; owner consume; ticket durable; possible-escape fence before send | Permit consume, ticket, egress boundary, terminal effect receipts | Every crash cut has same-attempt durable state; unresolved means no send/retry/release | YES |
| P1-03 | ResourceDispositionVectorV1; TERMINAL_* / RECONCILING | Owner claim-slice settlement and derived aggregate | Per-slice disposition and charge/release receipts | Conservation per owner/dimension; RETAINED/UNKNOWN never erased | YES |
| P1-04 | CompletionFrontierAttestationV1 / PhysicalBoundaryAttestationV1 | Owner-defined O31 frontier and O32 physical enforcement point | Owner topology, unit, enforcement, measurement and terminal receipts | Logical estimates cannot be physical enforcement | YES + owner evidence |
| P2-01 | QUIESCED / DRAIN_RECONCILING / DRAINED | AdmissionFenceCommit; complete blocker census / DRAINED commit | Fence, blocker inventory, owner drain receipts | QUIESCED ≠ DRAINED; no unknown blockers at DRAINED | YES |
| P2-02 | WorkBudgetVectorV1 | Atomic per-dimension reservation/debit | Parent/child grant, debit and settlement receipts | Conservation per dimension; no unlike-unit scalar | YES |
| P2-03 | EXPIRED_UNRESOLVED / RENEWED_VALID | Owner expiry and fresh renewal fence | Expiry, consume, renewal and terminal receipts | Expired permit never revived by historical reconciliation | YES |
| P2-04 | FairnessCohortV1 | Eligibility frontier/cohort snapshot | Policy revision, cohort and event receipts | Frozen denominator; logical requests ≠ attempts | YES |
| P2-05 | PeakReservationV1 | Atomic consume-before-allocate gate | Reservation, allocation, child and release receipts | No allocation without prior exact reservation | YES |
| P3-01 | MeasurementCohortManifestV1 | Frozen manifest before measurement window | Manifest, raw runs and independent analysis | No claim without reproducible denominator/environment | Usually evidence appendix |

## 14. Evidence acceptance matrix — mandatory contract versus external evidence

| Finding | Mandatory R5 contract amendment | External owner evidence only / after amendment | Independent verifier |
|---|---|---|---|
| P1-01 | Guard type, current-token/ACL/deletion binding, use lifetime, invalidation fence, drain semantics | Actual cache authority identity, guard receipts, invalidation event order, pin/reader census | Reconstruct linearization and zero-blocker drain |
| P1-02 | Egress intent, same-attempt pending state or atomicity boundary, ticket-before-send, no-release rules | Permit/egress/provider/sink journals, crash recovery receipts, worker fencing | Reconstruct every crash cut and no-free-retry property |
| P1-03 | Claim-slice vector, dispositions, aggregate derivation, separate effect/resource status | Owner-local charge/retained/release receipts, exact ledger data | Recompute vector and per-dimension conservation |
| P1-04 | O31/O32 typed evidence records, boundary/units/status classes and non-substitution | Actual owners, topologies, hard limits, measurements, failure actions and freshness | Independent measurement and worker/topology coverage |
| P2-01 | Separate QUIESCED/DRAINED states, common normal/blocked drain predicate | Actual blocker inventories, owner drain receipts, restore prerequisites | Recompute complete blocker census |
| P2-02 | Typed vector schema, value classes, parent/child states and conservation rules | Owner-defined units/budgets and grant/debit/settlement records | Per-dimension conservation and attempt binding |
| P2-03 | Expired vs historical/renewed permit states and send guard | Provider expiry, renewal and terminal receipts | Verify no use after expiry and exact renewal |
| P2-04 | Eligibility predicate/frontier, immutable cohort, request/attempt/progress split | Owner-approved fairness policy, frozen cohorts and scheduler event data | Recompute denominator/liveness claims |
| P2-05 | Peak reservation schema, atomic allocation-start gate, child/concurrent builder rules | Owner allocator inventory, actual allocation receipts and physical peak observations | Gate coverage and peak/conservation reconciliation |
| P3-01 | Usually no state-machine change; specify evidence schema if adopted | Complete cohort manifest, raw runs, samples, uncertainty and repeated analysis | Independent reproducibility |

An external evidence-only row cannot compensate for missing contract semantics. A contract amendment cannot substitute for actual owner evidence. Both are required where the table says both.

## 15. Cross-role dependencies and ordering

This proposal is H2-only.

- **H1 dependency:** Cache authorization, ACL/deletion/copy-fence semantics, disclosure permit, sink/recipient trust, possible-escape security and O38 remain H1/project-owner scope. H2 state/resource language does not grant privacy/security approval.
- **H3 dependency:** Totality and consistency of state machines, crash-cut completeness, replay, generation/pin ordering, coordinator/resource conservation and fairness/liveness proofs require independent H3 review where assigned. H2 proposal text is not a formal proof.
- **Owner dependency:** The relevant actual owner must identify itself, its authority incarnation, its unit, boundary, evidence and receipt semantics. H2 cannot appoint owners or infer their limits.
- **H0 dependency:** H0 decides whether proposed clauses belong in an integrated R5 successor, whether owner evidence is sufficient and whether technical disposition changes. Report-quality acceptance is separate.

No H1/H3 finding ID or status is assigned here because those inputs are outside this task's allowed scope.

## 16. Required non-claims and no-go defaults

The following are explicit:

1. This is an R5 amendment proposal only, not an integrated R5 successor.
2. All clauses remain PROPOSED / DESIGN ONLY / NOT APPROVED / NOT FROZEN.
3. P0=0 / P1=4 / P2=5 / P3=1 are preserved; all P1/P2 findings remain OPEN and P3 remains advisory.
4. The source technical disposition remains MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN.
5. No owner, issuer, verifier, physical boundary, unit, numeric budget, CPU/RSS/P95 limit, throughput target, fairness weight, SLO or freshness period is invented.
6. OWNER_UNKNOWN, UNIT_UNKNOWN, LIMIT_UNKNOWN, BOUNDARY_UNKNOWN, NOT_APPROVED and NOT_MEASURED remain explicit until owner evidence exists.
7. Logical estimates do not prove physical enforcement. Pressure/observational telemetry does not prove hard caps. Unlike resource units are not summed.
8. All adversarial schedules and closure predicates are DESIGN ONLY / NOT RUN.
9. No H1 security/privacy/O38 verdict, H3 formal verdict, owner approval, implementation authorization or Gate 3 pass is issued.
10. Gate 3 remains NOT PASSED; Stage B remains NOT STARTED / NO-GO; disposable target remains NOT QUALIFIED; Stage C remains EXCLUDED.
11. No source/code/schema/DDL/SQL/DB/tests/proofs/model-check/build/benchmark/runtime/host/VM/network/restore/deploy/service/indexing work was performed.
12. No existing R4 report or R4 closure matrix was modified.

**Final proposal disposition:** submit for H0, owner, H1 and H3 review as candidate R5 resource/SRE clauses. No technical finding is closed and no implementation or adoption authority is granted.

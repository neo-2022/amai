# Graph Core / Memory-WMA R8 — additive correction successor B76

> B76 successor to B75. This additive Stage-A clarification incorporates H2's incremental B73 consistency/concurrency/SRE advisory as design constraints: distinguish reservation-held from allocation-in-flight and confirmed allocation; bind UNKNOWN recovery to exact operation phase and component identity; extend O32 with a mixed three-component crash/replay conservation schedule; define measurable retention/backpressure obligations without selecting numeric thresholds; and separate durable cleanup responsibility from reader protection pins. B75, B74 and B73 remain immutable. No new public state/schema/API, owner policy or implementation primitive is selected.


**Date:** 2026-12-16  
**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Parent workline:** TaskCtl `AMAI-20261111-8091f46a` (remains IN_PROGRESS; same H0 owner/session)  
**Supersedes for review:** B75 successor and the B74/B73/B72/B71B correction-proposal lineage only. It does not replace or edit canonical R8, R5, R6, R7, DOD R2, typed Graph R8, Report R3 or Crosswalk R2.

## 1. Purpose and exact source lineage

This successor carries forward the exact-text Stage-A lineage from H1 (security/privacy), H2 (consistency/concurrency/SRE) and H3 (formal correctness), plus H0's source crosswalk and implementation-boundary reconciliation. It adds the H3 formal corrections to the B73/B74 proposal chain; it is not a rewrite of the frozen parent artifacts.

| Source | Exact fingerprint supplied/verified by H0 | Use in this review |
|---|---|---|
| R5 `86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md` | SHA-256 `3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a`; 4,060 lines / 383,215 bytes | Prior architecture lineage |
| R6 `87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md` | SHA-256 `5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40`; 709 lines / 63,986 bytes | OperationBindingV1 and separate authority/effect semantics |
| R7 `88_GRAPH_CORE_MEMORY_WMA_CORRECTIVE_SUCCESSOR_R7_DRAFT_20261125.md` | SHA-256 `b26a559b17e065a63a381458fabe15bfdd4c1c674fb3b51724ed0c4cafd07d8f`; 659 lines / 59,394 bytes | OwnerDispositionV1 and CapacityAllocationStateV1 receipt boundaries |
| Canonical resource-attribution R8 base `89_GRAPH_CORE_MEMORY_WMA_RESOURCE_ATTRIBUTION_SUCCESSOR_R8_DRAFT_20261216.md` | SHA-256 `9ca9a7dc60a4dabad77abd070e104a78fbf585f25dcc6c8579fe3fe734ea7b6b`; 345 lines / 33,945 bytes | Immutable parent; unchanged |
| B71B correction delta `90_GRAPH_CORE_MEMORY_WMA_R8_FORMAL_CORRECTION_DELTA_20261216.md` | SHA-256 `b71b9db72e2fdd28cf340d25b48e50d22d8c7fc0b96c546d05f658e9f3bd0062`; 229 lines / 36,924 bytes | Exact text reviewed by H1/H2/H3; unchanged |
| B73 predecessor `92_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B73_20261216.md` | SHA-256 `97b88664072ff17cb7d3751ca0ff4c862d04809e5ae7149426a1187bfc20c700`; 243 LF / 32,633 bytes | Immutable technical predecessor; exact B73 content received formal Stage-A review |
| B74 predecessor `93_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B74_20261216.md` | SHA-256 `73113341bc394dc649035b9032b1c0c5276f66fcce2940ac8cfc36fb1eca4511`; 244 LF / 32,912 bytes | Immutable editorial successor; its §12 review-target correction is preserved |
| B75 predecessor `94_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B75_20261216.md` | SHA-256 `370ae234ab6f53a0b5ab33fbf913229939c2ce653d098a2c0012979053a69a6e`; 283 LF / 46,029 bytes | Immutable H3-corrected design predecessor; exact B75 text carried forward |

The prior-art crosswalk R2 D2 lines 201–386 remain blocked/quarantined and were not opened. No new source or interpretation is inferred from that material.

### 1.1 Review evidence and limits

- H3 integrated B73 formal Stage-A result: message `20834311-ca2c-4fc5-bb7c-4ed2c50f34fd`; verdict `ACCEPT-WITH-CORRECTIONS`. H3 verified the five exact H0-delivered segments concatenate to the full 32,590-character B73 source and independently recomputed the stated SHA-256. Two mandatory text corrections are incorporated below: exhaustive partial-release conservation (§2.1) and the R/F2 allowed-combination/transition-gate matrix (§2.3). This remains manual supplied-text reasoning only.
- H1 incremental security/privacy advisory: message `56f6e513-7a19-444a-82a4-e61fc6a42868`; based only on H0's summary of the B72→B73 delta. H1 explicitly did not read B73 or verify its file hash. Its points are challenge inputs/OWNER_POLICY questions, not exact-file findings or sign-off.
- H2 integrated B72 exact-text SRE/concurrency/accounting review: `39ebf321-2e60-4234-9451-17b40bd94493`; disposition `ACCEPT-WITH-ONE-MATERIAL-LOCAL-CONSISTENCY-CLARIFICATION`. This B73 resolves the identified LIVE-head exception ambiguity and adds the explicit private-allocation cleanup guardrail and pointer/charge terminology split.
- H2 incremental B73 consistency/concurrency/SRE advisory: message `10a1bfdf-e99e-4fe9-9fc0-cfebf2d80003`; disposition `ACCEPT-WITH-LOCAL-CLARIFICATIONS / ADVISORY ONLY`. Provenance is limited to H0's supplied B73 delta summary plus H2's exact prior B72 result; H2 did not receive/read B73 bytes or independently verify its SHA. Its five challenge areas (reservation-in-flight boundary, phase-specific UNKNOWN identity, mixed-vector replay schedule, bounded-retention/backpressure objective, and cleanup-responsibility versus reader-pin separation) are incorporated below only as H0-authored design clarifications, not as an H2 exact-file audit or sign-off.

- H1 exact-text B71B security/privacy review: message `24ad9c10-c1fc-41cb-a93e-b2f9823fe739`; bounded security addendum: `e7896110-dda2-422e-9b3a-357dbb8a42a8`; ArcSwap 1.9.5 source-level refinement: `62a874ff-2a93-4ff1-9bcd-86034dbcded9`.
- H2 exact-text B71B SRE/concurrency/recovery review: `577bc575-253f-447a-8dbc-ce837f2f81d1`; ArcSwap release correction: `9f0c1f4f-c72f-4a1c-9c8d-273ea22faa35`; integrated cross-review of H1 security addendum: `dd40445d-751c-4f55-89c2-2f336481b464`.
- H3 integrated formal Stage-A review of B71B, H1 additions and H0's R accounting/publication orthogonality challenge: `173fb2a7-2a9a-4de3-9d71-3641b0a0e68c`.
- These are supplied-text/mailbox reviews, not independent path hashes by the helpers, exact-source audits, formal proof runs, implementation reviews, TaskCtl child results, security sign-off or runtime qualification. H0 verified source fingerprints separately. H3's earlier reviews are hand-derived and no solver/Lean execution is claimed.

This file remains a design proposal. No owner policy, numeric resource unit, public schema/state/API, access-control rule, dependency, transaction pattern or implementation primitive is selected here.

## 2. Normative correction 1 — keep R accounting orthogonal to F2 publication knowledge

The R admission buckets describe the knowledge and disposition of an exact R-side physical allocation component and amount. They must be selected only from authoritative R-side reservation/allocation/free/refund evidence for that exact identity and amount.

F2 publication/reader-visibility knowledge is an independent proof dimension. A lost or ambiguous head-CAS acknowledgement must not retroactively make an independently confirmed R allocation unknown.

**Required wording:**

> For each exact allocation-component identity and amount, choose the R admission bucket solely from authoritative R-side reservation, allocation, physical-free and refund evidence. Track F2 publication/reader-visibility outcome independently. If the R allocation is confirmed and remains physically live but the head-CAS acknowledgement or publication outcome is unknown, the amount remains in R_live_occupancy; publication/visibility is UNKNOWN; the same candidate, ticket and relevant lifetime guards remain retained; readers do not dereference the candidate; and no cancellation, refund, capacity reuse or replacement ticket is permitted. R_outcome_unknown applies only when the R-side reservation/allocation/free/refund outcome for that exact identity and amount is itself ambiguous, or the physical amount cannot be authoritatively classified. A confirmed private allocation before publication is R_live_occupancy while remaining reader-invisible. A confirmed exact-boundary free moves only the proven amount to R_freed_pending_refund after the candidate/descriptor is unreachable and all applicable pins/guards have drained. A timeout or missing response is not evidence for any of these transitions.

This correction prevents F2 uncertainty from contaminating a known R liability while remaining fail-closed for both domains. It introduces no public lifecycle state and no new API.

### 2.1 Internal bucket map (per exact component and amount)

| R-side evidence | Reader/publication condition | Exactly one R admission bucket | Exit condition |
|---|---|---|---|
| Exact R reservation exists; authoritative evidence proves allocation affirmatively never began | Candidate private; no publication | `R_pre_reserved_not_resident` | Cancel only with same-operation proof that allocation, aliasing and residency never began |
| R reservation/allocation response is lost and R-side outcome itself cannot be classified | Candidate payload remains non-readable while the exact R allocation prerequisite required for exposure is UNKNOWN, even if a head observation appears to reference it | `R_outcome_unknown` | Reconcile the same R operation/incarnation/ticket; a current/prior head does not substitute for the missing exact R receipt; no replacement ticket, cancellation, refund or reuse on timeout |
| Allocation is affirmatively successful and candidate remains private/unpublished | Not visible; no reader dereference | `R_live_occupancy` | Keep exact candidate/cleanup owner guard. Non-publication alone never releases an affirmatively allocated component: prove descriptor/candidate unreachability, drain applicable guards, and obtain exact R-boundary physical-free evidence before moving the amount; only a proven never-began reservation may be cancelled without a physical-free receipt |
| Head CAS acknowledgement/outcome is unknown, but R allocation is independently confirmed live | Publication/visibility UNKNOWN; candidate is not readable | `R_live_occupancy` | Resolve the same operation-bound publication outcome; retain candidate/ticket/pin and do not cancel/refund/reuse |
| `PUBLISHED_PENDING_PROMOTION` after successful publication | Not dereferenceable/returnable; descriptor inspection only under a valid independent lifetime guard | `R_live_occupancy` | Retain publication pin and descriptor guard through LIVE promotion or authoritative non-readable recovery/retirement plus exact free proof |
| `LIVE` | Read allowed only under existing R6/GTEA authorization, scope and evidence checks | `R_live_occupancy` | Retirement fence first; logical detach alone does not release the amount |
| `RELEASING` / `RETIRING`, component known live | No new pins after retirement wins; existing readers/pins drain under existing lifetime authority | `R_live_occupancy` | Prove complete pin/reference drain and exact physical-free evidence |
| Physical-free operation itself is ambiguous for an exact amount | No new use; do not infer free from Drop or refcount | `R_outcome_unknown` for only the unclassifiable amount | Reconcile the same free operation, incarnation and component |
| Exact physical free is authoritatively proved at the R-measured boundary, descriptor is unreachable, and relevant guards are drained | Not resident/usable | `R_freed_pending_refund` | Reconcile same-ticket owner settlement and capacity-reuse authorities independently |
| Refund receipt is authoritatively pending | Free is already proved | `R_freed_pending_refund` | Wait for the same owner operation; do not add a second amount |
| Refund/terminal outcome itself is ambiguous | Free remains proved, but the R-side refund/reuse disposition is unknown | `R_outcome_unknown` for the affected admission amount only if the R authority truly cannot classify its terminal disposition; otherwise retain the known pending bucket | Reconcile the same refund/settlement operation and exact owner record |
| All relevant owner authorities have reached their own terminal states | No payload is resident or reader-usable | Only the exact subamount explicitly authorized by the R owner as global reusable credit leaves the admission-held terms and enters `A_R_reusable_authorized`; every other unsettled subamount remains held | Parent-local residual and global R reusable authority remain separate and must each be satisfied where both apply |

The partial-release equation is defined per exact physical component, allocation incarnation and owner-defined unit. Let `A_total` be the immutable original amount, `A_R_reusable_authorized` the exact subamount for which the existing R owner has explicitly authorized global reusable admission credit, and `A_held` the subamount not yet so authorized. Then:

`A_held = A_live + A_pre_reserved + A_freed_pending_refund + A_outcome_unknown`

`A_total = A_held + A_R_reusable_authorized`

The four held terms are mutually exclusive and exhaustive for the still-held amount; every subamount appears exactly once. `A_R_reusable_authorized` is an accounting partition for an existing R-owner decision, not a new public lifecycle state, generic boolean or inferred credit. A physical-free receipt alone does not move an amount into it. If parent-local capacity residual is also consumed, its `CapacityAllocationStateV1` authority must separately authorize that residual; global R reuse and parent residual are not interchangeable. Q liability closeout remains a separate policy dimension and is a prerequisite only if the existing owner policy explicitly makes it one.

Do not change units or add unlike measures: resident-byte observations, R_phys, R_hold, Q_current/Q_refund, parent residual and R_unavailable are not one scalar budget. The immutable amount and all partitions must use the same owner-defined physical component and unit.

### 2.2 Publication uncertainty is not a bucket

Publication/visibility can be UNKNOWN while R remains known-live. Conversely, an R reservation/free/refund operation can be unknown while the last authoritative F2 head is known. These are separate axes and require separate evidence and recovery.

The same candidate/ticket/operation identity must be retained until both axes are independently reconciled. A known-live R amount cannot be moved to R_outcome_unknown merely because the F2 response was lost. A known F2 publication cannot be used to claim R physical free or refund.

### 2.3 Two-axis allowed-combination and transition-gate matrix

The following matrix is a design constraint for the existing R and F2 authority domains. It does not add a combined state machine or a new coordinator. “F2 current” means the authoritative current head/descriptor lineage has been revalidated; a historical commit receipt alone does not make a superseded candidate current.

| R-side knowledge/bucket | F2 publication/visibility knowledge | Permitted interpretation | Exposure / transition gate |
|---|---|---|---|
| `R_pre_reserved_not_resident` | Proven not published; same-operation allocation/aliasing/residency never began | Exact reservation exists but no payload allocation began | Candidate remains private and non-readable. Cancel only with same-operation proof that allocation, aliasing and residency never began; otherwise retain the amount. |
| `R_outcome_unknown` | Any F2 observation, including a head that appears to reference the candidate or a historical commit | R allocation/free/refund prerequisite is not classifiable | Payload and candidate metadata remain non-readable/non-disclosive. Reconcile the same R operation/incarnation/ticket. F2 head state cannot discharge R uncertainty; no cancel, refund, replacement or reuse. |
| `R_live_occupancy` | F2 not published / private | Allocation is known live; no publication is established | Retain candidate/ticket and cleanup-owner obligation; no reader dereference. Leave this bucket only through an authorized publication path or the exact abort/unreachability/guard-drain/physical-free path. |
| `R_live_occupancy` | F2 publication outcome UNKNOWN, including a possibly committed CAS with lost acknowledgement | Physical R allocation is known live; current visibility is not known | Payload remains non-readable. Reconcile the same operation-bound CAS outcome/history; retain candidate/ticket/pins/guards. No cancellation, refund or reuse. |
| `R_live_occupancy` | F2 proves current `LIVE` publication | Payload is physically live and current under the authoritative F2 lineage | Read only through existing R6/GTEA principal, scope and evidence authorization. Q may gate LIVE promotion only where existing policy requires it; Q never grants or independently denies a read after LIVE. |
| `R_live_occupancy` | F2 proves committed-then-superseded or retirement has won | Historical publication is proved, but candidate is not the current readable head | Do not treat it as current/readable. Retain the amount until the exact candidate/descriptor is unreachable, applicable guards drain and the R-measured physical-free boundary is proved. |
| `R_freed_pending_refund` | F2 proves candidate was never committed or is no longer reachable through authoritative retirement/unreachability evidence | Physical free is proved; same-ticket owner settlement/reuse is not terminal | No payload exposure and no new allocation from this amount. Obtain the same-ticket R/OwnerDisposition/CapacityAllocation terminal evidence independently; retain this bucket while required settlement remains pending. |
| `A_R_reusable_authorized` | F2 candidate is not reachable/current; prior generation is retired or proven never published | Existing R owner has explicitly returned the exact amount to global reusable admission credit | This permits only the existing R admission authority to reuse that amount. It does not publish a payload, grant read access, prove parent residual, or settle Q. Satisfy parent-local capacity authority separately where that limit applies. |

**Forbidden combinations and non-substitution:** `R_outcome_unknown` never permits exposure, regardless of a positive/current-looking F2 head. An `R_pre_reserved_not_resident` assertion that allocation never began cannot coexist with an authoritative F2 publication that references the same candidate; reconcile the conflicting histories and retain UNKNOWN rather than cancel or expose. An F2 committed/superseded history never proves physical free. `R_freed_pending_refund` cannot coexist with an authoritative current head that still makes the same allocation reachable; such evidence is a conflict/UNKNOWN requiring reconciliation. Exact physical free plus guard drain does not itself prove OwnerDisposition settlement, parent residual release or global R reusable credit. No receipt from one authority substitutes for another.

**Transition gates:** (1) payload exposure requires known-live R allocation, authoritative current F2 publication/descriptor eligibility, and the existing R6/GTEA principal/scope/evidence authorization; any Q readiness requirement is limited to pre-LIVE promotion if selected by existing policy. (2) entry to `R_freed_pending_refund` requires authoritative F2 non-reachability/never-commit evidence, candidate/descriptor unreachability across applicable references, guard drain, and exact R-measured physical-free receipt for the same operation/incarnation/component/amount. (3) entry to `A_R_reusable_authorized` requires the existing R owner’s explicit terminal reusable-credit decision for that exact amount; parent residual and Q closeout remain separate decisions where applicable. If an existing authority cannot prove a gate, retain UNKNOWN/held capacity; do not infer a transition.

### 2.4 Reservation-held versus allocation-in-flight; phase-bound UNKNOWN recovery

The reservation/acquisition boundary, allocation dispatch boundary and affirmative allocation result are distinct evidence points. Do not infer one from another:

- If an exact R reservation is durably acquired and the allocation request has not been dispatched, retain the existing reservation-held representation (`R_pre_reserved_not_resident` where its existing owner contract applies). This is not proof that allocation never began unless the same-operation evidence positively establishes that fact.
- Once allocation may have been dispatched or begun, but no authoritative terminal allocation result is available, retain the exact affected amount as `R_outcome_unknown` with recovery metadata identifying phase `allocation-in-flight` (or the precise existing owner-defined phase). Do not relabel it as affirmatively live, and do not treat it as reservation-never-began. Keep the same reservation/allocation operation, incarnation, ticket and component binding; no cancellation, refund, replacement ticket or reuse follows from timeout or missing response.
- Only an affirmative same-operation allocation-success result moves the exact component/amount to `R_live_occupancy`.
- Only an affirmative same-operation no-effect result proving allocation, aliasing and residency never began may use the existing never-began cancellation path. If the applicable R authority has an existing reservation/in-flight substate, use that existing contract; do not create a new state. If it does not, preserve `R_outcome_unknown` with phase metadata until the same operation is reconciled.

`R_outcome_unknown` is not a phase-free recovery key. Preserve which exact R operation and phase is unknown (reservation, allocation dispatch/allocation, physical free, or refund), together with the authority/issuer namespace where existing evidence provides it, allocation incarnation, ticket, physical component/subamount and owner-defined amount/unit. A later receipt can resolve only that same operation/phase/incarnation/component/amount. An allocation-unknown receipt cannot be reinterpreted as a free-unknown or refund-unknown result. If the existing authority cannot bind the phase and exact affected subamount, leave it UNKNOWN/held and do not invent fields or a new public schema.

This phase metadata is internal recovery identity, not a new public lifecycle state or permission. A head/descriptor observation still cannot prove an R allocation result or authorize payload exposure while the exact R prerequisite remains UNKNOWN.

## 3. Normative correction 2 — private allocation before publication

The former B71B table omitted the phase where payload allocation has affirmatively succeeded but the candidate has not yet been published. The row is added above as:

- exact covered allocation exists and is known;
- it is still private and reader-invisible;
- its exact component/amount is charged to R_live_occupancy;
- candidate/cleanup owner guard remains held;
- allocator ownership is distinct from observed resident payload bytes and from R_phys;
- publication has not yet linearized and no read permission is implied.

This closes the accounting gap between successful allocation and head CAS without introducing a public lifecycle state. Allocation ownership/accounting at the R-selected boundary does not by itself prove a particular OS RSS/page-residency amount. The measured units and conversion remain owner-defined.

During cleanup, a known-live amount stays R_live_occupancy until exact physical-free proof. If destruction itself becomes ambiguous, only the affected amount moves to R_outcome_unknown. No unrelated sibling component changes bucket.

The “cleanup owner guard” is the logical, identity-bound obligation to finish or reconcile cleanup; it must not be interpreted as permission to hold a global allocator mutex or blocking lock while waiting for an external receipt, owner decision or recovery response. The obligation must remain bound to the existing identities that distinguish the authenticated beneficiary/tenant (where existing attribution establishes one), storage owner, R reservation/operation, allocation incarnation, candidate/descriptor, physical component and amount. If an existing authority cannot demonstrate a required identity dimension, keep the affected state UNKNOWN rather than infer identity or invent a new field/schema. Unreachability must account for all applicable live-reference sources—including pending publication records/in-flight operations, strong/weak handles, reader pins, caches, queues, async callbacks and R-side registrations—before physical free is claimed. Its concrete implementation and the full reference inventory remain UNKNOWN until source/owner evidence establishes them. A numeric address is never the guard identity.

### 3.1 Cleanup responsibility is not a reader protection pin

The retained cleanup-owner guard/obligation is a durable responsibility record identifying who must complete and reconcile cleanup; it is not a reader pin and is not included in the reader-guard-drain predicate. The sequence remains: prevent new protection after retirement wins; prove the candidate/descriptor is unreachable; drain every applicable pre-existing reader/lifetime guard; then perform or confirm the exact R-measured physical free; close the cleanup-responsibility record only after the matching free evidence is accepted. Do not hold an allocator lock or reader pin across remote/owner-authority reconciliation. If an existing implementation uses a token for cleanup ownership, that token must remain distinct from reader protection tokens and must not itself block the drain it is responsible for completing. No new guard type, schema or API is selected by this wording.

## 4. Normative correction 3 — committed-then-superseded head CAS

A successful head CAS may be acknowledged late or not at all. A subsequent valid publication may supersede that head before the original operation is recovered:

1. Operation A's CAS commits its candidate as the head.
2. A's acknowledgement is lost.
3. Operation B validly publishes a newer head and supersedes A.
4. A's recovery reads only the current head; it no longer contains A.

**Absence from the current head is not proof that A's CAS never committed.** Current-head read/revalidation is necessary for current-state decisions, but it does not establish historical CAS outcome if later head transitions are possible.

**Required wording:**

> Recovery of an ambiguous head-CAS result must use an existing authoritative, operation-bound publication result or immutable head-transition receipt/history capable of distinguishing “the CAS never committed” from “the CAS committed and was later superseded”. The evidence must bind at least the same existing logical operation identity/generation, exact candidate identity, exact publication attempt and the relevant prior/new head revisions or equivalent authoritative transition lineage. Re-reading the current head is a current-state revalidation only; absence of the candidate from that head is not historical proof of CAS failure. R6 OperationBindingV1 supplies immutable operation context/correlation, not a terminal head-CAS receipt. R7 OwnerDispositionV1 and CapacityAllocationStateV1 receipts do not by themselves prove head publication history.

If the existing authority cannot provide this historical distinction, publication outcome remains UNKNOWN. Retain the exact candidate/ticket/guards; block cancellation, refund, replacement ticket and reuse. Do not create a new public history schema or pretend that OperationBindingV1 is itself the missing receipt. Whether a suitable existing operation-bound publication history is available remains UNKNOWN until a lawful source/authority mapping proves it.

### 4.1 Deterministic O32 superseded-CAS schedule

- Pin exact head H0 and prepare candidate A under operation A / allocation incarnation A / ticket T_A.
- Barrier 1: allow A's head CAS to commit, but suppress/drop its acknowledgement before the caller observes it.
- Barrier 2: allow a separate valid operation B to publish successor head H2, superseding A.
- Barrier 3: restart/re-enter recovery for A and return current head H2, which does not contain A.
- Oracle: current-head absence alone must not classify A as a CAS loser or authorize cleanup. If existing authoritative operation-bound history proves A committed, route A through the correct retirement/visibility path. If no such history exists, assert publication UNKNOWN, retain exact T_A and guards, keep capacity unavailable and reject cancel/refund/reuse/replacement.
- Negative control: an authoritative same-operation stale-CAS receipt that proves A never committed may enter the fenced losing-candidate abort path, but only after its R allocation/alias/free obligations are separately proven.

No new oracle ID is introduced; this is an extension to existing O32.

## 5. Four-way R7 receipt/authority crosswalk — no substitution

R7 intentionally exposes separate authority domains. The four decisions below must remain separate, even when they are correlated to one operation.

| Decision | Only acceptable authority/evidence class | Exact binding | It does not prove |
|---|---|---|---|
| (a) Graph physical free at the R-measured boundary | Existing owner of the actual allocator/pool/resource boundary measured by R | Exact allocation incarnation, existing R ticket, physical component and amount, owner-defined R unit/boundary; affirmative proof that the component is unreachable and applicable pins/guards have drained | OwnerDisposition charge settlement; parent CapacityAllocation residual reuse; Q liability release |
| (b) Owner charge settlement | Existing `OwnerDispositionV1` authority | Exact allocation ID/incarnation, original/outstanding amount, ResourceDimension unit/quantum, full issuer receipt, monotonic ownerSequence; RELEASED only under R7's full-settlement rule | Physical free; CapacityAllocation parent residual; Q E/V transition |
| (c) Parent capacity residual reuse | Existing `CapacityAllocationStateV1` authority, specifically RELEASE_PENDING → RELEASED | Exact allocation ID/incarnation/full amount and terminal owner receipt; parent/version conservation; residual returned exactly once | Graph physical free; OwnerDisposition settlement; Q liability release |
| (d) Beneficiary-liability release | Existing trusted beneficiary-attribution provenance and Q authority | Whole Q vector, consistent/non-reused E/V, exact existing R6 OperationBinding identity/generation and its idempotency/replay semantics | Physical free; OwnerDisposition settlement; CapacityAllocation residual; read authorization |

**No-substitution rule:** a receipt from one row cannot advance another row. Receipts cannot replay across allocation incarnation, physical component, amount, ResourceDimension/unit/quantum, lifecycle class or Q E/V. Do not create an artificial “global receipt” that makes separate authorities appear transactional.

Parent-local CapacityAllocation residual and global R reusable admission credit must also remain distinct. A CapacityAllocation RELEASED transition may authorize a parent-local residual change; global R_reusable credit is granted only by the existing R owner authority/policy. Where a caller consumes both limits, both authorities must be satisfied. Neither is represented by a generic boolean or by the other authority's receipt.

### 5.1 R6 binding boundary

R6 `OperationBindingV1` is an immutable operation context/correlation binding. It is not a mutable terminal receipt, does not prove any owner authority committed, and does not create cross-domain ACID/2PC semantics. It may correlate recovery of the same logical operation/generation, but every authority must supply its own authoritative result/receipt.

### 5.2 Current evidence boundary

R7's supplied field vocabulary supports owner settlement and capacity conservation, but the exact existing issuer for Graph payload physical free at the R-measured allocator/pool boundary remains UNKNOWN. No source evidence currently demonstrates a durable operation-bound Graph head-transition receipt capable of proving a committed-then-superseded CAS. Those gaps must remain UNKNOWN until exact existing authorities and fields are demonstrated; no fields, APIs, schema or public states are invented here.

### 5.3 Phase-bound operation identity and non-substitution

Where the existing R6/R7 authorities expose the corresponding identity, every reservation/allocation/free/refund reconciliation must remain bound to the exact authority/issuer namespace, immutable operation or idempotency identity, operation phase, allocation ID and incarnation, physical component/subamount, ResourceDimension and unit quantum, R ticket, and parent/capacity scope. Reader-protection identity (descriptor identity, generation/incarnation, pointer reference class and guard token) remains a separate lifetime domain; it cannot be inferred from, or substituted for, the economic allocation/beneficiary identity (owner, ticket, component, amount and unit). A terminal receipt must match the exact same tuple and permitted monotonic phase transition. If any required identity dimension is absent from the existing authority, the transition remains UNKNOWN; do not add a speculative field, token, global receipt or schema to make it appear complete.

## 6. Q is accounting, not authorization

Q_t remains a beneficiary-liability/accounting projection only. Trusted beneficiary-attribution provenance determines the B mapping; do not overload “trusted B” with H2 Option B (shared/system pool). Use the phrase **trusted beneficiary-attribution provenance/source**.

A Q commit or Q readiness prerequisite, where required before LIVE promotion, is an accounting-integrity/promotion-readiness condition only. It must not grant, broaden, replace or independently deny R6/GTEA read authorization. Existing R6/GTEA principal, scope and access checks remain the only read-authorization authority.

A separate Q authority may hold publication readiness closed until its required E/V result is known; this is not a new ACL or read-denial channel. Q E/V release remains separate from physical free, OwnerDisposition settlement, CapacityAllocation parent residual and global R reusable credit.

H2 owner-policy options A/B/C/D remain unselected. No single accountable owner, shared/system pool, virtual-share vector, or cross-tenant attach prohibition is selected by this correction.

## 7. O38 caller-visible and operational sink inventory

O38 must assess two distinct surfaces and report them separately.

### 7.1 Caller-visible surfaces

Include API response/status, admission category, error class/subcode/text/detail, Retry-After, response shape, receipt/cursor/witness metadata, retry cadence and timing. A fixed-admission exact-content comparison and admission/resource side-effect comparison remain separate planes. Admission variation is an observable side channel; no zero-leakage, constant-time, differential-privacy, fairness or epsilon claim is inferred.

### 7.2 Operator-only / operational sinks

Include logs, traces, metrics, crash dumps, test artifacts, support exports, debug output and any export/diagnostic path. Inspect for raw descriptor, ticket, allocation, operation and Q identifiers, foreign-beneficiary identity, cross-beneficiary correlation, exact occupancy and refund/settlement state.

“Operator-only” is not inherently safe. Every sink keeps its existing authority, access and retention rules. Caller-visible and operational observations must be classified separately; hiding an identifier from the public API does not prove it is absent from logs/traces/crash/support surfaces. O38 remains diagnostic until OWNER_POLICY selects permissible observables, timing, metadata granularity and retention; no numeric leakage threshold is introduced here.

### 7.3 Additional O38 sink classes to inspect

The following are candidate inspection surfaces, not assertions that every surface exists in the current implementation and not new retention/access policy: persistent DB rows and append-only event journals; transactional outbox/inbox and message spools; snapshots, backups and replicas; in-memory caches, disk spill and temporary files; swap/hibernation images; profiles, heap dumps, panic reports and core files; alerts, dashboard exemplars and exporter labels; CI, test and benchmark artifacts; bug trackers, ticket attachments, screenshots and recordings; email, webhook and incident integrations; admin/debug APIs; and downstream observability vendors or retained exports. The review must identify which sinks actually exist before making a completeness claim.

Before cross-beneficiary or shared-operator use, distinguish a tenant-scoped safe operational projection from privileged raw evidence. Consider whether raw stable IDs, foreign-beneficiary identity, high-cardinality metric labels or correlated occupancy/timing permit cross-tenant inference. Pseudonymization is not anonymization. No HMAC scheme, tenant registry, metric bucketing, access policy, retention period, DP or constant-time property is selected here; these remain threat-model/OWNER_POLICY questions.

## 8. O32 extension — required adversarial schedules

All cases below extend existing O32; no new oracle IDs are added. They are proposed deterministic schedules, not executed tests.

1. **Confirmed private allocation before publication:** reserve exact R ticket; affirmatively complete candidate allocation; pause before publication. Assert R_live_occupancy, reader-invisible, candidate cleanup owner guard retained. Re-enter recovery and prove no cancel/refund/reuse until exact abort/unreachable/free evidence.
2. **F2 CAS acknowledgement loss with known-live R:** confirm R allocation; permit head CAS to possibly commit; drop acknowledgement. Assert R remains R_live_occupancy, publication visibility UNKNOWN, same candidate/ticket/pin retained, no premature cancel/free/refund/replacement.
3. **Committed then superseded CAS:** A commits but loses ACK; B publishes a later head; A recovery observes head without A. Current-head absence is not CAS-loss proof; use existing operation-bound history or retain UNKNOWN.
4. **R reservation response loss:** independently lose R reservation/allocation acknowledgement. Only the exact affected amount becomes R_outcome_unknown; no duplicate ticket/operation is minted.
5. **R physical-free receipt loss:** inject ambiguity at the exact allocator/pool free boundary. Keep the affected amount unavailable/unknown until exact free receipt; once proved, move only that amount to R_freed_pending_refund after descriptor/pin/guard drain. Sibling components retain their own buckets.
6. **R refund receipt loss:** distinguish authoritatively known-pending refund from genuinely unknown terminal outcome. Both remain unavailable; no reuse until existing owner-authorized terminal receipt and CapacityAllocation evidence are independently satisfied.
7. **Four-way receipt non-substitution:** independently drop/duplicate/stale/replay each of (a)–(d). Wrong incarnation, component/amount, unit, lifecycle class or E/V must be rejected/no-op; no receipt advances a different authority.
8. **Crash after pre-CAS pin:** acquire publication pin, crash before head CAS. Candidate remains private/non-readable. Recovery must prove same-operation non-publication. If allocation affirmatively completed, retain its R_live_occupancy amount and ticket until the candidate/descriptor is proven unreachable, applicable guards have drained, and exact R-boundary physical-free evidence is obtained; non-publication alone does not release an allocated component. Only the reservation-never-began branch may cancel without a physical-free receipt. Any allocation/alias outcome still UNKNOWN remains unavailable.
9. **Descriptor pointer-load / guard acquisition / last-guard release / reclaim:** pause reader after initial pointer observation; let final old guard release and retirement/reclaim race; resume reader. Protection must be acquired by the existing race-free protocol before any descriptor dereference, including state inspection. If reclaim wins, fail/retry without dereference; if guard wins, reclamation waits that exact guard. Equal numeric addresses do not establish identity.
10. **Reference-class and provisional-protection-owner collisions (ArcSwap prior-art comparator only):** same/reused allocation address with different strong/weak pointer reference classes must not cross-use a reference counter or protected pointer; provisional protection acquired by storage owner A cannot be paid/reinterpreted by storage owner B; confirmation transfers protection to the exact non-reused allocation incarnation once. Pointer reference class is a lifetime/type/provenance dimension, not an economic charge or beneficiary class. Any OwnerDisposition, CapacityAllocation or Q settlement remains independently bound to its exact allocation identity and R7 authority.
11. **Pointer provenance revalidation:** pause between pointer observation and guard confirmation; retire/free/reuse address; reader must use the revalidated protected reference or fail/retry, never dereference the original raw pointer because address matches.
12. **Generation wrap/quiescence:** use a reduced-width generation in a synthetic schedule; force reader/writer/helper overlap. A slot/generation cannot be reused until every writer/guard/cleanup/recovery operation that could have observed the old value is proven quiescent. Width alone is not the wrap policy.
13. **Cross-domain lost response and crash boundary:** inject response loss after an effect and process crash before/after it for F1/F2/R/Q/head/promotion/free/refund. Recover same operation identity and per-authority receipts; no duplicate ticket/refund; unknown keeps payload/capacity closed; point reads are not a global snapshot.
14. **Mixed-component allocation, partial release and replay conservation:** create three independently identified subamounts under one parent allocation: component A has affirmative allocation success; component B has an allocation request that may have taken effect but whose response is lost, so only B's exact amount is `R_outcome_unknown` at phase `allocation`; component C has an acquired reservation plus affirmative same-operation evidence that allocation/aliasing/residency never began. Complete A's candidate/descriptor unreachability, reader-guard drain and exact R-boundary physical-free receipt, then crash before B is reconciled. On replay, A alone may advance through its same-ticket OwnerDisposition/CapacityAllocation/global-R settlement gates (with duplicate/reordered receipt deliveries remaining idempotent); B must remain phase-specific UNKNOWN with no replacement ticket/refund/reuse; C may cancel only using its positive never-began proof. Inject a second crash between A's physical-free, OwnerDisposition and CapacityAllocation terminal receipts. Oracle: no aggregate settlement is inferred from one sibling; no receipt crosses component/incarnation/phase/unit; each component remains in exactly one held or explicitly reusable partition and `A_total = A_held + A_R_reusable_authorized` remains true at every crash/replay boundary. Parent residual, global R reuse and Q E/V remain independently reconciled.

The ArcSwap cases are comparator-derived falsification schedules only; they do not imply ArcSwap is selected or implemented. Provenance clarification: the in-process `RwLock<Arc<GraphGeneration>>` statement refers only to the isolated Stage-A R3 candidate file `/home/art/.devspace/worktrees/agent-memory-index-50f26b9b/src/graph_core_mvp_r3.rs`, exact file SHA-256 `8d9311447574d52401831cbdb38977af0cf9d25c96667fafff5c6b672fcee445` (where `DeltaOverlay`, `GraphGeneration` and the `RwLock<Arc<GraphGeneration>>` head are present). It does **not** describe the canonical product HEAD `50ef0d7cb012921f4440a651682d08869f03c1b1`: that tracked source tree contains no `src/graph_core_mvp_r3.rs`, no `crates/` Graph Core crate, and no tracked `GraphGeneration`/segmented CSR runtime. The isolated candidate remains an unmerged, separately isolated design/source candidate; its prior host-side test/benchmark observations are not admissible Stage-B/VM evidence. No current-product implementation or runtime claim is made by this provenance note.

Pointer-reference class, provisional storage-protection ownership, allocation incarnation and economic beneficiary/charge class are separate dimensions; none can be inferred from equality of numeric addresses or from another dimension's receipt.

## 9. Cross-domain recovery contract

F1, F2, R, allocation ownership, Q attribution, head publication, promotion, physical free and refund are distinct authority domains. Do not imply one transaction or one linearization point unless the existing implementation demonstrably has one.

For every irreversible boundary:
- reconcile the same existing logical operation/generation;
- bind the exact candidate, allocation incarnation, ticket, component/amount, branch/head precondition and Q E/V where applicable;
- obtain that authority's authoritative commit/abort/UNKNOWN outcome and receipt;
- revalidate that authority's source version before any compensating write;
- never infer rollback from timeout, absent response or a non-authoritative projection;
- never mint a replacement operation/ticket or replay a completed effect to compensate for a missing acknowledgement;
- while an authority outcome required for payload exposure is UNKNOWN, keep payload not exposed and capacity unavailable;
- keep compensation/retirement/free/refund as distinct fenced transitions.

An existing operation trace is recovery correlation, not an invented coordinator, transaction, schema or receipt. If existing R6/R7 authorities cannot establish an identity/receipt/fence required for a transition, status remains UNKNOWN and adoption is blocked.

### 9.1 Transaction-pattern comparison boundary

Local ACID applies only to actual participants of one local transaction. An existing transactional outbox can close only its local database-to-event dual-write gap; consumers still need deduplication and idempotent effects. A Saga is a recoverable sequence of local steps, not cross-service atomicity. XA/2PC applies only if every participant and a durable coordinator actually support it. None is selected or presumed for an allocator, graph head or Q authority. Do not choose a pattern/order without a source-grounded inventory of actual participants and existing R6/R7 authorities.

## 10. ArcSwap / Epoch prior-art — comparator only

The upstream ArcSwap changelog reports a 1.9.4 fix for strong/weak pointer reference-class use-after-free across instances and a 1.9.5 fix for cross-instance type confusion when a freed address is reused. H1's tagged-source review further identifies provisional storage-owner binding, confirmation/revalidation of the protected pointer, and quiescence before generation-slot reuse. Crossbeam Epoch's deferred callback safety after unpin is not a bounded destructor deadline and is not proof that a physical allocator/pool returned capacity or an R7 owner receipt exists.

These are prior-art and optional regression comparator lessons only. No ArcSwap/Crossbeam dependency, reader primitive, writer protocol or reclamation scheme is selected. The actual Amai implementation and owner receipt semantics must be proven independently.

## 11. Owner-policy and evidence ledger

The following remain OWNER_POLICY or UNKNOWN and are deliberately unselected:

- exact R physical measurement boundary, unit/quantum and allocator/pool issuer that proves physical free;
- exact mapping from each R8 internal transition to existing R7 OwnerDisposition and CapacityAllocation receipts;
- whether existing CapacityAllocation parent residual and global R_reusable are one authority or require distinct independent authorization; do not assume equivalence;
- whether Q liability release is a prerequisite to physical capacity reuse or a separate accounting closeout;
- H2 option A/B/C/D choice and all associated policy parameters;
- permissible O38 caller/operator observables, timing, metadata granularity and retention;
- concrete race-free descriptor guard/reclamation primitive and its measured retention/backpressure behaviour;
- whether repeated or adversarially induced unresolved `R_outcome_unknown` / `R_live_occupancy` can consume shared capacity, reservation slots or progress resources across beneficiaries; existing per-beneficiary/global quota boundaries, pending-operation retention and admission backpressure remain UNKNOWN. No numeric cap, tenant registry or new quota schema is selected;
- per-resource/per-dimension retention evidence and owner policy for pending candidate capacity: bytes/units and counts in private `R_live_occupancy`; bytes/units and counts by phase in `R_outcome_unknown`; oldest and p95/p99 age of private candidates and outstanding reader guards; cleanup-to-unreachable, reader-guard-drain and physical-free-receipt latency; and a defined owner-policy high-watermark/maximum-retention objective with alert/escalation plus admission backpressure or reservation shedding for the affected budget. Metrics must preserve exact units and distinguish private-known-live from phase-specific-unknown. Numeric thresholds, fairness guarantees, tenant quota design and expiry policy remain OWNER_POLICY; no timeout may turn a retained amount into free/refunded/reusable capacity. If required observations or owner limits do not exist, record the liveness/capacity bound as UNKNOWN and do not claim bounded retention.
- durable operation-bound head publication history capable of distinguishing never-committed from committed-then-superseded CAS.

No numeric budget, resource cap, fairness promise, DP/epsilon, constant-time guarantee, tenant registry, ACL change or public API/schema/state is added.

## 12. Disposition and gates

**Disposition:** `PROPOSED ADDITIVE CORRECTION SUCCESSOR / STAGE-A DESIGN ONLY / NOT ADOPTED / NOT FROZEN / TESTS NOT RUN / NO GO`. B76 carries forward B75's two H3 formal corrections and adds H0-authored clarifications prompted by H2's supplied-summary advisory: reservation-held versus allocation-in-flight; phase-bound UNKNOWN identity; explicit cleanup-responsibility/reader-pin separation; a three-component crash/replay conservation schedule; and measurable retention/backpressure evidence obligations without numeric thresholds. These remain design-only; no owner authority, numeric budget, public state/schema/API, implementation primitive or read-side policy is selected.

B76 carries forward B75 conservation/two-axis corrections and clarifies the SRE recovery/liveness boundaries. It does **not** close the evidence dependencies in §11: no durable existing R6/R7 operation-bound head history or exact Graph allocator physical-free issuer is demonstrated; exact R7 receipt issuers, parent/global reuse authority, Q closeout policy, descriptor protection/reclamation primitive, actual per-beneficiary/global quotas and the configured retention/backpressure limits remain UNKNOWN/OWNER_POLICY. The R3 source provenance note identifies an isolated candidate only; it is not proof of canonical integration, executable correctness or qualification.

No source, schema, DB, build, solver, tests, VM, host, runtime, service or deployment operation was performed. No product dependency was added. No frozen parent or B71B file was changed. H1 #6293/#465, H2 #41/#322/seven protected records, H3 #332/#331/#328 and Crosswalk R2 D2 201–386 remain untouched and under their existing BLOCKED/QUARANTINED/NO-RESUME rules. Gate 3 remains NO-GO; Stage B is not accepted/qualified; POC-1 remains PRE-EXECUTION HOLD / NOT QUALIFIED; Stage C remains excluded.

### Review record

- H1 security/privacy critique and addendum: supplied-text Stage-A input; not file audit/sign-off.
- H2 consistency/concurrency/SRE critique and integrated H1 cross-review: supplied-text Stage-A input; not source audit/sign-off.
- H2 incremental B73 SRE/concurrency advisory `10a1bfdf-e99e-4fe9-9fc0-cfebf2d80003`: summary-derived challenge input only; not a B73 exact-file review, not a B76 review and not implementation/SRE sign-off. H0 independently authored and checked the B76 clarifications; the advisory did not change H2 #41 custody or TaskCtl state.
- H3 integrated formal review of B73: message `20834311-ca2c-4fc5-bb7c-4ed2c50f34fd`, `ACCEPT-WITH-CORRECTIONS`, supplied-text/manual Stage-A input; no solver/formal proof or tests run. The two mandatory corrections are incorporated in B75 as design text, not accepted as implementation evidence.
- H1 incremental security/privacy advisory: message `56f6e513-7a19-444a-82a4-e61fc6a42868`, based only on H0’s description, not an independent B73 file/SHA audit or security sign-off; its sink/tenant/ABA questions are retained as challenge inputs and OWNER_POLICY gaps.
- H0 adjudication: accept H3’s two formal corrections as requirements for this B75 proposal; retain all owner/evidence dependencies and release gates. H2’s requested B72→B73 SRE advisory was still queued at authoring time and is not represented as received or accepted.

**Next review:** exact-text cross-review of this B76 fingerprint by H1/H2/H3 as mailbox-only design input, without accessing any blocked child/protected scope. H1/H2 reviews must identify their provenance boundary (file-read exact review versus supplied-text advisory). Exact-source/owner receipt mapping remains a later, separately lawful evidence task.

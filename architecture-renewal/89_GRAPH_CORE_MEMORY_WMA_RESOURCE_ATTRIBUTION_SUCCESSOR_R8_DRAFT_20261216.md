# Graph Core + Memory/WMA — Resource Attribution Successor R8 (Draft)

**Parent:** `AMAI-20261111-8091f46a`  
**Revision:** additive successor overlay over R5/R6/R7  
**Date:** 2026-12-16  
**Disposition:** `DESIGN ONLY / NOT ACCEPTED / NOT ADOPTED / NOT FROZEN`  
**Evidence class:** H0 adjudication of Stage-A H1 security, H2 SRE and H3 formal mailbox reviews  
**Implementation authority:** not granted by this document; tests/proofs/build/VM/runtime not run

> R8 is an immutable additive overlay. It does not rewrite, silently supersede or normalize a predecessor. All statements below are candidate design requirements, not claims about current source. No database/schema change, product implementation, Stage-B execution or POC-1 execution is authorized by this draft.

## 1. Purpose and boundaries

R5 already defines the Memory/WMA resource-authority map, including GTEA tenant entitlement/service share, per-process/cgroup hard governance, DB/read-pressure governance, builder/generation fencing, parent/child capacity conservation and enforcement at actual shared bottlenecks. R6 supplies `OperationBindingV1`, with a required typed `tenant:ObjectRefV1`. R7 supplies `OwnerDispositionV1` and `CapacityAllocationStateV1` settlement/conservation rules.

R8 refines one narrower area: how Graph Core DeltaOverlay logical limits, physical payload allocation charges and beneficiary liability relate to those existing authorities. It must not create a second ACL, tenant registry, physical governor, visibility authority, capacity-state machine or public oracle namespace.

The five refinements are:

1. F1 ResourceGovernor configuration revision/admission.
2. F2 per-DeltaOverlay logical budget `L` and publication fencing.
3. Global physical allocation accounting `R`, one ticket per allocation incarnation, and internal `ChargedSegment` lifecycle.
4. Beneficiary liability projection `Q_t`, separate from `R` and associated with existing GTEA/R6 tenant context.
5. Identity lifecycle, merge/split, refund and O32/O38 implications.

No option A/B/C/D, tenant authority, owner rule, unit, quota, pool ceiling, scheduler, refund boundary, privacy budget or retention value is selected. Those remain `OWNER_POLICY / UNKNOWN`.

## 2. Immutable lineage and inherited authorities

### 2.1 Exact R5/R6/R7 parent pins

| Parent | SHA-256 | Size | Relevant existing authority |
|---|---|---:|---|
| `86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md` | `3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a` | 383,215 bytes / 4,060 lines | GTEA, resource partition, shared-bottleneck enforcement, capacity conservation, O31/O32 foundations. |
| `87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md` | `5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40` | 63,986 bytes / 709 lines | `OperationBindingV1`, typed tenant/scope context, canonical binding/digest and currentness fences. |
| `88_GRAPH_CORE_MEMORY_WMA_CORRECTIVE_SUCCESSOR_R7_DRAFT_20261125.md` | `b26a559b17e065a63a381458fabe15bfdd4c1c674fb3b51724ed0c4cafd07d8f` | 59,394 bytes / 659 lines | `OwnerDispositionV1`, `CapacityAllocationStateV1`, per-dimension settlement and release conservation. |

These are H0's exact PRE hashes used for this draft. A subsequent reviewer must independently re-read and re-hash allowed inputs. The parent files are not changed by R8.

### 2.2 Bounded frozen Graph Core references

H0 also considered the following frozen inputs within their permitted ranges:

- DOD R2 `GRAPH_CORE_DATA_ORIENTED_RUNTIME_ARCHITECTURE_20261111_R2.md`: §§2.3.3–2.3.4, §§3–7, §§10–14.
- Typed contract Graph R8 `GRAPH_CORE_X1_X2_TYPED_CONTRACT_ARCHITECT_DRAFT_20261111_R8.md`: §§3.2–3.8, §§4.1/4.5/4.6/4.8, §§5.2–5.5, §6, §14, §17.5, §19, §§26.2/26.5/26.7/26.8.
- Report R3 `GRAPH_CORE_FINAL_ARCHITECTURE_REPORT_DRAFT_20261111_R3.md`: §§4.1/4.5, §§6–9, §9.2 and §12.
- Crosswalk R2 `GRAPH_CORE_SCIENTIFIC_INTEGRATION_CROSSWALK_20261111_R2.md`: permitted §§0–5 and the permitted portion of §6 through physical line 200 only.

Crosswalk R2 physical lines 201–386 (D2) remain unread and quarantined. No claim in this overlay derives from that range or its derivative material. H3's bounded clause adjudication was based on H0's clause index, not an independent exact-hash audit of the frozen source files.

### 2.3 No substitution across existing resource domains

R5 §4.5 already separates WMA in-flight reservation, retained cache residency, process/cgroup RSS, DB/read-pressure governance, GTEA, builder/generation publication fencing and each actual shared worker/cache/compaction/dispatch bottleneck. R5 §4.6 requires stable allocation identity and one physical charge for one shared/COW allocation; R5 §6.1 keeps O31 completion evidence distinct from O32 resource enforcement/fairness evidence.

Therefore:

- `L` is logical per-DeltaOverlay accounting. It is not RSS, DB pressure, WMA in-flight work or GTEA service share.
- `R` is the proposed physical allocation/reservation domain for explicitly covered Graph payload allocations. It must bind to an owner-selected existing `ResourceDimensionV1`, unit, quantum and physical boundary. It is not assumed to equal total RSS/cgroup memory or every host allocation.
- `Q_t` is a beneficiary-liability projection over unique physical allocation tickets. It is not physical capacity, an ACL or a read-visibility boundary.
- GTEA sub-permits still need enforcement at the actual shared bottleneck that spends the resource; an API check alone is not enforcement.

R6 §3.1 requires `principal`, `tenant`, `scope`, `operation`, `attempt`, `operationGeneration`, `purpose`, `audience` and `issuingAuthority`; `tenant` is an `ObjectRefV1`. R8 does not add another tenant field. The meaning of the existing R6 tenant reference as product quota beneficiary must be defined by an authorized product owner, not inferred.

R7 §3 `OwnerDispositionV1` remains the parent authority for exact owner, resource dimension, unit, quantum, allocation incarnation, amount, receipt, sequence and retention semantics. R7 §8 `CapacityAllocationStateV1` remains the public lifecycle (`RESERVED`, `ALLOCATED`, `SPLIT`, `RETAINED`, `RELEASE_PENDING`, `RELEASED`, `CONSUMED`, `QUARANTINED`). Internal `ChargedSegment` states below are subordinate detail, not a second public state machine.

## 3. F1 — configuration revision and ledger admission

F1 is the ResourceGovernor **configuration** operation. It is distinct from F2 `L` and from a physical allocation ticket.

### 3.1 Zero configuration

One atomic publication must:

1. publish an empty allocation registry;
2. publish `ledger_records = 0`;
3. deny new covered allocations; and
4. advance the checked configuration revision.

No reader may observe the new revision paired with the old registry or an empty registry paired with positive admission. A stale/rejected candidate is not current.

### 3.2 Positive configuration

A positive candidate reserves one exact token bound to the proposed amount and expected configuration revision. Final publication compares the expected revision and atomically publishes the configuration. A losing candidate is cleaned up before its unused reservation is refunded. An ambiguous commit is reconciled against the same token/revision; it must not allocate a replacement token or blindly refund.

### 3.3 Unknowns

Exact token representation, durable receipt, commit-unknown protocol and whether configuration allocations themselves are covered by physical `R` remain `OWNER_POLICY / UNKNOWN`. No token schema or split-store/outbox protocol is introduced here.

## 4. F2 — per-DeltaOverlay logical budget `L`

### 4.1 Logical contents

The Stage-A candidate estimate covers only records, indexes, tombstones, sealed headers and branch-DAG nodes. It excludes allocator slack, owner wrappers, `Arc` control blocks, physical payload residency and other overhead not defined as logical overlay contents. Such physical costs enter `R` only if they are within the owner-approved `R` coverage boundary.

The estimator is pure and checked. Overflow is a reject/unknown outcome, never wraparound. `L` is not a hidden physical-memory estimate.

### 4.2 Publication fence

A candidate captures both:

- the exact overlay-budget revision/state; and
- the exact target branch parent/revision.

Final publication compares both in one overlay-wide CAS. A branch-only revision is insufficient if branches share the same overlay cap: another branch could consume the shared budget without changing the target branch revision. Every mutation affecting the shared cap advances the overlay-budget revision. Stale candidates are rejected, not silently rebased. No separate pending-`L` token is required if the overlay-wide CAS rejects every stale candidate and no auto-rebase path exists.

### 4.3 Ordering and failure behavior

The pure `L` preflight precedes any covered physical `R` reservation or resident allocation. If `L` is over budget, reject as a logical overlay-limit outcome. If `L` passes but physical `R` denies, do not allocate or publish; preserve the prior overlay and return a physical resource failure, not `DeltaOverlayBytesExceeded`.

A publication CAS loss after candidate construction triggers candidate-owner cleanup outside protected locks. An `R` reservation may be cancelled without a physical-free event only if affirmative evidence proves allocation, aliasing and residency never began. “Not published” is not proof of “never allocated”. If allocation began, destroy candidate owners, confirm physical free, then refund the exact ticket once.

Exact logical units/cap, public API/error shape and revision owner remain unselected. These are design refinements, not claims about current code.

## 5. Global physical `R` — one ticket per allocation incarnation

Let `a = (physical allocation ID, allocation incarnation)` denote one unique physical backing allocation, and `T_a` its one global physical resource ticket.

### 5.1 Uniqueness

For each unique physical allocation incarnation:

- exactly one global `R` ticket accounts for it;
- logical references, `Arc` clones and metadata-only generation clones sharing the same backing retain that ticket;
- a genuinely new physical copy, including materialized COW/dirty copy, is a new allocation incarnation and reserves a new ticket before residency; and
- the source ticket remains attached to its own backing until its own pin/reference drain and physical destruction are proven.

A ticket is not allocated per tenant, `Arc`, generation, branch or logical reference. Incarnation is part of identity to prevent destroy/recreate ABA.

### 5.2 Coverage boundary

`R` must bind to an owner-approved `ResourceDimensionV1`, unit, quantum, allocation issuer, physical boundary and covered-overlap rule. Reservation precedes residency. A resource gate failure leaves the prior visible generation/overlay unchanged.

Whether scratch, allocator overhead, staging buffers, control blocks and temporary source/destination overlap are covered is `UNKNOWN` until an owner pins that boundary. Such costs must not be silently double-counted or silently excluded.

### 5.3 Pin and reclaim authority

Local detach, generation switch, tenant refcount, `Arc::strong_count`, elapsed time or stale heartbeat alone cannot prove global pin-zero. New pin admission and `Live -> Retiring` must have one authoritative linearization order. Once `Retiring` wins, no new pin may publish; if a pin wins first, reclaim must observe it and retain the ticket. Release requires authoritative global pin/reference drain and confirmed physical destruction of the exact allocation incarnation.

## 6. Internal `ChargedSegment` lifecycle under R7

Normal internal payload/ticket path:

`RESERVED_UNPUBLISHED -> PUBLISHED_PENDING_PROMOTION -> LIVE -> RELEASING -> FREED_PENDING_REFUND -> REFUNDED`

Abort before publication:

`RESERVED_UNPUBLISHED -> RELEASING -> FREED_PENDING_REFUND -> REFUNDED`

These are internal substates; R7 `OwnerDispositionV1` and `CapacityAllocationStateV1` remain parent authorities.

### 6.1 Publication and promotion

Successful overlay CAS transfers candidate ownership irrevocably. A publication pin keeps the segment alive across post-lock promotion to `LIVE`. Promotion must be non-allocating and non-panicking; it occurs after protected locks are released. No final `Drop`, physical free callback or governor refund is invoked while holding GraphStore or ResourceGovernor locks.

### 6.2 Abort, stale publication and unwind

If affirmative evidence proves no allocation/alias/residency began, the exact unused reservation may be cancelled idempotently. Otherwise candidate owners are destroyed outside locks, exact physical free is confirmed, and only then is the exact ticket refund requested. Lost response/`COMMIT_UNKNOWN` reconciles against the same allocation incarnation, ticket and operation identity; it is never evidence of no spend.

If payload destruction unwinds or cannot be confirmed, remain charged in a non-terminal release state. If refund fails after physical free, remain `FREED_PENDING_REFUND` and retry idempotently with the same ticket identity. The governor-owned ticket record must outlive a local ticket handle. Durable root-ticket/inventory recovery is still `UNKNOWN` unless an authoritative inventory is identified.

### 6.3 Payload versus control-block lifetime

Payload and `Arc` control-block lifetimes are distinct. One payload allocation has one physical ticket; cloning a control block or metadata reference does not create another payload ticket. If control-block allocation is within the approved `R` boundary, measure/classify it separately rather than implicitly treating it as another payload incarnation.

### 6.4 Terminal release

`FREED_PENDING_REFUND` means the payload is physically freed and is no longer resident, while governor ticket/refund settlement remains pending. It is not `LIVE`, resident, or public R7 `RELEASED`. The same ticket/incarnation/refund operation identity receives one idempotent terminal receipt. Duplicate receipts are no-ops; ambiguous responses are reconciled against that same identity.

## 7. `Q_t` — beneficiary-liability projection, not a physical governor

`Q_t` is a versioned projection of tenant liability associated with GTEA and unique physical allocation tickets. It is not a second physical ledger or access-control decision.

### 7.1 Non-interchangeable identity axes

| Symbol | Meaning | Must not be substituted by |
|---|---|---|
| `S` | authenticated actor/principal, including delegated service actor | beneficiary, project, role, session |
| `B` | canonical product beneficiary/quota tenant resolved by trusted owner-approved authority | actor, user-supplied tenant string, project membership |
| `P` | project/namespace/scope authorization context | quota beneficiary |
| `H` | permanent project role and current holder | product tenant or TaskCtl owner |
| `U` | connection/session identity | account, role, tenant or allocation |
| `C` | canonical R6 `OperationBindingV1` context and digest | caller-supplied owner label |
| `a` | physical allocation ID plus incarnation | reference, generation or tenant row |
| `T_a` | one global physical `R` ticket for `a` | Q share, GTEA permit or capacity parent |
| `V` | version of the Q attribution projection for `a` | resource ticket or identity epoch |
| `E` | trusted beneficiary/alias mapping epoch for cutover | session epoch or allocation incarnation |

Chat2Agent v3 `subjectHash`, `project.members`, `assignedSubjectHash`, `project.ownerSubjectHash`, role `assistantId`, `projectId` and `openai/session` serve collaboration account/project/role/session purposes. None independently proves product beneficiary `B`. Project membership is not automatically customer, organization or billing identity. R6's `OperationBindingV1.tenant` remains the existing typed context; the authorized mapping from it to beneficiary `B` is owner-defined.

Equivalent credentials, principals, aliases, reconnects and key rotations for one beneficiary must resolve to one canonical `B` and one quota/rate-limit identity. A client cannot choose `B`, self-assign another tenant, or classify its allocation as shared/system. Delegation preserves actor, on-behalf-of beneficiary, exact project/scope and granting authority.

### 7.2 Q invariants

For each allocation `a`, `Q` is separately versioned and does not create, duplicate, resize or release `T_a`.

Under a future proportional-share policy, non-negative `q[a,t]` shares may be used, but their aggregate, units, rounding and residual must be owner-defined. Any residual must be assigned to an authorized bounded shared/system or escrow category; a free/unbounded residual is a quota bypass. Under an exclusive-owner policy, exactly one approved beneficiary bears the defined liability. Neither alternative is selected here.

A candidate expression such as `Q_t = sum_a amount(a) * q[a,t]` is meaningful only if the owner defines `Q_t` as compatible byte/resource liability with deterministic rounding. R8 does not adopt that unit/formula as a product contract.

A Q update is authorized and version-fenced. Transfer cannot remove the old charge before the new charge or bounded escrow is committed. A failed/unknown transfer preserves the last valid committed vector plus required escrow; it cannot create a zero-liability interval. Before exposing a new logical attachment, validate current Q/GTEA headroom and version, authorize `S/B/P/C`, and register the required lifetime pin. Q change and reference publication must serialize/CAS the same current attribution head. Two concurrent attaches cannot both succeed against stale headroom. New physical allocation also requires the independent `R` gate.

### 7.3 Owner-policy options A/B/C/D

| Option | Semantics | Main proof obligation | Status |
|---|---|---|---|
| A — exclusive accountable tenant | One approved canonical beneficiary owns the allocation liability; initiator/beneficiary/other criterion is undecided. | Avoid free-riding/misassigned debit; trusted versioned owner transfer. | Not selected. |
| B — bounded shared/system pool | Trusted authority assigns eligible allocations to a bounded pool plus a separate tenant-exposure rule. | Eligibility, non-self-assignable authority, ceiling and exposure policy; no unlimited default bucket. | Not selected. |
| C — virtual shares | Versioned share vector across canonical beneficiaries over ONE physical `R` ticket. | Trusted source, deterministic integer units/rounding/residual, atomic multi-tenant update, replay/transfer conservation; never multiply `R`. | Not selected. |
| D — deny new cross-tenant physical attachment | Reject new cross-tenant attachment; tenant-local physical copy, if separately authorized, obtains its own new ticket before residency. | Copy/fragmentation/compaction overlap; distinguish same-backing logical ref from physical copy. | Interim candidate only for new attachments; not adopted. |

H1's D posture does not change existing allocations, authorize automatic copies or define final policy. Existing attribution is not retroactively rewritten.

### 7.4 Identity lifecycle and merge/split

Alias/rename, credential rotation, reconnect, role change, project move or member leave does not by itself create/reset `B`, `Q_t` or rate-limit state. Tenant/workspace create, merge, split, suspend, delete/recreate and service-delegation revoke require trusted authority and a fenced cutover; they do not erase tickets, pins, Q liabilities, pending refunds or idempotent operations.

**Merge:** deduplicate aliases representing the same liability share for the same allocation incarnation. Add distinct beneficiary shares only when proven distinct and the owner policy says they combine. Never sum tenant-reference rows as separate physical allocations; preserve one `a` and one `T_a`.

**Split:** never copy the full old Q vector to every child. Require an owner-authorized partition/beneficiary mapping or bounded escrow for ambiguous residual. Fence cutover with `E` and `V`; preserve physical tickets, global pins and pending refunds independently of identity cutover.

Project owner/role-holder transfer is not product-beneficiary transfer. Recreated labels do not establish same/new beneficiary. Alias ABA, stale mapping, in-flight attach, credential revoke during retry and `COMMIT_UNKNOWN` require explicit authority/reconciliation, not silent reset.

## 8. `FREED_PENDING_REFUND` — five distinct measures

Keep these dimensions separate:

1. **Resident bytes:** payload actually resident now.
2. **Physical occupancy `R_phys`:** occupancy of the exact allocation incarnation; becomes zero only after authoritative pin/reference drain and confirmed physical free.
3. **Governor hold/settlement `R_hold`:** ticket/refund obligation; may remain pending after `R_phys = 0` until the exact refund receipt.
4. **Tenant liability `Q_current / Q_refund`:** committed beneficiary attribution and pending attribution awaiting the owner-defined release transition; not inferred solely from physical free.
5. **Reusable admission `R_reusable`:** owner-authorized remaining headroom; not automatically equal to `R_phys` or a local free-memory metric.

The Stage-A candidate uses mutually exclusive per-ticket admission buckets:

`R_unavailable = R_live_occupancy + R_pre_reserved_not_resident + R_freed_pending_refund + R_outcome_unknown`.

One ticket amount occurs in exactly one bucket at a time. After confirmed free, transition live occupancy to pending settlement: `R_phys = 0`, resident bytes are zero, while `R_hold` may still make the amount unavailable to new admission. This is not a claim that the freed payload remains resident. A candidate headroom expression is `R_reusable = max(0, R_admission_ceiling - R_unavailable)`, but admission ceiling, resource units, pending-settlement treatment and reuse-before-refund are owner decisions.

`Q_refund` preserves the last valid attribution snapshot until its owner-defined release transition. Physical free alone does not rewrite beneficiary identity or release quota. Refund receipt is bound to the same ticket, allocation incarnation, refund operation identity and Q version; it settles exactly once. Crash after free but before refund is conservative over-hold, not resident memory. Duplicate receipts are no-ops; lost outcome reconciles against the same ticket.

A bounded shared/system pool has its own admission gate. Pending settlement in that pool may block new pool use, but does not automatically block unrelated tenants when their own policy and global R permit admission. Borrowing/cross-pool transfer requires an owner-defined rule.

## 9. Combined ordering and failure contract

### 9.1 Same-backing logical attachment

1. Resolve actor `S`, beneficiary `B`, scope `P`, delegation and R6 binding `C` from trusted current authority.
2. Validate Q/GTEA headroom and version `V`; acquire a global lifetime pin under the authoritative `LIVE`/`RETIRING` gate.
3. Commit Q attribution/reference publication against the same current version/operation identity.
4. Expose the logical reference only after all applicable gates succeed. Reuse the same `a/T_a`; do not mint another physical ticket.

### 9.2 New physical COW/copy allocation

1. Compute pure F2 `L` estimate and capture exact overlay-budget revision plus branch parent.
2. Resolve `S/B/P/C` and pass the owner-selected Q/GTEA admission check.
3. Reserve the new physical `R` ticket for the new allocation incarnation before bytes become resident.
4. Build privately; validate resource, authorization, Q and overlay fences.
5. Commit overlay-wide `L` CAS and required Q version/pin transition before visibility.
6. Promote `ChargedSegment` after locks are released under its publication pin.
7. Retain the source allocation's own ticket until its own pins drain and physical free is confirmed.

The transaction/serialization boundary across Q, R and L owners is not assumed atomic. If authorities are separate, every intermediate state needs durable idempotency/recovery and an explicit publication barrier. Successful local pre-checks do not replace final owner-side fences.

### 9.3 Failure outcomes

| Failure | Safe outcome |
|---|---|
| F1 stale config revision | No config publication; clean losing candidate before refund; ambiguous commit reconciles same token. |
| F2 logical L over budget | Logical reject; no R allocation/publication. |
| F2 stale overlay revision/branch parent | CAS reject; no auto-rebase; old overlay remains current. |
| L passes, R denies | No allocation/publication; old overlay unchanged; physical resource failure, not `DeltaOverlayBytesExceeded`. |
| Q/GTEA denied/stale | No new ref/copy exposure; preserve existing allocation/service. |
| R reserved, allocation affirmatively never began | Cancel exact unused reservation idempotently. |
| R reserved, partial/full allocation began | Destroy candidate owners outside locks; confirm free; refund same ticket once. |
| Q transfer/merge/split stale or unknown | Preserve prior committed Q version and required bounded escrow; no zero-liability interval or replay onto a different beneficiary epoch. |
| Detach races new attach/read | One global pin/retire order; existing pins retained; no publish after Retiring wins. |
| Free confirmed, refund acknowledgement absent | `R_phys=0`; ticket hold and Q_refund remain pending; do not call payload resident or grant speculative headroom. |
| Duplicate/conflicting receipt | Same key/digest is idempotent; same key/different digest is conflict/quarantine; no second credit/decrement. |

## 10. O32/O38 — existing oracle IDs only

All schedules below are proposed and **NOT RUN**. They extend existing O32/O38; no O39+ is introduced.

### 10.1 O32 resource enforcement and attribution

- F1 zero/positive config race: stale revision cannot publish; zero path cannot expose old registry/positive admission; ambiguous commit reconciles same token.
- F2 shared overlay cap: two branches race to consume `L`; overlay-wide CAS permits at most one valid current candidate; branch-only revision must not over-publish.
- Ticket conservation: many refs/generations to one backing retain one ticket; true COW gets one new ticket before residency; source/destination overlap remains charged while both are resident/pinned.
- ChargedSegment abort/publication: stale CAS before allocation, allocation-start then abort, post-CAS promotion, destructor/refund failure and crash at each transition. Assert free-before-refund and no final Drop under GraphStore/Governor locks.
- Q headroom race: two attachments against one Q version cannot both commit if combined liability exceeds remaining headroom.
- Q merge/split: alias dedup versus distinct beneficiary slices; one allocation/ticket survives merge; split does not clone full shares; replay/rollback cannot create zero or duplicate liability.
- Pool pressure: bounded B pool rejects according to its future policy; no caller-labelled/unlimited system fallback.
- Pending refund: one amount moves live occupancy to pending settlement; `R_phys=0`, `R_hold` remains, Q_refund preserved until owner-selected receipt boundary; crash/restart/duplicate receipt settles once.
- Coverage: compaction, COW, source/destination overlap and covered scratch are counted once at the approved boundary.

### 10.2 O38 confidentiality/noninterference

Run two independent paired-world experiment classes:

1. **Fixed-admission exact content equivalence:** hold admitted source set/cut fixed; vary only hidden/denied other-tenant content/topology. Compare exact response shape, fields, ordering, counts, cursors, witness/receipt identity class, status/error classes and allowed telemetry labels.
2. **Admission/resource side-effect plane:** hold requester, beneficiary, project/scope, purpose, query and authorized visible data fixed; vary hidden foreign load, global R pressure, pin pressure, pending refund, shared-pool pressure and borrow/reclaim conditions. Do not fix admitted outcome. Measure admission categories, queue/backpressure, retry cadence, borrow/reclaim, latency bands and receipt/trace side effects.

Ordinary tenant responses must not reveal other-tenant identity, Q shares, owner mapping, ticket/segment IDs, exact global occupancy, exact queue position or raw global headroom. Exact public status/error categories, response shape and metadata policy remain owner-approved. Statistical latency/scheduling observables require an owner-approved leakage budget. No constant-time, zero-leakage, differential-privacy, epsilon or fairness guarantee is claimed.

Composition cases include repeated queries, cursors, facets, overlapping/sparse cohorts, time windows, repeated exports, credential/principal rotation, delegated service accounts and retries. Complementary suppression must resist differencing across releases. Raw operator/trace/benchmark evidence remains an egress sink under existing R5/R6 observer capability and O38 rules; low-cardinality telemetry does not replace restricted, re-authorized audit evidence.

## 11. Owner decisions still open

Implementation must not infer the following from symbols/formulas in this draft:

1. Canonical beneficiary `B` authority and mapping from R6 `OperationBindingV1.tenant`; alias/credential/service-principal composition and tenant/workspace create/merge/split/suspend/delete/recreate policy.
2. Exact meaning/unit of `Q_t`/`H_t`; initiator/beneficiary/other liability rule; virtual-share source/weight/rounding/residual and over-cap behavior.
3. Selection of A/B/C/D; permission for cross-tenant physical sharing; B eligibility/authority/ceiling; whether D is approved even as interim admission policy.
4. Authority to assign/transfer beneficiary and shared/system/escrow attribution; operation identity, cutover and recovery authority.
5. Exact R dimension/unit/physical boundary, covered scratch/allocator/control-block overhead, admission ceiling and mapping to existing GTEA/PPG/DBG authorities.
6. Reuse of global R after physical free but before refund settlement; Q_t headroom release at physical free versus refund receipt; pool-specific reuse/borrowing.
7. Exact pin-zero and physical-destroy proof, refund issuer/receipt, durable transaction boundary and restart reconciliation.
8. O38 permitted admission/status/latency observables, statistical leakage budget, suppression composition, telemetry ACL and retention.

All remain `OWNER_POLICY / UNKNOWN`. H0 has not selected tenant policy or numeric values on the owner's behalf.

## 12. Specialist reviews and evidence limits

Accepted Stage-A mailbox inputs:

- **H1 security/privacy:** shared-allocation attribution findings `3037ab15-bf67-47f7-94a9-3c63a6713c28`, supplemental `f1b2da5b-87b9-4d67-8971-2a9bd29823d2`; options `1b225eb2-6d1d-4d64-afe1-3141668618de`; canonical identity `a84bd690-aeb8-4a82-934b-6a768094a1ed`; lifecycle `97c0f54e-f7de-4537-8804-ec16085d45e5`; O38 test protocol `c5b8dd39-37df-4e91-9ea9-e3fd52ea6495`.
- **H2 resource/SRE:** shared-allocation review `49b7a2ad-b6fc-42af-a5c7-572398e8d905`; options matrix `d7c95767-a2d6-4375-863b-5d07889faaef`; lifecycle/recovery `a6602fc5-94b2-4ec8-a1be-95fb238f2b61`; pending-refund matrix `1c52fddc-85fd-4c66-95b0-caf2b821e678`; A/B/C/D SRE challenge `a0b77433-887d-4f3a-bf79-e9eaec49d905`.
- **H3 formal:** corrected F1/F2/R review `881e5ac7-ed79-4b4b-985c-a847bae278f5`; O32 attribution review `d97504ff-e8fe-4e3c-93d5-34a7e9862653`; security/refund supplement `f7894952-556a-48e9-aa00-32f70d6b6295`; merge/split review `59d5d9fc-bb5b-4fe2-aaf4-86aa414a3686`; option matrix `65b8e027-dd65-46a7-be14-c1029b062dcb`; bounded frozen-clause adjudication `99aecf0a-57aa-4a1b-8f23-297cc54fbff5`.

These are advisory design inputs, not exact-file sign-off or runtime evidence. Frozen DOD/R8/R3 clauses provide generic resource, overlay, pin/reclamation, identity and O32/O38 concepts; the exact F1/F2/R, ChargedSegment, beneficiary Q_t, merge/split and pending-refund details are not certified as already covered. The new rules are refinements/gaps, not claims of a discovered contradiction in current source.

H3's clause adjudication was bounded by H0's supplied section index. It does not constitute independent full-source/hash verification. No specialist ran the proposed tests, solver, build, VM, host or runtime verification for this R8 draft.

**Review order:** H3 formal review first; H0 adjudication; H1 security/privacy review; H0 adjudication; H2 SRE/recovery review; H0 final adjudication. Each reviewer must pin the exact R8 hash and cite only the permitted predecessor ranges. Mailbox delivery/ACK is not a TaskCtl claim, file lease, execution or sign-off.

## 13. Non-goals and acceptance boundary

R8 does not edit R5/R6/R7 or frozen DOD R2 / Graph R8 / Report R3 / Crosswalk R2; read or derive from Crosswalk R2 D2 lines 201–386; introduce a new ACL, tenant registry, read identity, visibility manifest, permit hierarchy, `ReadCutId`, resource dimension, capacity-state registry or public oracle ID; choose A/B/C/D, owner/beneficiary rules, caps, units, scheduler, privacy budget or retention; authorize source/schema/DDL/database/build/benchmark/VM/host/service/network/deployment operations; or claim any test/proof/model-check/build/POC-1 guest run/runtime measurement passed.

R8 is ready for specialist review only as an immutable Stage-A draft. It is not adopted, accepted, frozen or an implementation GO. Gate 3 remains NO-GO; Stage B remains NOT STARTED/NOT ACCEPTED; POC-1 remains PRE-EXECUTION HOLD and the disposable target remains STOP/NOT QUALIFIED; Stage C remains excluded. No host test or QEMU guest was started.

---

**End of R8 additive successor draft.**  
**Disposition:** `DESIGN ONLY / NOT ACCEPTED / NOT ADOPTED / NOT FROZEN / TESTS NOT RUN`.

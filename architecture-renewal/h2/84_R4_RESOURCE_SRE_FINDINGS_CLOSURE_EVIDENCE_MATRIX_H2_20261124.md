# Amai R4 H2 Resource/SRE Findings — Closure & Evidence Matrix

**Artifact ID:** AMAI-R4-RESOURCE-SRE-FINDINGS-CLOSURE-MATRIX-H2-20261124  
**TaskCtl:** AMAI-20261124-ac2f6778  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Role:** H2 — data consistency, concurrency, resource accounting, performance, SRE and recovery  
**Date:** 2026-11-24  
**Purpose:** Bounded closure/evidence planning derived only from H2's completed R4 review report  
**Status:** EVIDENCE PLAN / DESIGN ONLY / NOT AN AUDIT / NOT AN ACCEPTANCE

## 0. Governing disposition

This matrix is a traceability aid for the ten findings in H2's existing R4 report. It does not perform a new review of R4, re-grade any finding, close any finding, appoint an owner, approve a budget, authorize implementation or alter the prior technical verdict.

The source report's exact severity and disposition are preserved without change:

| Severity | Count | Treatment in this matrix |
|---|---:|---|
| P0 | 0 | unchanged |
| P1 | 4 | all remain OPEN |
| P2 | 5 | all remain OPEN |
| P3 | 1 | remains ADVISORY / OPEN FOR MEASUREMENT PLANNING |

**Technical disposition remains MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN.** The matrix itself is not evidence that any owner condition has been met.

All schedules and predicates below are proposed evidence requirements: **DESIGN ONLY / NOT RUN**. No test, proof, model checking, benchmark or runtime action is implied.

## 1. Sole input, custody and scope

### 1.1 Sole input fingerprint

- Path: `architecture-renewal/h2/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_H2_RESOURCE_SRE_REVIEW_20261123.md`
- SHA-256: `8538198fc3b4a2831fe951dd94c9eea13fa5859d79580ccb0b8b61b546f1160d`
- Physical lines: 276
- Bytes: 29,124
- File type: regular file
- Mode: 0600
- Inode: 113118856

The exact H2 TaskCtl assignment was accepted and claimed. The official one-file atomic input lease was acquired through `claim.sh` under the current H2 TaskCtl session. The input was read sequentially in contiguous ranges 1–100, 101–200 and 201–276; offset 277 returned empty EOF. No other file or derivative was read.

### 1.2 Sole output

`architecture-renewal/h2/84_R4_RESOURCE_SRE_FINDINGS_CLOSURE_EVIDENCE_MATRIX_H2_20261124.md`

No other output is authorized by this task.

### 1.3 Scope and exclusions

The matrix is derived only from the sole input H2 report. It preserves the findings and exact source anchors already recorded there. It does not inspect or cite the integrated R4 source, H1 report, H3 report, R3, owner docket, Crosswalk R2 D2 lines 201–386 or any other file.

It is limited to H2 resource/SRE closure planning. It issues no H1 privacy/security verdict, no O38 verdict, no H3 formal-correctness verdict and no owner signoff. It does not create or modify product code, schema, DDL, SQL, databases, tests, proofs, build, benchmarks, runtime, host/VM, network, restore, deployment, indexing or fixtures.

## 2. Evidence vocabulary and rules

### 2.1 Evidence classes

| Class | Meaning | What it cannot prove by itself |
|---|---|---|
| OWNER-CONTRACT | Versioned contract signed/attested by the actual authority owner, including identity/incarnation, units, scope and failure behavior | Actual enforcement or independent correctness |
| OWNER-RECEIPT | Durable, exact-attempt/identity receipt from the authority that owns the transition or resource | Completeness outside that owner's declared boundary |
| PHYSICAL-MEASUREMENT | Measurement at the actual process/cgroup/host/device/DB/resource boundary, with topology and freshness | Correctness of a state machine or omitted workers |
| INDEPENDENT-VERIFICATION | Reproduction or inspection by a verifier independent of the issuer/implementer, bound to exact artifacts and evidence | Owner authority where the verifier is not the owner |
| NEGATIVE-EVIDENCE | A safe, reproducible failure-path result showing that an invalid/late/unknown operation is denied or remains charged/non-serving | Untested schedules or unmeasured production properties |
| DESIGN-ONLY | Contract, state table, invariant or schedule proposal that has not been executed | Runtime correctness, enforcement, acceptance or closure |
| OWNER_UNKNOWN | Responsible authority, unit, boundary, limit or evidence is not yet identified/approved | Any implicit allow, default threshold or inferred owner |

A finding may be closed only when its owner contract, owner receipts/measurements and independent verification all satisfy the exact predicate recorded for that finding. A written amendment alone is not closure. A report-quality PASS is not technical acceptance.

### 2.2 Owner classes, not appointed individuals

The role labels below identify the *class of authority that must supply evidence*. They do not nominate or appoint a person or team. The actual owner, issuer and independent verifier must be identified through the project's authorized owner process; until then they remain OWNER_UNKNOWN.

| Owner class | Responsibility represented in this matrix |
|---|---|
| Cache / graph-generation authority | Cache token, hit-use guard, invalidation, pin and generation lifecycle |
| Permit / egress authority | One-use permit consume, egress ticket, possible-send boundary and same-attempt recovery |
| Provider / sink capacity authority | Recipient-specific capacity grant, consumption, expiry, renewal and terminal receipt |
| Coordinator / resource-ledger authority | Cross-owner saga, per-owner disposition vector and parent/child accounting |
| Physical resource authority | Actual process/cgroup/host/device boundary, physical units, enforcement and failure action |
| Database resource authority | DB readers/snapshots/pool/backend pressure and drain receipts |
| WMA work-admission authority | Logical work dimensions, budgets, child/fanout inheritance and debit settlement |
| Scheduler / fairness authority | Eligibility, cohorts, aging, service progress, starvation and liveness policy |
| Allocator / compaction authority | Peak reservation, builder admission, allocation identity and exact release |
| Independent verifier | Evidence review separate from the issuer/implementer; exact independence and scope must be documented |

### 2.3 Units are dimension-specific

No scalar "resource" or "work" total may add unlike quantities. The owner must state the unit, accounting boundary, epoch/clock and measurement method for each dimension.

Examples that must remain separate where applicable:

- candidate visits and edge inspections (logical count units);
- CPU work estimates versus measured CPU execution time;
- retained bytes versus transient/staging bytes;
- RSS/PSS versus cgroup memory charge;
- DB/read pressure, MVCC/snapshot and pool/backend occupancy;
- device work and GPU VRAM;
- disk and host staging;
- provider/sink capacity in the recipient authority's own units;
- queue occupancy and replay lag;
- generation/cache/pin references and physical allocation identity.

A byte count in a logical ledger does not prove RSS/cgroup charge. A work debit does not prove CPU enforcement. DB pages, host memory, disk and VRAM are not interchangeable. No numerical limit is introduced by this matrix.

## 3. Summary matrix

| Finding | Severity (preserved) | H2 report anchors | Required R5 contract change | Minimum closure evidence class | Residual default |
|---|---:|---|---|---|---|
| H2-R4-P1-01 Cache hit-use linearization | P1 OPEN | §§4.1, 4.2, 7.1; H2 report lines 92–108; upstream anchors §7.4 line 428 and §7.6 lines 446–461 | Yes — define hit-use guard and invalidation/drain ordering | Owner contract + guard/release receipts + race-negative evidence + independent ordering verification | Cache miss/deny/UNKNOWN; no stale serve |
| H2-R4-P1-02 Permit consume / EgressTicket crash gap | P1 OPEN | H2 report lines 111–124; upstream anchors §6.6 lines 368–380, §6.3 lines 305–310, §6.5 lines 354–359 | Yes — atomic commit or durable pending state | Durable owner state/receipt chain + crash-boundary recovery evidence + independent same-attempt verification | COMMIT_UNKNOWN / FENCED_PENDING_RECONCILIATION; retain charges; no retry/release |
| H2-R4-P1-03 Retained/mixed terminal settlement | P1 OPEN | H2 report lines 127–136; upstream anchors §6.3 lines 305–310, §6.4 lines 317–340, §11.1 lines 583–587 | Yes — terminal disposition vector and aggregate settlement semantics | Per-owner terminal receipts + ledger conservation + independent reconciliation | Keep retained/unknown charges live; no aggregate release |
| H2-R4-P1-04 O31/O32 physical enforcement | P1 OPEN | H2 report lines 139–156; upstream anchors §§11.2–11.4 and §13 | Yes, to record owner-backed contract; evidence is essential | Owner topology/units/limits + physical measurements + negative path + independent verifier | OWNER_UNKNOWN; affected capability not adoptable |
| H2-R4-P2-01 QUIESCED versus DRAINED | P2 OPEN | H2 report lines 161–167; upstream anchors §10.3 lines 550–560 and §7.4 lines 428–430 | Yes — define normal and blocked drain paths | Exact-generation blocker census + owner drain receipts + independent census check | Remain non-serving; no reclaim/restore |
| H2-R4-P2-02 Typed WMA budget vector | P2 OPEN | H2 report lines 169–177; upstream anchors §2.2, §8.5, §11.3 | Yes — typed dimensions and settlement contract | Owner unit/budget contract + parent/child receipts + independent conservation check | Deny/defer unknown or over-budget work |
| H2-R4-P2-03 Expired provider permit | P2 OPEN | H2 report lines 179–185; upstream anchor §6.5 lines 342–360 | Yes — distinguish historical grant from usable renewed permit | Provider owner expiry/renewal receipts + late-callback negative evidence + independent check | EXPIRED_UNRESOLVED remains non-usable and charged |
| H2-R4-P2-04 Fairness cohort denominator | P2 OPEN | H2 report lines 187–193; upstream anchor §11.4 lines 601–605 | Yes — versioned eligibility predicate and cohort snapshot | Scheduler owner policy + cohort/event data + independent recomputation | Fairness remains OWNER_UNKNOWN; no fairness claim |
| H2-R4-P2-05 PeakReservation allocation gate | P2 OPEN | H2 report lines 195–201; upstream anchors §7.3 lines 413–428 and §11.2 lines 589–593 | Yes — allocation-start guard for every allocator/child | Reservation and allocation receipts + overlap measurement + negative admission evidence | Deny/defer before allocation; no unreserved allocation |
| H2-R4-P3-01 Measurement cohort manifest | P3 ADVISORY | H2 report lines 205–209; upstream anchors §2.2, §§11.3–11.4, §13 | Evidence protocol/appendix change; no production state-machine change by itself | Versioned workload/cohort manifest + repeatable independent analysis | No performance/SLO claim; advisory remains |

## 4. P1 closure evidence records

### 4.1 H2-R4-P1-01 — Cache hit-use linearization

**Preserved severity/status:** P1 / OPEN.  
**H2 report anchor:** lines 92–108 (finding, failure schedule, required amendment and falsifiable invariant).  
**Upstream anchors recorded in H2 report:** §7.4 line 428; §7.6 lines 446–461.

**State/field/transition contract required in the next successor**

- Introduce CacheHitUseGuardV1 or an equivalent typed guard.
- Bind cache ID/incarnation, entry identity, generation/cut, token digest, principal/scope/deletion frontiers and read-use attempt.
- Define one owner-issued linearization position shared by guard acquisition and invalidation.
- Guard acquisition must atomically compare the token and register the reader. It must remain active through the complete protected use, or later semantic boundaries must revalidate under an explicit ordering.
- Invalidation must stop new old-token guards and wait for existing guards' exact terminal release receipts before declaring drain/reclaim complete.
- Specify timeout, abandoned-reader, eviction, retry and late-release behavior; heartbeat/TTL expiry is not drain proof.

**Owner class and dimensions**

- Primary: Cache / graph-generation authority.
- Related: deletion/ACL frontier authority and generation/pin authority where separate.
- Dimensions: cache-entry identity, generation/cut, token/invalidation epoch, active-use count/reference, pin/reference identity and owner-defined lifetime/clock. Any memory charge remains separately accounted in the appropriate byte/page allocator units.

**Minimum owner evidence**

1. Versioned owner contract for CacheHitUseGuardV1, token equality, guard lifetime and invalidation ordering.
2. Durable acquisition/release receipts carrying exact cache-entry/generation/token/use-attempt identities.
3. Evidence that invalidation prevents new old-token guards after its linearization point.
4. Evidence that invalidation/drain cannot complete while an old guard or dependent pin remains live.
5. Explicit abandoned-reader and failure recovery semantics that keep the blocker live until owner resolution.

**Independent verifier evidence**

- Independently inspect the declared linearization authority and transition ordering.
- Recompute guard/invalidation order from exact receipts for a race where the reader pauses after token validation.
- Verify that the negative outcome is a denied/missed hit or an accounted pre-invalidation reader, never a post-invalidation stale use.
- Verify exact-generation drain includes cache guards and associated pins.

**Negative schedule:** H2-R4-A01 and H2-R4-A11; DESIGN ONLY / NOT RUN.

**Exact closure predicate**

A protected hit either (a) acquires an accounted guard that linearizes before invalidation and remains charged until exact release, or (b) is denied/missed because invalidation linearized first. There is no validate-then-use interval in which invalidation completes before the protected use while the old entry remains usable. Independent verification covers both interleavings and release/drain.

**H1/H3 dependency**

- H1 must independently determine whether ACL, deletion, copy-fence and privacy/security requirements on cache hits are satisfied; this H2 matrix does not close those requirements or O38.
- H3 must independently challenge the guard/invalidation/retirement totality and race ordering as a formal state-machine concern.
- Exact H1/H3 finding IDs are not assigned here because those reports are outside this task's sole-input boundary.

**R5 text versus evidence**

R5 contract text change is required: a guard type, acquisition/release states and explicit invalidation ordering must be specified. Owner receipts and independent race evidence are also required; text-only amendment cannot close it.

**Residual no-go default**

Stale/missing/UNKNOWN token remains cache miss/deny/UNKNOWN. No stale serve, no hidden count/degree use, no reclaim based only on heartbeat/TTL. Relevant cache-backed behavior remains non-adoptable until closure.

### 4.2 H2-R4-P1-02 — One-use permit consumption versus durable EgressTicket

**Preserved severity/status:** P1 / OPEN.  
**H2 report anchor:** lines 111–124.  
**Upstream anchors recorded in H2 report:** §6.6 lines 368–380; §6.3 lines 305–310; §6.5 lines 354–359.

**State/field/transition contract required in the next successor**

- Make one-use permit consumption and durable EgressTicket/SUBMISSION_MAY_HAVE_ESCAPED intent a single owner-controlled durable transaction; or define PERMIT_CONSUMED_TICKET_PENDING as a durable intermediate state.
- Bind all states to the same operation/attempt, payload digest, recipient/route incarnation, fence, capacity permit, disclosure permit and idempotency identity.
- Define the exact ordering between permit owner, egress owner, provider-capacity owner and sink owner.
- Define recovery for every crash boundary between permit consume, ticket persistence, send opening and terminal receipt.
- Prohibit replacement permit, new key, new send or resource/capacity release while the same-attempt state is unresolved.
- Distinguish historical permit consumption from proof that a send could not escape. Only the egress-boundary owner may issue exact NO_SUBMIT after fencing detached workers/retries; only the sink/provider owner may issue NO_EFFECT/COMMITTED under the exact attempt.

**Owner class and dimensions**

- Primary: Permit / egress authority.
- Related: Provider / sink capacity authority and sink/effect authority.
- Dimensions: permit identity/state, effect/recipient identity, payload digest, idempotency key, phase/fence epoch, expiry clock, capacity quantity/unit and terminal receipt identity. Resource charge units remain provider/sink-owner-defined and cannot be inferred from a send/ACK state.

**Minimum owner evidence**

1. Durable state contract and journal semantics for consume-to-ticket transition, including atomic transaction boundary or explicit pending state.
2. Same-attempt owner receipts for permit consume, EgressTicket creation, possible-escape boundary, send outcome and terminal reconciliation.
3. Crash-recovery evidence for process loss after each persistence boundary; any detached worker/retry must be fenced or included in reconciliation.
4. Evidence that capacity/permit charges remain held while outcome is unresolved and are settled once by the owning authority.
5. Explicit NO_SUBMIT/NO_EFFECT/COMMITTED issuance rules and proof that terminal receipts cannot conflict silently.

**Independent verifier evidence**

- Independently reconstruct the same-attempt binding chain from owner receipts and durable journal records.
- Verify each crash cut reaches exactly one recoverable state, with no unrecorded send, free retry, duplicate capacity use or premature release.
- Verify changed payload/recipient/attempt is conflict/new admission rather than replay of old authorization.
- Verify owner receipts are independent of coordinator-local timeout or missing ACK inference.

**Negative schedule:** H2-R4-A02; related late-send/recipient reconciliation assumptions are in H2-R4-A05 and H2-R4-A10; DESIGN ONLY / NOT RUN.

**Exact closure predicate**

At every crash point from permit consumption through EgressTicket persistence, the system has one durable same-attempt state that blocks new sends/retries and holds all possibly exposed charges until owner receipts settle it. Either the exact ticket/send is reconciled, or the authorized owners prove no send/effect can occur and issue terminal no-submit/no-effect receipts. No local timeout or process death is treated as terminal evidence.

**H1/H3 dependency**

- H1 must independently review disclosure authorization, sink/recipient trust boundaries, commit-before-escape and privacy/security implications. This matrix does not provide H1/O38 signoff.
- H3 must independently assess totality, crash cuts, replay/idempotency and terminal state transitions.
- Exact H1/H3 finding IDs remain unassigned here.

**R5 text versus evidence**

R5 text change is required unless the existing architecture already supplies an atomic transaction that can be explicitly identified and bound to the permit/ticket. The successor must state the atomicity boundary or the durable intermediate state. Exact owner journal/receipt evidence and independent crash-cut verification are required either way.

**Residual no-go default**

Remain COMMIT_UNKNOWN / FENCED_PENDING_RECONCILIATION. Hold permit and capacity charges; no new key, retry, send or release. No aggregate effect success is declared while any recipient remains unresolved.

### 4.3 H2-R4-P1-03 — Coordinator terminal settlement for retained and mixed owner outcomes

**Preserved severity/status:** P1 / OPEN.  
**H2 report anchor:** lines 127–136.  
**Upstream anchors recorded in H2 report:** §6.3 lines 305–310; §6.4 lines 317–340; §11.1 lines 583–587.

**State/field/transition contract required in the next successor**

- Represent a canonical per-owner/per-claim terminal disposition vector.
- Each claim must be exactly one of RELEASED, DENIED_NO_GRANT, CONSUMED, RETAINED or UNKNOWN, bound to owner incarnation, operation/attempt, allocation identity, dimension/unit, parent/child relation and receipt digest.
- Define aggregate coordinator terminal states for retained and mixed outcomes (for example, TERMINAL_RETAINED and TERMINAL_MIXED), or define a canonical vector whose aggregate settlement is independently computed.
- Separate terminal effect status from resource-saga settlement. A COMMITTED effect cannot imply every reservation is released.
- RETAINED allocations remain charged in the retained owner ledger until a separate exact release receipt. UNKNOWN remains charged and blocks any aggregate settlement that would discard it.
- Define idempotent replay and conflicting-receipt quarantine.

**Owner class and dimensions**

- Primary: Coordinator / resource-ledger authority.
- Related: each owner-local reservation authority and retained-allocation authority.
- Dimensions: one record per resource authority, dimension, unit, accounting boundary and physical allocation identity. Shared/COW pages count once at the declared boundary; no cross-ledger addition of RSS, DB pages, logical bytes, disk or VRAM.

**Minimum owner evidence**

1. Versioned transition table for the coordinator terminal disposition vector and aggregate-state derivation.
2. Exact owner receipts for RELEASED, DENIED_NO_GRANT, CONSUMED and RETAINED dispositions; UNKNOWN explicitly preserved where unresolved.
3. Parent/child charge records proving conservation before/after settlement, including split/merge/shared/COW allocation identities.
4. Evidence that a terminal effect/task can coexist with a still-live retained allocation without releasing or hiding its charge.
5. Idempotency/conflict evidence showing replay settles once and changed receipt preimages quarantine rather than double-release.

**Independent verifier evidence**

- Reconcile the vector from owner receipts without trusting a coordinator summary alone.
- Independently recompute the per-authority conservation equation at each relevant boundary.
- Verify every physical allocation identity is counted once and only released after the final exact owner receipt.
- Verify mixed cases do not collapse RETAINED/UNKNOWN to RELEASED.

**Negative schedule:** H2-R4-A03, H2-R4-A08 and H2-R4-A12; DESIGN ONLY / NOT RUN.

**Exact closure predicate**

Every terminal coordinator result enumerates every owner claim exactly once with an exact disposition and receipt reference. The per-owner ledger state and parent/child conservation equation reconcile. RETAINED remains charged; UNKNOWN remains explicitly open; no release is inferred from COMMITTED, task completion or coordinator aggregate success. Independent reconciliation yields the same vector.

**H1/H3 dependency**

- H3 must independently assess coordinator/owner state-machine totality, terminal vectors and conservation.
- H1 dependency exists only where effect/disclosure/sink settlement changes permission or privacy outcomes; H1 must independently review those aspects. This matrix does not infer a security closure from resource accounting.
- Exact external finding IDs are not mapped from outside the sole input.

**R5 text versus evidence**

R5 text change is required to make retained and mixed terminal outcomes first-class and to separate effect terminality from resource terminality. Owner receipts and independent ledger reconciliation must then prove the contract.

**Residual no-go default**

Any RETAINED or UNKNOWN charge remains live. No TERMINAL_RELEASED aggregate result, no parent-charge decrement and no adoption of the affected resource lifecycle until all owners reconcile.

### 4.4 H2-R4-P1-04 — O31/O32 physical resource enforcement evidence

**Preserved severity/status:** P1 / OPEN / OWNER_UNKNOWN.  
**H2 report anchor:** lines 139–156.  
**Upstream anchors recorded in H2 report:** §11.2 lines 589–593; §11.3 lines 595–599; §11.4 lines 601–605; §13 lines 743–747.

**State/field/transition contract required in the next successor**

- For each relevant resource dimension, record the actual authority, owner, issuer, independent verifier, physical enforcement point, topology, unit, accounting boundary, freshness and failure action.
- Enumerate all covered processes and children: scheduler, detached workers, replay, callbacks, device/GPU, DB and recovery workers where applicable.
- Distinguish logical work estimate/admission debit from measured physical execution/charge.
- State hard enforcement versus pressure/throttling versus advisory telemetry. In particular, memory.high pressure is not memory.max hard enforcement.
- Define denial/defer, OOM/limit failure, partial allocation, cancellation and exact release/drain behavior.
- Preserve O31 work/completion frontier and O32 physical enforcement/fairness as separate obligations. Neither closes the other.

**Owner class and dimensions**

- Physical resource authority: CPU/process/cgroup/host boundary and host memory accounting.
- Database resource authority: DB/backend/pool/snapshot/read-pressure boundary.
- Device authority: device and GPU/VRAM boundary.
- WMA work-admission and scheduler authorities: logical work and service/fairness accounting.
- Dimensions remain separate:
  - CPU execution/work and its measured clock/unit;
  - RSS/PSS/cgroup memory charge in owner-defined byte units;
  - retained versus transient/staging memory;
  - DB/read pressure and DB resource occupancy in DB-owner-defined units;
  - disk/host staging bytes;
  - GPU VRAM and device work in device-owner-defined units;
  - queue occupancy and child/fanout accounting.
No numeric cap, SLO or named individual is assigned here.

**Minimum owner evidence**

1. Owner-attested process/cgroup/host/device/DB topology and coverage inventory, including all child, scheduler, replay, callback and recovery workers.
2. Exact unit and accounting boundary for every dimension; source, freshness and collection method.
3. Enforced limit or owner-approved denial/defer policy and the actual failure action at the physical boundary.
4. Before/after measurements for admitted, denied, cancelled, detached-child, recovery and resource-pressure cases.
5. Exact allocation/charge and terminal release/drain receipts; parent/child conservation evidence for each relevant authority.
6. Explicit owner statement of which measures are hard enforcement, pressure signals, estimates or advisory telemetry.

**Independent verifier evidence**

- Independent review of topology coverage against the declared deployed/qualified boundary.
- Reproduction of physical measurements using independent instrumentation or independently controlled collection, with exact run/build/hardware/configuration fingerprints.
- Negative-path evidence that excess work/allocation is denied, deferred or contained at the claimed enforcement point, not merely reported after overrun.
- Independent reconciliation of child/parent charges and release receipts across each separate dimension.
- Independent check that logical estimates are not presented as physical enforcement.

**Negative schedules:** H2-R4-A06, H2-R4-A07 and H2-R4-A10 plus a future explicit child-worker-over-limit schedule; all DESIGN ONLY / NOT RUN.

**Exact closure predicate**

For every capability claiming O31/O32 coverage, each admitted unit is assigned to a declared authority/boundary and dimension-specific unit. All relevant workers and resource consumers are enumerated. Owner evidence proves actual enforcement/failure behavior and fresh physical measurement; independent verification reproduces the measurement and confirms parent/child conservation and terminal release. Any missing dimension, worker or enforcement boundary remains OWNER_UNKNOWN and non-adoptable.

**H1/H3 dependency**

- H3 must independently challenge resource conservation, dimensional boundaries and the claimed logical/physical invariant.
- H1 security/privacy review and O38 remain independent; physical resource evidence cannot close privacy/non-interference obligations.
- O31 and O32 remain separate. No evidence for one is substituted for the other.

**R5 text versus evidence**

Both are required. The next successor must record the owner-defined units, limits/boundaries, coverage and failure semantics without inventing them. The decisive closure is evidence-only in the sense that actual topology, measurements, enforcement and independent verification must be supplied by owners; text cannot substitute.

**Residual no-go default**

OWNER_UNKNOWN. Do not call logical budgets physical limits; do not claim hard CPU/memory/DB/device protection. Keep affected capabilities disabled/deferred or otherwise within the already approved conservative path. No Gate 3 advancement follows from this matrix.

## 5. P2 closure evidence records

### 5.1 H2-R4-P2-01 — Normal QUIESCED-to-DRAINED lifecycle

**Preserved severity/status:** P2 / OPEN.  
**H2 report anchor:** lines 161–167.  
**Upstream anchors recorded in H2 report:** §10.3 lines 550–560; §7.4 lines 428–430.

**State/field/transition contract required in the next successor**

- Define QUIESCED as a precise state: at minimum distinguish non-serving/admission-fenced from fully drained.
- Define the normal transition from QUIESCED to DRAINED for operations requiring full drain; if a class may safely stop at QUIESCED, enumerate that class and the reason.
- Make normal and blocked routes converge on the same complete exact-generation blocker census and terminal receipt semantics.
- Census readers, generation/cache pins, builders, replay, device, DB, provider, sink/effect and any child worker/charge.
- No reclaim/restore based on TTL, heartbeat loss, cancellation or task completion alone.

**Owner class and dimensions**

- Primary: quiesce/restore and generation lifecycle authority.
- Related: cache/pin, allocator/builder, replay/device, database, provider/sink/effect authorities.
- Dimensions: exact generation/fence identity, live blocker count/reference identity, owner charge dimensions and terminal receipt IDs. DB and device counters remain separate from graph generation pin counts.

**Minimum owner evidence**

1. Explicit state/transition contract distinguishing QUIESCED, DRAIN_RECONCILING and DRAINED.
2. Complete generation/fence-scoped blocker inventory with owner and terminal state.
3. Exact owner drain/release/lease-transfer receipts for every blocker class.
4. Evidence that a late blocker or receipt reopens/reconciles only the exact generation/attempt and cannot affect a successor.
5. Normal-path and blocked-path evidence converging to the same drain predicate.

**Independent verifier evidence**

- Independently recompute census completeness from the declared owner source inventories.
- Verify no reader/pin/backend/builder/provider/effect remains before DRAINED/reclaim/restore.
- Verify a timeout/expired heartbeat/late receipt does not manufacture a drain completion.

**Negative schedules:** H2-R4-A04 and H2-R4-A10; DESIGN ONLY / NOT RUN.

**Exact closure predicate**

QUIESCED has a documented meaning distinct from DRAINED. Every full-drain operation proceeds through complete blocker reconciliation, with exact-generation receipts from all owner classes. DRAINED is accepted only when the independently checked blocker census is empty and all resource/effect obligations are terminal.

**H1/H3 dependency**

- H3 must independently review transition totality and recovery ordering.
- H1 must independently review deletion/copy-fence and sink/provider blockers where they affect protected data or effects; H2 does not close those gates.
- Exact external finding IDs are not assigned.

**R5 text versus evidence**

R5 text change required to define state meaning and normal drain path. Owner census/receipts and independent verification are required for actual DRAINED claims.

**Residual no-go default**

Remain QUIESCED/QUIESCE_BLOCKED/RESTORE_BLOCKED and non-serving as applicable. No reclaim, restore-to-SERVING or resource release based on timeout alone.

### 5.2 H2-R4-P2-02 — Typed multidimensional WMA budget and parent/child settlement

**Preserved severity/status:** P2 / OPEN.  
**H2 report anchor:** lines 169–177.  
**Upstream anchors recorded in H2 report:** §2.2 lines 100–104; §8.5 lines 512–515; §11.3 lines 595–599.

**State/field/transition contract required in the next successor**

- Define WorkBudgetVectorV1 with per-dimension unit, authority/incarnation, scope, epoch/clock, upper bound, reserved amount, actual debit, residual, child allocation identity and terminal settlement receipt.
- Keep distinct at least the dimensional classes already raised by H2: candidate/edge inspections, CPU time, retained bytes, transient bytes, DB/read pressure, queue occupancy and device work.
- Classify each dimension as estimate, admission quota or physical charge; these have different semantics.
- Define parent→child reservation, debit, cancellation, retry, partial completion, residual return and owner receipt per dimension.
- Recursive fanout may not multiply the parent's share; a child must inherit a bounded residual or obtain an owner grant for each applicable dimension.
- Define clock-domain and epoch for time-based units and fairness/expiry where relevant.

**Owner class and units**

- Primary: WMA work-admission authority.
- Related: CPU/process, memory allocator, DB, device and scheduler authorities for their respective dimensions.
- Units must be owner-defined and dimension-specific: counts for candidate/edge visits; time units for CPU work/measurement; bytes for memory categories; DB-owner-defined pressure units; counts or time/slot units for queue occupancy; device-owner-defined work/VRAM units.
- This list is dimensional, not a claim that these budgets currently exist or have accepted values.

**Minimum owner evidence**

1. Versioned per-dimension budget schema with explicit unit and accounting boundary.
2. Owner grant/debit/refund/settlement receipts for parent and every child/fanout/retry.
3. Evidence that child cancellation/retry does not drop outstanding work or release another attempt's charge.
4. Separate physical evidence for any dimension claimed as physical enforcement.
5. Conservation reconciliation per authority/dimension, not an aggregate scalar total.

**Independent verifier evidence**

- Recompute each dimension's parent/child balance from owner receipts.
- Confirm unlike units are never summed or converted without an owner-approved conversion.
- Exercise adversarial parent resize, concurrent child debit and cancellation/retry interleavings.
- Independently verify that physical dimensions are supported by physical boundary evidence, not estimates.

**Negative schedules:** H2-R4-A06 and H2-R4-A12; DESIGN ONLY / NOT RUN.

**Exact closure predicate**

Every applicable work/resource dimension has one owner-defined unit and authority, exact parent/child allocation identity and complete grant/debit/settlement receipts. The conservation rule holds independently per dimension and attempt; no detached child or retry is uncharged and no unlike units are combined.

**H1/H3 dependency**

- H3 must independently challenge typed state/transition totality and the conservation properties.
- H1 security/privacy review remains separate; a work budget does not prove safe disclosure or O38.
- Exact external finding IDs are not mapped.

**R5 text versus evidence**

R5 text change required for the vector schema and per-dimension state machine. Owner unit/budget contracts, receipts and independent conservation checks are also required. No numeric thresholds may be introduced without approval.

**Residual no-go default**

Unknown dimension or missing child receipt means deny/defer that work dimension or keep its charge held. No scalar "remaining work" may authorize an unknown CPU, memory, DB or device allocation.

### 5.3 H2-R4-P2-03 — Expired provider permit must not become usable again by reconciliation

**Preserved severity/status:** P2 / OPEN.  
**H2 report anchor:** lines 179–185.  
**Upstream anchor recorded in H2 report:** §6.5 lines 342–360.

**State/field/transition contract required in the next successor**

- Distinguish historical grant confirmation from currently usable capacity authorization.
- Once a permit validity interval expires, it is non-usable for new send/dispatch.
- Reconciliation may establish historical CONSUMED, RELEASED or DENIED_NO_GRANT, or retain an unresolved charge; it may not silently revive the old permit as usable GRANTED.
- Any same-attempt renewal or replacement authorization needs an explicit capacity-owner transition, fresh validity/expiry and exact binding/fence/preimage.
- A late callback/send remains attached to the original attempt and cannot consume a renewed permit by alias.

**Owner class and units**

- Primary: Provider / sink capacity authority.
- Related: per-recipient effect/egress authority.
- Dimensions: recipient/route incarnation, permit ID, owner fence, integer capacity quantity and its owner-defined unit, expiry clock-domain and terminal receipt identity.

**Minimum owner evidence**

1. Provider-owned state transition table separating EXPIRED_UNRESOLVED from usable GRANTED.
2. Exact expiry and renewal receipt with same-attempt binding and fresh validity boundary, if renewal is supported.
3. Same-attempt terminal capacity receipts for consume/release/deny-no-grant; unknown charge remains held.
4. Evidence that late callback/send cannot use an expired or superseded permit.
5. Proof that capacity is not released/reused while effect outcome may have escaped.

**Independent verifier evidence**

- Recompute permit validity at the send boundary using the declared monotonic clock.
- Verify historical reconciliation does not create a new send authorization.
- Check late-response, expiry and renewal interleavings against exact recipient/attempt identities.
- Verify capacity charge settlement exactly once.

**Negative schedule:** H2-R4-A05; DESIGN ONLY / NOT RUN.

**Exact closure predicate**

An expired permit is never usable after its validity boundary. It may become usable only through an explicit owner-issued fresh renewal/replacement authorization bound to the exact attempt and a fresh expiry/fence. Unknown possible effects retain the charge and cannot be reused.

**H1/H3 dependency**

- H3 must independently verify permit/effect transition totality and expiry fencing.
- H1 must review any disclosure/sink authorization interaction; this matrix does not grant privacy/security signoff.
- Exact external finding IDs are not assigned.

**R5 text versus evidence**

R5 text change required to make historical grant state and usable permit state non-ambiguous. Provider expiry/renewal receipts and independent late-callback verification are also required.

**Residual no-go default**

EXPIRED_UNRESOLVED remains non-usable and charged. No new send or capacity reuse without exact owner settlement or fresh valid authorization.

### 5.4 H2-R4-P2-04 — Fairness denominator and eligibility snapshot

**Preserved severity/status:** P2 / OPEN.  
**H2 report anchor:** lines 187–193.  
**Upstream anchor recorded in H2 report:** §11.4 lines 601–605.

**State/field/transition contract required in the next successor**

- Define a versioned eligibility predicate and the exact frontier/event at which a logical request enters a fairness cohort.
- Freeze cohort membership for a named observation window; define treatment of requests rejected/cancelled before eligibility.
- Count logical requests, attempts and service opportunities separately.
- Define retry/requeue deduplication and how cancellation, defer, denial and in-progress status affect the denominator.
- Bind aging clock/rule, service-progress event, priority inversion and starvation predicate to the same policy revision.
- Dequeue and transport ACK remain non-progress unless an owner explicitly defines another semantic service event.

**Owner class and units**

- Primary: Scheduler / fairness authority.
- Related: WMA work-admission authority for attempt accounting.
- Dimensions: logical-request count, attempt count, cohort size, service-progress event count, observation window and monotonic aging clock; all numeric thresholds and aging rules remain owner-defined.

**Minimum owner evidence**

1. Owner-approved FairnessPolicyV1 with eligibility predicate, cohorts, denominator, aging, priority inversion, starvation threshold and liveness assumptions.
2. Immutable cohort snapshots and event records for enqueue/admit/defer/retry/cancel/reject/complete/service progress.
3. Evidence that logical requests and attempts are counted separately and requeues do not silently create/destroy cohort members.
4. Owner-approved observation window and terminal outcome definitions.

**Independent verifier evidence**

- Independently recompute denominators from exact cohort/event snapshots.
- Verify same workload history gives the same starvation/aging decision.
- Check rejected/cancelled-before-eligibility and retry/requeue cases under the declared predicate.
- Verify the service-progress event is not merely dequeue or transport ACK.

**Negative schedule:** H2-R4-A09; DESIGN ONLY / NOT RUN.

**Exact closure predicate**

Every fairness result names one policy revision, frozen cohort, eligibility frontier, denominator, observation window, logical-request/attempt split and service-progress events. Independent recomputation yields the same denominator and starvation/liveness result under the declared conditional assumptions.

**H1/H3 dependency**

- H3 may independently review the fairness/liveness assumptions and formal properties; no H3 conclusion is implied by this matrix.
- H1/O38 is separate: fairness telemetry or cohort data must not be treated as privacy-safe merely because it measures service. H1/O38 review remains required for any observable privacy implications.
- Exact external finding IDs are not mapped.

**R5 text versus evidence**

R5 text change required for the eligibility frontier, cohort snapshot and denominator rules. Owner-approved policy and measured event evidence are required for closure. No starvation threshold is invented here.

**Residual no-go default**

Fairness remains OWNER_UNKNOWN. No fairness guarantee, starvation-free claim or numeric scheduler promise may be made.

### 5.5 H2-R4-P2-05 — PeakReservation allocation-start guard

**Preserved severity/status:** P2 / OPEN.  
**H2 report anchor:** lines 195–201.  
**Upstream anchors recorded in H2 report:** §7.3 lines 413–428; §11.2 lines 589–593.

**State/field/transition contract required in the next successor**

- Define immutable PeakReservationV1 for exact old/new generation, dirty block set, compaction scratch/overlay, cache skin, WMA frontier/lineage, hydration/output, host staging, device staging and concurrent-builder budget.
- Every allocator entry point must atomically consume from this reservation before its first physical allocation.
- Late child, callback, replay or device allocations require an exact child reservation before allocation.
- Reservation insufficiency denies/defer before physical allocation; no optimistic allocation followed by accounting.
- Bind every allocation to owner/allocation identity and exact release receipt.
- Define how simultaneous builders contend for and consume the same shared peak envelope.

**Owner class and units**

- Primary: Allocator / compaction authority.
- Related: cache, WMA, process/cgroup/host/device and DB authorities for the dimensions they physically own.
- Dimensions: actual allocation units defined by each owner (bytes/pages/slots/VRAM or other boundary-specific units), generation identity, dirty-block set, concurrent builder count and owner clock. Units must not be merged across authorities.

**Minimum owner evidence**

1. Owner contract for PeakReservationV1, per-dimension quantity and atomic consume-before-allocate gate.
2. Reservation receipts bound to exact generation, dirty set, scratch/overlay/cache/WMA/device allocations and builder identity.
3. Evidence every allocator/callback/child entry point is behind the reservation gate.
4. Physical peak-overlap measurements including old pinned generation, replacement blocks, delta/tombstones, scratch, concurrent builders, cache, WMA and staging.
5. Exact allocation/release receipts proving each charge is settled once; no overdraw or unreserved allocation.

**Independent verifier evidence**

- Independently compare allocator call-surface inventory with reservation-gate coverage.
- Reconcile reserved amount, actual allocation and residual per dimension.
- Verify concurrent builders cannot both spend the same residual and late callbacks cannot allocate after parent cancellation without a child reservation.
- Independently inspect peak measurements and their topology/units.

**Negative schedules:** H2-R4-A07, H2-R4-A08, H2-R4-A11 and H2-R4-A12; DESIGN ONLY / NOT RUN.

**Exact closure predicate**

Every physical allocation path is guarded by a prior exact PeakReservation and atomic per-dimension consume. Concurrent and late child allocations cannot exceed owner-approved residual; every allocation has one identity and one terminal release receipt. Physical overlap stays within owner-defined boundary and is independently measured.

**H1/H3 dependency**

- H3 must independently review admission/conservation and the ordering between reservation, allocation, pin and retirement.
- H1 review remains separate for any cache/deletion/privacy behavior; PeakReservation closure does not validate ACL or O38.
- Exact external finding IDs are not assigned.

**R5 text versus evidence**

R5 text change required for the reservation object, allocation-start transition and child/concurrent-builder semantics. Owner allocator coverage, receipts, physical overlap measurements and independent verification are also required.

**Residual no-go default**

Deny/defer before allocation if reservation or owner boundary is missing/insufficient. No unreserved allocation, no release on timeout alone and no adoption of peak-memory claims without measured owner evidence.

## 6. P3 advisory measurement record

### 6.1 H2-R4-P3-01 — Versioned cohort measurement manifest

**Preserved severity/status:** P3 / ADVISORY.  
**H2 report anchor:** lines 205–209.  
**Upstream anchors recorded in H2 report:** §2.2 lines 96–104; §§11.3–11.4 lines 595–605; §13 lines 743–750.

**Evidence plan**

Before any performance or SLO claim, pin one versioned cohort manifest containing workload inputs, request mix, concurrency distribution, hardware/topology, cache and compaction state, source cut/generation, retry/defer/deny/cancel/unknown denominators, clock sources, toolchain and run IDs. Include independent runs and sample sizes, accepted uncertainty/confidence intervals, p50/p95/p99/max (and p99.9 only where the owner-approved protocol requires it), cold/warm cohorts and ingress-to-terminal as well as scheduled-to-terminal clocks.

Owner class: performance/SLO and measurement authority, with independent evaluator. Units, sample sizes and thresholds are owner-approved, not introduced here.

**Minimum evidence**

- Manifest hash and exact run/input/configuration fingerprints.
- Owner-defined cohorts and denominator covering terminal outcomes.
- Raw measurement sources and freshness.
- Independent reproducibility/analysis, with uncertainty and exclusions stated.

**Negative schedule:** measurement cohort changes mid-run or omits deferred/denied/unknown requests; DESIGN ONLY / NOT RUN.

**Closure predicate**

Any performance claim is reproducible from a versioned, complete cohort manifest with transparent terminal denominators and independent analysis. This advisory does not itself close P1/P2 or authorize an SLO.

**H1/H3 dependency**

No H1 or H3 finding is closed by measurement. If measurement outputs or cohorts expose privacy-sensitive data, the relevant independent privacy/O38 gate remains separate.

**R5 text versus evidence**

Evidence package / measurement appendix change is normally sufficient. R5 architecture text changes only if owner-approved measurement policy alters a resource state, admission or fairness contract.

**Residual default**

No quantitative performance/SLO claim. P3 remains advisory until owner protocol and reproducible evidence exist.

## 7. Cross-finding dependency map

This section records cross-role dependencies at the level supported by the sole H2 report and this task's scope. It deliberately does not invent H1/H3 finding IDs or claim that either role has closed anything.

| H2 finding | H1 dependency class | H3 dependency class | Non-substitution rule |
|---|---|---|---|
| P1-01 cache hit-use | ACL/deletion/copy-fence and privacy effect of cached reads; H1 verdict required separately | guard/invalidation/retirement ordering and concurrency totality | H2 hit-use/resource guard does not close security/privacy or formal correctness |
| P1-02 permit/egress | disclosure, sink/recipient and possible-escape authorization | crash-cut, replay and effect-state totality | H2 recovery/charge chain does not establish disclosure authorization |
| P1-03 retained/mixed settlement | only where effect/sink status and protected disclosure are coupled | coordinator/owner totality and parent-child conservation | resource terminal vector cannot imply effect/security terminality |
| P1-04 physical O31/O32 | O38/privacy is separate and not inferred from resource data | formal resource invariants may be challenged independently | physical enforcement does not close O38; logical work debit does not prove enforcement |
| P2-01 quiesce/drain | deletion/copy/sink/provider blockers remain under H1 scope | quiesce/restore transition totality | QUIESCED/DRAINED evidence does not prove deletion or privacy closure |
| P2-02 WMA budget | no permission/privacy inference from budget admission | typed units, debit and conservation may need formal review | resource budget does not validate taint or ACL |
| P2-03 provider expiry | recipient/sink authorization remains H1 scope | permit/effect transition totality | capacity validity is not disclosure permission |
| P2-04 fairness | observer/cohort leakage remains H1/O38 scope | liveness/fairness proof may be separately required | denominator evidence does not prove non-interference |
| P2-05 peak reservation | cache/deletion behavior remains H1 where applicable | admission/pin/retirement ordering may be formally reviewed | reservation gate does not establish privacy or current ACL |
| P3-01 measurement manifest | privacy review remains separate if metrics are observable or sensitive | no automatic H3 closure | reproducible performance data closes neither H1 nor H3 by itself |

**Boundary:** exact H1/H3 report identifiers, severities and status are not crosswalked here because those sources are excluded by the sole-input task. H0/H1/H3 must establish their own exact-hash mappings in their authorized review work.

## 8. Evidence sequencing and acceptance rule

A safe closure sequence for each finding is:

1. **Successor contract:** the relevant R5 clause states the typed fields, owner class, units, transition guards and non-terminal behavior without inventing owners or budgets.
2. **Owner attestation:** actual authority owner identifies its scope, incarnation, issuer, units, boundary, freshness and terminal receipt schema.
3. **Owner evidence:** exact receipts, physical measurements or durable transition evidence for the required positive and negative cases.
4. **Independent verification:** a verifier separate from issuer/implementer checks exact artifacts, identities, event ordering, unit consistency and required negative cases.
5. **Cross-role review:** H1 and H3 independently inspect only their assigned concerns; no H2 matrix row substitutes for their signoff.
6. **Architect disposition:** H0 records technical disposition separately from report-quality acceptance.

A finding remains OPEN if any required owner, unit, receipt, worker boundary, negative case, independent verifier or cross-role decision is unknown. A finding does not close when the text merely names a state or invariant.

## 9. Status preservation and non-claims

- P0=0 / P1=4 / P2=5 / P3=1 are retained exactly from the H2 R4 review.
- P1-01 through P1-04 remain OPEN.
- P2-01 through P2-05 remain OPEN.
- P3-01 remains ADVISORY.
- Technical disposition remains MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN.
- No finding is declared VERIFIED or CLOSED by this matrix.
- No owner is appointed or named; all unresolved owner identities/units/limits remain OWNER_UNKNOWN.
- No numeric limit, SLO, fairness threshold, budget or physical enforcement claim is introduced.
- All negative schedules and closure predicates are DESIGN ONLY / NOT RUN.
- No H1 privacy/security/O38 verdict or H3 formal-correctness verdict is issued.
- No implementation, tests, proofs, model checking, build, benchmark, runtime, DB/SQL, host/VM, network, restore, deployment or indexing work was performed.
- Gate 3 remains NOT PASSED; Stage B remains NOT STARTED / NO-GO; disposable target remains NOT QUALIFIED; Stage C remains EXCLUDED.

**Final matrix disposition:** reference plan for a future R5 successor and owner-evidence collection only. No technical adoption or implementation authority is granted.

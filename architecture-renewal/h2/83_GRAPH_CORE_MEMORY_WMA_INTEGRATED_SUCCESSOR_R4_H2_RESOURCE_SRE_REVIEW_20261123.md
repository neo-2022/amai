# Amai Graph Core + Memory/WMA R4 — H2 Resource/SRE Review

**Artifact ID:** AMAI-GRAPH-CORE-MEMORY-WMA-INTEGRATED-SUCCESSOR-R4-H2-RESOURCE-SRE-REVIEW-20261123  
**TaskCtl:** AMAI-20261123-7d59b41e  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Review role:** H2 — data consistency, concurrency, resource accounting, performance, SRE and recovery  
**Date:** 2026-11-23  
**Disposition:** MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN  
**Status:** Static exact-hash design review only

## 0. Executive decision

R4 is a meaningful successor to R3. It closes several important specification gaps at the level of proposed contracts: the immutable operation binding is broader; authority-candidate completeness is explicit; owner-local and coordinator reservation sagas are separated; provider capacity has a distinct lifecycle; the egress boundary is represented; cache fill publication uses compare-and-publish; cache occupancy counters are separated; parent/child charge conservation and peak-overlap reservation are stated; and quiesce/restore recovery is more explicit.

That progress does not establish that the proposed transitions are executable, linearizable or physically enforced. The review identifies **P0=0, P1=4, P2=5, P3=1**. The P1 issues affect cache freshness under concurrency, crash-safe effect/resource settlement, terminal accounting for retained allocations, and the still-unknown physical resource enforcement boundary. They must be resolved before technical adoption.

**Recommendation: MODIFY / WITHHOLD.** R4 is not ready to freeze or authorize implementation. The design remains DESIGN ONLY. All proposed invariants and schedules below are DESIGN ONLY / NOT RUN.

## 1. Exact input, custody and verification

### 1.1 Sole input

- Path: architecture-renewal/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_DRAFT_20261123.md
- SHA-256: b8819a95103d4c9c2c18bf988339080f074c2fc240b9c0bd8bbf147e30251976
- Physical lines: 804
- Bytes: 80,684
- File type: regular file
- Mode: 0600
- Inode: 113119117

### 1.2 Read and lease protocol

The required H1 dependency AMAI-20261123-0387a99d was confirmed DONE through its TaskCtl record. The H0 activation also independently confirmed the R4 six-field source pin and exact-path lock census zero before H2 began.

The first official claim.sh invocation was safely refused because six active H2 TaskCtl sessions existed and an explicit session identifier was required. A read-only TaskCtl database query confirmed exactly one active H2 session marked current_connection=1. The official one-file atomic claim.sh was then invoked with that current session and succeeded for the sole R4 input, TTL 60 minutes. No claim-next operation was used.

Before reading the source body, the H2 independent exact-path locks.sh census confirmed the single R4 source lease was active under the current H2 role. The output path was absent.

The source was read sequentially in contiguous non-overlapping ranges:
- 1–100
- 101–200
- 201–300
- 301–400
- 401–500
- 501–600
- 601–700
- 701–800
- 801–804

A subsequent read at offset 805 returned empty EOF.

POST matched PRE on all six pins: SHA-256, physical line count, file type, mode, byte count and inode. The output path remained absent at the end of source read.

### 1.3 Scope boundary

This is an H2-only static review of data consistency, concurrency, resource accounting, performance, SRE and recovery. No H1 security/privacy verdict, O38 verdict, H3 formal-correctness verdict or owner signoff is issued. The review does not read the H1 report, R3, H3 materials, Crosswalk R2 D2 lines 201–386, or any other source document.

No product source/code, schema, DDL, SQL, database, test, fixture, proof, model checker, benchmark, build, runtime, host, VM, network, restore, deployment, service or indexing operation was run.

## 2. What R4 improves

The following improvements are real textual advances in the R4 design, but remain proposals rather than implementation evidence:

1. Sections 4.1–4.4 define a wider immutable operation/attempt binding, deterministic tagged encoding, immutable authority-registry snapshot and explicit VALUE / NOT_APPLICABLE / UNKNOWN semantics.
2. Sections 6.3–6.4 separate owner-local reservation state from coordinator saga state and preserve partial grants through compensation/reconciliation.
3. Section 6.5 separates ProviderCapacityPermit from general resource reservations and ties uncertainty to a recipient effect.
4. Sections 6.6–6.7 represent the possible-escape boundary, COMMIT_UNKNOWN and FENCED_PENDING_RECONCILIATION.
5. Sections 7.3–7.6 define dirty-block compaction publication, separate used_length / spare_capacity / allocated_slots and propose generation-token compare-and-publish for cache fills.
6. Sections 7.4, 11.1 and 11.2 distinguish generation pins, DBResourceDrain, parent/child conservation, shared/COW allocation identity and peak-overlap reservation.
7. Sections 8.5 and 11.3 broaden WMA work accounting to include rejected/duplicate scans, child/fanout, scheduler, device, DB, retry, cancellation and fallback work.
8. Sections 10.3–10.4 provide explicit non-serving quiesce/restore recovery paths and guarded restoration to SERVING.

These improvements reduce specification ambiguity, but do not close the findings below.

## 3. Findings summary

| ID | Severity | Area | Required disposition |
|---|---:|---|---|
| H2-R4-P1-01 | P1 | Adjacency-cache hit versus invalidation linearization | Define an atomic hit-use guard/lease that is serialized with invalidation through the last protected use |
| H2-R4-P1-02 | P1 | One-use permit consume versus EgressTicket crash gap | Make the transition atomic or define a durable same-attempt intermediate/reconciliation state |
| H2-R4-P1-03 | P1 | Coordinator terminal settlement for RETAINED and mixed owner outcomes | Add an explicit retained/mixed terminal disposition vector and charge-preserving settlement |
| H2-R4-P1-04 | P1 | O31/O32 physical resource enforcement evidence | Supply owner-defined units, hard boundaries, topology and independently verified enforcement/measurement evidence |
| H2-R4-P2-01 | P2 | Normal QUIESCED-to-DRAINED lifecycle | Define whether QUIESCED is only admission-fenced or fully drained; provide the complete normal drain path |
| H2-R4-P2-02 | P2 | Typed multi-dimensional WMA budget and child settlement | Specify per-dimension units, debit/reservation/settlement and parent-child conservation |
| H2-R4-P2-03 | P2 | Expired provider-capacity permit reconciliation | Prevent an expired permit from returning to usable GRANTED without explicit renewal/new validity |
| H2-R4-P2-04 | P2 | Fairness denominator and eligibility instant | Freeze eligibility cohorts and define how cancelled/rejected/retried requests affect starvation metrics |
| H2-R4-P2-05 | P2 | Peak-overlap reservation guard | Turn reserve-before-allocate into an explicit owner-checked state transition covering each allocator and concurrent builder |
| H2-R4-P3-01 | P3 | Measurement/evidence reproducibility | Add a future owner-approved cohort manifest and baseline protocol before making performance claims |

## 4. P1 findings

### H2-R4-P1-01 — Cache hit validation is not yet a linearized cache use

**Source anchors:** §7.4 line 428; §7.6 lines 446–461, especially 459–461.

**Finding.** R4 correctly serializes invalidation with fill publication and requires a hit to validate the current token and protected admission. However, the specified hit operation is still phrased as a validation before expansion/score/count/hydration/effect. It does not define an atomic hit-use lease, read guard or equivalent linearization point that prevents invalidation from winning after token validation but before the cached adjacency influences a protected decision.

The statement that hit, invalidation, eviction and generation retirement all participate in one lifecycle ordering is an intended property, not a complete operation protocol. The generation AcquirePin rule in §7.4 protects generation lifetime against retirement; it does not by itself prove the cache entry's ACL/deletion token remains current through the hit's semantic use.

**Failure schedule.**
1. Reader obtains token T and verifies T equals the cache's current token.
2. Reader pauses before using the adjacency members in expansion/ranking/count.
3. Deletion, ACL or generation invalidation advances the current token to T+1.
4. Reader resumes and consumes the adjacency under the earlier successful validation.
5. The result may include a member or degree derived from the invalidated view even though the invalidation completed first.

**Required amendment.** Define a CacheHitUseGuardV1 (or equivalent) with cache incarnation, entry identity, generation/cut, token digest, principal/scope/deletion frontiers, read-use attempt and an owner-issued linearization position. Acquiring the guard must atomically compare the token and register the reader against the same authority that serializes invalidation. The guard must cover the entire protected use of the cached adjacency, or the consumer must revalidate at each later semantic boundary under an explicit ordering. Invalidation must prevent new old-token guards and must not report completion/reclaim until existing guards have terminal release receipts. Define timeout, abandoned-reader and retry semantics without treating heartbeat expiry as drain proof.

**Falsifiable invariant.** For every protected cache hit, either the hit-use guard linearizes before invalidation and is accounted as an old-generation reader until terminal release, or invalidation linearizes first and the hit is denied/missed. No hit may validate T, lose the race to T+1, and subsequently use data under T.

### H2-R4-P1-02 — Permit consumption and EgressTicket persistence have an unspecified crash window

**Source anchors:** §6.6 lines 368–380, especially steps 1–5 at lines 372–375; §6.3 lines 305–310; §6.5 lines 354–359.

**Finding.** The egress protocol first atomically consumes the one-use disclosure permit under the current fence, then persists the same-attempt EgressTicket and SUBMISSION_MAY_HAVE_ESCAPED record, and only then opens the send boundary. The text does not state that permit consumption and ticket persistence are one atomic owner transaction, nor does it define the durable intermediate state if the process crashes after step 2 but before step 3.

The protocol remains conservative about actual network escape, but the crash gap can leave a consumed/charged one-use permit with no durable EgressTicket record. The resource/capacity settlement and same-attempt recovery obligations for this state are not specified. A local inference that the send could not have started is insufficient unless the egress owner also fences every worker/retry and issues NO_SUBMIT under the exact attempt.

**Required amendment.** Either:
- commit permit consumption and the EgressTicket/SUBMISSION_MAY_HAVE_ESCAPED intent in one owner-controlled durable transaction; or
- add an explicit state such as PERMIT_CONSUMED_TICKET_PENDING, with exact attempt/payload/recipient/fence identity, an owner-query transition table and charge rules.

The state must reconcile the permit owner, egress owner, provider-capacity owner and sink owner under the same operation/attempt. No replacement permit, new key, capacity release or new send may occur while the consumed permit/ticket outcome is unresolved. Recovery must prove either that the ticket was durably created and the send is reconciled, or that no ticket/send can ever be created by a detached worker and the relevant owners have returned terminal no-effect/no-submit receipts.

**Falsifiable invariant.** A crash at every persistence boundary from permit consume through EgressTicket persistence has one durable same-attempt state. None of those schedules can produce an unrecorded send, a free retry, a prematurely released capacity charge or an unaccounted consumed permit.

### H2-R4-P1-03 — Coordinator terminal states omit retained and mixed terminal settlement

**Source anchors:** §6.3 lines 305–310; §6.4 lines 317–340, especially lines 333–340; §11.1 lines 583–587.

**Finding.** The owner-local state machine expressly distinguishes CONSUMED from RETAINED and says a retained allocation converts to a retained ledger rather than being silently released. The coordinator terminal table, however, only names TERMINAL_RELEASED, TERMINAL_CONSUMED and DENIED_NO_GRANTS. The RUNNING completion edge is COMMITTED or TERMINAL_CONSUMED. It has no explicit TERMINAL_RETAINED or TERMINAL_MIXED owner-vector disposition.

Section 6.4 says the coordinator preserves a per-owner mixed result including RELEASED, DENIED_NO_GRANT, CONSUMED, RETAINED and UNKNOWN. That is useful, but the end-of-saga state does not say how a terminal operation retains live physical child charges while some other owner charges are released or consumed. It is therefore unclear whether TERMINAL_CONSUMED includes retained objects, whether COMMITTED means only the effect or also the resource saga, and which owner receipt set closes the coordinator saga while the retained allocation remains charged.

**Required amendment.** Add a typed terminal settlement vector for every owner/resource claim, including RELEASED, DENIED_NO_GRANT, CONSUMED, RETAINED and any still-UNKNOWN state. Define explicit coordinator outcomes such as TERMINAL_RETAINED and TERMINAL_MIXED (or a canonical terminal vector with an independently checked aggregate state). Bind the terminal vector to the operation/attempt, parent/child allocation identities, dimensions, units, authority incarnations and receipt digests. A terminal task/effect must not imply resource release. A retained allocation remains charged in its retained owner ledger until its separate exact release receipt.

**Falsifiable invariant.** For every terminal coordinator result, every owner claim is represented exactly once as released, denied-no-grant, consumed, retained or unknown; no retained/shared/COW allocation disappears from the parent ledger, and no released amount is counted twice.

### H2-R4-P1-04 — O31/O32 physical limits and enforcement remain OWNER_UNKNOWN

**Source anchors:** §11.2 lines 589–593; §11.3 lines 595–599; §11.4 lines 601–605; §13 lines 743–747.

**Finding.** R4 explicitly distinguishes logical work debit from physical CPU enforcement and correctly states that memory.high is a pressure/throttling signal rather than a hard cap and memory.max is a separate enforcement boundary. It also says that neither is claimed for Amai without owner-backed host evidence. That is accurate, but it leaves the key adoption dependency unresolved: no named owner, physical topology, exact units, hard boundaries, worker coverage, denial/failure action, telemetry freshness or independent evidence is supplied.

The same unknown applies to process/cgroup/device/DB/recovery worker accounting and fairness. A proposed work estimate, a reservation ledger or a resource label is not evidence that actual allocations and child workers are constrained at the host/process/DB/device boundary.

**Required evidence before adoption.** Owners must provide, separately for each relevant dimension:
- authority, issuer, verifier and physical enforcement point;
- exact unit, accounting boundary and allocation identity;
- process/cgroup/host/device/DB topology including detached children, scheduler, replay, callback and recovery workers;
- hard limit or owner-approved denial/defer policy and the actual failure action;
- freshness, measurement source and full terminal release/drain semantics;
- parent/child conservation evidence and independently checked negative-path evidence.

CPU, RSS/cgroup memory, DB/read pressure, disk/host staging and GPU VRAM remain separate dimensions. Do not substitute logical byte counts for physical charges or memory.high pressure for a memory.max hard bound.

**Falsifiable invariant.** Every admitted work/allocation unit is covered by an owner-attested physical boundary or explicitly remains OWNER_UNKNOWN and non-adoptable; no unbounded detached child, device callback, DB reader or recovery worker can outlive its accounting record.

## 5. P2 findings

### H2-R4-P2-01 — Normal QUIESCED path has no explicit drain completion semantics

**Source anchors:** §10.3 lines 550–560, especially lines 552–557; §7.4 lines 428–430.

**Finding.** The normal path is SERVING → QUIESCE_REQUESTED → FENCING → QUIESCED. The blocked path is QUIESCE_BLOCKED → DRAIN_RECONCILING → DRAINED. The text does not state whether QUIESCED is only an admission/write fence or also proves all readers, pins, cache references, DB snapshots, builders and resource charges are drained. Nor does it define a normal QUIESCED → DRAIN_RECONCILING → DRAINED path when maintenance/restore requires a fully drained system.

**Required amendment.** Define QUIESCED as a precise non-serving admission/fence state, separately from DRAINED. Add the normal drain path (or explicitly state which operations may safely stop at QUIESCED and why). Both normal and blocked paths must use the same complete exact-generation blocker census and owner terminal receipts for readers, pins, builders, cache, replay, device, DB, provider and effect resources.

### H2-R4-P2-02 — WMA work budget is described as a whole-path envelope but not as a typed resource vector

**Source anchors:** §2.2 lines 100–104; §8.5 lines 512–515; §11.3 lines 595–599.

**Finding.** R4 enumerates the correct classes of end-to-end work, including rejected/duplicate scans, fanout, scheduler, device, DB, retry, cancellation, reconciliation and fallback. It also says children inherit a bounded parent residual or obtain their own owner grant. It does not define the dimensional budget vector and exact debit/settlement semantics: for example, how candidate/edge inspections, CPU time, retained bytes, transient bytes, DB pressure, queue occupancy and device work are separately reserved, debited, refunded or settled; how a child obtains and returns each dimension; and which clock/unit authority governs deadlines and aging.

A scalar “work” residual cannot safely add unlike units. A CPU estimate cannot replace a DB read-pressure charge, and a candidate-count ceiling cannot bound memory/allocator overlap.

**Required amendment.** Define WorkBudgetVectorV1 with typed dimension/unit/authority/incarnation, scope, epoch, bound, reservation, actual debit, residual, child allocation identity, retry/cancel treatment and terminal owner receipt. For each dimension, specify whether it is an upper-bound work estimate, an admission quota or an actual physical charge; never merge these classes.

### H2-R4-P2-03 — EXPIRED_UNRESOLVED permit recovery does not state the renewal/usable-expiry rule

**Source anchors:** §6.5 lines 342–360, especially lines 354–359.

**Finding.** A granted provider permit that expires before the owner proves no effect becomes EXPIRED_UNRESOLVED and is not reusable. It then enters RECONCILING, whose terminal possibilities include GRANTED. The text does not state whether a same-attempt owner response can return an expired permit to usable GRANTED, or whether GRANTED in this branch merely means a historical reservation awaiting a new validity/expiry. This ambiguity matters for capacity reuse and late callback/send behavior.

**Required amendment.** Distinguish historical grant confirmation from a currently usable permit. Once the original validity boundary has expired, the permit must not authorize a new send unless the capacity owner issues an explicit same-attempt renewal or a new capacity permit with a fresh expiry/fence and exact preimage. Reconciliation may prove CONSUMED, RELEASED or DENIED_NO_GRANT; an expired permit that is still held must remain non-usable until the owner settles or renews it.

### H2-R4-P2-04 — Fairness denominator needs a fixed eligibility snapshot

**Source anchors:** §11.4 lines 601–605.

**Finding.** The eligible denominator includes queued, admitted, deferred, retried, cancelled, rejected and in-progress logical requests, while attempts are separately charged. The text does not define when a request enters the eligible cohort, how a cancellation or rejection before service eligibility is treated, how requeues/retries are deduplicated into logical request versus attempt counts, or how denominator membership is frozen for an observation window. A changing denominator can conceal or invent starvation.

**Required amendment.** Define a versioned eligibility predicate and cohort snapshot at a named admission/scheduling frontier. Separate logical requests, attempts and service opportunities. Specify whether pre-admission rejected/cancelled requests enter the denominator and why. Preserve cohort membership and service-progress event IDs for the full observation window; transport ACK and dequeue remain non-progress as stated.

### H2-R4-P2-05 — Peak-overlap reservation needs an explicit allocation-start guard

**Source anchors:** §7.3 lines 413–428; §11.2 lines 589–593.

**Finding.** R4 lists the important contributors to peak overlap and says reserve-before-allocate. It also says to bound concurrent builders/readers/pins. It does not define the single state transition/receipt that every builder/allocation path must pass before the first physical allocation, or how simultaneous dirty-block builders and late allocator/device callbacks atomically consume the reserved peak envelope. Without that connection, reserve-before-allocate remains a design rule rather than an enforceable allocation gate.

**Required amendment.** Bind each allocation plan to an immutable PeakReservationV1 with exact old/new generation, dirty block set, scratch/overlay/cache/WMA/device staging dimensions and concurrent-builder budget. All allocator entry points must atomically consume from that reservation before allocating; late child/callback allocations require a child reservation first. Reservation insufficiency must deny/defer before allocation. Release is by exact allocation identity and owner receipt only.

## 6. P3 advisory

### H2-R4-P3-01 — Measurement protocol needs a versioned cohort manifest

**Source anchors:** §2.2 lines 96–104; §11.3–11.4 lines 595–605; §13 lines 743–750.

The measurement section correctly refuses to invent numeric limits and distinguishes cold/warm cohorts and terminal outcomes. Before any performance claim, the future evidence package should pin workload inputs, concurrency distribution, hardware/topology, cache/compaction state, retry/defer/deny/unknown denominators, clock sources, toolchain and run IDs in one cohort manifest. This is advisory measurement refinement, not evidence that a numeric SLO is currently missing by omission; the relevant owners and budgets are explicitly UNKNOWN.

## 7. Required invariants for the next successor

The following invariants are proposed closure tests. They are not executed or proved.

| ID | Required invariant |
|---|---|
| H2-R4-INV-01 | Cache hit and invalidation have one linearization authority: a hit either acquires a live use guard before invalidation or is rejected after invalidation; no validate-then-use race exists. |
| H2-R4-INV-02 | A consumed one-use permit always has a durable same-attempt egress-ticket state or an explicit recoverable permit-consumed/ticket-pending state; no retry, release or send is inferred from a local crash. |
| H2-R4-INV-03 | Every terminal coordinator saga contains a complete per-owner resource/effect disposition vector; RETAINED and mixed dispositions remain charged and cannot be collapsed into RELEASED. |
| H2-R4-INV-04 | No O31/O32 claim is adoptable until exact physical boundary, unit, owner, failure action and independent enforcement evidence are supplied. |
| H2-R4-INV-05 | QUIESCED and DRAINED are distinct states; both normal and blocked quiesce paths enumerate and settle all exact-generation blockers before reclaim/restore. |
| H2-R4-INV-06 | Each WMA resource dimension has one typed unit/authority and parent-child debit; unlike units are never combined into a scalar residual. |
| H2-R4-INV-07 | EXPIRED_UNRESOLVED provider capacity is non-usable unless the exact owner supplies an explicit valid renewal; it is never revived by a stale receipt. |
| H2-R4-INV-08 | Fairness cohorts freeze eligibility at a named frontier and separately count logical requests, attempts and service progress. |
| H2-R4-INV-09 | No allocator or detached callback can allocate outside a prior exact PeakReservation and owner-approved child allowance. |
| H2-R4-INV-10 | Shared/COW physical allocations are charged once per allocation identity and released only after the final exact owner receipt. |

## 8. Proposed adversarial schedules

All schedules are DESIGN ONLY / NOT RUN. They are not test evidence.

| ID | Schedule | Required result |
|---|---|---|
| H2-R4-A01 | Cache reader validates token T; deletion/invalidation commits T+1; reader resumes before score/count/use | Hit-use guard orders with invalidation; reader is either a pre-invalidation accounted reader or denied |
| H2-R4-A02 | One-use permit consume commits; process crashes before EgressTicket persistence | Durable pending state reconciles same attempt; no send/retry/release is inferred |
| H2-R4-A03 | One owner returns RETAINED, another RELEASED, a third CONSUMED; coordinator attempts terminal close | Terminal vector preserves all three dispositions and retained charge; no aggregate release |
| H2-R4-A04 | Normal FENCING reaches QUIESCED with an old DB snapshot or generation pin still live | QUIESCED cannot be treated as DRAINED/reclaimable; exact blocker census and drain receipts required |
| H2-R4-A05 | Provider permit expires while a callback/send may still have escaped; late response claims historical GRANTED | Expired permit remains non-usable; same-attempt owner settlement or explicit fresh renewal required |
| H2-R4-A06 | WMA fans out across candidate, CPU, DB and device budgets; one child retries after parent cancellation | Each dimension remains charged to exact parent/child attempt; no recursive share multiplication or uncharged detached worker |
| H2-R4-A07 | Two dirty-block compactions reserve concurrently while a pinned old generation, cache skin and WMA staging are live | Peak reservation rejects/defer before any allocation that exceeds the physical owner limit |
| H2-R4-A08 | Shared COW page is referenced by two child generations; one child retires first | One physical allocation remains charged until final owner confirms last reference release |
| H2-R4-A09 | A tenant is repeatedly rejected before admission while another cohort is retried and requeued | Fixed eligibility cohort and logical-request/attempt split report starvation consistently |
| H2-R4-A10 | QUIESCE_BLOCKED has an unknown provider effect, DB reader and detached child builder; one receipt arrives late | Remains non-serving until every exact blocker is reconciled; late receipts settle only matching allocation/effect IDs |
| H2-R4-A11 | A cache entry is evicted while an active hit-use guard holds a generation/cache reference | Eviction/reclaim waits for the exact use guard release; no stale use or unaccounted pin |
| H2-R4-A12 | Parent reservation is resized while a child is consuming its residual budget | Parent/child CAS and charge vector prevent overdraw, double refund or cross-attempt settlement |

## 9. H2 disposition and closure evidence

**Disposition: MODIFY / WITHHOLD.** R4 is not accepted, adopted or frozen by this H2 review.

P1 closure requires:
- an exact cache hit-use linearization protocol and counterexample schedule;
- a complete crash-safe transition between one-use permit consumption and durable egress ticket;
- a terminal coordinator settlement model that retains exact resource disposition vectors;
- owner-supplied O31/O32 physical boundary, unit, hard-enforcement and independent evidence.

P2 closure requires:
- an explicit normal quiesce-to-drain path and QUIESCED/DRAINED semantics;
- typed multi-dimensional WMA budgets with parent/child settlement;
- a non-revivable provider-capacity expiry/renewal rule;
- a fixed fairness eligibility cohort;
- an allocation-start guard connected to peak reservations and all child allocator paths.

P3 measurement refinement is advisory until owners define the actual workload/SLO protocol.

H2 does not close H1 security/privacy findings, approve O38, issue H3 formal correctness verdict, approve owner budgets, grant implementation authority or pass Gate 3. No proposed schedule or invariant is reported as run or verified.

## 10. Gate and stage non-claims

- R4 remains DESIGN ONLY / PROPOSED / NOT OWNER-APPROVED / NOT ADOPTED / NOT FROZEN.
- Gate 3 remains NOT PASSED.
- Stage B remains NOT STARTED / NO-GO.
- Disposable target remains NOT QUALIFIED.
- Stage C remains EXCLUDED.
- No implementation, test, proof, model check, benchmark, build or runtime claim is made.


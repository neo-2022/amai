# H2 Resource / Consistency / SRE Review — R5 + R6 + R7

**TaskCtl:** AMAI-20261125-62a2f7ce  
**Parent:** AMAI-20261111-8091f46a  
**Role:** H2 — data consistency, concurrency, resource accounting, performance, SRE and recovery  
**Review type:** independent exact-hash, read-only review of the combined R5 + R6 + R7 design contract  
**Date:** 2026-11-25  
**Disposition:** **MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN**  
**Implementation / test / proof / model-check / build / benchmark / runtime authority:** NOT GRANTED  
**Gate 3:** NOT PASSED  
**Stage B:** NO-GO / NOT STARTED  
**Disposable target:** NOT QUALIFIED  
**Stage C:** EXCLUDED

## 1. Executive decision

The R5 → R6 → R7 sequence materially improves the resource and recovery contract. In particular, the combined proposal now distinguishes capacity partition from lifecycle charges; makes owner dispositions carry explicit amount/allocation/state/receipt relationships; defines closed capacity-allocation states; strengthens cache-hit lifetime accounting; orders authority mutation, cache-use and dispatch decisions through one proposed currentness log; separates FENCE_UNKNOWN from receipt-backed quarantine; makes DRAINED stricter; and adds a populated F01–F11 traceability matrix.

The design is substantially safer and more precise than R5 alone. This review nevertheless finds one P1 contract gap and two P2 contract/SRE gaps in the exact combined draft. Several previously recorded H2 resource/SRE findings also remain open because the drafts do not supply actual owner appointments, a selected DB-admission/lock-order protocol, complete bottleneck topology, approved numeric profiles or execution evidence.

**New findings in this review:** P0=0 / P1=1 / P2=2 / P3=0. All three remain OPEN. This tally is local to this exact R5+R6+R7 review; it does not replace or add to any predecessor ledger.

**Technical recommendation:** do not freeze or adopt the combined R5+R6+R7 contract yet. Resolve the owner-set completeness gap, correct the F04 trace row, and add an owner-backed resource/lifecycle contract for the common currentness log. Preserve the existing fail-closed defaults. No implementation or Stage B gate is passed by this review.

## 2. Exact inputs and integrity

Only the following three files were read, in the assigned order:

| Order | Exact path | SHA-256 | Lines | Bytes | Inode | Device | Mode |
|---|---|---|---:|---:|---:|---:|---:|
| 1 | architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a | 4,060 | 383,215 | 111055841 | 66306 | 0600 |
| 2 | architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40 | 709 | 63,986 | 111019254 | 66306 | 0600 |
| 3 | architecture-renewal/88_GRAPH_CORE_MEMORY_WMA_CORRECTIVE_SUCCESSOR_R7_DRAFT_20261125.md | b26a559b17e065a63a381458fabe15bfdd4c1c674fb3b51724ed0c4cafd07d8f | 659 | 59,394 | 111019364 | 66306 | 0600 |

All three were verified as regular, non-symlink files. Official READ leases were acquired atomically for the exact three paths before the first content read. The six-field PRE values matched the task pins. Each file was read sequentially in contiguous, non-overlapping ranges through its final physical line, followed by an explicit empty EOF read at offsets 4061, 710 and 660 respectively. The post-read six-field vectors (SHA-256, line count, byte count, inode, device and mode) matched PRE exactly for all three inputs.

The three official READ leases were released. An independent exact-path lock census returned ZERO_LOCK for R5, R6 and R7. The sole output path was confirmed absent before drafting and is the only file created by this task.

No R4 base, individual annex source file, prior H1/H3 review output, Crosswalk R2 D2 lines 201–386 or derivative, Chat2Agent source/runtime, application source, schema, DDL, SQL, database, fixture, test, proof runner, model checker, build, benchmark, runtime, host, VM, network, restore, deployment, service or indexing artifact was read or executed.

## 3. Scope and evidence vocabulary

This is a contract/resource/SRE review of the exact combined R5+R6+R7 draft. It is not an implementation audit, formal proof, security/privacy verdict, owner approval, runtime reproduction or performance measurement.

The following categories are kept separate:

- **Normative contract gap:** the draft does not yet specify a necessary identity, state, ordering, guard, completeness rule or terminal predicate.
- **OWNER_UNKNOWN:** the contract requires an owner, authority, issuer, verifier, boundary or registry, but the actual responsible entity/evidence is not supplied.
- **NOT_MEASURED / NOT_APPROVED:** a proposed resource amount, queue/service limit, timing, topology or physical enforcement claim has no owner-approved measurement.
- **DESIGN ONLY / NOT RUN:** an invariant or adversarial schedule has been proposed but not executed or independently verified.

A hash, a report-quality PASS, a complete read, a schema definition or a design-only schedule does not establish runtime conformance.

## 4. Positive findings in the combined contract

### 4.1 Owner dispositions and terminal settlement

R5 introduced an explicit receipt envelope, independent verifier distinction and per-dimension resource disposition vector. R6 added OwnerSetWitnessV1, a closed owner-disposition state vocabulary and a deterministic aggregate function. R7 materially strengthens this by binding originalAmount and outstandingAmount separately, requiring exact allocation identity for charged states, validating receipt digest/issuer incarnation/sequence, and defining a state-to-amount matrix.

The important accounting rules now align:

- NO_GRANT and NOT_APPLICABLE require explicit proof and no allocation.
- RESERVED is fully outstanding and requires an exact active reservation receipt.
- RELEASED and CONSUMED require exact terminal receipts for the original amount; neither silently rewrites originalAmount to zero.
- RETAINED remains fully outstanding and carries a retention horizon.
- UNKNOWN and CONFLICT never become zero; the maximum proven obligation remains held.
- Partial settlement has no permissive implicit representation; until a separate partial-settlement schema exists it remains UNKNOWN/CONFLICT.
- Aggregation is per homogeneous resource dimension, owner set and unit. Effect settlement cannot be inferred from resource settlement.

**Assessment:** no direct state/amount contradiction was found in the specified rows. The remaining P1 issue is that the completeness of the owner set itself is not sufficiently instantiated; see H2-R7-P1-01.

**Anchors:** R5 §§4.5–4.6 (physical lines 129–156); R6 §5 (physical lines 277–329); R7 §3 (physical lines 142–204).

### 4.2 Capacity partition versus lifecycle charge

R6 ResourceDimensionV1 and CapacityAllocationV1, followed by R7 CapacityAllocationStateV1, distinguish a parent capacity partition from the separate lifecycle-charge ledger. The same-dimension parent equation is explicit:

Q_parent = sum(exclusive child allocations) + sum(unique shared/COW allocation identities) + parent residual.

RESERVED/ALLOCATED/SPLIT/RETAINED/RELEASE_PENDING/RELEASED/CONSUMED/QUARANTINED have explicit transition behavior. Release confirmation returns capacity only once under the exact terminal owner receipt. CONSUMED remains spent and cannot reappear as residual. RETAINED, RELEASE_PENDING and QUARANTINED remain accounted. Checked arithmetic and unit/boundary mismatch fail closed.

R7 §8.4 also correctly prohibits a capacity-allocation receipt from settling a DB session, snapshot, cache payload, queue item, dispatch ticket, reader pin or recipient obligation. The reverse substitution is also prohibited.

**Assessment:** the partition/lifecycle separation is correct at contract level. The global uniqueness and actual ownership of shared allocations across multiple parent partitions still require explicit owner evidence and, if cross-parent references are allowed, a canonical physical-boundary rule that prevents the same shared identity being counted in multiple parent equations. No quantity, conversion or overlap is inferred here.

**Anchors:** R6 §10 (physical lines 522–551); R7 §8 (physical lines 448–501); R5 §4.6 (physical lines 129–156).

### 4.3 Builder admission, immutable generations and publication

R5 keeps WMA in-flight reservation, retained cache residency, process/cgroup RSS, project-wide DB/read-pressure, tenant entitlement, builder fencing and publication authority as distinct resource/control domains. It also requires the target-side generation CAS to validate the exact current generation, reservation and fence identities; a builder pre-check is advisory. Stale workers must not publish or release a successor's charge.

The unresolved issue is not that the draft conflates the resource domains; it does not. The unresolved issue is that the actual owner and selected acquire/renew/release protocol linking builder lease, DB reservation and publication remains unappointed/unproven. This is carried forward in §8.

**Anchors:** R5 §§4.5 and 4.7 (physical lines 129–144 and 158–163); R5 §§3.1–3.3; R7 §§2.3–2.5 (physical lines 72–141).

### 4.4 Outbox, replay and quarantine

R5 requires per-authority/partition contiguous prefixes, complete commit groups, idempotent replay and prefix blocking for missing, incompatible or conflicting events. A durable quarantine record does not advance the cursor. Restart discards volatile generation/cursor state, takes a fresh canonical cut and replays after that cut; an old-generation outcome cannot suppress replay into the new generation.

**Assessment:** this is directionally consistent and fail-closed. No cursor-skip or incomplete-group contradiction was identified in the reviewed text. The actual outbox, partition, commit-group, cursor, replay and retention owners remain OWNER_UNKNOWN; the draft is not evidence that those mechanisms exist.

**Anchors:** R5 §4.7; R5 Appendix F, §§3.4–3.5 and schedules A7–A8 (all embedded in the R5 source, not separately read).

### 4.5 Cache pin, protected use and copies

R6 binds a CacheCurrentnessManifestV1 and CacheHitUsePinV1 to the exact entry, operation/attempt, binding digest, currentness vector and consumer/purpose/recipient. R7 requires a single currentness log to serialize authority changes against cache use, and separates ACQUIRED, USE_COMMITTED, USE_COMPLETED, ABORTED, RELEASED, EXPIRED, INVALIDATED and CONFLICT. EXPIRED does not mean released. A use-completion receipt identifies whether a separately accounted output/queue/serialized copy remains. Releasing a cache pin cannot settle another copy or effect owner.

**Assessment:** this closes the validate-then-use ambiguity at contract level, subject to owner/currentness and actual copy-lifecycle evidence. No race was run.

**Anchors:** R6 §7 (physical lines 394–420); R7 §2 and §5 (physical lines 72–141 and 248–296); R5 §4.8 (physical lines 168–175).

### 4.6 Egress permits, tickets and possible escape

R6 improves the R5 permit/ticket ordering: persist EgressIntent; reserve one-use disclosure and provider-capacity permits; persist EgressTicket with the exact reservation receipts; execute DispatchAuthorizationCommit at the actual egress boundary; only then send. A possible-escape boundary without terminal evidence remains COMMIT_UNKNOWN and retains charges. R7 adds one AuthorityCurrentnessFenceLogV1 so source changes, revocation/deletion, cache-use and dispatch decisions share one proposed order.

R7's staged authority-change protocol appends the global hold before the source mutation becomes effective, obtains source-side hold acknowledgement, applies the mutation, waits for participant acknowledgements and releases the hold only after the complete vector is verified. A source mutation is not allowed to outrun the common hold. If a participant cannot synchronously read and honor the current log head, the protected path is unavailable.

**Assessment:** the stale-source-publication window is materially narrowed in the normative proposal. Actual issuers, writer-path coverage, dispatch authority, log durability and physical egress boundary remain OWNER_UNKNOWN. F04's row-level trace sequence still needs correction; see H2-R7-P2-01.

**Anchors:** R6 §6 (physical lines 330–393); R7 §§2 and 4 (physical lines 72–141 and 205–247); R5 §4.8 (physical lines 168–175).

### 4.7 FENCE_UNKNOWN, quarantine, DRAINED and restore

R7 makes the state meanings appropriately distinct:

- FENCE_UNKNOWN makes no claim that serving/writer/dispatch paths are contained.
- QUARANTINED_NON_SERVING requires a current, independently verified GlobalNonServingFenceReceiptV1 covering the exact scope/generation and complete path inventory.
- DRAIN_RECONCILING retains the current non-serving fence and reconciles the exact blocker census.
- DRAINED requires a complete current inventory, terminal owner receipts and no LIVE, RESERVED, RETAINED, UNKNOWN, CONFLICT or missing in-scope blocker.
- SERVING is reached only through the single target-side compare-and-publish from READY_TO_SERVE.
- Loss/expiry/revocation of the fence returns to FENCE_UNKNOWN or SERVING_UNKNOWN; local stop, timeout or process disappearance is not global containment evidence.

R7 explicitly supersedes the more permissive R6 phrase allowing “explicitly retained obligations” in a DRAINED census. That is the correct stricter rule. Restore/rollback stays non-serving through staging, replay and validation; an unlisted event does not silently advance state.

**Assessment:** no permissive drain/serve transition was identified in the combined successor reading. The global-fence owner inventory, path coverage, blocker census and independent totality verification remain absent. No quarantine, drain or restore was executed.

**Anchors:** R6 §8 (physical lines 421–492); R7 §6 (physical lines 297–396); R5 §4.9 (physical lines 177–183).

### 4.8 Fairness, arithmetic and scalar oracle

R6 freezes fairness cohort membership at an owner-defined eligibility event, uses one monotonic clock domain/epoch, keeps retries/cancellation/deferrals in the cohort and rejects dequeue/transport ACK as useful progress by itself. R7 retains that design. The actual clock, eligibility, service-unit and fairness-policy owners remain UNKNOWN; therefore O32 service-share/starvation guarantees are not established.

R7 F08 uses same-dimension, same-unit, same-quantum unsigned-64-bit amounts and checked arithmetic; F09 defines a signed-64-bit score domain, exact rational quantum and checked signed-128-bit intermediates. No overflow, wraparound, saturation or silent conversion is permitted. These are representation rules, not resource caps.

F11 now has a row schema and populated F01–F11 matrix with explicit OWNER_UNKNOWN and NOT_CREATED references. This is better traceability, but it does not turn the named A31–A41 schedules into executed coverage. The F04 row itself has a sequence ambiguity noted below.

**Anchors:** R6 §§12–13 (physical lines 599–665); R7 §§8–10 (physical lines 448–600); R5 §§4.10–4.11 (physical lines 185–197).

## 5. New H2 review findings

### H2-R7-P1-01 — OwnerSetWitnessV1 completeness is asserted but not fully specified

**Severity:** P1  
**Classification:** normative contract gap; actual owner roster is also OWNER_UNKNOWN.  
**Status:** OPEN.

R6 §5.1 makes the coordinator's required owner set an immutable OwnerSetWitnessV1. It says the witness is bound to operation, attempt, security context, resource boundary and dimension registry revision; it lists every applicable owner exactly once plus explicit N/A entries and an authenticated closure receipt. R7 §3.1 and §3.3 then rely on the witness being complete/current before validating owner dispositions and aggregating them.

However, neither R6 §5 nor R7 §3 defines the witness's own completeness proof with the specificity that R6 §4 gives AuthorityCandidateCompletenessWitnessV1. The resource owner witness does not instantiate an authoritative owner-registry root/incarnation, immutable snapshot epoch, page/cursor chain or equivalent complete enumeration, terminal end-of-universe proof, classification/exclusion proof for every dimension/boundary/claim owner, and independent reconstruction of the complete owner universe.

A vector can therefore be internally complete relative to an incomplete owner list. If a DB snapshot owner, payload-copy owner, child allocator, dispatch owner, retained cache, queue or sink owner is omitted from the asserted roster, the aggregate function could appear terminal while an unenumerated charge remains. A signature or digest of the selected owner list does not prove that no applicable owner was omitted.

**Required correction:**

1. Define OwnerSetWitnessV1 as a first-class versioned schema, not only a reference to an asserted list.
2. Bind it to one authoritative owner/dimension/boundary registry root, authority incarnation and immutable snapshot/revision vector.
3. Require a complete non-forked enumeration/closure proof (page chain plus terminal receipt, or a formally equivalent owner-registry mechanism) and explicit applicability/N/A classification for every enumerated owner/dimension.
4. Bind each entry to operation/attempt, security context, resource boundary, dimension/unit, parent/child/shared allocation domain and exact owner authority incarnation.
5. Require an independent verifier to reconstruct the expected owner set from the authoritative registry before the settlement vector may be called complete.
6. Registry change, missing owner, unknown applicability, stale or incomparable revision, unenumerated sink/worker or incomplete closure must yield RECONCILING_UNKNOWN; no terminal aggregate, zero charge, release or DRAINED claim is allowed.

R6's candidate-universe witness is a useful structural precedent, but it must not be treated as proof of the different resource-owner universe. Owner identities and actual registry evidence remain OWNER_UNKNOWN.

**Closure predicate:** the independent verifier reconstructs the full authoritative owner set for the exact attempt/dimension/cut and finds a one-to-one match with all disposition entries, including explicit N/A classifications; otherwise the vector remains RECONCILING_UNKNOWN.

**Anchors:** R6 §5.1–5.3 (physical lines 277–329); R7 §3.1–3.4 (physical lines 142–204); R5 §4.6 (physical lines 129–156).

### H2-R7-P2-01 — F04 trace row does not fully encode its stated initial state and required egress event order

**Severity:** P2  
**Classification:** normative traceability/ordering ambiguity.  
**Status:** OPEN.

R7 §10.2 declares FindingTraceRowV1 to require an exact ordered event sequence and states that blank or incomplete fields invalidate the row. The F04 row gives initial state INTENT_NOT_CREATED, but its sequence begins with AUTHORITY_CHANGE_HOLD and does not explicitly include EgressIntent persistence or each permit owner's reservation/prepared receipt. It later gives TICKET_PERSIST → PREPARE_ALL → DISPATCH_COMMIT → SEND → EFFECT_RECEIPT.

R6 §6.2 requires the egress sequence: persist EgressIntent; obtain one-use disclosure/provider-capacity reservation receipts; persist EgressTicket linked to those receipts; perform DispatchAuthorizationCommit; then send. R6 §6.3 further distinguishes issuer PREPARED receipts from the aggregate PREPARED_ALL log event. R7 §2.3 defines authority-change hold/apply/propagate/release as a separate conditional mutation protocol, not an event that must be manufactured for every ordinary dispatch when no authority change is pending.

The F04 matrix row is therefore not yet an executable, unambiguous trace for its own INTENT_NOT_CREATED initial state. The reader cannot tell whether PREPARE_ALL means the issuer reservation work already happened (but is omitted from the sequence), or whether the row has moved permit preparation after ticket persistence. The row also conflates the optional preceding authority-change barrier with the normal egress-attempt sequence.

**Required correction:** split the row into (a) an optional AuthorityChangeIntent/hold/apply/propagate/barrier-release branch when a relevant authority mutation exists, and (b) the mandatory egress sequence:
EGRESS_INTENT_PERSIST → per-issuer PERMIT_PREPARE / PREPARED_RECEIPTS → EGRESS_TICKET_PERSIST → PREPARED_ALL (only after the complete owner set is verified) → DispatchAuthorizationCommit on the common currentness log → exact one-use consumption acknowledgement(s) → POSSIBLY_ESCAPED fence → physical SEND → exact terminal effect receipt. Include crash cuts between each durable event and exact same-attempt recovery outcomes.

**Closure predicate:** the F04 row starts from a state consistent with its first event, represents every required reservation/ticket/commit/send boundary exactly once and preserves the R6 ordering without moving permit preparation after ticket persistence or treating an authority-change event as unconditional.

**Anchors:** R6 §6.2–6.4 (physical lines 330–393); R7 §4.1–4.4 (physical lines 205–247); R7 §10.1–10.2 (physical lines 536–600).

### H2-R7-P2-02 — AuthorityCurrentnessFenceLogV1 has no explicit resource, retention, replay or backpressure lifecycle

**Severity:** P2  
**Classification:** normative SRE/resource contract gap plus OWNER_UNKNOWN.  
**Status:** OPEN.

R7 introduces one canonical AuthorityCurrentnessFenceLogV1 as the total-order serialization point for authority mutations, dispatch commits, cache-use commits and serving/quarantine fence changes. Protected paths must synchronously consult and honor its current head; if they cannot, they fail closed. This is an important consistency improvement, but it also creates a common shared resource and availability dependency for protected reads/cache hits, dispatch and mutation.

The draft defines log identity, sequence, previous-record digest, event kinds and receipts, but does not provide a resource/lifecycle contract for the log itself. In particular, the reviewed R5/R6/R7 text does not select or evidence:
- the actual log owner, storage authority, deployment topology or replication/failover boundary;
- admission/backpressure behavior when appends or head reads are delayed/unavailable;
- append/read throughput and resource dimensions charged to each caller or tenant;
- retention, archival, compaction and replay horizons that preserve the complete ordering/previous-digest chain needed by old unresolved tickets, pins and authority changes;
- capacity exhaustion, recovery and sequence-continuity behavior after restore/authority-incarnation change;
- the exact owner receipts that permit log-record archival without erasing unresolved effect, cache-use or fence obligations.

No numeric quota, queue bound, retention period or replication target should be invented. The gap is that the log is a proposed common critical-path authority without a corresponding resource-boundary and lifecycle register.

**Required correction:** add an owner-controlled ResourceDimension/Lifecycle record for log storage, append/read work, replication and retained evidence; define admission/backpressure and fail-closed behavior; define how compaction/archive preserves a verifiable chain and the current head; bind log incarnation/sequence continuity across recovery; and require owner/independent evidence for the actual topology and retention policy. Until then, the common log remains a proposed design authority, not an available or qualified service.

**Closure predicate:** an appointed owner supplies the immutable log contract, resource units/boundaries, admission and failure semantics, continuity/recovery and retention/archive rules; an independent verifier reconstructs the required head/chain for unresolved tickets, cache pins and authority changes. Missing or stale log state keeps protected use unavailable.

**Anchors:** R7 §2.2–2.5 (physical lines 72–141); R7 §4.1–4.4 (physical lines 205–247); R5 §§4.5–4.6 and §§6–8.

## 6. Carry-forward findings that remain OPEN

The following earlier H2 resource/SRE findings were not closed by the exact R5+R6+R7 text or by this review. The new draft improves the contract direction, but owner/evidence or exact sequencing remains incomplete.

| Earlier finding | Severity | Current assessment | Required closure evidence |
|---|---:|---|---|
| H2-R8R3-01 — builder lease and project-wide DB reservation atomicity/linearization | P1 | R5 distinguishes authorities and requires admission before DB-consuming work, but the actual same-authority transaction or separate prepare/commit/reconciliation protocol is not selected or owner-evidenced. | Named authority map; exact acquire/renew/compensate/release protocol; stale-builder fencing; terminal DB session/backend/transaction/MVCC/pool drain receipts; target CAS validation. |
| H2-R8R3-02 — O32 shared-bottleneck fairness and cross-host admission | P1 | GTEA, PPG, DBG and actual shared bottleneck enforcement remain responsibility labels, not evidence of a complete builder/host/worker inventory or non-bypassable enforcement. | Complete signed topology/builder inventory; owner-to-enforcement matrix at DB/worker/cache/compaction/dispatch spend boundaries; per-tenant/service-share/starvation/queue-wait policy and independent verification. |
| H2-R8R3-03 — numeric stage/profile mapping | P2 | R5/R6/R7 type units and arithmetic, but no selected compatible stage profile or measured overlap is supplied. | Owner-approved profile mapping candidate refs/IDs/inspections/edges, hydration/transient/cache/serialized/queue/scratch/RSS dimensions to one owner/unit/enforcement point; end-to-end allocation and peak measurements. |
| H2-R8R3-04 — lifecycle settlement across pins, DB sessions, queues and payload copies | P2 | R7 improves pin/use and DRAINED accounting, but there is still no single owner-approved lifecycle crosswalk for every retained copy/class. | Crosswalk of DB query/session/snapshot/pool, builder, generation, pin, cache, WMA activation, hydrated/serialized/queued copies, dispatch, outbox/tombstone; each class's owner, transfer, terminal receipt, verifier and retention horizon. |
| H2-R8R3-05 — cross-scope lock ordering and resource admission | P2 | R5 says reserve DB/work capacity before the DB lock/snapshot phase, or include governor rows in the same global lock order. These are alternatives; the exact owner-selected lock/admission sequence and SQL-only versus retained-projection ordering are not instantiated. | One canonical lock-order diagram including governor state; reservation/transaction/snapshot sequence; no capacity wait while holding scope/row locks; bounded retries and proof that charges remain until backend/pool drain. |

The earlier H2 pre-audit severity ledger remains P0=0 / P1=2 / P2=3 / P3=0, all findings OPEN. Its schedules A1–A12 remain DESIGN ONLY / NOT AUTHORIZED / NOT RUN. These are not added to the new findings tally above.

## 7. Required review coverage and residual owner evidence

| Area | Review conclusion | Residual evidence / safe state |
|---|---|---|
| Owner-set completeness | Not sufficient until H2-R7-P1-01 is corrected | OWNER_UNKNOWN; no terminal resource vector |
| OwnerDisposition state/amount/receipt | Internally consistent at contract level for full-settlement states; partial settlement remains UNKNOWN/CONFLICT | Exact owner receipts and per-dimension reconstruction absent |
| Capacity partition | Parent equation and checked arithmetic are directionally sound | Actual units, quantum, physical boundary and shared-allocation owner remain OWNER_UNKNOWN |
| Shared/COW identities | Unique IDs are counted once in the proposed partition | Cross-parent physical identity/ownership must be made explicit by the owner or explicitly prohibited |
| Builder/DB admission | Correct separation of PPG/cache/RSS/DBG and target CAS intent | Builder and DBG protocol/topology unqualified; no release from TTL or heartbeat alone |
| DB locks/snapshots | Reservation-before-expensive-work direction is present | Exact common lock order and snapshot/pool drain evidence remain open |
| Immutable generations/target CAS | One target-side CAS and stale-fence rejection are preserved | No actual target authority or runtime CAS evidence |
| Outbox/prefix replay | Contiguous prefixes, complete commit groups and quarantine are specified directionally | Actual outbox/cursor owners, receipts, retention and replay evidence absent |
| Cache pin/use/copies | Exact operation-bound use, invalidation order and separate copy terminality are specified | Actual authority/issuer and every copy's owner/terminal receipt absent |
| Egress | Ticket-before-consume and shared currentness order are improved | F04 trace row needs correction; real owner/log/dispatch evidence absent |
| Fence/quarantine/drain | FENCE_UNKNOWN and receipt-backed quarantine are distinct; DRAINED excludes retained/unknown blockers | Complete global fence and blocker inventory not supplied |
| Restore/rollback | Closed state/event vocabulary, conservative default and sole SERVING CAS are proposed | No totality/model-check or restore execution |
| Fairness/O32 | Frozen cohort and monotonic age structure are proposed | Service unit, clock owner, topology and actual shared-bottleneck enforcement UNKNOWN |
| Scalar oracle | F01–F11 row schema and explicit UNKNOWN/NOT_CREATED references are present | Oracle not implemented; A31–A41 not run; F04 row incomplete |

### 7.1 Resource and lifecycle non-substitution

The following distinctions must remain normative and must be preserved in any successor:

- a capacity allocation receipt is not a lifecycle-charge settlement receipt;
- a consumed resource amount is not reusable residual;
- a RELEASE_PENDING allocation is still charged;
- a cache pin release is not proof that hydrated, serialized, queued or recipient copies are terminal;
- a DB transaction/session/snapshot/pool slot has its own terminal predicate;
- a transport ACK is not recipient application completion or payload erasure;
- a resource permit is not an ACL/disclosure grant;
- QUIESCED or QUARANTINED_NON_SERVING is not DRAINED;
- quarantine containment does not release charges;
- an unknown/expired receipt is not a zero;
- a completed external effect does not imply all resource charges are released.

### 7.2 Numeric, clock and physical-boundary constraints

No owner, unit, quantum value, physical boundary, numeric cap, queue bound, lease duration, retry count, service share, fairness weight, clock, retention horizon, replication target or SLO is assigned by this review. The 64-bit allocation amount and score representation are schema-width choices, not resource budgets. The 128-bit intermediate arithmetic rule is not a CPU/memory guarantee. O31/O32 and O38 remain separate evidence/owner gates.

## 8. Preserved ledgers and no-go boundary

The source ledgers are preserved exactly and independently:

1. **H2 R5 resource/SRE amendment ledger:** P0=0 / P1=4 / P2=5 / P3=1. All P1/P2 findings remain OPEN; P3 remains advisory/open for measurement planning.
2. **H2 R8/R3 pre-audit ledger:** P0=0 / P1=2 / P2=3 / P3=0. All findings remain OPEN; A1–A12 remain DESIGN ONLY / NOT AUTHORIZED / NOT RUN.
3. **H3 F01–F11 ledger:** P0=0 / P1=6 / P2=5 / P3=0. Every F01–F11 remains OPEN; A31–A41 remain DESIGN ONLY / NOT RUN.
4. **H1 ledgers:** every carried H1 finding remains OPEN; no H1 security/privacy/tenant-isolation/O38 verdict is issued by this H2 review.

No combined severity total is computed. The new H2 findings in §5 do not rewrite or close any source finding.

The common project state remains DESIGN ONLY. Gate 3 is NOT PASSED; Stage B is NO-GO / NOT STARTED; the disposable target is NOT QUALIFIED; Stage C is EXCLUDED. Protected Evidence Graph consumption remains blocked by the carried HIST-EG-P0 boundary; protected payload fast-cache and projection-backed WMA remain gated by their separate currentness, deletion, resource, topology and proof requirements. This review neither reproduces nor closes those findings.

## 9. Final recommendation and non-claims

**Recommendation to H0: MODIFY / WITHHOLD.**

Before any integrated R5+R6+R7 freeze:
1. make OwnerSetWitnessV1 independently verifiable as a complete authoritative resource-owner universe;
2. repair the F04 trace row so it starts from EgressIntent persistence and explicitly orders per-owner permit preparation, ticket persistence, PREPARED_ALL, final commit, possible escape, send and terminal receipt, while keeping authority-change events conditional;
3. define the common currentness log's owner-controlled resource, availability, retention, compaction, replay and recovery contract;
4. retain H2-R8R3-01..05 as OPEN until their actual owner and independent evidence predicates are met.

No H2 finding is technically closed by report quality or by the existence of these drafts. No implementation, test, proof, model check, benchmark, runtime, DB, SQL, host, VM, network, restore, deployment, service or indexing operation was performed. No owner approval, security signoff, formal proof, physical resource enforcement, O32/O38 pass, architecture adoption/freeze, Gate 3 pass or Stage B readiness is claimed.

**End of H2 exact-hash review.**

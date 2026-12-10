# H2 Independent Resource / SRE Review — R5 + R6 (Exact-Hash)

**Artifact:** AMAI-GRAPH-MEMORY-WMA-R6-H2-RESOURCE-SRE-REVIEW  
**TaskCtl:** AMAI-20261125-6613d832  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Reviewer:** H2 — data consistency, resource accounting, performance, SRE and recovery  
**Review date:** 2026-11-27  
**Review disposition:** **MODIFY / WITHHOLD NORMATIVE FREEZE**  
**Contract status:** DESIGN ONLY / NOT ACCEPTED / NOT ADOPTED / NOT FROZEN  
**Implementation, test, proof, model-check, build, benchmark or runtime authority:** NOT GRANTED  
**Gate 3:** NOT PASSED  
**Stage B:** NO-GO / NOT STARTED  
**Disposable target:** NOT QUALIFIED  
**Stage C:** EXCLUDED

---

## 1. Executive disposition

R5 and R6 materially improve the resource and recovery contract. The strongest parts are the separation of physical-capacity partition from lifecycle charges, explicit preservation of UNKNOWN/RETAINED obligations, rejection of false atomicity across separate authorities, ticket-before-consumption for egress, conservative handling of possible external effects, and the requirement for a complete owner vector before terminal settlement. The draft also correctly refuses to invent physical budgets, queue bounds, fairness shares, retention windows, clocks or SLO values.

The combined contract is **not ready for normative freeze**. The remaining blockers are contract-level, not merely a lack of measurements:

1. R6's owner-set and settlement schema does not state whether one owner can have multiple independently settleable allocations/charges in one operation. Its witness requires one disposition per owner, while each disposition identifies a single allocation/charge. This leaves an accounting-completeness gap unless a one-allocation-per-owner invariant is explicitly imposed.
2. The total settlement function does not unambiguously classify a complete owner set containing both a terminal disposition and another still-RESERVED disposition. The intended distinction between known reconciliation and unknown reconciliation must be made total.
3. R5 requires builder/fence admission and DB/resource admission both to be committed before DB consumption, but does not specify the durable cross-authority intermediate-state and crash-recovery table needed when those admissions are separate.
4. R6's restore state registry and transition rules do not fully reconcile R5's FENCE_UNKNOWN concept with the enumerated R6 states, and the generic TIMEOUT/CRASH/RESTART transition needs explicit precedence for the SERVING-to-SERVING_UNKNOWN case.
5. The capacity equation is unambiguous for shared/COW references under one parent, but not for a physical shared allocation referenced from multiple parent allocations.
6. The egress fence gives a strong global ordering model, but the durable authority of the COMMIT record versus independently stored issuer-side permit consumption needs one explicit rule and recovery representation.
7. R6's fairness cohort is not explicitly bound to each actual shared bottleneck/service unit, and nested child work has no explicit resource-attribution rule when it is not itself a cohort member.
8. R5 and R6 use overlapping but non-identical evidence-class / maturity vocabularies.
9. R6's NOT_APPLICABLE owner/dimension entries need an explicit operation-class applicability matrix consistent with the canonical presence rules.

These are review observations for the R5/R6 successor. They **do not close, renumber, downgrade or merge** any pre-existing H1, H2 or H3 ledger. Every H2 R5 finding, every H2 R8/R3 pre-audit finding, every H3 F01–F11 finding and the preserved H1 findings remain OPEN. The severity suggestions below are local to this H2 R6 review and are not a replacement for H0's consolidated adjudication.

No runtime defect, actual resource leak, over-release, duplicate dispatch, unsafe serving state or production outage was reproduced. No executable scenario was run. The findings describe incomplete contract predicates and owner-evidence dependencies, not observed production failures.

---

## 2. Exact inputs, custody and read coverage

Only the two TaskCtl-pinned inputs were used. No H1/H3 peer report, R4 base, R17.1 candidate, Crosswalk D2, individual annex source, database, runtime, host, VM, network, deployment or indexing surface was inspected.

| Input | Exact SHA-256 | Lines | Bytes | Type / mode | Inode / device / nlink |
|---|---|---:|---:|---|---|
| architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a | 4,060 | 383,215 | regular / 0600 | 111055841 / 66306 / 1 |
| architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40 | 709 | 63,986 | regular / 0600 | 111019254 / 66306 / 1 |

**Read coverage and verification**

- R5: sequential read coverage 1–4,060, contiguous. The first range 1–20 was read once; subsequent reading continued at line 21 and did not repeat that range. EOF probe at physical line 4,061 returned an empty result.
- R6: sequential read coverage 1–709, contiguous. EOF probe at physical line 710 returned an empty result.
- R5 PRE = POST across SHA-256, line count, byte count, regular-file type, mode, inode, device and link count.
- R6 PRE = POST across the same metadata and content fields.
- The sole output was absent before review and was not present in either input tree before writing this report.
- No input was modified. The exact three-path lease set was held under the current H2 assignment: READ R5/86, READ R6/87, WRITE sole output H2/87.

**Primary review scope**

- R5 §§3.1–3.3, 4.5–4.7, 4.9–4.11, 5.2/5.4 and 6–8.
- R6 §§2, 5–6, 8, 10 and 12–14.
- Cross-references outside these sections are used only where needed to explain a directly in-scope resource or recovery dependency.

---

## 3. What should be preserved

### 3.1 Authority and evidence boundaries

R5 §3.1 correctly separates the canonical database, derived graph projections, ExecCtl control authority, account identity, project-role identity, session telemetry, object identity and receipt identity. Graph edges, vector matches, scores, resource permits and fairness positions cannot become task ownership, ACL authority or evidence authority.

R5 §3.2–3.3 correctly distinguish contract text, owner evidence, independent verification and execution maturity. An author summary, timeout, dequeue, broker acknowledgement, lease expiry or process exit is not a general terminal proof. Missing, stale, conflicting or incomparable evidence remains UNKNOWN / NO-GO. Preserve this rule.

### 3.2 Resource authority and admission

R5 §4.5 correctly keeps separate:
- WMA process-wide in-flight reservations;
- retained cache residency;
- process/cgroup RSS;
- DB/read-pressure governor capacity;
- tenant entitlement/service share;
- builder lease and generation-publication fencing; and
- actual shared worker, cache, compaction and dispatch bottlenecks.

The separation between GTEA, PPG, DBG and per-bottleneck enforcement is directionally correct. An API admission ledger alone cannot prove that all processes/hosts obey the grant at the physical spend point. The requirement to avoid long-lived DB snapshots across expensive CPU work and to reserve bounded capacity before entering a DB lock/snapshot phase is also sound.

R5 explicitly rejects false atomicity when builder admission and DB admission belong to different authorities. That principle must be retained.

### 3.3 Capacity conservation versus lifecycle settlement

R5 §4.6 and R6 §10 correctly treat these as two different ledgers:

- capacity partition: exclusive child allocations + unique shared/COW physical allocations + parent residual;
- lifecycle charge: the continuing obligation for a DB session/snapshot, pin, cache entry, payload copy, queue item, outbox event, dispatch attempt or other retained resource.

A pin release is not payload or queue terminality. A capacity release does not release a DB snapshot or recipient attempt. UNKNOWN and RETAINED remain charged. Shared physical allocations must be counted once, not once per reference.

### 3.4 Durable publication, egress and restore containment

R5 §4.7's target-side compare-and-publish, contiguous commit-group prefix, prefix-blocking quarantine and fresh-cut restart rules are consistent with immutable generation publication. Pre-checks are advisory; an old builder must not publish or release a successor's reservation.

R6 §6 improves R5's egress order by persisting intent, reserving permits, persisting the EgressTicket, and only then consuming one-use permits at the final dispatch commit. It correctly keeps the effect obligation unresolved after a possible escape until the original ticket receives terminal evidence. Late callbacks are tied to the original attempt.

R5 §4.9 and R6 §8 correctly state that quarantine is containment, not DRAINED, release, restore authority or permission to serve. SERVING is reachable only after full validation and one guarded target-side publication commit. DRAINED is not a capacity-release signal.

### 3.5 Fairness and oracle discipline

R5 §4.10 and R6 §12 correctly require an immutable eligible cohort, a declared eligibility event, a monotonic clock domain, a useful-service-progress event and explicit denominator rules. Dequeue, queue removal, transport ACK and worker acceptance are not automatically useful service.

R5 §4.11 and R6 §13 provide a sound traceability direction: finding → typed field/state/guard → invariant → schedule → expected result → owner evidence → independent verifier. A named schedule is not an executed test. A clean document or report-quality pass does not advance a row to EXECUTED or VERIFIED.

---

## 4. H2 review observations and required corrections

The following observations are scoped to the R5/R6 resource, consistency, SRE and recovery contract. They are not claims that an implementation has these defects.

### H2-R6-01 — P1 suggested: owner-set cardinality does not match allocation/charge record granularity

**Anchors:** R5 §4.6; R6 §§5.1–5.2, 5.3.

R6 §5.1 requires the settlement vector to contain exactly one current disposition for each applicable owner. R6 §5.2 then makes each OwnerDispositionV1 identify one resource dimension, one allocation/charge ID and incarnation, one amount, one state, and one receipt ID/digest.

The contract does not state that an owner can have only one independently settleable allocation/charge for a given operation/attempt. A single owner may control multiple resource classes, dimensions, allocation instances or independently retained charges. If that is allowed, one disposition per owner cannot prove that every charge was settled. An aggregate amount alone is insufficient unless the aggregation preserves the complete set of allocation identities, receipts, retention horizons and owner sequence evidence.

This is a completeness issue: an apparently complete owner vector could conceal an unrepresented allocation or incorrectly treat several independently settleable charges as one.

**Required resolution — choose and normatively enforce one model:**

1. Define the vector key as a complete owner × resource-dimension × allocation/charge identity (including incarnation), with one current disposition for each applicable key; or
2. Explicitly constrain the architecture to exactly one allocation/charge per owner per operation and dimension, then make that invariant part of OwnerSetWitnessV1 and independently verifiable; or
3. Define a nested owner disposition containing a complete sorted set of allocation/charge dispositions, each with its own receipt, sequence and retention horizon.

The owner-set witness must prove completeness at the same granularity at which charges can be independently acquired, transferred, retained and released. Do not let an aggregate owner-level receipt release unlisted child allocations.

**Classification:** contract completeness gap; no actual over-release was reproduced. Suggested severity applies to the R6 review only. Existing H2 R5 ledger remains unchanged and OPEN.

### H2-R6-02 — P1 suggested: partial terminal settlement with a remaining RESERVED owner is not explicitly total

**Anchors:** R6 §5.2; §5.3 steps 1–10.

R6 enumerates RESERVED alongside terminal outcomes such as CONSUMED, RELEASED and RETAINED. Step 3 says that any RESERVED disposition with no terminal vector returns RECONCILING. Steps 6–9 define fully settled RELEASED, CONSUMED, RETAINED and MIXED_SETTLED outcomes. Step 10 sends unhandled combinations to RECONCILING_UNKNOWN.

The intermediate case is not specified precisely: a complete owner set may contain one or more terminal dispositions while another owner remains RESERVED. The text does not define what “no terminal vector exists” means, whether a partial terminal subset constitutes a terminal vector, or whether a known in-flight reservation plus already-settled owners is RECONCILING or RECONCILING_UNKNOWN.

The current fallback is fail-closed, but it collapses two materially different operational states:
- known, complete owner set with an expected outstanding reservation; and
- genuinely unknown, incomplete, conflicting or incomparable evidence.

That can make safe reconciliation indistinguishable from missing evidence and can leave retained charges without a deterministic next transition.

**Required resolution**

- Define “terminal vector” explicitly: per-owner terminal dispositions, the complete all-owner terminal vector, or a separate aggregate.
- Add a truth table for every legal combination of NO_GRANT, RESERVED, CONSUMED, RELEASED, RETAINED, NOT_APPLICABLE, UNKNOWN and CONFLICT.
- State whether any still-RESERVED owner keeps a complete otherwise-valid vector in RECONCILING until all applicable owners are terminal; never classify it as MIXED_SETTLED prematurely.
- Define allowed per-owner state transitions, including whether and how RETAINED can later become RELEASED, how UNKNOWN can be reconciled by a later current receipt, and how stale sequence/changed digest remains non-overwritable.
- Make the transition function total for mixed terminal/pending combinations without weakening the fail-closed fallback.

**Classification:** under-defined total settlement algebra; not an observed release bug.

### H2-R6-03 — P1 suggested: builder-fence and DB admission need an explicit durable cross-authority state model

**Anchors:** R5 §4.5, especially the admission and linearization requirements at lines 140–144; R5 §4.7 stale-builder publication rule; R6 §§5 and 10 for the associated owner/charge evidence.

R5 correctly says a builder must not enter a DB-consuming phase until both builder/fence admission and required DB/resource admission are committed. If one authority owns both, the contract requires one linearization point. If authorities differ, it explicitly rejects calling the operations atomic and requires durable intermediate states, idempotent retry, compensation, restart reconciliation and a serving/publication barrier.

However, the contract does not define the concrete intermediate-state/receipt model for this specific pair of admissions. It does not state which durable state is authoritative if builder admission succeeds and DB admission fails, if DB capacity is reserved but the builder fence is lost, or if a crash occurs between admission, opening a DB session/snapshot, and charging the resource owner. Nor does it give a total recovery table for a lease expiry/cancellation while a backend query, transaction, MVCC snapshot or pool slot remains live.

The high-level invariant is correct, but the state machine needed to prove it is not supplied. The generic OwnerDisposition vector is not a substitute for the builder/DB admission protocol.

**Required resolution**

- Identify the actual owner of builder/fence admission, DB/read-pressure admission and each relevant physical DB resource. These remain owner-controlled facts; do not invent names or budgets.
- Specify a single linearization point if a single authority can truly commit both gates.
- Otherwise define the durable intermediate states and receipts, exact admission ordering, idempotent retry, compensation/cancel transitions, crash/restart reconciliation and the barrier that prevents DB work or publication before both obligations are satisfied.
- Bind DB session, transaction, snapshot, MVCC and pool-slot charges to their own lifecycle receipts. Expired builder leases and cancellation must not release a still-live DB resource.
- Define when a failed or stale builder may release its own reservation and how it is prevented from releasing a successor's allocation.

**Classification:** contract state/recovery gap. No DB or runtime execution was performed.

### H2-R6-04 — P1 suggested: restore state registry and serving-transition precedence are not fully reconciled

**Anchors:** R5 §4.9; R6 §§8.1–8.5, particularly the state registry, generic TIMEOUT/CRASH/RESTART transition and total-function guard precedence.

Two points need normative reconciliation.

1. R5 §4.9 names FENCE_UNKNOWN/SERVING_UNKNOWN as the conservative outcome when a fence receipt expires, is revoked, conflicts, is superseded or loses scope/path coverage. R6 §8.1's explicit state registry contains SERVING_UNKNOWN but not FENCE_UNKNOWN. It is unclear whether FENCE_UNKNOWN is intended to be a separate fence-evidence state, a restore state, or merely a shorthand for SERVING_UNKNOWN.
2. R6 §8.3 includes a generic “any state | TIMEOUT / CRASH / RESTART | durable recovery cut can be reconstructed | QUARANTINED_NON_SERVING pending reconciliation” row. R6 §8.4 separately requires a security/currentness ambiguity from SERVING to move immediately to SERVING_UNKNOWN. Because the generic row says “any state”, the exact precedence and distinction between these two serving-uncertainty outcomes are not explicit in the transition table.

Both outcomes are non-serving, so this review does not claim that the text grants unsafe service. The problem is that the state machine is not yet one unambiguous, mechanically enumerable function over the declared state/event pairs.

**Required resolution**

- Define FENCE_UNKNOWN as either a separately typed fence-evidence status with an explicit mapping into restore state, or remove the shorthand and map the condition directly to SERVING_UNKNOWN / QUARANTINED_NON_SERVING as appropriate.
- Split the generic TIMEOUT/CRASH/RESTART row into state/guard-specific transitions, or explicitly state that §8.4's SERVING security/currentness rule takes precedence over the generic row.
- Supply a complete state × event × guard result matrix, including UNKNOWN_EVENT and every failure/rejection path.
- Preserve the rule that a definitively false guard may reject only when no protected action can proceed and all obligations remain retained.
- Preserve DRAINED as an operational state only, never a grant, reclaim or release receipt.

**Classification:** formal transition-table ambiguity; no restore execution or model-check was run.

### H2-R6-05 — P2 suggested: shared/COW allocation identity is not explicitly global across multiple parent allocations

**Anchors:** R5 §4.6; R6 §§10.1–10.3, especially the per-parent equation and unique shared-allocation rule.

R6 §10.2 says that, for each parent allocation and one exact dimension, the parent amount equals exclusive children + unique shared/COW allocations + parent residual. It correctly says a shared allocation referenced by multiple children is counted once and cannot be counted both as exclusive and shared.

The text does not say what happens when the same physical shared/COW allocation is referenced by children belonging to different parent allocations. If each parent's equation independently includes the shared allocation, the same physical bytes may be counted once in each parent equation. If only one parent is allowed to own the shared allocation, that ownership/root rule is not stated. The CapacityAllocationV1 parent reference also needs an explicit non-reusable parent identity/incarnation guarantee.

**Required resolution**

- State whether cross-parent sharing is permitted.
- If permitted, define one canonical physical allocation owner/root and one global unique-allocation accounting identity; parent equations must reference the shared identity without re-charging it.
- If prohibited, encode and verify the one-parent restriction.
- Bind the parent reference to a canonical non-reusable allocation identity/incarnation, not an unqualified reusable ID.
- Preserve the separate lifecycle charge ledger; a unique physical allocation counted once can still have multiple reference/pin obligations.

**Classification:** accounting identity ambiguity; no actual double count was measured.

### H2-R6-06 — P2 suggested: DispatchFence COMMIT needs one explicit issuer-side consumption authority model

**Anchors:** R6 §§6.1–6.4.

R6 substantially improves the egress sequence: the intent is persisted; one-use permits are reserved; the ticket is persisted before permit consumption; the final dispatch commit orders current authorization, revocation/deletion/quarantine and possible escape; the physical send occurs only after the commit receipt; and unresolved effects stay bound to the original ticket.

The remaining ambiguity is the authoritative meaning of permit consumption when permit issuers maintain independent durable state. R6 §6.3 says issuers prepare their own reservations and must honor the shared fence-log sequence. It then says the coordinator's COMMIT consumes those reservations. The contract does not explicitly choose between:
- the append-only fence log itself being the canonical consumption authority, from which every issuer derives consumed state; or
- each issuer also committing its local reservation and emitting a durable consumed/commit-observed receipt that recovery must reconcile.

This matters at the crash cut after the COMMIT record is durable but before one or more independent issuer ledgers have observed or applied it. The text correctly forbids send if issuers cannot honor the same log order, but the durable owner-state reconciliation for a partially observed commit should be explicit.

**Required resolution**

- Declare the fence log as the sole canonical one-use consumption state and define how every issuer proves it has honored the relevant sequence; or require per-issuer idempotent commit receipts and define their reconciliation before send.
- Define the exact durable receipt that authorizes the dispatcher to invoke the physical send, and how it is bound to the unique ticket/attempt/route.
- Preserve the conservative POSSIBLY_ESCAPED / COMMIT_UNKNOWN state after commit until the actual egress boundary issues exact terminal or NO_ESCAPE evidence.
- State explicitly that the contract is at-most-once dispatch with unresolved outcomes retained unless a provider-specific idempotent effect protocol is owner-evidenced; do not imply an exactly-once external effect from a single local invocation.
- A late callback must remain attached to the original ticket and must never create a replacement attempt or release unrelated resource charges.

**Classification:** authority/recovery detail under-specified; no duplicate send or effect leak was reproduced.

### H2-R6-07 — P2 suggested: fairness cohort needs a binding to the actual shared bottleneck and nested-work attribution

**Anchors:** R5 §§4.5, 4.10; R6 §§12.1–12.3.

R6 gives the fairness cohort an immutable eligibility event, member set, source cut, monotonic clock domain and explicit denominator treatment for retries, cancellation, timeout, defer, rejection and child operations. This is a strong basis.

R5 §4.5, however, distinguishes multiple physical bottlenecks: tenant entitlement, process/cgroup governor, DB/read-pressure governor and shared worker/cache/compaction/dispatch bottlenecks. A fairness cohort that is not explicitly attached to the bottleneck whose service is being measured can combine incomparable requests or hide starvation in one resource behind progress in another. R6 §12 also says a child operation is not a new member unless it independently satisfies the eligibility predicate, but it does not explicitly state how the child's resource consumption and useful work are charged to its parent request when it is not a separate cohort member.

**Required resolution**

- Bind each measured cohort/profile to the exact shared bottleneck owner, physical boundary/resource dimension, eligibility predicate and service unit.
- Define whether separate DB, compaction, cache, dispatch and process/cgroup queues require separate cohorts.
- Define parent/child attribution for service consumption and progress where child work is not an independent cohort member.
- Keep retries and cancellation attached to the original cohort member as R6 requires.
- Keep the monotonic clock owner, clock epoch continuity, service-progress event owner and any numeric service-share/starvation/queue-wait targets OWNER_UNKNOWN until provided.

**Classification:** fairness measurement comparability gap, not evidence of a measured starvation incident.

### H2-R6-08 — P2 suggested: evidence class and artifact-maturity vocabularies need separate canonical enums

**Anchors:** R5 §3.2 and §4.11; R6 §13.4.

R5 distinguishes evidence classes such as CONTRACT, OWNER EVIDENCE, INDEPENDENT VERIFICATION, EXECUTION EVIDENCE and UNKNOWN from artifact maturity states such as DESIGN_ONLY, IMPLEMENTED, EXECUTED and VERIFIED.

R6 §13.4 calls its list “evidence statuses” but lists CONTRACT, OWNER_EVIDENCE, INDEPENDENT_VERIFICATION, EXECUTED, VERIFIED and UNKNOWN. This omits EXECUTION_EVIDENCE and IMPLEMENTED, changes the representation of several values, and places execution/maturity states in the same list as evidence classes.

That can make a row's state ambiguous: for example, whether EXECUTED is an evidence class, an artifact maturity, or the presence of execution evidence from an owner.

**Required resolution**

- Define separate versioned enums for evidence provenance/class and artifact/verification maturity.
- Preserve a separate DESIGN_ONLY / IMPLEMENTED / EXECUTED / VERIFIED maturity progression.
- Define the canonical evidence class for execution evidence and the required source/receipt fields.
- Provide an explicit mapping for the existing R5 terms to the R6 registry; do not silently alias display strings or promote status.

**Classification:** schema vocabulary inconsistency; no false verification was observed.

### H2-R6-09 — P2 suggested: NOT_APPLICABLE needs a complete operation-class/field applicability map

**Anchors:** R6 §§2.2–2.3 and 5.1–5.2.

R6 §2.2 permits only VALUE(payload) and NOT_APPLICABLE(reasonCode, evidenceDigest). NOT_APPLICABLE is valid only when the operation-class registry explicitly permits it; it cannot hide a missing owner or receipt. R6 §5.1 requires explicit N/A entries for declared non-applicable dimensions in the owner-set witness.

The relationship between those rules is not fully enumerated. The draft does not provide the field-by-field applicability matrix that states which OwnerSetWitness and OwnerDisposition fields may be NOT_APPLICABLE for each operation class and owner/dimension combination. For example, a NO_GRANT disposition may have no allocation or terminal receipt, while an applicable but ungranted owner still must be represented. The contract should not rely on an implicit null or absent field to express this.

**Required resolution**

- Provide a versioned operation-class × owner/dimension × field applicability registry.
- Define explicit presence variants for allocation, charge, receipt and retention-horizon fields for NO_GRANT, NOT_APPLICABLE and other legal states.
- Require authenticated reason/evidence for every N/A and prove that N/A is allowed for that field and operation class.
- Keep missing values distinct from N/A and UNKNOWN.

**Classification:** canonical field/applicability gap; conservative rejection remains the correct default.

---

## 5. Owner-evidence and measurement register — still UNKNOWN

R5 §6 and R6 §14 correctly leave these as OWNER_UNKNOWN / OPEN. This H2 review does not appoint owners or supply invented limits.

| Evidence domain | Status after this review | Required owner-backed evidence |
|---|---|---|
| Builder/fence admission authority and DB/read-pressure admission authority | OWNER_UNKNOWN | Named authorities/incarnations, exact admission/linearization receipts, lock order, crash/compensation and stale-builder rules |
| GTEA tenant entitlement/service-share owner | OWNER_UNKNOWN | Actual enforcement point per tenant and per shared bottleneck; grant/consume/release receipts |
| PPG process/cgroup hard-governor owner | OWNER_UNKNOWN | Real cgroup/process boundary, units, enforcement and peak overlap evidence |
| DBG shared DB/read-pressure owner | OWNER_UNKNOWN | DB governor identity, DB session/snapshot/pool-slot charge lifecycle and lock-order proof |
| Cache/worker/compaction/dispatch bottleneck owners | OWNER_UNKNOWN | Complete topology and spend-point enforcement inventory; no API-only claims |
| Physical allocation and capacity boundaries | OWNER_UNKNOWN | Owner, boundary incarnation, dimension, unit, quantum, overflow and unique shared-allocation registry |
| Lifecycle charge owners | OWNER_UNKNOWN | Acquire/transfer/release events, terminal receipts, retention horizon and verifier for each distinct class |
| OwnerSetWitness registry and closure issuer | OWNER_UNKNOWN | Complete owner/dimension/allocation universe, revision vector, closure receipt and independent reconstruction |
| DispatchFenceAuthority / fence-log and permit issuers | OWNER_UNKNOWN | Shared sequence participation, commit/abort authority, per-issuer recovery semantics and exact physical send/no-send evidence |
| Restore/fence authority and blocker/sink census owners | OWNER_UNKNOWN | Complete scope/generation blocker universe, fence-revocation evidence and total transition reconstruction |
| Fairness eligibility, clock and useful-progress owners | OWNER_UNKNOWN | Per-bottleneck cohort, monotonic clock domain/epoch, defined service unit, denominator and progress receipt |
| O32 service share/starvation/queue-wait policy | UNKNOWN | Owner-approved, measured target; no numeric value inferred here |
| O38 observer/statistical/equivalence budget | NOT APPROVED / UNKNOWN | Explicit observer authority and privacy/non-interference evidence; no resource/telemetry budget inferred here |
| Scalar oracle schema, runner and independent verifier | OWNER_UNKNOWN | Versioned state/event registry, fixture/source authority, durable cutpoints and independent row-level reconstruction |
| Gate 3 evidence packet and disposable Stage B target | NOT QUALIFIED | Separate authorized gate packet and qualified isolated target; this review creates neither |

**Measurement status:** not run. No resource budget, capacity limit, service-share, queue bound, lease duration, retention window, clock rate, latency target or SLO is inferred from draft prose.

---

## 6. Preserved findings, evidence maturity and non-claims

The following ledgers remain independent and OPEN:

- H2 R5: P0=0 / P1=4 / P2=5 / P3=1; all ten findings remain OPEN; P3 remains advisory/open for measurement planning; MODIFY/WITHHOLD remains.
- H2 R8/R3 pre-audit: P0=0 / P1=2 / P2=3 / P3=0; all five findings remain OPEN; A1–A12 remain DESIGN ONLY / NOT RUN.
- H3 F01–F11: P0=0 / P1=6 / P2=5 / P3=0; all eleven remain OPEN; MODIFY/WITHHOLD NORMATIVE FREEZE remains.
- H1 findings and the historical HIST-EG-P0 remain OPEN as stated by the R5/R6 source contract. This review did not inspect H1's separate output and does not provide a security/privacy sign-off.

No combined severity total is computed. The H2-R6-01…09 observations above are separate review recommendations and do not alter any source ledger. H0 owns any adoption, severity adjudication, renumbering or successor decision.

All named A1–A12 and A31–A41 schedules remain DESIGN ONLY / NOT RUN. R6 F01–F11 remain OPEN. This review did not execute a test, model-check, proof, fixture, build, benchmark, runtime, database, SQL, host, VM, network, restore, deployment or indexing operation. A document-level pass cannot promote a contract to IMPLEMENTED, EXECUTED or VERIFIED.

---

## 7. Review-order note for H0

R6 §14 (physical line 682) states that H3 must review the exact R6 hash before H1 and H2, then gives the order H3 → H1 → H2. The current H0 direct activation of TaskCtl #6613 places H2 after H1/H0 report-quality acceptance while the H3 #620 review is held behind #6613 to avoid overlapping leases.

H2 has followed the direct #6613 authorization and has not inspected any peer output. A durable question was sent to H0 asking whether the direct dispatch intentionally supersedes the review order written in R6 §14. At the time of this report, no H0 adjudication of that question had been received. This is a governance/order clarification for H0; it does not change the source hashes or close any technical finding.

---

## 8. Required next actions before any freeze or implementation

1. Resolve H2-R6-01…09 or explicitly defer each item with an owner and a no-go condition; do not hide incomplete predicates behind N/A or aggregate receipts.
2. Publish one canonical field/enum registry for evidence class, artifact maturity, resource dimension, owner disposition and restore/fence state.
3. Define the exact owner-set granularity and per-owner/per-allocation settlement transition table, including partial RESERVED/terminal combinations.
4. Define builder/fence and DB admission as either one demonstrated authority transaction or a durable cross-authority protocol with exact crash/recovery states.
5. Reconcile the restore state/event function and DRAINED/SERVING predicates, preserving non-serving behavior under any ambiguity.
6. Define cross-parent shared/COW identity and physical-allocation ownership, and bind fairness measurement to each actual bottleneck/service unit with explicit parent/child attribution.
7. Define the DispatchFence COMMIT/permit-consumption authority model and recovery evidence for the actual egress boundary.
8. Obtain real owner appointments, physical boundaries, units, queue/retention rules, measurements and independent reconstruction. Do not invent thresholds or claim they exist.
9. Keep every proof/test/benchmark/implementation activity behind its separate approved task, exact input hash, required owner evidence and authorized isolated target.
10. H0 must resolve the R6 §14 review-order discrepancy and record the chosen sequence against this exact R6 hash.

---

## 9. Final H2 position

**MODIFY / WITHHOLD NORMATIVE FREEZE.**

R5/R6 contain sound resource and safety principles and are substantially clearer than a generic “reserve/release” design. The remaining findings concern exact completeness, lifecycle accounting, multi-authority admission/dispatch, restore-state totality and measurement comparability. They should be repaired or explicitly dispositioned before the combined contract is frozen.

Until H0 adjudicates this exact R5/R6 successor and owner-backed evidence is supplied:
- every inherited H1/H2/H3 finding remains OPEN;
- O32 remains UNKNOWN and O38 remains NOT APPROVED;
- protected Evidence Graph consumption remains blocked by the preserved HIST-EG-P0;
- protected cache and retained projection-backed WMA remain subject to their stated gates;
- DESIGN ONLY remains the only justified maturity;
- Gate 3 remains NOT PASSED;
- Stage B remains NO-GO / NOT STARTED;
- the disposable target remains NOT QUALIFIED; and
- Stage C remains EXCLUDED.

**No implementation, proof, test, model-check, build, benchmark, runtime, DB, host, VM, network, restore or deployment authority is granted by this review.**

# H3 Formal Correctness Review — Integrated Graph Core + Memory/WMA Successor R4

**Artifact ID:** AMAI-GRAPH-CORE-MEMORY-WMA-INTEGRATED-SUCCESSOR-R4-H3-FORMAL-REVIEW-20261123  
**TaskCtl:** AMAI-20261123-7ada8071  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Role:** H3 — formal correctness, state-machine completeness, scalar reference-model and oracle architecture only  
**Review date:** 2026-11-24  
**Recommendation:** MODIFY / WITHHOLD NORMATIVE FREEZE  
**Findings:** P0=0 / P1=6 / P2=5 / P3=0  
**Source disposition:** exact-hash static design review completed; source unchanged  
**Implementation / test / proof / model-check / benchmark status:** NOT RUN  
**Gate 3:** NOT PASSED  
**Stage B:** NOT STARTED / NO-GO  
**Disposable target:** NOT QUALIFIED  
**Stage C:** EXCLUDED

---

## 1. Executive conclusion

R4 is materially more explicit than the predecessor design in several areas: canonical operation binding, authority-registry snapshots, same-attempt reservation/effect records, recipient-specific egress, cache generation tokens, parent/child accounting, non-serving restore states, WMA completion evidence, and a first safety-invariant/schedule set.

That improvement is not enough for normative freeze. The central remaining issue is that R4 names many of the right identities, states and receipts but does not yet define enough of their byte-level canonical form, independent completeness evidence, cross-machine transition algebra and linearization points to make the contract unambiguous or independently executable.

The most consequential unresolved points are:

1. OperationBindingV1 is not yet a fully specified canonical wire/preimage schema. Several crucial uniqueness rules are named but not concretely enumerated.
2. AuthorityRegistrySnapshotV1 requires completeness, but the completeness witness is not specified sufficiently to let an independent verifier prove that the candidate universe itself is exhaustive rather than merely internally consistent.
3. The coordinator saga has an explicit per-owner mixed outcome vector, but no fully defined coordinator terminal representation and guard for mixed consumed/retained/released settlement.
4. The provider-capacity, disclosure-permit, EgressTicket and EffectState transitions do not yet define every partial durable-commit/crash boundary as one total cross-machine protocol.
5. Cache publication and invalidation are serialized, but the token-validation-to-protected-use path has no explicit atomic hit/use linearization guard.
6. Restore has named blocked and terminal states, but not a complete transition table covering ingress, rollback, incomplete, unknown and quarantine edges.

The five P2 findings concern taint join semantics, quantitative parent/child conservation, WMA completion/frontier proof criteria, measurable fairness/liveness, and oracle-to-schedule traceability.

No P0 issue was found in the document-only review. That is not a pass and does not imply the absence of implementation defects. All P1/P2 findings remain OPEN. All proposed schedules in R4 and this review are DESIGN ONLY / NOT RUN.

## 2. Scope, evidence and custody

### 2.1 Reviewed source

The sole reviewed input was:

- Path: architecture-renewal/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_DRAFT_20261123.md
- SHA-256: b8819a95103d4c9c2c18bf988339080f074c2fc240b9c0bd8bbf147e30251976
- Physical line count by wc -l: 804
- Bytes: 80,684
- Type: regular file
- Mode: 0600
- Inode: 113119117

The official one-file atomic claim was acquired for this input from the current H3 TaskCtl session after the exact task was claimed. The output path was confirmed absent before the source read. The exact six-field PRE fingerprint and POST fingerprint matched. The source was read sequentially in ordered ranges covering lines 1–804; a subsequent read at offset 805 returned empty EOF. The input was not modified.

### 2.2 Sole output

This review is the sole authorized output:

architecture-renewal/h3/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_H3_FORMAL_REVIEW_20261123.md

No other project artifact was created or modified by this task.

### 2.3 Evidence boundary

This is a static formal-design review of the contents of the exact R4 input only. It is not a review of implementation, tests, proof, model-checking, runtime, host/VM or deployment state.

The R4 document itself names and summarizes prior-role reports in §1.2. Those source reports and their derivatives were not opened or independently checked in this task. No H1 security/privacy verdict or H2 resource/SRE verdict is issued here. The finding severities below are H3’s independent formal-correctness assessment of the R4 text and do not replace, combine or re-grade any other role’s finding set.

The following remained outside the review: R3 as a separate input, all H1/H2 reports and closure matrices, Crosswalk R2 D2 physical lines 201–386 and derivatives, all source code, schema, DDL, SQL, database, test, build, proof, benchmark, runtime, host/VM, network, restore, deployment, service and indexing artifacts.

## 3. Finding summary

| ID | Severity | Subject | Primary R4 anchors | Status |
|---|---:|---|---|---|
| F01 | P1 | OperationBindingV1 canonical codec is not fully instantiated | §§4.1–4.2, lines 152–187 | OPEN |
| F02 | P1 | Authority-registry completeness witness is under-specified | §§4.3–4.4, lines 189–211 | OPEN |
| F03 | P1 | Coordinator saga lacks a complete mixed-settlement terminal contract | §§6.2–6.4, lines 289–341 | OPEN |
| F04 | P1 | Permit / capacity / EgressTicket / EffectState crash boundaries are not fully composed | §§6.5–6.7, lines 342–408 | OPEN |
| F05 | P1 | Cache hit validation has no explicit atomic validation-to-use linearization | §7.6, lines 446–462 | OPEN |
| F06 | P1 | Restore and rollback state transitions are not total | §§10.3–10.4, lines 552–578 | OPEN |
| F07 | P2 | Taint lattice ordering and join algebra are not fully defined | §5.1, lines 230–245 | OPEN |
| F08 | P2 | Parent/child conservation equation does not fully model shared and transitional charges | §§11.1–11.2, lines 579–600 | OPEN |
| F09 | P2 | WMA Top-K and CompletionProof terminal predicates remain abstract | §§8.4–8.5, lines 498–528 | OPEN |
| F10 | P2 | Fairness/liveness cohort and service-progress measurement are not operationally defined | §11.4 and §13, lines 601–608 and 735–747 | OPEN |
| F11 | P2 | Scalar oracle and finding-to-evidence traceability are not yet a complete executable algebra | §§12.1–12.5, lines 609–740 | OPEN |

The severity counts are for this H3 review only. They are not additive with prior-role counts. No synthetic cross-role count is produced.

---

## 4. Detailed findings

### F01 — P1: OperationBindingV1 canonical codec is not fully instantiated

**Anchors:** R4 §§4.1–4.2, lines 152–187; related safety properties R4-01–R4-03 in §12.2.

**Observation**

R4 establishes the correct high-level need for one immutable binding and lists its logical fields. It also requires fixed numeric field IDs, explicit type/presence discriminants, tagged VALUE / NOT_APPLICABLE / UNKNOWN unions, canonical sorted arrays, rejection of duplicate/noncanonical fields and a domain-separated digest.

However, it does not provide the actual per-schema field registry or the complete canonical byte grammar. In particular, the document does not enumerate:

- the assigned field IDs and exact wire types for every OperationBindingV1 member;
- the fixed widths/ranges and overflow rejection rule for every integer, counter, epoch, quantity and deadline;
- the exact tags and encoded reason-code schema for VALUE, NOT_APPLICABLE and UNKNOWN;
- the canonical byte framing and length rules for variable-size identifiers and strings;
- the normalization/encoding rule for text-bearing identifiers and reason values;
- the exact sort key for domain components, authority candidates and resource claims;
- the complete digest preimage composition, including the precise exclusion/inclusion rules for nested digests and schema/codec identifiers.

The statement that field IDs are in ascending order is not itself a field-ID registry. Likewise, “canonical sorted arrays” does not define the comparator. These details are material to the claim that two independent owners produce the same binding digest for the same attempt, and that a changed binding can never alias an earlier attempt.

**Failure mode / counterexample**

Two independently implemented participants can encode a logically similar binding differently, or accidentally accept different encodings as equivalent. A disagreement over omitted/null values, array ordering, text encoding, reason codes, numeric overflow or digest preimage can break same-attempt receipt matching. A changed attempt field can then be treated as replay of the prior binding or an otherwise valid receipt can fail to match the actual operation.

**Required closure**

Publish a normative field-by-field codec table with fixed field IDs, wire types, required/presence union, widths/ranges, exact enum and reason-code registries, byte framing, string normalization, array sort keys, overflow/duplicate/trailing-byte rejection and digest preimage. Include byte-for-byte canonical vectors for valid VALUE, NOT_APPLICABLE and UNKNOWN cases, plus negative vectors for every rejected encoding. Specify that all participants validate the canonical bytes and digest before accepting a grant, permit, effect or receipt.

**Proposed future schedule:** H3-R4-A31 — two independent encoders receive semantically equivalent values in different input-map orders, text forms and array insertion orders; they must emit identical canonical bytes. Mutated field IDs, duplicate fields, null/absent substitutions, overflow and trailing bytes must be rejected. DESIGN ONLY / NOT RUN.

### F02 — P1: Authority-registry completeness witness is under-specified

**Anchors:** R4 §§4.3–4.4, lines 189–211; §14 item 2.

**Observation**

R4 correctly requires an immutable registry snapshot, complete candidate universe, per-candidate APPLICABLE / NOT_APPLICABLE / UNKNOWN classification, exact owner/issuer and independent verifier identities, and an inventory/completeness receipt. It also correctly states that partial endpoint responses, mutable lists, cache snapshots, HTTP success and coordinator assertions are not completeness proof.

The missing contract is the independent proof of the candidate universe itself. The snapshot lists a receipt and digest but does not define the receipt preimage or how an independent verifier reconstructs the full authority candidate set from an authoritative enumeration root. It does not specify the snapshot-consistent enumeration cursor/page chain, anti-truncation proof, registry epoch/freshness frontier, exclusion witness, or anti-rollback check. A receipt can be internally well-formed and still attest only to a partial input list unless the verifier has an independent completeness source and a closed enumeration rule.

The generic InventoryCompletenessReceiptV1 in §5.4 addresses sink/producer inventory. It does not, by itself, specify the authority-registry candidate-universe proof required by §§4.3–4.4.

**Failure mode / counterexample**

An authority candidate omitted upstream from the enumerated set never receives an UNKNOWN classification because it is absent from the candidate universe. A digest over that partial set can still be stable and self-consistent. The coordinator may then incorrectly regard all *enumerated* candidates as complete.

**Required closure**

Define an AuthorityCandidateCompletenessWitnessV1 with: authoritative registry/root identity and incarnation; exact registry epoch/revision; immutable enumeration snapshot; complete candidate-universe digest; pagination/cursor chain with explicit end-of-universe proof; per-candidate applicability record and rule revision; explicit exclusion reasons; issuer and independent verifier; monotonic freshness/anti-rollback frontier; and an independently reproducible verification procedure. State the invalidation rule for any registry epoch or candidate-set change between snapshot, grant fan-out and commit.

**Proposed future schedule:** H3-R4-A32 — truncate one page or omit a candidate while preserving a syntactically valid registry digest; the independent witness verifier must reject the snapshot as incomplete. A stale/rolled-back snapshot must also be rejected. DESIGN ONLY / NOT RUN.

### F03 — P1: Coordinator saga lacks a complete mixed-settlement terminal contract

**Anchors:** R4 §§6.2–6.4, lines 289–341; §11.1, lines 579–588; safety properties R4-04–R4-06.

**Observation**

The owner-local reservation state machine is more explicit than its predecessor, and R4 correctly distinguishes GRANTED, CONSUMED, RETAINED, RELEASED, UNKNOWN and QUARANTINED. The coordinator saga also has useful states for PARTIAL_GRANTED, DENIED_WITH_POSSIBLE_GRANTS, COMPENSATING and RECONCILING.

The coordinator's terminal table is not fully aligned with its own stated per-owner mixed result vector. In §6.4 the terminal successors from RECONCILING are listed as TERMINAL_RELEASED, TERMINAL_CONSUMED or DENIED_NO_GRANTS. A few lines later R4 says that a mixed owner result is represented explicitly per owner as RELEASED, DENIED_NO_GRANT, CONSUMED, RETAINED or UNKNOWN. It does not define the coordinator-level terminal value, invariant or receipt digest for a settled vector containing more than one of RELEASED, CONSUMED and RETAINED. TERMINAL_CONSUMED might be intended to contain such a vector, but that meaning and its guard are not stated.

The cross-machine rules for late owner receipts also remain incomplete. For example, RECONCILING can return an exact owner outcome to a corresponding owner state, but R4 does not enumerate every late-grant/late-denial/compensation receipt ordering or specify the coordinator terminal rule for each combination.

**Failure mode / counterexample**

A valid operation may finish with one authority's charge RELEASED, another authority's charge CONSUMED, and a third allocation RETAINED. If the coordinator cannot classify the complete vector into a normative terminal result, it can remain indefinitely in RECONCILING or collapse the mixed vector into an inaccurate aggregate state. The latter risks an incorrect charge/release interpretation.

**Required closure**

Add a coordinator settlement-vector schema keyed by exact authority, claim, unit, quantity, allocation identity and owner receipt digest. Define all terminal combinations and distinguish at least all-released, denied-no-grants, consumed-only, retained, and mixed terminal settlement. Specify how late receipts interact with COMPENSATING and RECONCILING, including duplicate same-digest receipt replay and changed/conflicting receipts. State the exact predicate that permits the coordinator to leave RECONCILING.

**Proposed future schedule:** H3-R4-A33 — two owners return different terminal outcomes in every ordering (release before consume, consume before release, retained plus released, delayed grant after denial, duplicate receipt, conflicting receipt); the coordinator must converge to one correct immutable settlement vector without double release. DESIGN ONLY / NOT RUN.

### F04 — P1: Permit, capacity, EgressTicket and EffectState crash boundaries are not fully composed

**Anchors:** R4 §§6.5–6.7, lines 342–408; safety properties R4-03 and R4-07–R4-09 in §12.2; schedule R4-A08.

**Observation**

R4 gives provider-capacity states, a per-recipient EffectState sequence, an EgressBarrier and a conservative COMMIT_UNKNOWN rule. It correctly states that no send may occur without a durable same-attempt EgressTicket, and that local timeout, socket reset, process death or missing ACK is not NO_SUBMIT/NO_EFFECT proof.

The remaining gap is the total, explicit transition contract across the separate disclosure-permit, provider-capacity and EffectState owners at the crash boundaries before the EgressTicket is durable. Step 2 atomically reserves/consumes the one-use disclosure permit; step 3 separately persists EgressTicket and SUBMISSION_MAY_HAVE_ESCAPED. R4-A08 explicitly considers a crash after CONSUME_RESERVED and before durable submit intent, but the state tables do not define a complete product state and owner-receipt decision table for each possible partial commit at that boundary. In particular, the document does not say which durable state is authoritative when one permit owner has consumed, capacity is still GRANTED or CONSUME_REQUESTED, and the egress journal has not yet committed the ticket.

FENCED_PENDING_RECONCILIATION is introduced as a preservation state in §6.7 but is not integrated into a complete per-recipient EffectState transition/guard table covering every ingress, late receipt, retry and terminal edge.

**Failure mode / counterexample**

A crash between permit consumption and EgressTicket persistence leaves different owner records at different stages. A safe system can remain blocked until an owner proves NO_SUBMIT, but the document does not define the exact composite state, which authority must reconcile each component, or the terminal proof predicate that allows release or continuation. This leaves an essential recovery path underspecified.

**Required closure**

Define a single per-recipient composite transition table across disclosure permit, provider capacity, EffectState, egress journal and sink receipt. For each durable write boundary, state the atomicity guarantee, possible-escape classification, source-of-truth owner, retry rule, same-attempt reconciliation query and terminal receipt required. Include explicit pre-ticket and post-ticket crash states. Make FENCED_PENDING_RECONCILIATION a first-class reachable state with enumerated ingress/exit edges and no-release/no-replay guards. Prove that the send boundary cannot open until all required records are durably committed for the same payload, attempt, recipient and idempotency key.

**Proposed future schedule:** H3-R4-A34 — crash after each individual durable step from disclosure reservation through capacity consume, submit intent, ticket commit and send dispatch; restart with delayed and duplicate owner receipts. No new attempt or charge release is allowed until every owner reaches the required same-attempt terminal predicate. DESIGN ONLY / NOT RUN.

### F05 — P1: Cache hit validation has no explicit atomic validation-to-use linearization

**Anchors:** R4 §7.6, lines 446–462; invariants R4-13 and R4-17; schedule R4-A16.

**Observation**

R4 specifies a rich CacheGenerationTokenV1 and an atomic compare-and-publish for fills. It also says the cache authority serializes invalidation and publication, and every hit validates token equality and current protected admission before expansion, score, count, hydration or observable effect.

What is missing is the linearization point for the hit itself. Serialization of invalidation and publication does not automatically serialize invalidation against the interval between a hit's token/admission validation and its subsequent protected use. The final sentence says that hits participate in the same cache lifecycle ordering, but it does not name a hit lease/pin, compare-and-use commit, or shared fence that makes validation and use one indivisible operation.

**Failure mode / counterexample**

A hit reads the current token and passes admission. A deletion, ACL, policy or graph-generation invalidation then advances the token. The previously admitted hit continues into count, ranking, hydration or output using the stale entry. A test that only checks equality at lookup time will miss this TOCTOU interleaving.

**Required closure**

Define the exact hit-use linearization protocol. Either hold an owner-issued immutable token pin/lease valid through the protected operation, or perform a target-side compare-and-use/commit guard at the final use boundary. State how invalidation waits for or fences in-flight hits, how hit pins enter drain/reclaim accounting, and how each output sink revalidates the relevant currentness frontier. Enumerate whether the hit wins before invalidation or is rejected after invalidation; no third stale-serve path is allowed.

**Proposed future schedule:** H3-R4-A35 — pause a hit after token equality/admission but before protected consumption; advance deletion high-water or ACL/generation invalidation; resume the hit. It must either hold an exact pre-invalidation linearized pin or be denied before use. DESIGN ONLY / NOT RUN.

### F06 — P1: Restore and rollback state transitions are not total

**Anchors:** R4 §§10.3–10.4, lines 552–578; invariants R4-19–R4-20; schedules R4-A25–A26.

**Observation**

R4 improves the RESTORE_BLOCKED rule and specifies a strong RESTORED_FENCED → SERVING predicate. However, the restore state list contains PREPARING, FENCING, INVENTORY_VALIDATING, REPLAYING, VALIDATING, PUBLISHING, RESTORED_FENCED, SERVING, RESTORE_BLOCKED, DRAIN_RECONCILING, ROLLBACK_REQUESTED, ROLLED_BACK, INCOMPLETE, UNKNOWN, QUARANTINED_NON_SERVING and ABANDONED_NON_SERVING without a complete transition/guard table for the whole machine.

The document lists three actions available from RESTORE_BLOCKED, but does not enumerate which stage failures enter RESTORE_BLOCKED, the exact retry/rollback guards, or the transitions among ROLLBACK_REQUESTED, ROLLED_BACK, INCOMPLETE, UNKNOWN and QUARANTINED_NON_SERVING. It also does not specify how partial publication and late replay/copy receipts affect those transitions. The quiesce machine is more explicit, but the complete relationship between its DRAIN_RECONCILING state and the restore machine's DRAIN_RECONCILING state is not defined.

**Failure mode / counterexample**

A failure during REPLAYING or PUBLISHING may have partial work, pins, copy-producer output or a partially published generation. Without a total entry and rollback/reconcile table, two conforming implementations can disagree about whether the attempt is still retryable, must be quarantined, is incomplete or may be abandoned. The strong SERVING predicate does not by itself define all non-serving recovery edges.

**Required closure**

Add a restore transition matrix with every state as a row and every event/guard as a column, including owner receipt, source/high-water freshness, generation identity, copy frontier, pin/charge vector and late receipt handling. Explicitly classify each state as serving or non-serving. Define entry to RESTORE_BLOCKED from every relevant phase; define retry-same-attempt, rollback, incomplete, unknown, quarantine and abandon edges; ensure rollback/abandon never serve and never erase outstanding charges/effects. Define whether restore DRAIN_RECONCILING is a typed instance of the quiesce census or a separate machine with a strict composition rule.

**Proposed future schedule:** H3-R4-A36 — inject failure and late receipts at every restore phase from PREPARING through PUBLISHING; verify the attempt reaches a named non-serving reconciliation/rollback/quarantine/abandon state and can enter SERVING only through the single guarded fence. DESIGN ONLY / NOT RUN.

### F07 — P2: Taint lattice ordering and join algebra are not fully defined

**Anchors:** R4 §5.1, lines 230–245; invariant R4-10.

**Observation**

R4 identifies four taint axes and names a join behavior for each. The enum lists suggest an ordering, but the formal partial order and complete join algebra are not declared. “Maximum restriction,” “minimum assurance” and “most restrictive” do not explicitly define a rank/order table or all pairwise join results. JOIN_CONFLICT and JOIN_UNKNOWN are named without a complete cross-axis compatibility table, including mixed schema revisions and tenant/scope conflicts.

Because the transform/field/sink rules depend on this join, a scalar reference model cannot yet compute expected labels from the text alone without inferring the intended enum order and conflict semantics.

**Failure mode / counterexample**

Two independent implementations choose different interpretations for a new or conflicting enum value, or disagree about whether a particular provenance combination yields CONFLICT versus UNKNOWN. Their serialization decisions can then diverge even with the same inputs.

**Required closure**

Publish an explicit partial-order and join table for each axis, plus the product-lattice combination rule. Define unknown enum/version, missing provenance, tenant/scope mismatch and mixed transform-version behavior. State which outcomes are non-serializable and whether JOIN_CONFLICT and JOIN_UNKNOWN are ordered or terminal incomparable results. Add canonical scalar vectors.

**Proposed future schedule:** H3-R4-A37 — all pairwise and selected multi-axis joins, enum/version mismatch, missing provenance and incompatible tenant/scope; independent implementations must return identical join values or the same fail-closed result. DESIGN ONLY / NOT RUN.

### F08 — P2: Parent/child conservation equation does not fully model shared and transitional charges

**Anchors:** R4 §§11.1–11.2, lines 579–600; invariants R4-15–R4-18.

**Observation**

R4 gives the useful conservation equation ParentQuantity = Sum(ExclusiveLiveChildren) + ResidualQuantity, and states that Shared/COW allocations have one stable allocation identity counted once at the parent boundary. It also distinguishes RESERVED, COMMITTED, CONSUMED and RETAINED.

The equation itself contains only exclusive live children and residual quantity; it does not define the separate shared-allocation set or precisely state whether shared allocations are included in parent quantity, residual quantity, or a separately reconciled term. It also lacks the complete transition equation when a reservation becomes consumed or retained, when a split/merge closes an allocation and opens successors, and when one child releases while another still references a shared allocation. The document explicitly says the owners must supply limits, but the accounting identity can and should be defined independently of the yet-unknown numeric limits.

**Failure mode / counterexample**

The same physical allocation may be counted twice, omitted from the parent, or subtracted at the wrong lifecycle transition. A ledger can appear balanced while a shared allocation is still live or a child charge has been released before the final owner receipt.

**Required closure**

Define the charge conservation equation with disjoint sets for exclusive child allocations, shared allocation identities counted once, and parent residual. Specify unit/boundary identity and equations for reserve, commit, consume, retain, release, split and merge. Add exact rules for shared reference count, final close receipt, overflow/negative-quantity rejection and cross-ledger quarantine. Keep each physical allocation identity counted exactly once.

**Proposed future schedule:** H3-R4-A38 — split one parent into exclusive and shared COW children, perform out-of-order child close/replay and a late final-release receipt; verify conservation at every step with no double count or premature decrement. DESIGN ONLY / NOT RUN.

### F09 — P2: WMA Top-K and CompletionProof terminal predicates remain abstract

**Anchors:** R4 §§8.4–8.5, lines 498–528; invariant R4-21; schedules R4-A23–A24.

**Observation**

R4 correctly separates best-path strength from independent source-lineage support and states that Top-K is COMPLETE only when the competitive frontier is closed under score/operator bounds. CompletionProofV1 also lists many useful bindings.

The document does not define the exact admissible upper-bound function or the stopping predicate that proves no unvisited candidate can outrank the Kth result under each allowed operator/profile. It also does not specify exact tie handling, arithmetic/overflow/rounding interaction with the bound, how duplicates and source-lineage equivalence affect the frontier, or the validation algorithm for CompletionProofV1. The declared scoring profile parameters are immutable/versioned but numeric and operator-specific bounds remain OWNER_UNKNOWN; without a conservative bound semantics, the COMPLETE decision cannot yet be independently computed.

**Failure mode / counterexample**

A traversal stops after finding K candidates while an unvisited branch has an unknown or underestimated bound. The output may be presented as complete even though a better-ranked or independently supported candidate remains outside the frontier.

**Required closure**

Define a conservative upper-bound function per approved operator/profile, the exact Kth-score/tie frontier condition, deterministic arithmetic/overflow behavior, duplicate/source-lineage treatment, and a scalar CompletionProof verifier. UNKNOWN bounds must keep the result PARTIAL/UNKNOWN, never COMPLETE. State how a zero-result COMPLETE proof covers the full eligible universe.

**Proposed future schedule:** H3-R4-A39 — construct an unvisited branch whose admissible score bound equals/exceeds the current Kth score, including tie, overflow and incomplete-lineage cases; the oracle must refuse COMPLETE until the frontier is proven closed. DESIGN ONLY / NOT RUN.

### F10 — P2: Fairness/liveness cohort and service-progress predicate remain non-operational

**Anchors:** R4 §11.4, lines 601–608; §13, lines 735–747; invariant R4-23.

**Observation**

R4 identifies workload classes, shares, precedence, aging, starvation, priority inversion, nested child/fanout inheritance, cancellation/retry accounting, recovery reserve, denominator, observation window and progress event. It also states that dequeue or transport ACK is not service progress and that liveness is conditional.

The contract remains owner-defined, but it does not yet identify a measurable eligibility point for inclusion in the denominator, a precise age-start event/clock, a starvation predicate, a service-progress event tied to useful bounded work, or how cancelled/rejected/deferred/retried attempts contribute to per-request fairness. Section 13 requires broad outcome denominators and time measurements but does not give the fairness calculation or cohort membership algorithm.

This is correctly marked OWNER_UNKNOWN; the issue is that a formal liveness claim cannot be evaluated until the metric is fully defined.

**Failure mode / counterexample**

A scheduler can report an acceptable average or throughput while a continuously eligible lower-priority class is starved, because requests enter the denominator at different points or dequeue/ACK is miscounted as progress. Different observers can compute different eligibility cohorts or service durations.

**Required closure**

Define the eligible-request admission event, cohort snapshot, age clock, service-progress event, starvation/priority-inversion predicate, denominator, observation window, retry/cancel accounting and conditional assumptions. Specify the independent evidence required to demonstrate that a continuously eligible request receives bounded progress under the declared load assumptions. Keep fairness UNKNOWN until owner approval and measurement evidence exist.

**Proposed future schedule:** H3-R4-A40 — sustained higher-priority arrivals with one continuously eligible lower-priority request; vary retry, cancellation, deferred and worker-queue states; verify the declared starvation predicate and denominator. DESIGN ONLY / NOT RUN.

### F11 — P2: Scalar oracle and finding-to-evidence traceability are not yet a complete executable algebra

**Anchors:** R4 §§12.1–12.5, lines 609–740; §14 item 19.

**Observation**

R4 provides a useful scalar-model state vector, 25 safety properties, 30 adversarial schedules and an exact closure-traceability rule. This is a meaningful architecture outline, but it is not yet a complete oracle specification. The state vector and invariant list do not define the initial-state schema, command/event alphabet, transition function, guard evaluation order, nondeterministic fault model, durable-write cut points, receipt acceptance rules or expected terminal result for each schedule.

The finding-to-clause matrix in §12.4 maps findings to R4 sections and missing evidence, but it does not map each finding to the exact invariant ID, counterexample schedule ID, scalar command sequence and independent pass predicate. Section 12.5 states the desired chain, but does not instantiate it for each finding. R4 itself leaves “complete transition algebra” and “test/proof IDs” OPEN in §14 item 19.

**Failure mode / counterexample**

Two future oracle implementations can use different transition orders or treat the same event as valid/invalid and still claim to implement the listed invariant names. A schedule may be present but not assert the invariant that should fail. A report-quality pass could then be mistaken for formal coverage.

**Required closure**

Specify a typed scalar state schema and command/event alphabet; define deterministic transition/guard semantics and the crash/replay/fault injection points; define exact pre/post state assertions for every safety invariant. For each finding, instantiate the full mapping: finding → field/edge/guard → invariant ID → schedule ID and event sequence → expected result → owner receipt → independent verifier → pass criterion. Include positive, negative, parity, race, crash/recovery and bounded-resource fixture classes, with exact schema versions and deterministic seeds. Keep all schedules DESIGN ONLY / NOT RUN until separately authorized and executed.

**Proposed future schedule:** H3-R4-A41 — mutate one transition guard or remove one owner receipt while leaving the document's invariant labels unchanged; the oracle-coverage map must show the exact finding/invariant/schedule/pass-predicate edge that detects the mutation. DESIGN ONLY / NOT RUN.

---

## 5. Required invariant and transition closure

Before normative freeze, the following closure conditions must be explicit in the successor:

1. Canonical encoding is a uniquely computable byte string for every valid binding, with all invalid/ambiguous inputs rejected.
2. Authority candidate completeness is independently reconstructible from an authoritative immutable enumeration root, not merely asserted by a digest over the candidates already seen.
3. Coordinator settlement is terminal for every possible per-owner terminal vector; mixed consumed/retained/released outcomes remain explicit and conserved.
4. Each crash boundary across disclosure, provider capacity, egress ticket, possible escape and sink result has one same-attempt owner-resolution path.
5. Cache hit validation and protected use share one linearization guard or a pinned immutable currentness token held through use.
6. Every restore and rollback state has explicit ingress, guard, non-serving classification, outgoing edges and late-receipt behavior.
7. Taint joins are a deterministic finite algebra; no implementation-defined ordering or conflict fallback remains.
8. Parent/child conservation includes shared allocation identity and every reservation/consume/retain/release transition.
9. Top-K COMPLETE is supported by a conservative, independently computable frontier-closure predicate.
10. Fairness/liveness has a measurable eligibility cohort, service-progress event and starvation predicate.
11. Every finding, state edge and safety invariant maps to at least one future counterexample schedule and exact pass predicate.

## 6. Proposed H3 scalar invariants

The following are proposed additions/refinements for the next successor. They are design requirements only.

| ID | Invariant |
|---|---|
| H3-R4-I01 | One logical OperationBindingV1 has exactly one canonical byte encoding and digest; all noncanonical/ambiguous encodings are rejected. |
| H3-R4-I02 | AuthorityRegistrySnapshot completeness is independently verifiable against a monotonic authoritative enumeration root and end-of-universe proof. |
| H3-R4-I03 | Every coordinator terminal result is a deterministic function of the complete owner settlement vector; no mixed terminal state may be silently collapsed. |
| H3-R4-I04 | Egress cannot open until disclosure, provider-capacity and same-attempt EgressTicket records meet one explicit atomic guard; a crash at every durable boundary has a same-attempt reconciliation state. |
| H3-R4-I05 | Cache-hit token validation remains valid through protected consumption by one linearized hit-use guard or a pinned token receipt. |
| H3-R4-I06 | Every restore state and every restore failure has an explicit non-serving or serving guard; rollback/abandon never erases outstanding owner obligations. |
| H3-R4-I07 | Taint join is deterministic and closed over every supported label/version combination; UNKNOWN/CONFLICT cannot produce a less restrictive output. |
| H3-R4-I08 | Parent/child conservation counts each physical allocation identity exactly once across exclusive, shared, residual and transitional charge states. |
| H3-R4-I09 | COMPLETE Top-K requires a conservative operator-specific upper-bound proof closing the entire competitive frontier and all lineage/debit obligations. |
| H3-R4-I10 | Fairness claims are computed from a versioned eligible cohort and owner-defined service-progress and starvation predicates. |
| H3-R4-I11 | Every finding has an exact invariant, schedule, command sequence, expected state and independent pass predicate in the oracle traceability map. |

## 7. Additional adversarial schedules

All schedules listed below are DESIGN ONLY / NOT RUN. They are proposals for a future, explicitly authorized oracle/test task. No fixture was created or executed in this review.

| ID | Counterexample order | Required result |
|---|---|---|
| H3-R4-A31 | same OperationBinding values encoded with reordered fields, alternate string forms, duplicate IDs, null/absent substitutions or integer overflow | canonical bytes identical for equivalent valid values; all noncanonical/ambiguous encodings rejected |
| H3-R4-A32 | authority candidate page truncated or snapshot rolled back while receipt digest remains internally valid | independent completeness witness rejects the snapshot |
| H3-R4-A33 | mixed owner terminal vector (RELEASED + CONSUMED + RETAINED) and delayed/duplicate/conflicting receipts | coordinator produces one correct immutable terminal settlement vector or remains UNKNOWN; no double release |
| H3-R4-A34 | crash after each separate disclosure/capacity/submit-intent/EgressTicket durable write | same-attempt composite state reconciles; no egress without ticket; no charge release/new key while unresolved |
| H3-R4-A35 | hit validates cache token; deletion/ACL/generation invalidation linearizes before actual protected use | hit is rejected or is protected by a prior exact immutable pin; no stale protected use |
| H3-R4-A36 | failure and late receipts injected at every restore phase from PREPARING through PUBLISHING | named non-serving retry/rollback/incomplete/unknown/quarantine/abandon result; SERVING only through one atomic fence |
| H3-R4-A37 | pairwise and multi-axis taint joins across all supported label values, unknown versions and tenant/scope conflicts | deterministic join result; incompatible/unknown inputs fail closed |
| H3-R4-A38 | mixed exclusive/shared COW allocation split/merge, out-of-order child close and late final release | exact per-boundary conservation; allocation counted once; no premature decrement |
| H3-R4-A39 | unvisited WMA branch with an upper bound equal to or above current Kth score, tie and incomplete-lineage cases | no COMPLETE until competitive frontier and witness/debit set are proven closed |
| H3-R4-A40 | sustained high-priority arrivals with one continuously eligible lower-priority request plus retries/cancels/deferred work | versioned denominator and starvation predicate detect any violation; ACK/dequeue alone is not progress |
| H3-R4-A41 | remove or mutate a transition guard while leaving invariant labels unchanged | oracle traceability identifies the exact finding/invariant/schedule/pass predicate that must fail |

## 8. Non-claims, boundaries and disposition

- This review is a static design assessment of the single pinned R4 document only.
- No production source, schema, DDL, SQL, database, test, fixture, model checker, proof, build, benchmark, runtime, host/VM, network, restore, deployment, service or indexing operation was performed.
- No R4 schedule, including R4-A01 through R4-A30 or H3-R4-A31 through H3-R4-A41, was run.
- No finding is marked VERIFIED or technically closed.
- The R4 text's descriptions of prior H1/H2/H3 work were not independently checked against those role reports here.
- No H1 security/privacy verdict, H2 resource/SRE verdict, owner signoff, architecture adoption, normative freeze, implementation authority or Gate 3 pass is issued.
- O38 remains NOT APPROVED; legacy reinforcement remains LEGACY_DISABLED; ActualUse receipts remain NOT IMPLEMENTED.
- R4 remains DESIGN ONLY / PROPOSED / NOT OWNER-APPROVED / NOT ADOPTED / NOT FROZEN.
- Gate 3 remains NOT PASSED; Stage B remains NOT STARTED / NO-GO; disposable target remains NOT QUALIFIED; Stage C remains EXCLUDED.
- Crosswalk R2 D2 physical lines 201–386 and derivatives remain outside scope.

**H3 recommendation:** MODIFY / WITHHOLD NORMATIVE FREEZE. Resolve F01–F06 before any normative freeze decision. Resolve F07–F11 with owner evidence and an independently specified scalar oracle contract. H0 retains sole authority for the project’s final technical disposition.

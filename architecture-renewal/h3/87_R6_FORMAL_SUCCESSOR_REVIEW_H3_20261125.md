# H3 Formal Review — Integrated Graph Core + Memory/WMA R5 + R6

**TaskCtl:** AMAI-20261125-87702972  
**Parent:** AMAI-20261111-8091f46a  
**Reviewer:** H3 — formal correctness, transition systems and proof-readiness  
**Review date:** 2026-11-25  
**Review type:** independent, exact-hash, documentary review of the combined R5 base + R6 additive overlay  
**Disposition:** **MODIFY / WITHHOLD — R6 materially improves the contract but is not ready for normative freeze**  
**Implementation / tests / proof / model-check / build / benchmark / runtime authority:** NOT GRANTED

## 0. Executive decision

R6 is a substantial and directionally sound response to the eleven formal gaps in the exact R5 review. It adds a concrete 26-field OperationBindingV1 registry and byte grammar; a page/cursor/end-of-universe completeness witness; an owner-set witness and ordered settlement algebra; a ticket-before-consume egress protocol with a durable dispatch-fence log and crash cuts; a currentness manifest and compare-and-consume cache pin; explicit restore states/events; a taint join; typed resource dimensions and allocation identities; a score/tie/frontier CompletionProof; a frozen fairness cohort; and an F01–F11 oracle traceability table.

The review does **not** find a basis to close F01–F11. Three areas are materially specified at the contract-text level (F01, F02 and F10), but their owner registries and independent verification remain absent. The remaining eight themes receive useful structure, but still contain formal gaps or ambiguity that can change a protected-use, settlement, drain, taint, conservation, Top-K or verification result.

The most consequential residuals are:

1. **F04/F05 — revision changes are not explicitly made atomic with publication into the common fence/currentness serialization domain.** The protocol requires revocation/deletion/currentness events to be represented in the DispatchFenceLog or currentness manifest domain, but does not say that the underlying authority mutation itself linearizes there or remains fail-closed until its log/manifest update is committed. An issuer-side change could otherwise become effective while the common log is still stale.
2. **F06 — the restore contract still permits an unsupported non-serving/drained claim.** TIMEOUT/CRASH/RESTART may lead to QUARANTINED_NON_SERVING without an explicit current QuarantineFence/GlobalNonServingFence receipt in that transition. FENCE_UNKNOWN is absent from the R6 state registry. R6 also says DRAINED may be supported by “explicitly retained obligations”, whereas the stricter R5 rule excludes retained/unknown blockers from DRAINED.
3. **F03/F08 — settlement and capacity models need stricter type/transition invariants.** Owner dispositions carry amount, but state-to-amount consistency is not defined. CapacityAllocation has a state field and names transitions, but no closed capacity-state registry or complete transition/guard table.
4. **F07/F09/F11 — the algebra and proof interface are improved but not fully reconstructible.** The taint order leaves the ordering among UNKNOWN-completeness values unspecified; the score type says “fixed-width” without fixing the width/range; and the traceability rows do not actually populate all fields that the text says each row must contain.

**H3 recommendation:** preserve R6 as a strong additive draft, but keep **MODIFY / WITHHOLD** for normative freeze. H0 may decide whether to activate the serial H1 review based on this result; this review does not activate H1/H2, accept R6, or replace H0's decision. The exact R5+R6 package remains DESIGN ONLY / NOT ACCEPTED / NOT ADOPTED / NOT FROZEN.

## 1. Exact scope, custody and method

### 1.1 Sole inputs

Only the following three assigned files were used:

| Input | Exact path | SHA-256 | Lines | Bytes |
|---|---|---|---:|---:|
| R5 base | architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a | 4,060 | 383,215 |
| R6 overlay | architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40 | 709 | 63,986 |
| Prior H3 review | architecture-renewal/h3/86_R5_INTEGRATED_SUCCESSOR_FORMAL_REVIEW_H3_20261125.md | c0ee340674b3221a79428f5af3da4d30dc6086d4b57fd991ad20c1ed4636aafd | 471 | 53,101 |

All three files were regular files, mode 0600, device 66306, link count 1. Inodes were respectively 111055841, 111019254 and 111019560. Six-field PRE metadata matched the TaskCtl pins. Each file was read sequentially to its final physical line, followed by an explicit empty EOF read at offsets 4061, 710 and 472 respectively. POST SHA-256, line count, byte count, type, mode, inode/device and link count matched PRE. No source drift was observed.

R5's normative body is lines 1–274. Its later appendices are explicitly non-normative provenance snapshots; they were not treated as independent sources or used to repair the R5 normative text. The previous H3 review was used only to recover the exact F01–F11 finding definitions and the original finding disposition.

### 1.2 Exclusions and limits

No other document, appendix source file, H1/H2 report, R4 base, Crosswalk R2 D2 lines 201–386 or derivative, source/code/schema/DDL/SQL/database/test/fixture/proof/model-check/build/benchmark/runtime/host/VM/network/restore/deployment/service/indexing artifact was opened or used as an additional input.

This is a documentary consistency and formal-contract review. No tests, proofs, model checking, implementation, owner evidence collection or runtime activity was performed. An addressed design clause is not implementation conformance, owner approval or independent verification.

### 1.3 Meaning of statuses below

- **ADDRESSED:** R6 materially supplies the missing normative structure identified in the prior H3 review. This does not close the finding; owner evidence and independent verification remain.
- **PARTIALLY ADDRESSED:** R6 supplies useful structure, but a specific contract ambiguity, missing guard, incomplete state/transition rule or unfilled verification field remains.
- **NOT ADDRESSED:** the prior contract gap remains materially absent. No F finding is assigned this status in the present review.

## 2. F01–F11 finding assessment

### F01 — OperationBindingV1 canonical field registry and byte grammar

**Status: ADDRESSED (contract structure only).**

**Anchors:** R5 §4.1, lines 87–101; R6 §2.1–2.3, lines 64–107; R6 §3, lines 108–213.

R6 supplies the main missing contract: 26 stable field IDs; typed PrincipalRef, AuthorityRef, ObjectRef, RevisionVector, Purpose and Lineage references; explicit VALUE / NOT_APPLICABLE presence; operation-class applicability; a closed N/A reason-code registry; fixed big-endian integer/length rules; canonical ordering and duplicate rejection; the AMAI-OB1 envelope; a domain-separated digest preimage; and explicit separation of immutable binding fields from later mutable permit/receipt state.

The self-reference concern is handled well: evidenceContext, resourceOperation and effectIntent are preallocated references, not the terminal receipts they later identify; bindingIssueSequence is distinct from each later owner's receipt sequence; oneUseRequirement is immutable policy, not the mutable permit state. The digest is outside its own preimage. No circular hash dependency was found in the described shape.

**Remaining requirements:** the issuing authorities must approve the exact identity/applicability registries and their semantics. The canonical types also need independently agreed conformance vectors, including every operation-class/N/A combination, unknown issuer/incarnation, malformed nested references, duplicate fields, overflow and trailing bytes. The source names two independent encoders/decoders as a future requirement but supplies no executed result.

**Conservative default:** any missing field, disallowed N/A, unknown code, unresolved issuer, stale incarnation or digest mismatch rejects protected use.

**Owner evidence still missing:** canonical subject/delegation, tenant/scope, policy/visibility/deletion, purpose registry, recipient route and issuer identities/incarnations. Independent encoder/decoder evidence is also absent.

### F02 — AuthorityCandidateCompletenessWitnessV1

**Status: ADDRESSED (contract structure only).**

**Anchors:** R5 §4.2–4.3, lines 103–119; R6 §4, lines 214–276; R6 §2.1, lines 64–78.

R6 defines a typed witness, page identity and predecessor digest, cursor continuity, page and candidate counts, candidate applicability outcomes, exact query/scope digest, registry/snapshot reference, source RevisionVector, terminal-page marker and end-of-universe receipt. Its closure predicate checks contiguous page ordinals, one issuer/incarnation/snapshot/scope/query/revision vector, unique candidate identities, terminal proof commitment and independent reconstruction. The revision-race clause requires the currentness authority to compare the witness vector at the dependent authorization linearization point; incomparable revisions yield UNKNOWN and deny use.

This materially addresses the earlier absence of a typed witness and a revision-race boundary.

**Remaining requirements:** the actual registry/snapshot owner must supply an independently inspectable source commitment and page receipts. The implementation of the verifier must establish that the page chain is rooted in the authoritative universe, not merely that a coordinator-supplied chain is internally self-consistent. The currentness authority and its atomic relation to the grant/use boundary remain owner-controlled and unproven.

**Conservative default:** missing, forked, incomplete, stale, UNKNOWN or incomparable candidate evidence invalidates the witness; no grant, sufficiency, fallback suppression or protected use may rely on it.

**Owner evidence still missing:** authoritative registry and snapshot issuers, candidate-universe membership and exclusion rules, revision/incarnation semantics, end-of-universe receipts and an independent reconstruction result.

### F03 — OwnerSetWitnessV1 and total settlement algebra

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.5–4.6, lines 129–156; R6 §5, lines 277–329; R6 §10.3, lines 542–551.

R6 materially improves the model with an immutable expected OwnerSetWitness, exact owner/attempt/binding/dimension/unit/allocation identities, a closed disposition vocabulary and an ordered aggregate function. It explicitly handles invalid or incomplete owner sets, empty vectors without a witness, UNKNOWN/CONFLICT, RESERVED, NOT_APPLICABLE, DENIED_NO_GRANTS, all-released, all-consumed, all-retained and mixed terminal vectors. Resource settlement remains separate from external effect settlement.

**Residual formal gap — amount/state consistency:** OwnerDisposition carries a non-negative amount and a state, but the contract does not define the legal amount/charge relationship for every state. For example, it does not explicitly require NO_GRANT and NOT_APPLICABLE to carry zero amount and no allocation/charge identity, nor define the exact amount and terminal-receipt consistency required for RELEASED, CONSUMED and RETAINED. Because the aggregate function's DENIED_NO_GRANTS/NOT_APPLICABLE branches depend on proving the absence of grants or charges, the state/amount invariants must be explicit rather than left to owner interpretation. “Any input combination not covered” provides a safe fallback, but it does not specify which contradictory state/amount combinations are invalid before aggregation.

**Required amendment:** define a closed state-to-amount/allocation invariant table, including zero/nonzero amount, allocation presence, terminal receipt and horizon requirements; define how an invalid combination maps to RECONCILING_UNKNOWN; and make stale-sequence/duplicate-key handling part of that same total input predicate.

**Conservative default:** a disposition whose state, amount, allocation identity or owner sequence is inconsistent remains RECONCILING_UNKNOWN; retain the charge and do not infer zero, release or denial.

**Owner evidence still missing:** authoritative owner-set roster and closure receipt, per-dimension unit/quantum, allocation and charge IDs, terminal/retention receipts, sequence and replay semantics. No independent exhaustive aggregate verification exists.

### F04 — EgressIntent/EgressTicket/EffectState crash composition

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.5, lines 129–144, and §4.8, lines 164–175; R6 §6, lines 330–393, especially §6.2–6.4, lines 350–390.

R6 fixes the most serious R5 ordering gap: reserve permits first, persist EgressTicket with all prepared reservation receipts, and only then run DispatchAuthorizationCommit. It adds a closed EffectState vocabulary, a durable DispatchFenceLog with monotonic sequence and previous-record digest, a PREPARE_SET / PREPARED_ALL / REVOCATION / DELETION / QUARANTINE / COMMIT / ABORT event set, a complete-owner-set check, and crash outcomes from before intent through terminal receipt. It also correctly states that independent authorities are not one atomic transaction merely because they participate in a common protocol.

**Residual formal gap — the revocation mutation itself is not tied atomically to the common log.** R6 requires revocation/deletion/quarantine events that affect a ticket to be appended to DispatchFenceLog and requires participating issuers to honor the log order. It does not state that the underlying ACL/policy/deletion/quarantine state mutation must itself linearize at that append, or that the issuer must keep the mutation non-effective/fail-closed until the log append is durably acknowledged. If an issuer commits a revocation/deletion in its own authority and only later publishes the event to the common log, the dispatcher could append COMMIT while the log still lacks an already-effective change. A monotonic log orders records; by itself it does not prove atomic coupling to the authority's state mutation.

**Additional precision required:** specify whether each prepared permit owner applies consumption by an idempotent owner transition keyed to the durable COMMIT sequence, and what owner receipts are required before dispatch; specify abort/compensation completion and late-owner reconciliation. The “COMMIT consumes” sentence must not leave room for a send while a required issuer has not honored the exact commit sequence.

**Required amendment:** make the revocation/deletion/quarantine mutation and its fence-log publication one owner-linearized action, or require the issuer to fence all dependent commits/uses until its sequence is durably visible in the common order. Define the exact consumption receipts or make the commit record itself the authoritative owner transition with explicit owner-side validation. Keep abort reservations charged until exact owner release/compensation receipts.

**Conservative default:** absent complete PREPARED_ALL and a current, fully ordered COMMIT, do not send. After COMMIT or possible escape, an unknown outcome remains POSSIBLY_ESCAPED / COMMIT_UNKNOWN; retain charges and prohibit replacement attempt or retargeting.

**Owner evidence still missing:** DispatchFenceAuthority, every permit/revocation/deletion/quarantine issuer, actual dispatcher boundary, recipient/effect owners, durable log receipts and evidence that every issuer honors the same sequence. No crash-cut proof or test was run.

### F05 — CacheCurrentnessManifestV1 and CacheHitUsePinV1

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.8, lines 164–166; R6 §7, lines 394–420; R6 §2.1, lines 64–78.

R6 adds a complete typed currentness manifest with cache entry/generation/scope identity and a RevisionVector covering principal/delegation, ACL, policy, visibility, source and every parent, deletion and cache-currentness authority. It names a single CacheUseFenceAuthority and defines compare-and-consume at the protected cache-use boundary: invalidation first rejects; pin/use commit first authorizes only that exact operation/attempt; incomparable or incomplete revisions reject.

**Residual formal gap — authority update/publication coupling and use lifetime.** R6 says each relevant authority must publish its monotonic currentness update into the serialized manifest domain, but does not require the source ACL/policy/deletion mutation and its publication into that domain to share one linearization point or an enforced fail-closed barrier. This is the same stale-publication race identified in F04. Also, the pin states include CONSUMED and RELEASED, but the contract does not fully define whether a successful compare-and-consume is itself the entirety of protected consumption or whether the pin must remain a blocker until a longer semantic/cache use actually completes. If the protected use continues after the commit, the completion and release receipt must be linked to that exact use.

**Required amendment:** serialize the authority mutation and its manifest revision update as one operation, or deny cache use until every relevant authority's current revision is durably visible. Define the protected-use completion boundary and exactly when CONSUMED can be released; a live use must remain accounted until its owner-backed terminal receipt.

**Conservative default:** no protected cache hit when any revision is missing, stale, incomparable or not published; no pin or authorization reuse by another waiter, recipient, scope, attempt or turn.

**Owner evidence still missing:** CacheUseFenceAuthority, ACL/policy/visibility/source/parent/deletion issuers, cache owner, monotonic update receipts and independent invalidation/use race reconstruction.

### F06 — Total restore/rollback state and event system

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.9, lines 177–183; R6 §8, lines 421–492, especially state registry lines 429–431, event registry lines 437–439, transition table lines 443–465, total-function rules lines 467–479 and DRAINED/SERVING predicates lines 481–488.

R6 improves R5 by defining a closed state and event vocabulary, a transition table, ordered guard precedence, APPLIED / REJECTED_NO_CHANGE / QUARANTINED results, a sole SERVING publication commit, and explicit preservation of obligations during rollback/quarantine.

**Residual gap 1 — non-serving proof is missing from quarantine transitions.** The transition table maps TIMEOUT / CRASH / RESTART to QUARANTINED_NON_SERVING when a durable recovery cut can be reconstructed, but does not require an exact current QuarantineFenceReceipt or GlobalNonServingFenceReceipt proving that all relevant serving, writer, allocator, callback and dispatch paths are actually fenced. R5's stricter operational rule distinguishes QUARANTINED_NON_SERVING from FENCE_UNKNOWN / SERVING_UNKNOWN; R6 does not carry FENCE_UNKNOWN into its closed state registry. A recoverable local cut is not, by itself, proof of global non-serving containment. The unknown-state-code fallback to QUARANTINED_NON_SERVING has the same concern.

**Residual gap 2 — DRAINED conflict with the R5 base.** R6 §8.5 says DRAINED may rely on terminal receipts “or explicitly retained obligations”. R5 §4.9 requires a full exact-scope blocker census and excludes LIVE, RETAINED, UNKNOWN or missing blockers from a DRAINED claim. R6 §1.1 says unresolved R5/R6 conflicts use the stricter non-permissive result. The effective combined contract must therefore retain the stricter R5 rule: a retained in-scope blocker is not DRAINED. R6 must make this explicit rather than leave two readings.

**Residual gap 3 — totality is stated more broadly than the table demonstrates.** R6 provides a generic outcome function for every state/event pair, but does not enumerate the complete cross-product or explicitly classify every unlisted known-event/state pair. FENCE_REVOKED is shown only from SERVING; the other operational states need an exact transition/rejection outcome when their fence is revoked. Guard precedence is useful, but it does not replace the missing per-state mapping for such safety-critical events.

**Required amendment:** include FENCE_UNKNOWN as a first-class non-serving/unknown state; require an owner-issued current non-serving fence receipt before claiming QUARANTINED_NON_SERVING; map FENCE_REVOKED and all late/fault events for every state; make every unlisted state/event pair explicitly REJECTED or QUARANTINED according to a deterministic rule; and resolve DRAINED strictly as no unresolved/retained in-scope blockers, consistent with R5.

**Conservative default:** without a verified non-serving fence, use FENCE_UNKNOWN / SERVING_UNKNOWN and block new protected use; do not claim QUARANTINED_NON_SERVING or DRAINED. Retain all charges, copies, pins and possible effects.

**Owner evidence still missing:** actual admission/global non-serving fence issuer, blocker-census owners, serving/dispatch/allocator/worker inventory, transition receipts, restore publication authority and independent totality/crash verification.

### F07 — InstructionTaintV1 lattice and transfer rules

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.4, lines 121–127; R6 §9, lines 493–521.

R6 supplies a typed taint value, source/derivation atoms, completeness state, a monotonic union operation and transform transfer requirements for extraction, relation, summary, embedding, ranking, score/association, serialization, alias, cache and turn carryover. It preserves the conservative whole-union rule when span attribution is lost and explicitly defines no implicit declassification.

**Residual formal gap — order on UNKNOWN values.** R6 states set inclusion for COMPLETE values and says every UNKNOWN-completeness value is above every COMPLETE value, but does not define the ordering between two UNKNOWN-completeness values. Its join preserves the union of known atoms while retaining UNKNOWN completeness. Without the order within the UNKNOWN layer (or a single explicit top element), that join is a specified function but not yet a fully specified least-upper-bound algebra for every pair in the declared domain.

**Required amendment:** define the full product partial order, including UNKNOWN-vs-UNKNOWN comparison and top/bottom behavior, then prove the stated join is the least upper bound and remains associative, commutative, idempotent and monotonic for all domain values. Define the enforcement consequence of MAY_CONTAIN_INSTRUCTIONS and UNKNOWN at every model/tool/output boundary so neither can be interpreted as authority or executable instruction.

**Conservative default:** unsupported atom, transform, lineage or ordering yields UNKNOWN; preserve the union of known atoms; tainted text remains data, never tool instruction.

**Owner evidence still missing:** approved atom and transform registry, complete producer inventory, source/derivation authority, downstream enforcement owners and independent algebra/transfer verification.

### F08 — ResourceDimensionV1, CapacityAllocationV1 and charge conservation

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.5–4.6, lines 129–156; R6 §5, lines 277–329, and §10, lines 522–551.

R6 adds owner/boundary/dimension/unit/quantum/revision identity, stable allocation IDs and incarnations, parent/child references, operation/attempt/security binding, checked unsigned arithmetic and the partition equation over exclusive children, unique shared/COW allocations and residual. It also keeps capacity partition and lifecycle charges separate and prohibits one resource's terminal receipt from settling another resource class.

**Residual formal gap — allocation state and transition registry.** CapacityAllocation contains a state field, and §10.2 names split, merge, reserve, commit, consume, retain and release as typed transitions. However, R6 does not provide the closed capacity-allocation state enum or the per-event preconditions, legal next states, amount deltas and terminal receipt rules for those transitions. The owner disposition algebra in §5 covers charge settlement; it does not by itself define the capacity partition's own lifecycle. Thus two implementations could preserve the equation at a snapshot while disagreeing on whether a split/merge/release transition is legal.

**Required amendment:** define CapacityAllocationStateV1, the full transition table and exact pre/post equations and guards for each named operation; bind each shared reference to one physical allocation identity; specify how each capacity transition links to, but cannot substitute for, the distinct lifecycle-charge receipt in §5.

**Conservative default:** on unknown state, unit, boundary, parent, shared identity, amount or transition receipt, quarantine without decrement/release. Never sum unlike dimensions.

**Owner evidence still missing:** actual resource owners and boundaries, dimension/unit/quantum registries, allocation identity source, charge owners, measured peak overlap and independent partition/receipt reconciliation.

### F09 — CompletionProofV1 and WMA Top-K frontier

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.4 and §4.11, lines 121–127 and 191–197; R6 §11, lines 552–598.

R6 adds a deterministic total comparator: score descending, canonical candidate identity ascending, incarnation ascending. It requires the exact universe witness, pinned profile/operator revisions, Kth boundary and tie key, all unvisited frontiers, operator upper-bound records, lineage/support/debit evidence and independent recomputation. Equal/unresolved bounds remain open; missing or stale proof elements result in PARTIAL/UNKNOWN.

**Residual formal gap — score type precision.** The score is described as a signed fixed-width integer in a profile quantum, but the exact width/range is not specified in the contract. Arithmetic and rounding are referred to by a pinned profile/operator rule, but the exact score-domain registry must carry the fixed width, legal range and overflow semantics used by both scoring and upper-bound verification. Without that, two conforming encoders/verifiers can disagree about the value domain at a boundary even while using the same comparator.

**Required amendment:** require an explicit score-domain descriptor (signed width, minimum/maximum, quantum, arithmetic/rounding and checked overflow rule) in the pinned scoring profile; require each operator bound's admissibility proof to be independently checked against that exact descriptor and frontier.

**Conservative default:** unresolved width/range/quantization, unknown operator bound, equal unresolved tie, stale universe or missing debit/lineage evidence keeps the result PARTIAL/UNKNOWN; never COMPLETE.

**Owner evidence still missing:** scoring/profile/operator registry owner, approved score quantum and width, candidate-universe authority, conservative bound evidence, debit/source-lineage receipts and independent frontier recomputation.

### F10 — FairnessCohortV1 and liveness accounting

**Status: ADDRESSED (contract structure only).**

**Anchors:** R5 §4.10, lines 185–189; R6 §12, lines 599–627.

R6 defines a versioned frozen cohort with eligibility predicate revision, admission linearization event, immutable member set/digest, request and attempt identities, inclusion/exclusion evidence, event cut and issuer receipt. Age uses a declared monotonic clock domain/epoch and event sequence; incomparable or restarted clocks become UNKNOWN. The denominator keeps an eligible logical request through retry, cancel, timeout, reject, defer and nested child work according to explicit rules. Dequeue and transport ACK are not useful progress by themselves; the progress event must represent an owner-approved bounded service unit.

This materially fills the prior missing cohort/clock/denominator structure.

**Remaining requirements:** appoint actual eligibility, clock and service-unit owners; supply the event ledger and policy revision; independently reconstruct cohort membership and denominator. Numeric service-share/starvation/queue-wait values remain owner-controlled and were not invented.

**Conservative default:** age or membership uncertainty remains UNKNOWN; do not issue a fairness/liveness guarantee.

**Owner evidence still missing:** eligibility authority, monotonic clock issuer/epoch mapping, service-unit owner, event receipts, policy and any eventual target. No fairness test or metric was run.

### F11 — ScalarOracleV1 and row-level finding traceability

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.11, lines 191–197, §5.4, lines 228–230; R6 §13, lines 628–665.

R6 adds an F01–F11 table mapping each finding to a typed object/guard, invariant, adversarial schedule, expected scalar result, owner evidence category and independent closure predicate. It preserves A31–A41 in order and explicitly keeps all schedules DESIGN ONLY / NOT RUN / NOT AUTHORIZED. Evidence maturity is separated into CONTRACT, OWNER_EVIDENCE, INDEPENDENT_VERIFICATION, EXECUTED, VERIFIED and UNKNOWN.

**Residual formal gap — declared row schema is not instantiated in the table.** Section 13.2 states that every row also includes the exact R5/R6 clause and physical-line anchor, transition ID, initial state, operation class, owner-evidence reference and verifier reference. The displayed F01–F11 matrix does not populate those values or provide corresponding columns. It provides broad owner-evidence descriptions and closure predicates, not exact evidence references and row-specific transition/initial-state identifiers. The ScalarOracle schema also remains a contract outline; no complete event/initial-state registry or independently executable oracle instance is supplied.

**Required amendment:** make the additional fields explicit columns in the F01–F11 matrix and populate exact R5/R6 line anchors, transition ID, initial state, operation class and owner/verifier reference (or mark each UNKNOWN with a named blocking dependency). Define the complete state/event/initial-state registry and ensure every schedule has an ordered event sequence and assertion, not only a scenario label.

**Conservative default:** any blank/UNKNOWN trace edge prevents VERIFIED status; no schedule is counted as executed or as proof coverage.

**Owner evidence still missing:** approved oracle/state/event registries, exact owner receipt references, verifier identity and later separately authorized fixture/execution evidence. No oracle or schedule was run.

## 3. Cross-finding consistency and unresolved conflicts

### 3.1 Shared revision serialization (F04 / F05)

Both dispatch and cache currentness depend on a common ordering domain. R6 describes the required logs/manifests, but does not prove that the authoritative mutation (revoke, delete, policy/ACL change, source/parent update) and publication of its new revision into the shared serialization domain are one linearized action. The contract must forbid a window in which the underlying authority has committed a change that the dispatcher/cache fence has not yet observed. Otherwise the common log can be internally ordered yet stale relative to the source of authority.

### 3.2 Drain and quarantine vocabulary (F06)

R5's DRAINED rule is stricter than the R6 §8.5 phrase allowing “explicitly retained obligations”. Under R6 §1.1's own conflict rule, the stricter R5 requirement controls: retained/unknown in-scope blockers preclude DRAINED. R6 must say this directly.

Similarly, QUARANTINED_NON_SERVING is a claim about actual enforcement, not merely a durable local recovery record. If a current non-serving fence cannot be established, use FENCE_UNKNOWN / SERVING_UNKNOWN and retain all blockers. R6 should preserve the exact operational-fence distinction from R5.

### 3.3 Capacity and charge accounting (F03 / F08)

The two ledgers are correctly separate, but their link must be total: an allocation transition and a lifecycle charge transition must reference the same stable allocation/charge lineage while preserving their separate owner, dimension and terminal receipts. State/amount validation in F03 and capacity transition state in F08 are both needed to prevent an internally balanced capacity equation from hiding an unsettled charge.

### 3.4 No new severity or closure

No additional F finding is created and none is split, merged, downgraded or closed. The observations above are residual requirements within F01–F11.

## 4. Consolidated status matrix

| Finding | R6 assessment | Main residual |
|---|---|---|
| F01 | ADDRESSED | Owner-approved registries and independent codec vectors |
| F02 | ADDRESSED | Authoritative snapshot/root evidence and independent reconstruction |
| F03 | PARTIALLY ADDRESSED | State/amount/allocation invariants and invalid-vector classification |
| F04 | PARTIALLY ADDRESSED | Atomic coupling of authority mutation with common fence-log order |
| F05 | PARTIALLY ADDRESSED | Atomic currentness publication and protected-use completion lifetime |
| F06 | PARTIALLY ADDRESSED | Fence-backed quarantine, strict DRAINED, complete state/event totality |
| F07 | PARTIALLY ADDRESSED | Full partial order for UNKNOWN taint values |
| F08 | PARTIALLY ADDRESSED | Closed allocation states and exact split/merge/reserve/release transitions |
| F09 | PARTIALLY ADDRESSED | Explicit fixed-width score-domain descriptor and arithmetic contract |
| F10 | ADDRESSED | Owner evidence and independent cohort reconstruction |
| F11 | PARTIALLY ADDRESSED | Populate exact row-level anchors/transition/initial-state/evidence references |

“ADDRESSED” here describes the presence of a substantive contract amendment only. It does not mean that a finding is closed. F01–F11 remain OPEN pending H0 decision, authoritative owner evidence and independent verification.

## 5. Preserved ledger, gates and non-claims

- H3 aggregate preserved exactly: **P0=0 / P1=6 / P2=5 / P3=0**.
- F01–F11: **OPEN**.
- H3-R4-A31 through H3-R4-A41: **DESIGN ONLY / NOT RUN**.
- Formal proof/model-check: NOT RUN.
- Tests/fixtures: NOT RUN / NOT CREATED.
- Implementation: NOT AUTHORIZED.
- Technical adoption / normative freeze: NOT CLAIMED.
- Gate 3: NOT PASSED.
- Stage B: NO-GO / NOT STARTED.
- Disposable target: NOT QUALIFIED.
- Stage C: EXCLUDED.

No runtime defect, exploit, unauthorized disclosure, owner approval, successful proof, test pass, architecture adoption or implementation conformance is claimed. R5 and R6 were not modified.

H1 and H2 R6 materials were not opened. Their reviews remain serial dependents; no claim is made that either has started or completed. H0 retains sole authority to accept this report and determine the next stage.

## 6. Source and output custody

### 6.1 Inputs

The three inputs in §1.1 were acquired under the exact multi-file READ lease before content reading. PRE matched the TaskCtl pins. Each was read sequentially to the final physical line and explicit empty EOF. POST matched PRE for all three files. No input was modified.

### 6.2 Sole output

The sole H3 output is:

architecture-renewal/h3/87_R6_FORMAL_SUCCESSOR_REVIEW_H3_20261125.md

The output hash is intentionally excluded from this document to avoid a self-referential fingerprint. Its final line/byte count, SHA-256, metadata, complete sequential readback/EOF and marker scan are recorded in the TaskCtl handoff after independent verification.

### 6.3 Handoff

The source READ leases and sole output WRITE lease are released only after the output verification. An independent exact-path lock census must report ZERO_LOCK. TaskCtl is submitted for H0 review only after those checks; one review_result is sent to H0 with the exact input/output fingerprints and preserved statuses.

**Final H3 disposition for this exact R5+R6 package: MODIFY / WITHHOLD — materially improved, not ready for normative freeze.**

# H3 Formal Review — Integrated Graph Core + Memory/WMA R5

**TaskCtl:** AMAI-20261125-a4e0cdda  
**Parent:** AMAI-20261111-8091f46a  
**Reviewer:** H3 — formal correctness, transition systems and proof-readiness  
**Review date:** 2026-11-25  
**Sole reviewed artifact:** architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md  
**Reviewed SHA-256:** 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a  
**Reviewed source size:** 4,060 physical lines; 383,215 bytes; regular file; mode 0600; inode 111055841; device 66306; nlink 1  
**Review boundary:** normative core §§3.2–3.4, 3.7, 4.1–4.11, 5.4–5.6, 6, 7 and 8; exact source physical-line anchors below  
**Disposition:** MODIFY / WITHHOLD — FORMAL CONTRACT NOT READY FOR FREEZE  
**Implementation / test / proof / model-check / build / benchmark / runtime authority:** NOT GRANTED

---

## 0. Executive disposition

The R5 draft establishes a coherent high-level safety direction: canonical authority is separated from derived graph/WMA state; missing or conflicting authority remains UNKNOWN; the document distinguishes design, owner evidence, independent verification and execution evidence; resource accounting is separated from disclosure permission; uncertain effects and charges are retained; and protected service remains NO-GO until the relevant gates are evidenced.

That direction is useful and should be preserved. The formal review nevertheless finds that the normative core is not yet a closed transition-system contract. Several clauses state the required property but do not define the typed objects, complete state/event algebra, guard order, linearization authority or row-level verification mapping that would let independent implementers and verifiers derive the same expected result.

The principal formal gaps are:

1. OperationBindingV1 is required to have a canonical codec, but the normative core does not provide its actual field registry, field identifiers, tagged-presence grammar, wire types/ranges or canonical byte layout.
2. Authority-candidate completeness is required, but the core does not define a complete typed witness and its page/cursor/end-of-universe/revision-vector validation rules.
3. The coordinator is told to derive a terminal result from per-owner settlement, but the terminal algebra is not enumerated for all possible owner-result vectors.
4. The egress sequence consumes permits before persisting the EgressTicket, while the same section requires an atomic ordering with revocation/deletion/quarantine. The core does not resolve the crash cuts or reconcile the single-authority rule with the separate-authority case.
5. CacheHitUsePin is named as a linearized guard, but the exact authority and atomic comparison boundary against every current invalidation frontier are not defined.
6. Restore/rollback is called total, but the normative body does not contain the required total state × event × guard → transition/rejection table.
7. InstructionTaint is described as monotonic union, but the lattice/domain and total join behavior for unknown, incomparable and conflicting label values are not defined.
8. Parent/child conservation has a useful equation, but typed amount dimensions, allocation identities, legal transitions and receipt semantics are not fully specified.
9. Top-K completion has a sound high-level rule, but CompletionProof fields and the exact comparator/frontier closure procedure are not fully specified.
10. Fairness requires a frozen cohort and progress event, but a concrete typed cohort object and clock/progress semantics remain absent.
11. The scalar-oracle section gives a traceability template, not a finding-by-finding transition/invariant/schedule/evidence/closure matrix.

There is also one cross-section ordering conflict requiring an explicit resolution: §4.5 says separate authorities must not be described as atomic and must use durable intermediate states and compensation; §4.8 nevertheless requires final dispatch authorization to be atomically ordered against revoke/delete/quarantine and the possible-escape fence. Those clauses can be reconciled, but R5 does not yet select or define the authority/coordinator that supplies the shared ordering point.

**Overall formal result:** the draft is directionally coherent but materially underspecified for normative freeze. Keep MODIFY / WITHHOLD. This is a static documentary review of the exact R5 hash; it is not an implementation defect reproduction, proof, test result, security verdict or owner decision.

## 1. Scope, custody and method

### 1.1 Sole input and custody result

Only the exact R5 path and hash shown in the header were used as the technical review input. No R4 base body, individual proposal source, H1/H2 report, owner docket, Crosswalk blocked range, source code, schema, database, test, fixture, proof runner, model checker, build, benchmark, runtime or deployment artifact was opened or used as an additional input.

The source was acquired under an official exact-path READ lease for the H3 task. The six-field PRE identity/metadata vector matched the TaskCtl pin:

| Field | PRE / TaskCtl value |
|---|---|
| SHA-256 | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a |
| Physical lines | 4,060 |
| Bytes | 383,215 |
| File type | regular file |
| Mode | 0600 |
| Inode | 111055841 |
| Device | 66306 |
| Link count | 1 |

The file was read sequentially in non-overlapping ranges from physical line 1 through line 4,060. A further read at offset 4,061 returned an empty result, confirming explicit EOF. The POST SHA-256, line/byte count and stat vector matched PRE exactly. No source drift was observed.

The normative body is the opening R5 text through §8, physical lines 1–274. The source then explicitly labels the appended proposal and pre-audit copies as “verbatim source appendices — non-normative provenance snapshots” at lines 275–280. Those appendices were not treated as independent review inputs and were not used to fill gaps in the normative core. All findings below cite the normative body only.

### 1.2 Review method and evidence labels

This review separates four kinds of result:

- **Normative contract gap:** required fields, transitions, guards, linearization or closure behavior are not sufficiently defined in the operative R5 body.
- **Cross-section ordering conflict:** two operative clauses impose requirements whose common ordering/authority is not specified.
- **Owner-evidence gap:** the contract correctly leaves a fact UNKNOWN, but an identified owner must provide authoritative evidence before the corresponding capability can be enabled.
- **Independent-verification gap:** the contract requires verification but does not specify the evidence object or reproducible predicate needed for a separate verifier to reconstruct the result.

The review does not treat an unknown owner, unit, threshold, clock or physical boundary as permission to invent one. Where R5 intentionally leaves such a fact OWNER_UNKNOWN, the finding distinguishes the valid conservative default from the additional normative detail still needed.

### 1.3 Review outcome summary

| Dimension | Result |
|---|---|
| Canonical identity/codec | Incomplete normative schema |
| Candidate-universe witness | Completeness concepts present; witness schema and closure procedure incomplete |
| Mixed owner settlement | High-level outcomes present; terminal algebra incomplete |
| Permit/EgressTicket/effect crash composition | Ordering conflict and missing crash-boundary transition model |
| Cache validation-to-use | Linearization named; authority/revision compare-and-use contract incomplete |
| Restore/rollback | Totality asserted; total transition table absent |
| Taint | Monotonic propagation stated; typed lattice and total join absent |
| Parent/child resource conservation | Conservation equation present; typed vector and allocation state machine incomplete |
| WMA Top-K / CompletionProof | Sound completion principle present; typed proof/frontier contract incomplete |
| Fairness cohort | Required cohort dimensions present; immutable typed cohort/clock rules incomplete |
| Scalar oracle / traceability | General template present; finding-specific mapping absent |

## 2. Finding ledger

The following F01–F11 ordering follows the eleven formal themes expressly enumerated in R5 §5.4, physical lines 228–230. The integrated body preserves the original aggregate tally but does not restate a per-finding priority mapping. This review therefore does not invent or reassign individual severities. Preserve the original H3 aggregate exactly: P0=0 / P1=6 / P2=5 / P3=0; all F01–F11 OPEN; MODIFY / WITHHOLD. No finding is closed by this review.

### F01 — Canonical OperationBindingV1 codec

**R5 anchors:** §3.1, lines 68–71; §4.1, lines 87–101; §5.4, lines 228–230.

**Existing contract strength:** lines 89–100 require all protected permits/receipts/capabilities to bind to one immutable, non-portable security context. The listed semantic fields include principal/delegation, tenant and scope incarnations, operation/attempt/generation/cut/lineage, consumer/purpose/recipient, policy/visibility/deletion frontier and issuer/receipt/replay data. Line 101 also names important codec obligations: versioned field registry, stable field IDs, presence unions, wire types/ranges, normalization, deterministic collection ordering, duplicate rejection, framing, overflow rejection, domain separation and digest preimage.

**Finding — missing normative schema:** the core specifies what the codec must accomplish, but not the actual canonical schema. It does not supply the field registry or IDs, required/optional/critical classification, concrete wire-type mapping, exact presence-union encoding, canonical field order, byte framing grammar, normalization table, or the version-compatibility/unknown-field rules needed for independent encoders to produce identical bytes. “Must have one” is not itself the codec definition.

**Required R5 amendment:**
1. Add the normative OperationBindingV1 field registry with stable field IDs, field names, requiredness, criticality, wire type, permitted range/cardinality and presence variant.
2. Define canonical byte encoding, field ordering, string/identifier normalization, integer/length encoding, collection ordering, duplicate detection and the exact digest preimage.
3. Define absent versus explicit null versus default, unknown optional versus unknown critical fields, trailing bytes, overflow and schema-version behavior.
4. Define which context fields are mandatory for every binding and which are conditionally mandatory by protected operation class; a conditional omission must be a typed NOT_APPLICABLE with a rule, not an absent value.
5. Require independent implementations to reproduce the same canonical bytes and digest from the same typed value. This is a later verification requirement; no codec implementation or test is authorized by this review.

**Owner evidence still required:** canonical principal/delegation, tenant/scope incarnation, policy, visibility, deletion and issuer authorities must supply their stable identifiers and semantic rules. R5 correctly leaves those owners UNKNOWN at §6, lines 242–248.

**Independent-verifier evidence required:** a schema/encoding conformance package with canonical positive and negative vectors, unknown-field cases, absent/null/default cases, duplicate/order/overflow/trailing-byte cases and digest-preimage reconstruction. The verifier must be separate from the encoder/issuer.

**Closure predicate:** two independent encoders/decoders agree on the normative field registry, canonical bytes and digest for all required vectors; malformed/noncanonical/ambiguous inputs reject; owner issuers and incarnations resolve unambiguously. Until then: invalid or unresolved binding → reject protected use; F01 remains OPEN.

**Classification:** mandatory normative contract gap + owner-evidence gap + independent-verification gap.

### F02 — Authoritative authority-candidate completeness witness

**R5 anchors:** §4.2, lines 103–113; §4.3, lines 115–119; §5.4, lines 228–230.

**Existing contract strength:** line 105 correctly rejects candidate digests as proof of universe completeness and calls for authoritative registry/snapshot evidence, non-forked page/cursor linkage, end-of-universe proof, exact epoch/incarnation and independent reconstruction. Lines 107–113 separate structural discovery from permission admission and require per-waiter 0C admission for coalesced builds.

**Finding — witness and closure structure incomplete:** R5 does not define the typed completeness witness that proves the enumeration. In particular, it does not specify the exact page/cursor chain fields, predecessor linkage, terminal end marker, snapshot/revision vector, query/filter scope, exclusion records, per-candidate applicability result, or how the independent verifier establishes that the pages cover the authoritative universe exactly once. “Non-forked” and “end-of-universe proof” are requirements, but their verifiable representation is absent.

The invalidation boundary is also incomplete: line 105 identifies stale/forked/incomplete enumeration as UNKNOWN, but the core does not define the exact ordering between a registry revision change and the grant/fan-out/protected-use commit that relies on the witness.

**Required R5 amendment:**
1. Define an immutable AuthorityCandidateCompletenessWitnessV1 (or equivalent) with issuer/incarnation, query scope, source registry/snapshot ID, source revision vector, page identity and predecessor/successor cursor, per-page digest, candidate identity/incarnation, explicit exclusions/reasons, per-candidate VALUE/NOT_APPLICABLE/UNKNOWN result and terminal end-of-universe receipt.
2. Define an exact closure predicate: every authoritative page in the pinned universe is linked, each candidate/exclusion appears exactly once, all required candidate outcomes are authenticated, and the end marker commits the same query and source revision.
3. Define the revision-race rule and the linearization point at which a witness becomes usable. A relevant source change before that point invalidates the witness and every dependent grant.
4. Define the independent reconstruction procedure and prohibit verification that merely rereads the coordinator’s derived copy.
5. Preserve per-waiter isolation: each SingleFlight waiter gets its own current authority and deletion admission; no waiter inherits another waiter’s grant.

**Owner evidence still required:** the authoritative registries and issuers, source revision/incarnation semantics, candidate-universe ownership and permitted exclusion rules. Do not invent their identities or enumeration limits.

**Independent-verifier evidence required:** an independently reconstructed page/cursor chain, exact candidate/exclusion reconciliation, duplicate/omission/fork/stale-revision negative cases and evidence that a registry change cannot race through to a dependent grant.

**Closure predicate:** the complete authoritative candidate universe is reconstructible from issuer-backed source evidence for the exact scope and revision; any missing, duplicate, forked or changed page invalidates the witness before protected use. Until then: UNKNOWN / NO-GO; F02 remains OPEN.

**Classification:** mandatory normative contract gap + owner-evidence gap + independent-verification gap.

### F03 — Total coordinator mixed-settlement terminal algebra

**R5 anchors:** §4.6, lines 146–156; supporting resource/authority separation in §4.5, lines 129–144; §5.4, lines 228–230.

**Existing contract strength:** lines 152–156 separate capacity partition from lifecycle charges, require per-resource owners and receipts, keep UNKNOWN/RETAINED charged, define MIXED_SETTLED for mixed RELEASED/CONSUMED/RETAINED outcomes, and use RECONCILING/UNKNOWN for missing or conflicting results. Same-key/same-digest replay is idempotent; changed-digest replay is conflict.

**Finding — terminal algebra is not total:** the core does not give the closed per-owner disposition type or a complete mapping from settlement vectors to coordinator terminal states. It describes a few aggregate cases but does not specify all cases: empty/zero-grant vectors, all-released, all-consumed, release/consume/retain mixtures, explicit NOT_APPLICABLE, missing owner, duplicated owner, stale owner sequence, same-key replay, conflicting digest, partial owner response and a late terminal receipt after reconciliation. It therefore does not yet let two coordinators derive one deterministic outcome from every vector.

**Required R5 amendment:**
1. Define a versioned per-owner disposition enum and required fields: owner/authority incarnation, resource dimension, allocation/charge identity, amount and unit, operation/attempt, receipt identity/digest, sequence, state and terminal reason.
2. Define a closed coordinator aggregate-state enum and a total function over the complete owner vector. For every legal input combination, state the output, retained charge behavior and allowed next transition.
3. Explicitly define empty-vector and zero-grant behavior; do not let either be silently interpreted as denial or successful release.
4. Define missing, duplicate, stale, same-digest and conflicting-digest owner responses, plus late receipts after RECONCILING.
5. Keep resource settlement separate from external effect settlement and disclosure authorization; no resource receipt may terminalize an EgressTicket or EffectState.

**Owner evidence still required:** exact owner roster for each retained resource dimension, its amount/unit semantics, receipt issuer and replay horizon.

**Independent-verifier evidence required:** a separately computed aggregate from a complete owner vector; exhaustive enumeration of the defined disposition combinations; duplicate/conflict/stale/late receipt cases; reconciliation against authoritative owner ledgers.

**Closure predicate:** every legal owner vector maps deterministically to exactly one aggregate state and retained-charge result; no missing/conflicting evidence becomes RELEASED or DENIED_NO_GRANTS; resource receipts cannot settle external effects. Until then: retain unresolved obligations and block release; F03 remains OPEN.

**Classification:** mandatory normative contract gap + owner-evidence gap + independent-verification gap.

### F04 — Crash-boundary composition of permits, EgressTicket and EffectState

**R5 anchors:** §4.5, lines 129–144; §4.6, lines 146–156; §4.7, lines 158–162; §4.8, lines 168–175; §7, lines 255–265.

**Existing contract strength:** §4.8 requires an exact EgressIntent, one-use disclosure/provider-capacity permits, durable EgressTicket and submit-intent/possible-escape state before dispatch, and a final DispatchAuthorizationCommit. It also retains COMMIT_UNKNOWN/POSSIBLY_ESCAPED when escape may have occurred but terminal evidence is absent. §4.5 correctly says separate authorities must not be called atomic and need durable intermediate states, idempotent retry, compensation and restart reconciliation.

**Finding — cross-section ordering conflict and missing crash matrix:** §4.5 says that where admission is owned by separate authorities the sequence is not atomic and must be represented by durable intermediate states. §4.8 line 173 nevertheless requires the final dispatch authorization to be “atomically” ordered against revoke/delete/quarantine and the possible-escape fence. R5 does not identify the common authority/transaction that provides this ordering, nor define a distributed fencing/commit protocol if the authorities are separate.

Additionally, the five egress steps place permit consumption at line 170 before durable EgressTicket persistence at line 171. The core does not define the durable result if a crash occurs after permit consumption but before the ticket/effect record is written. EffectState is referenced as part of the binding but is not given a closed typed state/event algebra in the normative body.

**Required R5 amendment:**
1. Define an explicit state machine spanning disclosure permit, provider-capacity permit, EgressIntent, EgressTicket and EffectState. Each record must bind to the same operation/attempt/security context and owner receipts.
2. Define durable cut points and recovery outcomes for at least: before intent; after intent; after each permit reservation/consumption; after permit consumption but before ticket persistence; after ticket persistence but before DispatchAuthorizationCommit; after commit but before physical send; during/after possible send but before external receipt; after receipt; and late callback/restart.
3. For each cut point define whether the attempt is certainly not sent, possibly escaped, committed, settled, retained or UNKNOWN; which charges remain; which retries are legal; and what can never be replayed or retargeted.
4. Resolve the §4.5/§4.8 ordering issue explicitly: either name one authority and one linearization transaction that orders permit consumption, final authorization and revocation, or specify the separate-authority prepare/commit/fence protocol and stop calling it atomic across authorities.
5. Define exactly when EffectState enters POSSIBLY_ESCAPED/COMMIT_UNKNOWN and which receipt is sufficient to leave it; a provider-capacity receipt must never substitute for a disclosure/effect receipt.
6. Make the durable EgressTicket/intent ordering safe against the consume-before-ticket crash gap. A consumed permit with no ticket must be recoverable without permitting a second use or losing the charge/effect ambiguity.

**Owner evidence still required:** permit issuers, effect authority, egress/recipient authority, actual send boundary, owner receipt/sequence semantics and the physical boundary that can attest possible escape.

**Independent-verifier evidence required:** an independently reviewed state/cutpoint matrix and later, separately authorized fault-cut evidence at every durable boundary. No such tests or proofs were executed by this review.

**Closure predicate:** every crash cut has one deterministic non-permissive recovery state; no consumed permit is lost or reused; no possibly escaped effect is reported as not sent; no stale authorization can dispatch; the one ordering authority or distributed fence is explicit and verifiable. Until then: UNKNOWN/POSSIBLY_ESCAPED retains charges and blocks retry/release; F04 remains OPEN.

**Classification:** cross-section ordering conflict + mandatory normative contract gap + owner-evidence gap + independent-verification gap.

### F05 — Cache-hit validation-to-use linearization

**R5 anchors:** §3.3, lines 79–81; §4.2, lines 107–113; §4.3, lines 115–119; §4.8, lines 164–166.

**Existing contract strength:** line 166 requires protected cache-hit validation to be serialized with invalidation using a CacheHitUsePin or equivalent compare-and-use guard. It binds the pin to cache key/entry digest, generation/currentness token, ACL/policy/deletion frontier, consumer operation, attempt and scope; it defines which side wins and excludes a stale-serving third path.

**Finding — linearization authority and transition evidence are underspecified:** the core does not define the authoritative compare-and-use record, its issuer/incarnation, atomic read/write set, revision vector or exact commit point. It does not specify how the CacheHitUsePin is ordered against every relevant ACL, PolicyRevision, source/parent revision, visibility manifest and privacy-deletion frontier named in §§4.1–4.3. “Or equivalent compare-and-use guard” leaves multiple possible implementations with different race outcomes. The pin’s acquired/consumed/released/expired/revoked states and exact release receipt are not enumerated.

**Required R5 amendment:**
1. Define a typed CacheHitUsePinV1 (or one canonical equivalent) with entry key/digest, generation, exact scope incarnation, operation/attempt, consumer/purpose/recipient where relevant, policy/visibility/deletion/source-parent revision vector, issuer and sequence.
2. Name the authority that serializes pin acquisition against invalidation and define the single linearization point.
3. Define the winning outcomes: invalidation first → reject; pin first → only the exact pinned use is allowed and accounted; uncertainty or incomparable revisions → reject/UNKNOWN.
4. Define pin lifecycle and terminal receipt: acquire, protected use, abort, release, invalidation, expiry and late release. Releasing a pin does not erase another retained copy or obligation.
5. Require fresh authorization for every new operation, waiter, consumer or recipient; one pin cannot be carried across changed scope or attempt.

**Owner evidence still required:** cache-currentness, ACL/policy/deletion and generation authorities, their revisions and the issuer responsible for the compare-and-use operation.

**Independent-verifier evidence required:** a race-ordering proof/model and later authorized positive/negative concurrency evidence for invalidation-before-pin, pin-before-invalidation, changed frontier, scope change, expiry and duplicate/late release.

**Closure predicate:** every cache hit has one exact operation-bound pin ordered against all required currentness authorities; invalidation that wins first cannot serve; pin that wins first is scoped to that one use and is charged through terminal release. Until then: protected payload cache remains blocked; F05 remains OPEN.

**Classification:** mandatory normative contract gap + owner-evidence gap + independent-verification gap.

### F06 — Total restore/rollback transition system

**R5 anchors:** §4.7, lines 158–162; §4.9, lines 177–183; §6, lines 240–253; §7, lines 255–265.

**Existing contract strength:** §4.9 distinguishes QUIESCED, QUIESCED_BLOCKED, QUARANTINED_NON_SERVING, DRAIN_RECONCILING, DRAINED and FENCE_UNKNOWN/SERVING_UNKNOWN. It correctly states that quarantine is not drain or release, that unknown charges/pins/copies/effects remain, and that SERVING is reachable only through a guarded publication commit after inventory, replay, currentness and receipt reconciliation.

**Finding — totality is asserted, not specified:** line 183 says every failure, timeout, partial replay/publication, missing receipt, outstanding pin/charge/effect, cancellation, crash/restart and late callback maps to a named transition or rejection. The operative core does not provide the corresponding state × event × guard × durable action × next-state/rejection table. It also does not enumerate all states and legal events, guard precedence, idempotency keys, transition receipts, or the complete SERVING-entry predicate. The reader cannot verify totality from the sentence that declares it.

**Required R5 amendment:**
1. Define the closed state registry, event registry and transition relation, including initial states and terminal/non-serving states.
2. For each state/event pair define guard order, durable write/cut point, required owner receipts, allowed next state and explicit rejection/retention behavior. Include a defined result for every unlisted event (reject/UNKNOWN; never infer success).
3. Include partial generation publication, replay-prefix failure, stale builder, expired/revoked fence, late callback, active DB/session/MVCC resource, outstanding pin, unresolved copy, possible external effect and restart.
4. Define the exact blocker census scope and terminality proof required by DRAINED; distinguish DRAINED from quarantine, release and restoration permission.
5. Define one guarded publication transition to SERVING and prove that every pre-publication failure is non-serving. Rollback must preserve resource, data-copy and external-effect obligations.
6. Define idempotent retry/reconciliation after each durable cut and a rule for conflicting or missing transition receipts.

**Owner evidence still required:** authoritative state/event registries, fence issuer, blocker-census owners and terminal receipt owners for every retained resource/effect.

**Independent-verifier evidence required:** a totality check over the declared state/event matrix, guard-precedence reconstruction and later separately authorized crash/restart/late-callback evidence. This report did not execute a model checker or restore test.

**Closure predicate:** every declared state/event/guard has exactly one deterministic transition or rejection; every unknown remains non-serving and retains obligations; SERVING can be reached only through the complete guarded publication commit. Until then: restore/rollback remains NO-GO; F06 remains OPEN.

**Classification:** mandatory normative contract gap + owner-evidence gap + independent-verification gap.

### F07 — Typed InstructionTaint lattice and total join

**R5 anchors:** §4.4, lines 121–127; §5.1, lines 201–210; §5.4, lines 228–230.

**Existing contract strength:** line 125 requires monotonic taint across source/parent derivation and WMA transformations, separates source authenticity/digest integrity from instruction taint, and propagates the union of contributing taints when span attribution is lost.

**Finding — the join domain is not defined:** “union” suggests a set-based lattice, but R5 does not define the typed label universe, axes, ordering/compatibility rules, bottom/top values, unknown/conflict result or the total join function. It also does not define how taint is represented and preserved through derived identifiers, hashes, scores, metadata or transform outputs, or how unknown/unsupported transforms are handled. The reference to a full union after attribution loss is conservative but does not say what the universe of that union is.

**Required R5 amendment:**
1. Define the InstructionTaint value domain and its component axes, source labels and canonical representations.
2. Define a total join operator and its algebraic properties: at minimum deterministic, associative, commutative, idempotent and monotonic under the declared partial order. Define the result for incomparable, malformed, missing or unknown labels.
3. Define transfer rules for every approved producer/transform class and schema revision, including summarization, embeddings, scores, derived IDs, aliases, serialization and carryover.
4. Define span-loss behavior and prove it cannot reduce taint. Define declassification as a separate explicitly authorized transition, not as a transform side effect.
5. Make an unknown transform or absent label state fail closed at the protected output boundary.

**Owner evidence still required:** canonical label registry, label issuers and any approved ordering/declassification authority. Do not invent a trust/taint rank or owner.

**Independent-verifier evidence required:** algebraic property checks and a producer/transform inventory showing that every approved path uses the same total join and transfer rule. Any later executable checks require a separate task; none were run here.

**Closure predicate:** every source and derived value has a resolvable typed taint; every approved transform applies the total monotonic join; unknown/incomparable inputs cannot lower taint or become executable instruction authority. Until then: taint state UNKNOWN on uncovered paths; F07 remains OPEN.

**Classification:** mandatory normative contract gap + owner-evidence gap + independent-verification gap.

### F08 — Parent/child resource conservation

**R5 anchors:** §4.5, lines 129–144; §4.6, lines 146–154; §6, lines 240–253; §5.4, lines 228–230.

**Existing contract strength:** lines 148–152 provide an explicit parent conservation equation and require unique shared/COW allocations to be counted once. Line 154 separates resource classes, owner receipts and lifecycle horizons, and rejects substitution between pin release, payload/queue/recipient terminality.

**Finding — the conservation rule lacks its typed accounting model:** the equation is meaningful only “for each declared boundary and unit”, but the normative core does not define the amount type, unit registry, dimension identity, parent/child allocation identity, split/merge receipt schema, exact transfer event or how shared/COW allocation identity is assigned and retired. The distinction between capacity partition and lifecycle charge is stated but not fully joined by a formal allocation/charge reference model. Section 6 appropriately says units, limits, owners and physical boundaries remain UNKNOWN; that is a valid evidence limitation, but the contract still needs a typed per-dimension representation that can preserve UNKNOWN without mixing unlike units.

**Required R5 amendment:**
1. Define a typed allocation record: boundary/host/process/scope identity as applicable, dimension, unit, capacity amount, allocation ID/incarnation, parent ID, child IDs, shared/COW identity, operation/attempt and owner.
2. Define legal split, merge, reserve, commit, consume, retain and release transitions with pre/post conservation equations and unique-allocation rules.
3. Keep capacity partition separate from lifecycle charges but define stable linkage between them; specify the terminal receipt for each charge and prohibit cross-dimension settlement.
4. Define arithmetic/range/overflow and unit-conversion behavior. Incompatible units, unknown boundaries, missing parents or conflicting allocation identities must quarantine without decrement.
5. Preserve OWNER_UNKNOWN for actual physical boundaries, units, limits and named owners until the authoritative owner supplies them; do not replace UNKNOWN with an invented budget.

**Owner evidence still required:** physical resource boundaries, unit meanings, allocation/charge owners, actual shared/COW identity source and measured overlap. Section 6, lines 246–247 already marks these as OWNER_UNKNOWN / OPEN.

**Independent-verifier evidence required:** reconstruct the parent partition from owner receipts, count shared allocations exactly once, reconcile each lifecycle charge separately and confirm no cross-unit or cross-owner subtraction.

**Closure predicate:** for each owner-approved dimension, every live child/shared allocation is unique and the parent residual plus its children/shared allocations equals the admitted parent amount; every retained lifecycle charge has its own terminal receipt. Unknown dimension/boundary keeps the corresponding resource path NO-GO. F08 remains OPEN.

**Classification:** mandatory normative contract gap + owner-evidence gap + independent-verification gap.

### F09 — WMA Top-K and CompletionProof frontier

**R5 anchors:** §4.4, lines 121–127; §4.11, lines 191–197; §5.4, lines 228–230.

**Existing contract strength:** line 127 has the essential soundness rule: every unvisited eligible candidate must be proven unable to outrank the Kth retained candidate under a pinned scoring/profile/operator/tie contract. It correctly makes an unknown universe, frontier, bound, tie, arithmetic, lineage or debit evidence PARTIAL/UNKNOWN and requires an independent verifier to recompute closure.

**Finding — proof object and ordering contract are incomplete:** the core names the CompletionProof contents at a high level, but does not define typed candidate/frontier/bound records, score intervals, exact operator-specific bound schema, total tie ordering, numeric arithmetic/rounding/overflow/NaN policy, or the transition that advances the unvisited frontier. It is therefore unclear how two independent verifiers compute “unable to outrank” at equal scores, arithmetic boundaries, missing candidates or an incomplete universe. “Bounds must be conservative and operator-specific” needs a registry of eligible operators and an owner-approved proof rule for each.

**Required R5 amendment:**
1. Define CompletionProofV1 fields: exact universe/completeness witness, scoring/profile/operator revision, K and retained candidate set, Kth boundary record, unvisited frontier and cursor, per-operator bound evidence, total tie-break key, source/lineage/support references, arithmetic rules, owner/debit receipts and verifier result.
2. Define a total comparator for score plus tie key, with exact equal-bound behavior. An unvisited candidate at the tie frontier must remain unclosed unless its full total ordering proves it cannot outrank.
3. Define operator-specific admissible upper-bound contracts and require proof that each bound is conservative under the exact pinned arithmetic/profile.
4. Define frontier progression and what invalidates completion: universe revision, scoring profile/operator revision, lineage loss, debit/owner evidence change, missing bound or altered tie rule.
5. Make PARTIAL/UNKNOWN the only result when any component is unresolved; never convert a timeout or exhausted local queue to COMPLETE.

**Owner evidence still required:** approved scoring/profile/operator revisions, candidate-universe authority, bound-rule ownership and debit evidence semantics. No bound formula or numeric target is invented by this review.

**Independent-verifier evidence required:** reconstruct the universe/frontier and independently recompute each unvisited candidate's maximum rank under exact arithmetic and tie semantics; provide negative cases at equality, overflow, NaN/invalid values, missing lineage and changed profile.

**Closure predicate:** every eligible candidate is either retained or independently proved unable to outrank K under a total, pinned order; any unknown candidate/bound/frontier/tie/debit keeps the result PARTIAL/UNKNOWN. F09 remains OPEN.

**Classification:** mandatory normative contract gap + owner-evidence gap + independent-verification gap.

### F10 — Frozen fairness/liveness eligibility cohort

**R5 anchors:** §4.5, lines 129–144; §4.10, lines 185–189; §6, lines 246–248; §5.4, lines 228–230.

**Existing contract strength:** line 187 correctly requires a versioned eligible-request cohort, eligibility linearization event, immutable cohort snapshot, monotonic age clock, useful-service-progress event, denominator, observation window and load/availability assumptions. It also rejects dequeue/transport ACK as progress unless a defined service unit is complete and requires deterministic denominator treatment for retries and other outcomes.

**Finding — cohort and clock semantics are not yet a typed frozen object:** the core does not define the cohort record, immutable membership digest, eligibility predicate revision, request/attempt identity, inclusion time, clock domain/epoch, age derivation or progress receipt. “Deterministic denominator treatment” is required but the actual classifications for retry, cancel, defer, reject, timeout, child work and eligibility change are not set out. Without these, two reviewers can calculate different waiting ages and cohort denominators from the same events.

**Required R5 amendment:**
1. Define FairnessCohortV1 (or equivalent) with cohort ID/revision, eligibility predicate revision, exact admission event and time domain, immutable member set/digest, request/attempt identities, inclusion/exclusion reason and snapshot cut.
2. Define the monotonic clock source/domain/epoch and how age behaves across pause, restart, clock reset, retry and transfer. Do not invent a duration or service target.
3. Define the useful-service-progress event and owner-approved service unit. State which terminal/retry/defer/cancel/reject/timeout/child outcomes contribute to the denominator and how duplicate attempts are counted.
4. Define membership freeze and any allowed cohort amendment as a new version with a new digest; do not retroactively remove eligible requests to improve a measured result.
5. Keep service-share/starvation/queue-wait numbers OWNER_UNKNOWN until the owner supplies the target. This finding is about the structure needed to measure the target, not an instruction to invent one.

**Owner evidence still required:** fairness-policy owner, shared-bottleneck inventory, service unit, eligibility authority, clock authority and eventual numeric targets.

**Independent-verifier evidence required:** reconstruct the frozen cohort and denominator from immutable event evidence, independently calculate age/progress and show that retries/cancellations/child work cannot be silently omitted.

**Closure predicate:** the cohort, clock, eligibility and service-progress rules are versioned and reconstructible; denominator treatment is deterministic; owner targets remain explicitly UNKNOWN until supplied. F10 remains OPEN.

**Classification:** mandatory normative contract gap + owner-evidence gap + independent-verification gap.

### F11 — Scalar oracle and end-to-end traceability

**R5 anchors:** §3.2–3.3, lines 73–81; §4.11, lines 191–197; §5.4, lines 228–230; §6, lines 240–253; §8, lines 267–274.

**Existing contract strength:** §4.11 identifies the correct oracle components: typed versioned states/events, initial conditions, guard order, durable-write cuts, receipt/replay/conflict rules, total transitions, invariant assertions and expected results. It also provides the desired trace chain and correctly says a named scenario or report-quality pass is not proof coverage. §5.4 preserves A31–A41 as DESIGN ONLY / NOT RUN.

**Finding — a template is present but the required traceability matrix is absent:** no row-by-row mapping is given for F01–F11 from typed field/state/edge/guard to invariant, negative schedule, expected result, owner evidence, separate verifier and closure predicate. Nor does the core identify the exact oracle schema/version or enumerate the initial state/event registry and durable cutpoints. The statement that the oracle is a typed transition system does not define the transition system sufficiently for independent reconstruction.

**Required R5 amendment:**
1. Add a row for every F01–F11 with: exact normative clause and line anchor; typed fields; state/event/guard; linearization point; invariant; negative schedule; expected scalar result; owner evidence; independent-verifier evidence; closure predicate and conservative NO-GO default.
2. Define the oracle state/event schema version, initial conditions, total guard precedence, durable-write cutpoints, receipt identity/replay/conflict behavior and terminal-state function.
3. Link every A31–A41 schedule to the exact invariant and expected result. Keep them DESIGN ONLY / NOT RUN; this review does not execute or authorize them.
4. Separate the statuses CONTRACT, OWNER EVIDENCE, INDEPENDENT VERIFICATION, EXECUTED and VERIFIED in the matrix. A document-level report-quality pass must never promote technical status.
5. Make unresolved/unknown owner fields visible as blockers instead of omitting them from the matrix.

**Owner evidence still required:** approved schema/transition registry, owner receipt issuers, fixtures/fault cuts when a separately authorized execution task exists, and decision rights for every closure predicate.

**Independent-verifier evidence required:** an independent reviewer must reconstruct every row and expected result from the normative R5 body and owner receipts without relying on author summaries. Any future proof/model-check/test execution requires a separate task and appropriate gates.

**Closure predicate:** all eleven findings and all eleven schedules map to exact fields, transitions, invariants, expected outcomes, owner evidence and independent verification. No schedule is called executed or verified until evidence exists. F11 remains OPEN.

**Classification:** mandatory normative contract gap + owner-evidence gap + independent-verification gap.

## 3. Cross-section consistency findings

### 3.1 Dispatch/revocation ordering must reconcile §4.5 and §4.8

- §4.5, lines 142–144: if builder/fence and DB/resource admission belong to separate authorities, R5 says not to call them atomic and requires durable intermediate states, idempotent retry, compensation and restart reconciliation.
- §4.8, lines 168–173: the final DispatchAuthorizationCommit must be atomically ordered against revoke/delete/quarantine and the possible-escape fence.

These clauses are not necessarily impossible to reconcile, but the common serialization authority and protocol are absent. R5 must identify one authority that owns the shared linearization point, or define the exact prepare/commit/fence protocol across separate authorities and state honestly what is and is not atomic. Until resolved, the final dispatch ordering is not formally closed. This is part of F04 and is not an additional severity-counted finding.

### 3.2 “Total” and “deterministic” assertions exceed the specified transition tables

- §4.6, line 156 describes a deterministic coordinator terminal function but does not enumerate all vector inputs and outputs.
- §4.9, line 183 calls restore/rollback total but gives no total state/event/guard table.
- §4.11, lines 193–195 describes a typed oracle and trace chain but gives no finding-specific matrix.

These are specification-completeness gaps, not evidence that the desired properties are false in an implementation. The remedy is to define the missing algebra/tables in the normative contract before a later independent verifier evaluates implementation conformance.

### 3.3 H3 traceability is an aggregate, not a row-level reconciliation

R5 §5.4, lines 228–230 preserves the eleven H3 themes and the aggregate tally but does not map each theme to an exact R5 clause, typed transition, invariant, schedule and closure test. This report gives a review-side crosswalk in §2; it does not close the source findings or substitute for the normative row-level matrix required by F11.

## 4. Owner evidence versus normative text

The following are intentionally UNKNOWN in R5 and should remain so until authoritative owners provide evidence:

| Domain | R5 anchor | Owner evidence still required | H3 disposition |
|---|---|---|---|
| Principal/delegation and tenant/scope incarnation issuers | §§4.1, 6; lines 89–101, 242–248 | Canonical issuer identities, incarnation and revision semantics | Keep OWNER_UNKNOWN; schema still needs definition (F01) |
| Candidate registries and provider-set membership | §§4.2, 6; lines 103–113, 244–245 | Authoritative source set, complete inventory and enumeration evidence | Keep UNKNOWN until witness and independent reconstruction exist (F02) |
| Policy/visibility/deletion and egress/recipient authorities | §§4.1, 4.8, 6; lines 89–101, 168–175, 244, 248 | Issuer, revocation/deletion frontier and actual dispatch boundary | Keep UNKNOWN; settle shared dispatch ordering in normative text (F04/F05) |
| Builder/topology and resource enforcement | §§4.5–4.6, 6; lines 129–156, 246–247 | Actual owners, processes/hosts, linked sub-permits and physical enforcement evidence | Do not invent units or limits (F08) |
| Resource dimensions and physical limits | §§4.5–4.6, 6; lines 129–156, 247 | Boundary, dimension, unit, limit and overflow semantics | Keep each unknown; typed dimension model is still a contract requirement (F08) |
| Fairness and observer policy | §4.10 and §6; lines 185–189, 248 | Eligibility authority, clock, service unit, observer and eventual numeric targets | No invented service-share or privacy budget (F10) |
| Oracle/transition registry | §§4.11 and 6; lines 191–197, 250–253 | Approved schema, owner receipts, proof/fixture authorization and independent reviewer | No proof or execution claim (F11) |

A lack of owner evidence is not, by itself, a reason to invent a value or to declare the architecture false. It is a closure blocker. Conversely, marking a value UNKNOWN does not excuse missing normative structure: R5 must still specify the typed field, state and transition that will carry UNKNOWN safely.

## 5. Required integrated R5 amendment order

The following order is necessary to avoid defining downstream proofs over unstable upstream identities:

1. **Define the canonical typed binding and identity domain (F01).** All following permits, receipts, pins, tickets, allocations and proof records depend on it.
2. **Define authoritative source/candidate completeness (F02).** A correct transition proof cannot prove completeness over an unknown universe.
3. **Define resource and effect receipt algebra (F03/F04/F08).** Resource settlement, capacity partition and external effect terminality must remain distinct but causally linked.
4. **Resolve shared linearization domains (F04/F05).** Cache invalidation, permit consumption, dispatch authorization and revoke/delete must have explicit serialization authority or a declared distributed protocol.
5. **Define total lifecycle/restore transitions (F06).** All durable cutpoints and terminal obligations must be mapped before calling recovery total.
6. **Define taint and WMA completion semantics (F07/F09).** Typed labels, transfer rules, operator bounds and proof frontiers must be stable.
7. **Define fairness cohort and progress semantics (F10).** Cohort evidence depends on typed event and clock definitions; numeric targets remain owner-controlled.
8. **Complete the oracle and row-level traceability matrix (F11).** Only after the types, guards and transitions are fixed can expected results and independent closure predicates be reconstructed.

This ordering is a review recommendation, not a claim that implementation work is authorized.

## 6. Formal status and required disposition

### 6.1 Preserved H3 ledger

| Item | Required carried-forward status |
|---|---|
| P0 | 0 |
| P1 | 6 — preserve original per-finding assignments; do not regrade here |
| P2 | 5 — preserve original per-finding assignments; do not regrade here |
| P3 | 0 |
| F01–F11 | OPEN |
| Technical disposition | MODIFY / WITHHOLD |
| H3-R4-A31..A41 | DESIGN ONLY / NOT RUN |
| Formal proof/model check | NOT RUN |
| Tests/fixtures | NOT RUN / NOT CREATED |
| Implementation | NOT AUTHORIZED |
| Adoption/freeze | NOT CLAIMED |
| Gate 3 | NOT PASSED |
| Stage B | NO-GO / NOT STARTED |
| Target | NOT QUALIFIED |
| Stage C | EXCLUDED |

### 6.2 What would change this disposition

A new immutable integrated successor must incorporate the required typed schemas, state/event tables, linearization resolution and traceability mapping. The exact new hash must then receive the serial H1 and H2 reviews specified by H0. Only after those documentary reviews and the actual owner/evidence gates have been independently assessed can the architect consider a technical adoption/freeze decision.

The present review is bound only to SHA-256 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a. A corrected/new hash does not inherit this review verdict.

### 6.3 Non-claims

This report does not claim:
- any runtime defect, exploit, cross-tenant leak or unsafe ALLOW was reproduced;
- any H1 or H2 finding was closed, accepted or regraded;
- any H3 F01–F11 finding was closed;
- any proof, test, fixture, model-check, build, benchmark or runtime action was performed;
- any named owner, unit, limit, clock, physical boundary, scheduler target or privacy budget was approved;
- any technical signoff, adoption, normative freeze or implementation permission was granted;
- Gate 3 passed, Stage B started, a disposable target was qualified or Stage C was enabled.

## 7. Source and output custody record

### 7.1 Source

The source exact-path READ lease was held only for the assigned H3 task. PRE and POST matched:

- SHA-256: 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a
- 4,060 physical lines; 383,215 bytes
- regular file; mode 0600; inode 111055841; device 66306; nlink 1
- sequential read: lines 1–4,060
- explicit empty EOF: offset 4,061
- PRE = POST: YES

No source file was modified. The six verbatim appendices were not treated as independent review sources.

### 7.2 Output record

The output artifact is the sole H3 deliverable at:

architecture-renewal/h3/86_R5_INTEGRATED_SUCCESSOR_FORMAL_REVIEW_H3_20261125.md

Its final SHA-256, physical line/byte count, file metadata, full sequential readback/empty EOF and placeholder-marker scan are recorded in the TaskCtl completion handoff after the artifact is written and independently checked. The output hash is intentionally not embedded in its own contents, avoiding a self-referential fingerprint.

### 7.3 Lease and review handoff

The source READ lease and sole output WRITE lease are to be released through the official release procedure after verification. Independent exact-path lock census must show ZERO_LOCK for both paths. The TaskCtl card is submitted for H0 review only after those checks. The review_result message reports the exact source hash, output fingerprint, readback/EOF, marker scan, lease release and unchanged finding dispositions.

**Final H3 disposition for this exact R5 hash: MODIFY / WITHHOLD. F01–F11 remain OPEN.**

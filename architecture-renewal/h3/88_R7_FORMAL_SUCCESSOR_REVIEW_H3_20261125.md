# H3 Formal Review — Integrated Graph Core + Memory/WMA R5 + R6 + R7

**TaskCtl:** AMAI-20261125-c1e77fb7  
**Parent:** AMAI-20261111-8091f46a  
**Reviewer:** H3 — formal correctness, transition-system totality, algebra and proof-readiness  
**Review date:** 2026-11-25  
**Review type:** independent, exact-hash, documentary review of the combined R5 base + R6 formal overlay + R7 corrective overlay  
**Disposition:** **MODIFY / WITHHOLD — R7 materially corrects the R6 design, but the combined contract is not yet ready for normative freeze**  
**Implementation / tests / proof / model-check / build / benchmark / runtime authority:** NOT GRANTED

## 0. Executive decision

R7 is a substantial corrective response to the exact R5+R6 residuals. It materially improves the proposal in five important areas:

1. a single AuthorityCurrentnessFenceLogV1 is now named as the common serialization domain for authority changes, dispatch commits, cache-use commits and serving/quarantine fence changes;
2. source-side hold, source mutation, propagation acknowledgements and barrier release are ordered explicitly;
3. OwnerDisposition receives a state-to-amount/allocation/receipt matrix and per-dimension settlement validation;
4. restore semantics now distinguish FENCE_UNKNOWN from verified QUARANTINED_NON_SERVING, prohibit retained in-scope blockers from DRAINED, and define a deterministic default for unlisted state/event pairs;
5. taint receives one mathematical UNKNOWN_TOP, capacity allocation receives a closed state registry and transition table, score representation becomes signed 64-bit with checked 128-bit intermediates, and the F11 matrix is substantially populated.

These are meaningful contract improvements. They do **not** establish that the relevant owners, authorities, receipts, issuers, clocks, resource boundaries, enforcement points or verifiers exist.

The combined R5+R6+R7 package remains **MODIFY / WITHHOLD** for normative freeze. The decisive residuals are:

- **F04/F05:** the global hold is correctly ordered before the proposed source mutation, but the source-side hold acknowledgement is not specified as an atomic fence against every already-running or concurrently committing source writer. The contract needs to close the in-flight-writer cut before it can claim the source revision cannot move behind an acknowledged hold.
- **F06:** the global fence-loss table maps READY_TO_SERVE to SERVING_UNKNOWN, although SERVING_UNKNOWN is defined as a formerly serving scope whose fence/currentness proof was lost. READY_TO_SERVE has not served. This is an internal state-semantic contradiction. The common-log representation of GLOBAL_NON_SERVING_FENCE_CONFIRMED also needs an explicit event/receipt mapping.
- **F08:** RELEASE_CONFIRM already credits the parent residual, while the SPLIT→MERGE row again directs the exact released amount to that residual. As written, the same capacity may be credited twice. The transition table also lacks an explicit total default for every unlisted state/event pair.
- **F09:** the score width/range and intermediate arithmetic are now much clearer, but the rational quantum's canonical numeric encoding and the exact source-scale conversion grammar are not pinned.
- **F11:** the declared FindingTraceRowV1 schema requires row schema revision, invariant ID/scalar assertion, evidence maturity, closure predicate and exact evidence digest; the populated matrix does not expose/populate all of those fields.

**H3 recommendation:** retain R7 as a materially improved immutable corrective draft, but do not freeze or adopt the combined R5+R6+R7 contract. Keep all F01–F11 OPEN. The review does not authorize tests, proofs, model checking, implementation or Stage B.

## 1. Exact scope, custody and method

### 1.1 Sole inputs

Only the four TaskCtl-pinned inputs below were used.

| Input | Exact path | SHA-256 | Physical lines | Bytes |
|---|---|---|---:|---:|
| R5 integrated base | architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a | 4,060 | 383,215 |
| R6 formal overlay | architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40 | 709 | 63,986 |
| R7 corrective overlay | architecture-renewal/88_GRAPH_CORE_MEMORY_WMA_CORRECTIVE_SUCCESSOR_R7_DRAFT_20261125.md | b26a559b17e065a63a381458fabe15bfdd4c1c674fb3b51724ed0c4cafd07d8f | 659 | 59,394 |
| Prior H3 R6 review | architecture-renewal/h3/87_R6_FORMAL_SUCCESSOR_REVIEW_H3_20261125.md | 702666b46dbe192dd2fcf7c5cbe7a4dc2418ecc1327ff9d137933fad598bad86 | 312 | 36,097 |

All four PRE fingerprints matched the TaskCtl pins. All were regular files, mode 0600, device 66306, link count 1; PRE inode values were respectively 111055841, 111019254, 111019364 and 111019239. PRE byte counts and physical line counts matched the pins.

Each input was read sequentially through its final physical line and followed by an explicit empty EOF read: R5 EOF 4061, R6 EOF 710, R7 EOF 660 and prior H3 report EOF 313. POST SHA-256, physical line count, byte count, file type, mode, inode, device and link count matched PRE for all four inputs. No input drift was observed.

The sole output path, architecture-renewal/h3/88_R7_FORMAL_SUCCESSOR_REVIEW_H3_20261125.md, was absent before this review and was reserved exclusively for this H3 report.

### 1.2 Exclusions and evidence boundary

No R4 base, individual annex source, H1/H2 report, Crosswalk R2 D2 physical lines 201–386 or derivative, Chat2Agent artifact, code/source, schema, DDL, SQL, database, test, fixture, proof runner, model checker, build, benchmark, runtime, host, VM, network, restore, deployment, service or indexing artifact was opened or used.

This is a documentary formal-contract review. No test, proof, model check, fixture, implementation or runtime activity was performed. A candidate clause, exact hash, completed review or report-quality PASS is not an owner receipt, implementation conformance or proof.

### 1.3 Status meanings

- **ADDRESSED:** R7/R6 supplies the previously missing normative structure at contract-text level. Owner evidence and independent verification are still required.
- **PARTIALLY ADDRESSED:** useful corrective structure exists, but an exact contract ambiguity, contradiction, totality hole or unfilled required trace field remains.
- **NOT ADDRESSED:** the prior gap remains materially absent. No finding is placed in this category in this review.

## 2. F01–F11 finding assessment

### F01 — OperationBindingV1 canonical field registry and byte grammar

**Status: ADDRESSED (contract structure only).**

**Anchors:** R5 §4.1 lines 87–101; R6 §§2–3 lines 64–213; R7 §1.5 lines 51–65 (explicit carry-forward).

R6's 26-field registry, operation-class applicability matrix, VALUE/NOT_APPLICABLE presence model, closed reason-code set, canonical byte grammar and domain-separated digest are retained. The binding/receipt self-reference distinction remains explicit: preallocated context/intent references are distinct from later terminal receipts; one-use policy is immutable binding content rather than mutable permit state.

No new normative F01 defect was found in the R5+R6+R7 composition.

**Remaining requirements:** authoritative principal/delegation, tenant/scope, purpose, policy, visibility, deletion, recipient and issuer registries; owner approval of each applicability rule; independent canonical encoder/decoder conformance vectors.

**Conservative default:** missing/unknown field, disallowed N/A, invalid issuer/incarnation, noncanonical encoding or digest mismatch rejects protected use.

**Owner evidence still missing:** actual registry authorities and their immutable revisions; independent byte/digest reconstruction. F01 remains OPEN.

### F02 — AuthorityCandidateCompletenessWitnessV1

**Status: ADDRESSED (contract structure only).**

**Anchors:** R5 §§4.2–4.3 lines 103–119; R6 §4 lines 214–276; R7 §1.5 lines 51–65 (explicit carry-forward).

R6's witness defines the issuer/snapshot/scope/query/revision binding, page identity and predecessor digest, cursor continuity, terminal-page/end-of-universe proof, candidate applicability and independent reconstruction predicate. The exact source RevisionVector is compared at the dependent authorization boundary; incomplete or incomparable evidence remains UNKNOWN.

No new omission/fork/stale-universe rule weakening was found in R7.

**Remaining requirements:** an authoritative root commitment and source-backed page receipts; evidence that independent reconstruction is rooted in the actual candidate universe rather than merely validating a coordinator-supplied chain.

**Conservative default:** no grant, protected use, fallback suppression or COMPLETE result from missing, forked, incomplete, stale, UNKNOWN or incomparable candidate evidence.

**Owner evidence still missing:** registry/snapshot issuer, universe membership/exclusion rules, revision/incarnation semantics, end-of-universe receipt and independent reconstruction. F02 remains OPEN.

### F03 — OwnerDispositionV1 state/amount/allocation/receipt consistency

**Status: ADDRESSED (contract structure only).**

**Anchors:** R5 §§4.5–4.6 lines 129–156; R6 §5 lines 277–329 and §10.3 lines 542–551; R7 §3 lines 142–204.

R7 materially closes the R6 state/amount gap. It distinguishes immutable originalAmount from outstandingAmount and defines state-specific amount/allocation/receipt conditions:

- NOT_APPLICABLE and NO_GRANT require zero original/outstanding amounts and no allocation, with distinct explicit evidence;
- RESERVED requires a positive amount, outstanding equal to original, an active reservation and no terminal receipt;
- CONSUMED and RELEASED require positive original amount, zero outstanding amount and an exact full terminal receipt for the named charge/allocation;
- RETAINED requires the full original amount to remain outstanding and an exact retention receipt/horizon;
- UNKNOWN and CONFLICT cannot be treated as zero or settled; partial settlement is not silently encoded as terminal CONSUMED/RELEASED.

The validation order binds owner-set completeness, owner/dimension/unit/allocation identity, amount validity, state-to-amount row, receipt identity/digest/sequence, terminal amount and replay semantics before aggregation. The coordinator result is per homogeneous ResourceDimension/owner-set/unit; incomplete or invalid input becomes RECONCILING_UNKNOWN and retains the obligation. Resource settlement remains separate from effects, disclosure and other resource dimensions.

No contradictory or permissive state/amount path was found in the proposed matrix. Treating partial settlement as UNKNOWN/CONFLICT is intentionally conservative.

**Remaining requirements:** actual owner roster, dimension/unit/quantum, allocation IDs/incarnations, issuer sequences, terminal receipts and independent exhaustive vector evaluation.

**Conservative default:** invalid/missing amount, allocation, sequence or receipt means RECONCILING_UNKNOWN; never infer zero, RELEASED, CONSUMED or DENIED_NO_GRANTS.

**Owner evidence still missing:** owner-set registry and closure receipt; per-dimension authority and exact settlement receipts; independent total-function verification. F03 remains OPEN.

### F04 — Authority mutation / dispatch fence ordering and effect crash composition

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.5 lines 129–144 and §4.8 lines 164–175; R6 §6 lines 330–393; R7 §2 lines 72–141 and §4 lines 205–247.

R7 materially fixes the R6 stale-common-log window at the protocol level. It names one AuthorityCurrentnessFenceLogV1 for authority changes, dispatch commits, cache-use commits and serving/quarantine fence changes. The source mutation is not to become effective before a global AUTHORITY_CHANGE_HOLD is appended; the source issuer then acknowledges that hold and marks the local scope held; only then may it apply the exact source revision and issue an applied receipt. Participant acknowledgements and an explicit barrier-release record are required before protected use resumes. Dispatch commit and authority hold use the same ordered sequence. Permit consumption, EgressTicket persistence, dispatch commit, send and effect receipt remain separate stages; post-commit uncertainty remains POSSIBLY_ESCAPED/COMMIT_UNKNOWN.

**Residual formal gap — source-side hold acknowledgement is not explicitly atomic against already-running writers.** R7 says the issuer installs a source-side hold and may not apply the underlying change before verifying the global hold receipt. It does not define the source-store linearization mechanism that fences *all* mutation paths, including a writer/transaction that passed an earlier revision check but has not yet committed when the hold is appended. Nor does it state whether the hold acknowledgement is withheld until such in-flight writes are drained, aborted or ordered before the hold. Without that precise rule, two conforming implementations could disagree about whether an already-started source mutation may commit after SOURCE_HOLD_ACK.

**Required amendment:** bind source-hold installation to the same source-authority commit serialization used by every ACL/policy/deletion/visibility/source/parent writer. Require a source-side compare-and-mutate/epoch fence or equivalent transaction rule: no pre-existing writer may commit after the acknowledged hold unless it is ordered before the hold; the applied receipt must name the exact prior and resulting revision and hold sequence. Define the disposition for in-flight writers and retries.

**Conservative default:** if the source authority cannot prove that every writer path honors the acknowledged hold, keep the global hold active and deny dispatch/cache use. Never infer a source-side fence from the common-log append alone.

**Owner evidence still missing:** common-log authority/incarnation, source-hold issuer, every source mutation writer, dispatch/permit/revocation/deletion owners, actual egress boundary, owner receipts and independent log-order/crash-cut verification. F04 remains OPEN.

### F05 — Cache currentness, compare-and-use and protected-use lifetime

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.8 lines 164–166; R6 §7 lines 394–420; R7 §2 lines 72–141 and §5 lines 248–296.

R7 materially improves the R6 pin lifecycle. The cache manifest commits to the common log head, authority incarnation, full RevisionVector, unresolved holds, exact cache entry/generation/scope and operation binding. Invalidation and cache-use commit share the same common order. The pin state machine distinguishes ACQUIRED, USE_COMMITTED, USE_COMPLETED, ABORTED, RELEASED, EXPIRED, INVALIDATED and CONFLICT. A use commit authorizes only the exact operation/attempt and is not itself a release receipt. ProtectedUseCompletion/Abort receipts bind the exact use and copy disposition; independent retained copies remain separately charged.

**Residual formal gap:** F05 inherits the same source-side in-flight-writer race described under F04. A currentness manifest can be synchronized with the common log yet still be stale relative to an authority writer that is not fenced at its source commit point. R7 also needs to state that the manifest participant acknowledgement is not valid until every writer in that source authority has adopted the new revision/hold epoch.

**Required amendment:** make the F04 source-side commit fence apply to all cache currentness authorities and manifest publishers. Bind each acknowledgement to a source revision/hold epoch that cannot be bypassed by an already-running writer; reject cache use until the complete revision vector and participant receipts reflect that epoch.

**Conservative default:** missing, stale, incomparable or incompletely published authority revision rejects the hit. A committed use remains charged until its exact completion/abort receipt and all pin-owned copy obligations are terminal.

**Owner evidence still missing:** cache/currentness log owners, ACL/policy/visibility/source/parent/deletion issuers, copy owners, revision receipts and independent invalidation/use race reconstruction. F05 remains OPEN.

### F06 — Restore/rollback fence, quarantine, DRAINED and total state/event semantics

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.9 lines 177–183; R6 §8 lines 421–492; R7 §6 lines 297–396.

R7 resolves the major R6 residuals:

- FENCE_UNKNOWN is now a first-class state distinct from verified QUARANTINED_NON_SERVING;
- QUARANTINED_NON_SERVING requires a current GlobalNonServingFenceReceiptV1 tied to an exact scope/generation and complete enforcement inventory;
- TIMEOUT/CRASH/RESTART and receipt conflict cannot assert quarantine without that current fence;
- every known authenticated non-global event absent from the current state's allowed table is REJECTED_NO_CHANGE with a durable reason; malformed/unknown/conflicting/incomparable evidence maps to FENCE_UNKNOWN unless a valid global fence proves containment;
- retained, LIVE, RESERVED, UNKNOWN, CONFLICT, missing or incomplete in-scope blockers are expressly incompatible with DRAINED;
- SERVING requires one target-side compare-and-publish CAS over exact generation/cut/currentness/fence/receipts and no unresolved blocker.

**Residual formal contradiction — READY_TO_SERVE is mapped to SERVING_UNKNOWN.** R7 §6.3 defines SERVING_UNKNOWN as a *formerly serving* scope that lost its current fence/currentness proof. R7 §6.4 maps both SERVING **and READY_TO_SERVE** to SERVING_UNKNOWN on FENCE_REVOKED/FENCE_EXPIRED. READY_TO_SERVE has not yet served, so this mapping contradicts the state definition and collapses “not yet serving, fence unknown” into “formerly serving, current fence lost”. The conservative result should be FENCE_UNKNOWN for READY_TO_SERVE (or the state definition must be explicitly broadened and its implications reconciled).

There is a related cross-section binding that must be made explicit: §2.2 includes QUARANTINE as a common-log event, while §6.1 uses GLOBAL_NON_SERVING_FENCE_CONFIRMED as the state-machine event. State which exact common-log event/sequence and receipt digest represents GLOBAL_NON_SERVING_FENCE_CONFIRMED; otherwise the containment transition and the common dispatch/cache fence order may be independently interpreted.

**Required amendment:** split the FENCE_REVOKED/FENCE_EXPIRED mapping by prior-serving status: SERVING → SERVING_UNKNOWN; READY_TO_SERVE and other non-serving states → FENCE_UNKNOWN. Bind GLOBAL_NON_SERVING_FENCE_CONFIRMED to the exact QUARANTINE log record, scope/generation, receipt digest and sequence. Preserve the current strict DRAINED and target-CAS rules.

**Conservative default:** no current complete global receipt means FENCE_UNKNOWN, not QUARANTINED_NON_SERVING. Retained or unknown in-scope blockers mean not DRAINED. Any lost serving fence blocks new protected use.

**Owner evidence still missing:** global fence issuer and inventory, all serving/writer/allocator/queue/worker/callback/dispatch/restore enforcement owners, blocker census, target publication owner and independent full state/event/recovery verification. F06 remains OPEN.

### F07 — InstructionTaintV1 lattice and transfer

**Status: ADDRESSED (contract structure only).**

**Anchors:** R5 §4.4 lines 121–127; R6 §9 lines 493–521; R7 §7 lines 397–447.

R7 replaces the incomplete family of UNKNOWN-completeness values with one unique UNKNOWN_TOP. COMPLETE values are ordered by set inclusion; every COMPLETE set is below UNKNOWN_TOP; COMPLETE(∅) is the bottom; join of two complete values is canonical set union; join with UNKNOWN_TOP is UNKNOWN_TOP. The declared join is total, associative, commutative, idempotent and monotonic over the defined domain. Producer/transform transfer joins all contributing inputs and the transform atom; span loss joins all inputs; unknown source/lineage/transform/atom/schema yields UNKNOWN_TOP. Tainted text remains data and cannot become authority, policy or executable tool instructions; no implicit declassification is allowed.

No new algebraic contradiction was found in the declared lattice.

**Remaining requirements:** owner-approved taint atom and transform registries, full producer inventory, sink/output enforcement ownership and independent algebra/transfer verification.

**Conservative default:** unregistered/unknown transform, source, lineage or atom yields UNKNOWN_TOP; tainted text is never instruction authority.

**Owner evidence still missing:** registry issuers, producer inventory, output/tool-boundary enforcement receipts and independent algebra checks. F07 remains OPEN.

### F08 — CapacityAllocationStateV1, split/merge and parent residual conservation

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §§4.5–4.6 lines 129–156; R6 §10 lines 522–551; R7 §8 lines 448–501.

R7 supplies the missing closed state set and most of the named transitions: RESERVE, COMMIT, CANCEL_RESERVATION, SPLIT, MERGE, RETAIN, RELEASE_REQUEST, RELEASE_CONFIRM, CONSUME, QUARANTINE and duplicate/conflict handling. It also preserves the separation between the capacity partition ledger and lifecycle-charge settlement, counts each shared/COW allocation identity once, prohibits ID/incarnation reuse and requires checked arithmetic.

**Residual formal contradiction — release and merge can credit the same amount twice.** In §8.2 the RELEASE_PENDING → RELEASE_CONFIRM row says to return the exact amount to parent residual once. The SPLIT → MERGE row separately says to retire child IDs and return the exact released amount to parent residual. §8.3 also says RELEASE_CONFIRM/CANCEL_RESERVATION can increase residual once and MERGE validates before returning residual. If a split child receives RELEASE_CONFIRM and is subsequently included in MERGE, the text appears to credit its released amount at RELEASE_CONFIRM and again at MERGE. The conservation equation is then violated unless one of those steps is explicitly defined as non-crediting.

**Additional totality gap:** the state registry is closed and many transitions are tabulated, but there is no explicit default mapping for every unlisted (state,event) pair. An independent implementation still has to infer whether an unlisted known event is REJECTED_NO_CHANGE or QUARANTINED and whether the parent residual is unchanged. A closed list of legal transitions is not by itself the requested total transition function.

**Required amendment:** choose one residual-credit point. Either RELEASE_CONFIRM atomically credits residual and MERGE only retires/consolidates already-released child identities with zero additional credit, or child release records remain escrowed and MERGE performs the single credit. State the conservation equation before and after each step with unique child/shared identities and parent residual. Add the explicit default for every unlisted pair: known authenticated but illegal pair → REJECTED_NO_CHANGE with no accounting mutation; unknown/conflicting/incomparable event or receipt → QUARANTINED with no decrement/credit.

**Conservative default:** on a split/merge/release ambiguity, quarantine and make no residual increase. Never count a released child and its returned amount simultaneously.

**Owner evidence still missing:** physical boundary, capacity owner, dimension/unit/quantum registry, allocation ID issuer, parent residual owner, terminal receipts and independent partition/transition reconciliation. F08 remains OPEN.

### F09 — ScoreDomainV1 and deterministic fixed-point arithmetic

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.4 lines 121–127 and §4.11 lines 191–197; R6 §11 lines 552–598; R7 §9 lines 502–535.

R7 fixes the score representation at signed 64-bit two's-complement, an 8-octet big-endian wire value, the exact signed range, a positive rational quantum, checked signed 128-bit intermediate operations, no implicit rounding/truncation, no saturation/wraparound and tie ordering over score, canonical candidate ID and incarnation. CompletionProof binds the ScoreDomain digest and invalidates prior proofs on descriptor/profile/operator/frontier change.

**Residual formal gap — rational descriptor canonicalization/source conversion is incomplete.** ScoreDomainV1 names a positive rational numerator/denominator and an input-scale conversion rule, but does not pin the numerator/denominator wire types and bounds, canonical reduced-fraction rule, or the exact typed source-value representation/conversion formula. The score result itself is fixed-width, but two independently authored descriptors or input converters could represent the same quantum differently or disagree at a conversion boundary before the signed-128 checked operation is reached.

**Required amendment:** specify canonical rational encoding (positive denominator, reduced numerator/denominator, fixed declared widths or an explicit bounded integer domain, no leading-zero/alternate representation), the source score input type/scale and exact integer-tick conversion equation, and the failure result for out-of-domain numerator/denominator/conversion intermediates. Bind this codec to the ScoreDomain digest and independent vectors.

**Conservative default:** noncanonical/unbounded rational descriptor, unsupported source scale, non-integral tick conversion or any checked intermediate overflow yields PARTIAL/UNKNOWN; never round, saturate or wrap.

**Owner evidence still missing:** profile/quantum/operator registry owners, approved source score scales, conservative operator upper-bound evidence and independent score/frontier recomputation. F09 remains OPEN.

### F10 — FairnessCohortV1 and liveness accounting

**Status: ADDRESSED (contract structure only).**

**Anchors:** R5 §4.10 lines 185–189; R6 §12 lines 599–627; R7 §1.5 lines 51–65 (explicit carry-forward).

The frozen cohort remains bound to an eligibility revision/linearization event, immutable member set/digest, monotonic clock domain/epoch, request/attempt identities and explicit denominator treatment. Retry/cancel/timeout/defer do not silently remove eligible requests. Unknown/incomparable clock continuity yields UNKNOWN rather than an inferred age or guarantee.

No new denominator/clock weakening was found in the combined contract.

**Remaining requirements:** real eligibility, clock and useful-service-progress owners; clock/event receipts; independently reconstructed cohort and denominator. Numeric targets remain owner-controlled and unmeasured.

**Conservative default:** unknown clock continuity or cohort membership remains UNKNOWN; no fairness guarantee.

**Owner evidence still missing:** cohort policy/eligibility authority, clock epoch source, service-unit owner and independent reconstruction. F10 remains OPEN.

### F11 — ScalarOracleV1 and populated FindingTraceRowV1 matrix

**Status: PARTIALLY ADDRESSED.**

**Anchors:** R5 §4.11 lines 191–197 and §5.4 lines 228–230; R6 §13 lines 628–665; R7 §10 lines 536–600.

R7 makes a substantial improvement over R6. Each F01–F11 row now carries exact R5/R6/R7 section anchors, a typed transition ID, initial state, operation class, ordered event sequence, expected scalar result/default, owner-evidence dependency and independent-verifier dependency. A31–A41 are explicitly linked one-to-one to F01–F11.

**Residual formal gap — the matrix does not instantiate the entire row schema it declares mandatory.** R7 §10.1 requires row schema revision, invariant ID and scalar assertion, evidence maturity status, closure predicate and exact evidence digest (as well as the owner/verifier reference). The §10.2 populated matrix has no explicit columns or populated per-row values for those required fields. Its “ordered event sequence / invariant” column is descriptive prose, not a separate invariant ID plus scalar assertion. Section 10.4's general OPEN/UNKNOWN statement does not populate those omitted fields for each individual row.

**Required amendment:** add the missing columns and populate every row, using typed OWNER_UNKNOWN / NOT_CREATED / DESIGN_ONLY / NOT_RUN values where actual evidence does not yet exist. Include exact invariant ID, scalar assertion, row schema revision, maturity status, closure predicate and evidence digest (or an explicitly typed absent-evidence state).

**Conservative default:** any missing required row field or owner/verifier reference keeps the row INCOMPLETE/NO-GO; no row becomes VERIFIED because the document itself is complete or report-quality accepted.

**Owner evidence still missing:** approved oracle schemas/initial states/event registries, actual owner receipt references, independent verifier identity, executable oracle and later separately authorized execution evidence. F11 remains OPEN.

## 3. Cross-finding consistency and additional residuals

### 3.1 F04/F05 — source mutation and global serialization

The new common log provides a valid high-level order among hold, dispatch commit, cache-use commit and barrier release. The remaining question is at the source authority's own commit boundary, not the common log's ordering. The source-hold receipt must certify that no writer which passed an earlier local pre-check can still commit a conflicting revision after the hold acknowledgement. Without that, the common log can be current relative to all acknowledged participants yet the authoritative source can move behind the acknowledgement.

This is a normative protocol gap, not a finding of an observed runtime race. The actual owner, lock/CAS protocol and writer inventory remain unknown.

### 3.2 F06 — quarantine receipt and common-log event identity

R7 correctly requires a current GlobalNonServingFenceReceiptV1 before QUARANTINED_NON_SERVING can be asserted. It must also make the event identity explicit across the two registries: the state-machine GLOBAL_NON_SERVING_FENCE_CONFIRMED event must reference the exact AuthorityCurrentnessFenceLogV1 QUARANTINE record (or define a separate common-log event kind), with the same scope/generation, receipt digest, issuer incarnation and sequence. Do not permit a state transition to establish containment outside the common serving/dispatch/cache fence order.

The separate READY_TO_SERVE/SERVING_UNKNOWN contradiction is recorded under F06 above. No claim is made that an actual fence was issued or that the paths are runtime-contained.

### 3.3 F08 — settlement and capacity ledgers remain distinct

R7 correctly preserves the separation between CapacityAllocation transitions and lifecycle charge settlement. The residual is inside the capacity ledger itself: duplicate parent-residual credit during release followed by merge. A balanced capacity snapshot cannot be inferred until this transition is clarified and independently reconstructed.

### 3.4 No new finding or severity change

No new finding ID is introduced. These residuals remain within F04/F05/F06/F08/F09/F11; no F finding is split, merged, downgraded or closed.

## 4. Consolidated F01–F11 disposition

| Finding | R7 assessment at contract-text level | Remaining reason |
|---|---|---|
| F01 | ADDRESSED | Registries/owner evidence and independent codec verification absent |
| F02 | ADDRESSED | Authoritative universe root and independent reconstruction absent |
| F03 | ADDRESSED | Owner roster, allocations/receipts and exhaustive independent vector verification absent |
| F04 | PARTIALLY ADDRESSED | Source-side hold must fence/drain all already-running mutation writers |
| F05 | PARTIALLY ADDRESSED | Cache manifest acknowledgements inherit the same source-side in-flight-writer gap |
| F06 | PARTIALLY ADDRESSED | READY_TO_SERVE incorrectly maps to SERVING_UNKNOWN; bind global-fence event to common-log record |
| F07 | ADDRESSED | Owner taint registry, producer inventory and independent algebra verification absent |
| F08 | PARTIALLY ADDRESSED | Possible double residual credit across RELEASE_CONFIRM then MERGE; no total default for all unlisted pairs |
| F09 | PARTIALLY ADDRESSED | Rational quantum canonical encoding and source-scale conversion are not fully pinned |
| F10 | ADDRESSED | Eligibility/clock/service owners and independent cohort reconstruction absent |
| F11 | PARTIALLY ADDRESSED | Populated matrix omits required row-schema/maturity/closure/evidence fields |

“ADDRESSED” means only that the proposed normative structure is present. It does not close the finding. All F01–F11 remain OPEN.

## 5. Preserved severity, schedules, gates and non-claims

- H3 aggregate preserved exactly: **P0=0 / P1=6 / P2=5 / P3=0**.
- F01–F11: **OPEN**.
- A31–A41: **DESIGN ONLY / NOT RUN / NOT AUTHORIZED**.
- Formal proofs and model checking: **NOT RUN**.
- Tests and fixtures: **NOT RUN / NOT CREATED**.
- Implementation and production changes: **NOT AUTHORIZED**.
- Normative adoption/freeze: **NOT CLAIMED**.
- Gate 3: **NOT PASSED**.
- Stage B: **NO-GO / NOT STARTED**.
- Disposable target: **NOT QUALIFIED**.
- Stage C: **EXCLUDED**.

No runtime defect, exploit, unauthorized disclosure, unsafe ALLOW, successful proof, passing test, owner approval, implementation conformance or architecture adoption is claimed. H1 and H2 R7 materials were not opened; their reviews remain serial dependents and no status is asserted for them beyond the existing TaskCtl dependency sequence.

## 6. Source and output custody

### 6.1 Inputs

The four inputs in §1.1 were acquired under official exact-path READ leases before content review. Six-field PRE metadata and SHA-256 matched TaskCtl pins. All four were read sequentially to their exact final line and explicit empty EOF. POST metadata and SHA-256 matched PRE. No source was modified.

### 6.2 Sole output

The sole H3 output is:

architecture-renewal/h3/88_R7_FORMAL_SUCCESSOR_REVIEW_H3_20261125.md

Its final SHA-256, metadata, full sequential readback/EOF and marker scan are recorded in the TaskCtl handoff after independent output verification.

### 6.3 Handoff

The four input READ leases and sole output WRITE lease are released only after output verification. An independent exact-path lock census must report ZERO_LOCK for all five paths. TaskCtl is submitted for H0 review only after those checks; one review_result is sent to H0 with the exact source/output fingerprints and preserved statuses.

**Final H3 disposition for this exact R5+R6+R7 package: MODIFY / WITHHOLD — materially improved, but not ready for normative freeze.**

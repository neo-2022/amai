# R4 Formal Findings Closure & Evidence Matrix — H3

**Artifact ID:** AMAI-R4-FORMAL-FINDINGS-CLOSURE-EVIDENCE-MATRIX-H3-20261124  
**TaskCtl:** AMAI-20261124-8e22f67c  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Role:** H3 — formal correctness, state-machine contracts, scalar oracle and test architecture  
**Date:** 2026-11-24  
**Document class:** design-only closure/evidence matrix derived solely from the completed H3 R4 formal review  
**Technical disposition inherited from source review:** MODIFY / WITHHOLD NORMATIVE FREEZE  
**Findings in scope:** P0=0 / P1=6 / P2=5 / P3=0  
**Finding state:** all 11 OPEN  
**Schedules:** H3-R4-A31 through H3-R4-A41 — DESIGN ONLY / NOT RUN  
**Implementation / test / proof / model-check / benchmark / runtime:** NOT RUN  
**Gate 3:** NOT PASSED  
**Stage B:** NOT STARTED / NO-GO  
**Disposable target:** NOT QUALIFIED  
**Stage C:** EXCLUDED

---

## 1. Purpose and evidence boundary

This matrix translates the eleven H3 findings in the exact completed R4 formal review into a structured closure contract. It specifies what a future architecture revision must say, which formal properties must be expressible, what counterexample schedules should exist, what a scalar oracle must decide, and which independent evidence is necessary before a finding can be considered closed.

This document is **not** a new review of the integrated R4 draft. It is not a re-grade, an acceptance, an architecture amendment, a proof, a test plan authorized for execution, or a declaration that any finding has been corrected.

### 1.1 Sole source inspected

The sole input used for this matrix was the completed H3 review:

- Path: `architecture-renewal/h3/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_H3_FORMAL_REVIEW_20261123.md`
- SHA-256: `cd69aa078ea27270cd7f56a37b54b028dbb26ec84f4a1a78dcdf7c1b46f9a16d`
- Physical lines: 397
- Bytes: 41,730
- Type: regular file
- Mode: 0600
- Inode: 113118877

The source was read sequentially through lines 1–397; a read at offset 398 returned empty EOF. PRE and POST custody vectors matched exactly. An official exact-path READ lease was held during the read and is released after this matrix is written and verified.

### 1.2 Explicit exclusions

No other project document, role report, matrix, source file, schema, query, test, database, build, proof, benchmark or runtime artefact was used as input.

In particular, this matrix does not inspect or rely on:

- the integrated R4 draft;
- any H1 or H2 report, matrix or derivative;
- R3 or any R3 successor;
- the excluded Crosswalk R2 D2 range or its derivatives;
- code, schemas, DDL, SQL, database contents, runtime, services, build output, benchmark output, host/VM or deployment state.

The finding descriptions and R4 section/line anchors below are reproduced as they were recorded in the sole H3 review. They are not fresh assertions about any uninspected source.

### 1.3 Evidence vocabulary

The matrix uses these evidence classes deliberately:

| Class | Meaning | What it does not mean |
|---|---|---|
| Contract evidence | A normative, versioned schema/state/guard definition issued through the architecture decision process | It does not prove an implementation conforms |
| Owner evidence | Durable records from the actual authority/owner responsible for the state or receipt being asserted | A coordinator summary is not a substitute |
| Independent verifier evidence | A separately reconstructed check of the owner evidence and the claimed invariant | A second signature over the same unchecked assertion is not independent reconstruction |
| Oracle specification | A deterministic scalar state/transition model with explicit expected outcomes | A schedule list or pseudocode outline is not an executable oracle |
| Executed proof/test evidence | Results from an explicitly authorized, pinned and isolated execution with command, inputs, output and exit status | None is produced by this document |
| Unknown / not supplied | Evidence not present in the sole source or not inspected under this task | It must not be interpreted as PASS or as zero |

Where the source review says OWNER_UNKNOWN, this matrix does not invent an owner, a numeric limit, a timeout, a fairness target, a threshold or a release authority. Such values remain decisions/evidence to be supplied by the actual authority under a later, explicit task.

---

## 2. Global closure protocol

### 2.1 Preserve the original finding ledger

The matrix covers exactly the H3 formal finding set:

| Severity | Count | Finding IDs | Required disposition now |
|---|---:|---|---|
| P0 | 0 | — | No H3 P0 finding was recorded |
| P1 | 6 | F01–F06 | OPEN |
| P2 | 5 | F07–F11 | OPEN |
| P3 | 0 | — | No H3 P3 finding was recorded |

No ID is added, removed, renumbered, merged, split or regraded by this matrix. No cross-role severity total is calculated. The H3 review's recommendation remains **MODIFY / WITHHOLD NORMATIVE FREEZE**.

### 2.2 Minimum closure packet per finding

A future closure claim must carry all of the following, as applicable:

1. **Exact revision identity:** immutable source path, revision/hash, schema or protocol versions, and the precise finding disposition.
2. **Normative contract delta:** field registry, state table, guards, event alphabet, transition rules, arithmetic/unit definitions and error/UNKNOWN behavior sufficient for two independent implementations to derive the same result.
3. **Formal invariant:** an assertion that can be evaluated over an explicit state and transition, not only a descriptive principle.
4. **Reachability coverage:** ingress, egress, denied transitions, duplicate/replay behavior, crash boundaries and recovery transitions for every named state.
5. **Counterexample schedule:** deterministic preconditions, event order, fault point, expected state/result and the exact invariant the schedule is intended to falsify.
6. **Scalar oracle:** typed state, command/event alphabet, deterministic transition semantics, guard evaluation order, expected output and negative-path classification.
7. **Owner evidence:** records from the authority that actually owns the relevant state or effect.
8. **Independent verifier evidence:** a separate reconstruction of the owner evidence and the required predicate. It must not merely trust a coordinator assertion or repeat the author's calculation without independently deriving it.
9. **Traceability:** finding → contract field/edge → invariant → schedule → oracle assertion → owner evidence → independent verification → closure decision.
10. **Residual risk and fallback:** any remaining UNKNOWN, unsupported state, unavailable authority, version mismatch or partial evidence must retain a conservative non-serving / no-go disposition.

A finding remains OPEN if any mandatory row is absent, any evidence hash is unknown, the oracle does not decide the specified counterexample, or the claimed result depends on an assumption that is not stated and owned.

### 2.3 Separation of author, owner and verifier

The person or component authoring a contract amendment is not thereby the owner of the source state or the independent verifier. A service that reports its own internal state is not independent evidence that its candidate universe, receipt set, charge ledger or send boundary is complete.

For every finding, identify these roles by actual project/contract authority in the later task. This matrix intentionally names no individual owner and assigns no authority not present in the H3 source review.

### 2.4 Closure state machine for findings

The following is a proposed evidence-management lifecycle, not a claim that the project already implements it:

| Matrix state | Entry predicate | Permitted next state | Prohibited interpretation |
|---|---|---|---|
| OPEN | Original H3 finding recorded | EVIDENCE_READY only when the full packet is assembled | A report-quality PASS does not change OPEN |
| EVIDENCE_READY | All contract/owner/verifier/oracle artefacts identified and pinned | INDEPENDENTLY_CHECKED or RETURNED | A plan, draft or signature alone is not evidence |
| INDEPENDENTLY_CHECKED | Independent verifier reproduced the specified predicate on the exact revision | ARCHITECT_DISPOSITION or RETURNED | It is not architecture adoption |
| ARCHITECT_DISPOSITION | H0 records a finding-specific technical decision against exact evidence | CLOSED only when closure predicate is met; otherwise OPEN/RETURNED | TaskCtl DONE and report-quality PASS are not technical closure |
| CLOSED | H0 accepts the exact revision and all finding-specific closure predicates/evidence | Reopened only through a new explicit finding/decision | No silent transfer to a later hash |

The actual project task/review mechanisms remain authoritative. The table above organizes evidence only.

### 2.5 Conservative defaults

- Missing or incomplete authority inventory → UNKNOWN / no grant.
- Ambiguous or noncanonical binding → reject.
- Mixed owner result without a complete terminal vector → RECONCILING / no unsafe release or replay.
- Possible egress escape without the required same-attempt ticket and owner proof → fenced / no new attempt.
- Cache token invalidated before protected use → reject the hit unless an exact immutable pin linearized earlier.
- Restore uncertainty, incomplete inventory or outstanding charge/effect → non-serving.
- Unknown taint or incompatible scope → fail closed.
- Unbalanced charge ledger → quarantine / no release.
- Unknown WMA frontier bound → PARTIAL or UNKNOWN, never COMPLETE.
- Unmeasured fairness cohort or progress predicate → liveness claim UNKNOWN.
- Missing oracle edge → finding remains OPEN.

---

## 3. Finding-to-evidence index

| Finding | Severity | H3 review anchors | R4 anchors as quoted in H3 review | Schedule | Proposed invariant | Current state |
|---|---:|---|---|---|---|---|
| F01 | P1 | §3 summary; §4 F01; §5 item 1; §6 H3-R4-I01; §7 A31 | §§4.1–4.2, lines 152–187 | A31 | H3-R4-I01 | OPEN |
| F02 | P1 | §3 summary; §4 F02; §5 item 2; §6 H3-R4-I02; §7 A32 | §§4.3–4.4, lines 189–211 | A32 | H3-R4-I02 | OPEN |
| F03 | P1 | §3 summary; §4 F03; §5 item 3; §6 H3-R4-I03; §7 A33 | §§6.2–6.4, lines 289–341 | A33 | H3-R4-I03 | OPEN |
| F04 | P1 | §3 summary; §4 F04; §5 item 4; §6 H3-R4-I04; §7 A34 | §§6.5–6.7, lines 342–408 | A34 | H3-R4-I04 | OPEN |
| F05 | P1 | §3 summary; §4 F05; §5 item 5; §6 H3-R4-I05; §7 A35 | §7.6, lines 446–462 | A35 | H3-R4-I05 | OPEN |
| F06 | P1 | §3 summary; §4 F06; §5 item 6; §6 H3-R4-I06; §7 A36 | §§10.3–10.4, lines 552–578 | A36 | H3-R4-I06 | OPEN |
| F07 | P2 | §3 summary; §4 F07; §5 item 7; §6 H3-R4-I07; §7 A37 | §5.1, lines 230–245 | A37 | H3-R4-I07 | OPEN |
| F08 | P2 | §3 summary; §4 F08; §5 item 8; §6 H3-R4-I08; §7 A38 | §§11.1–11.2, lines 579–600 | A38 | H3-R4-I08 | OPEN |
| F09 | P2 | §3 summary; §4 F09; §5 item 9; §6 H3-R4-I09; §7 A39 | §§8.4–8.5, lines 498–528 | A39 | H3-R4-I09 | OPEN |
| F10 | P2 | §3 summary; §4 F10; §5 item 10; §6 H3-R4-I10; §7 A40 | §11.4 and §13, lines 601–608 and 735–747 | A40 | H3-R4-I10 | OPEN |
| F11 | P2 | §3 summary; §4 F11; §5 item 11; §6 H3-R4-I11; §7 A41 | §§12.1–12.5, lines 609–740; §14 item 19 | A41 | H3-R4-I11 | OPEN |

The quoted R4 anchors are references contained in the sole H3 review. No fresh R4 source inspection was performed.

---

## 4. P1 closure matrices

### 4.1 F01 — P1: OperationBindingV1 canonical codec is not fully instantiated

**H3 source anchors:** review §3 row F01; §4 F01; §5 condition 1; §6 H3-R4-I01; §7 H3-R4-A31.  
**R4 anchors recorded by H3:** §§4.1–4.2, lines 152–187; related R4-01–R4-03.

**Finding preserved:** the logical identity and digest requirement are named, but the per-schema field registry and complete byte grammar are not instantiated sufficiently for independent, byte-identical implementations.

#### Contract delta required

A future successor must supply a normative OperationBindingV1 codec table with at least:

- stable field ID and name for every member;
- exact wire type and required/optional/presence rule;
- fixed width or length framing for every encoded value;
- numeric range, signedness, overflow and canonical integer encoding;
- VALUE / NOT_APPLICABLE / UNKNOWN discriminants and exact payload schema;
- closed enum and reason-code registries, including unknown-version handling;
- string/identifier byte encoding and normalization policy;
- exact sort key for every array/map/set whose order is canonicalized;
- duplicate-field, duplicate-ID, duplicate-array-entry and duplicate-key rejection;
- missing, null, empty, absent and default-value distinctions;
- canonical digest domain tag, version prefix and complete preimage composition;
- explicit inclusion/exclusion of nested digests, identifiers and schema/codec version;
- rejection of trailing bytes, unknown critical fields and noncanonical alternate representations.

No field IDs, enum values, widths or normalization rules are invented here. The successor must state them explicitly.

#### Required formal invariant

**H3-R4-I01:** one logical OperationBindingV1 has exactly one canonical byte encoding and digest; all noncanonical or ambiguous encodings are rejected.

Required subproperties:

1. Determinism: same typed value and schema version → same byte string.
2. Injectivity over the accepted schema domain: distinct accepted logical values cannot collide through ambiguous framing or omitted identity-bearing fields.
3. Canonicality: alternate encodings of one logical value are rejected rather than silently normalized unless normalization is explicitly normative.
4. Version binding: codec/schema version is domain-separated in the digest preimage.
5. Fail-closed parsing: duplicates, overflow, unknown critical fields, invalid union tags and trailing bytes are rejected.

#### State / transition obligations

The scalar model must make the following phases explicit, without assuming these are existing production states:

- input value received;
- field registry/version selected;
- typed fields validated;
- canonical bytes emitted;
- digest computed;
- binding validated for downstream use;
- reject path for every invalid/noncanonical representation.

The normative contract must state whether a rejected binding is immutable evidence, whether any later normalization creates a new binding identity, and how replay with a different digest is classified.

#### Adversarial schedule

**H3-R4-A31 — canonical byte agreement.** Construct semantically equivalent valid values with different map insertion order and input-array order. Also mutate field IDs, union tags, null/absent representation, integer range, duplicate fields, string encoding and trailing bytes.

Expected result: valid equivalent values produce exactly identical canonical bytes/digest; invalid or ambiguous inputs are rejected. No test is run by this matrix.

#### Scalar oracle requirements

- independent encoder and decoder implementations or a separately derived byte-level model;
- canonical round-trip property;
- same-value/same-digest property;
- distinct-value/different-preimage property over the accepted domain;
- positive vectors for every union variant and field class;
- negative vectors for every malformed encoding category;
- mutation hooks for field ID, sort order, length, enum, version and digest preimage;
- exact oracle outputs: ACCEPT_CANONICAL, REJECT_NONCANONICAL, REJECT_INVALID, REJECT_UNKNOWN_CRITICAL_VERSION.

#### Owner evidence required

- approved field registry and codec version;
- authoritative enum/reason-code and numeric-range definitions;
- normative digest-preimage definition;
- immutable canonical test-vector bundle and its hash;
- decision record explaining normalization and forward-compatibility policy.

#### Distinct verifier evidence required

- independent reconstruction of the registry and digest preimage from the approved specification;
- byte-for-byte recomputation of each positive vector;
- independent rejection of each malformed/ambiguous negative vector;
- confirmation that no required field is omitted from the digest identity;
- exact verifier version/hash and reproducible result record.

#### Closure predicate

F01 may be recommended for closure only when every required field is explicitly defined, all positive vectors independently recompute identically, all noncanonical/ambiguous negatives are rejected, and H0 accepts the exact pinned successor plus evidence. Until then: **OPEN / MODIFY / NO-GO FOR FREEZE**.

---

### 4.2 F02 — P1: Authority-registry completeness witness is under-specified

**H3 source anchors:** review §3 row F02; §4 F02; §5 condition 2; §6 H3-R4-I02; §7 H3-R4-A32.  
**R4 anchors recorded by H3:** §§4.3–4.4, lines 189–211; H3 review §14 item 2.

**Finding preserved:** a complete-looking digest of enumerated candidates is not enough to prove the candidate universe itself is complete.

#### Contract delta required

Define an AuthorityCandidateCompletenessWitnessV1 or an equivalently precise normative object containing:

- authoritative registry/root identity and incarnation;
- immutable registry epoch/revision or other monotonic snapshot identity;
- snapshot-consistent enumeration rule;
- page/cursor chain with predecessor/successor binding;
- proof of terminal end-of-universe (not merely end-of-page);
- total candidate count or equivalent cardinality commitment, if the authority model uses one;
- complete candidate-universe digest with canonical preimage;
- per-candidate identity and APPLICABLE / NOT_APPLICABLE / UNKNOWN decision;
- exact applicability rule revision;
- explicit exclusion records and reason codes;
- issuer identity and independent verifier identity;
- anti-rollback/freshness frontier;
- behavior when registry epoch changes between snapshot, grant fan-out and commit;
- invalidation and re-enumeration procedure.

A candidate omitted upstream must remain discoverable as a completeness failure; it must not disappear merely because it was not present in the coordinator's local list.

#### Required formal invariant

**H3-R4-I02:** authority candidate completeness is independently verifiable against a monotonic authoritative enumeration root and end-of-universe proof.

Required subproperties:

1. Snapshot identity is immutable and version-bound.
2. Every page is linked into one nonforked enumeration chain.
3. The final page proves enumeration completion.
4. Candidate-set digest covers the complete enumerated universe, not a caller-selected subset.
5. UNKNOWN and NOT_APPLICABLE are explicit per-candidate classifications.
6. Registry rollback or epoch drift invalidates the witness or requires a fresh proof.
7. Coordinator assertion alone cannot establish completeness.

#### State / transition obligations

The future model must cover:

- root/snapshot acquired;
- page/cursor chain appended;
- end-of-universe proof obtained;
- candidate classifications attached;
- completeness witness independently verified;
- witness pinned for a particular operation attempt;
- registry epoch changed / stale witness detected;
- incomplete or unverifiable witness rejected.

The contract must define whether grants can be issued before independent completeness verification (default: no) and how all grants are invalidated if the pinned registry epoch changes.

#### Adversarial schedule

**H3-R4-A32 — candidate-universe truncation and rollback.** Remove a candidate page or truncate the final cursor chain while leaving the locally computed candidate digest syntactically valid. Separately replay a stale registry snapshot after a newer epoch exists.

Expected result: independent witness verification rejects truncation, missing end proof or rollback. The coordinator cannot classify the visible subset as complete.

#### Scalar oracle requirements

- typed registry root, snapshot, epoch and candidate structures;
- page/cursor chain verifier;
- canonical candidate-set reconstruction;
- end-of-universe and anti-rollback predicate;
- per-candidate classification checks;
- exact state result: COMPLETE, INCOMPLETE, STALE, UNKNOWN or INVALID;
- negative cases for omitted page, duplicated page, forked cursor, missing terminal marker, stale epoch and candidate-list mutation;
- receipt binding to the same operation attempt and pinned registry version.

#### Owner evidence required

- authority's canonical registry/root identity;
- authoritative snapshot/export or verifiable commitment;
- epoch/revision and enumeration protocol;
- complete page/cursor and terminal evidence;
- signed or otherwise authenticated per-candidate classification records;
- currentness / anti-rollback evidence at grant and commit time.

#### Distinct verifier evidence required

- independent reconstruction of the page chain and end-of-universe predicate;
- independent recomputation of candidate count/digest;
- proof that excluded candidates have explicit rules and reason records;
- stale-epoch rejection reproduced independently;
- verifier evidence not derived only from the coordinator's own candidate array.

#### Closure predicate

F02 remains OPEN until an independent verifier can prove that the *universe* is complete, not only that the recorded list is internally consistent, and H0 accepts the exact revision/evidence. Until then: **OPEN / UNKNOWN AUTHORITY SET / NO GRANT**.

---

### 4.3 F03 — P1: Coordinator saga lacks a complete mixed-settlement terminal contract

**H3 source anchors:** review §3 row F03; §4 F03; §5 condition 3; §6 H3-R4-I03; §7 H3-R4-A33.  
**R4 anchors recorded by H3:** §§6.2–6.4, lines 289–341; H3 review safety properties R4-04–R4-06.

**Finding preserved:** owner-local terminal states exist, but the coordinator-level representation and guards for mixed owner outcomes are not fully specified.

#### Contract delta required

Define a canonical per-owner settlement vector, keyed by stable identities such as:

- authority/owner identity;
- reservation/claim identity;
- allocation identity;
- resource unit and quantity;
- operation/attempt identity;
- owner receipt digest and receipt version.

For every element, define the allowed owner states and their terminality, including the states explicitly listed in the H3 review: GRANTED, CONSUMED, RETAINED, RELEASED, DENIED_NO_GRANT, UNKNOWN and QUARANTINED.

The coordinator must define a deterministic aggregate classification for every complete vector. At minimum, the successor must distinguish:

- all required owners released;
- denied with proven absence of grants;
- consumed settlement;
- retained settlement;
- mixed but fully settled terminal vector;
- unresolved/unknown or quarantined vector.

These are required semantic classes; exact wire enum names remain a contract-authority decision.

Define:
- what constitutes a complete vector;
- which owner receipts are mandatory;
- how duplicate same-digest receipt replay is handled;
- how changed/conflicting receipts are handled;
- which late receipt can reopen reconciliation;
- which aggregate result is immutable;
- the exact predicate that permits leaving RECONCILING;
- the no-double-release/no-double-consume/no-new-attempt guards.

#### Required formal invariant

**H3-R4-I03:** every coordinator terminal result is a deterministic function of the complete owner settlement vector; no mixed terminal state may be silently collapsed.

Required subproperties:

1. One immutable owner result per owner/claim/attempt key.
2. Aggregate result is derived from all required owner results.
3. Mixed consumed/retained/released quantities remain explicit.
4. Missing or conflicting owner evidence prevents terminal settlement.
5. Duplicate same-digest receipt is idempotent.
6. A changed receipt cannot silently overwrite a previously accepted receipt.
7. Compensation and reconciliation cannot create an unaccounted second charge/release.

#### State / transition obligations

Define the full relation for coordinator states recorded in the H3 review, including PARTIAL_GRANTED, DENIED_WITH_POSSIBLE_GRANTS, COMPENSATING and RECONCILING, plus all named terminal successors.

The machine must enumerate:
- grant before denial;
- denial before late grant receipt;
- compensation begun before late consume receipt;
- some owners released while another is consumed or retained;
- duplicate and changed receipt replay;
- timeout with unknown owner state;
- all receipts resolved but mixed result vector;
- incomplete vector and quarantine.

The state machine must distinguish “terminal for this attempt” from “no outstanding owner obligation.”

#### Adversarial schedule

**H3-R4-A33 — mixed owner terminal vector.** Deliver terminal owner results in every relevant permutation, including RELEASED + CONSUMED + RETAINED, a delayed grant after denial, duplicate same-digest receipt and conflicting changed receipt.

Expected result: one correct immutable aggregate settlement vector, or continued RECONCILING/UNKNOWN. No double release and no inference of DENIED_NO_GRANTS while a possible grant exists.

#### Scalar oracle requirements

- typed owner-result vector;
- exact owner/claim/attempt key;
- receipt authenticity/identity binding abstraction;
- deterministic aggregate function;
- complete/partial/contradictory vector predicates;
- replay and conflicting-receipt transitions;
- assertion that all owner quantities are accounted for exactly once;
- expected aggregate result for every schedule permutation;
- no progress to terminal while required owners remain UNKNOWN or conflicting.

#### Owner evidence required

- each owner's durable state and receipt for the exact attempt;
- reservation/claim/allocation identifiers and quantities;
- terminal consume/release/retain/deny evidence;
- compensation result and any late receipt;
- authoritative owner-side state version and receipt digest.

#### Distinct verifier evidence required

- independent reconstruction of the complete expected owner set;
- independent comparison of every owner receipt against its owner identity, attempt and allocation;
- independent aggregate-vector recomputation;
- replay/duplicate/conflicting-receipt cases independently classified;
- proof that mixed results are not reduced to an inaccurate scalar status.

#### Closure predicate

F03 remains OPEN until every possible complete owner-result vector has one deterministic, evidence-backed coordinator result and every partial/conflicting vector remains nonterminal. H0 must accept the exact revision and evidence. Until then: **OPEN / RECONCILING / NO NEW ATTEMPT OR UNSAFE RELEASE**.

---

### 4.4 F04 — P1: Permit / capacity / EgressTicket / EffectState crash boundaries are not fully composed

**H3 source anchors:** review §3 row F04; §4 F04; §5 condition 4; §6 H3-R4-I04; §7 H3-R4-A34.  
**R4 anchors recorded by H3:** §§6.5–6.7, lines 342–408; R4-A08; safety properties R4-03 and R4-07–R4-09.

**Finding preserved:** the separate durable records are named, but the full product-state and reconciliation table at every partial-commit/crash boundary is absent.

#### Contract delta required

Define one per-recipient composite protocol that binds:

- disclosure permit identity, state and one-use attempt;
- provider-capacity permit/claim identity, quantity and state;
- EffectState identity and attempt;
- EgressTicket identity, payload digest, recipient and idempotency key;
- durable egress journal/submit-intent state;
- sink result/receipt identity and possible-escape classification.

For every durable write:
- state whether it is atomic with another record or separately committed;
- identify the owner/source of truth;
- identify the crash window before and after the write;
- state the recovery query and exact owner receipt required;
- state whether the send can possibly have escaped;
- state whether capacity/permit can be released;
- state whether retry is same attempt or prohibited;
- state whether a new attempt/key is permitted.

Integrate FENCED_PENDING_RECONCILIATION into the full per-recipient state/guard table rather than leaving it as an isolated preservation label.

#### Required formal invariant

**H3-R4-I04:** egress cannot open until disclosure, provider-capacity and same-attempt EgressTicket records meet one explicit atomic guard; a crash at every durable boundary has a same-attempt reconciliation state.

Required subproperties:

1. No send without a durable matching ticket and submit-intent record.
2. Ticket, permit, capacity, effect and payload belong to the same attempt/recipient/idempotency tuple.
3. A possible escape is never inferred to be NO_SUBMIT from timeout, socket reset or missing ACK.
4. Unknown owner state fences new attempts and unsafe release.
5. Duplicate receipt replay is idempotent; conflicting receipt is quarantined.
6. Every partial durable commit has one deterministic recovery state.
7. Charge and permit release require an owner-backed terminal predicate.

#### State / transition obligations

The successor must enumerate at least:
- permit reservation;
- capacity reservation;
- permit consume request/commit;
- capacity consume request/commit;
- submit intent;
- EgressTicket durable commit;
- dispatch/send boundary;
- sink ACK/result;
- possible escape;
- local crash/restart;
- owner reconciliation;
- same-attempt retry/replay;
- final consume/retain/release/quarantine.

For each cut point, define the composite state across all machines and an explicit no-send/no-release/no-new-key guard as appropriate.

#### Adversarial schedule

**H3-R4-A34 — crash after every durable boundary.** Crash after each separate disclosure/capacity/submit-intent/EgressTicket write; restart with delayed, duplicate and conflicting owner/sink receipts.

Expected result: exact same-attempt reconciliation; no send without ticket, no unsafe release while escape is possible, and no new attempt/key until every required owner predicate is satisfied.

#### Scalar oracle requirements

- typed product state across permit, capacity, EffectState, egress journal and sink receipt;
- durable-write event alphabet and crash cut points;
- possible-escape lattice/classification;
- same-attempt correlation key;
- transition guards and forbidden-transition assertions;
- deterministic replay/duplicate/conflict handling;
- per-cut-point expected state and recovery action;
- assertion that no state path permits egress before the composite commit guard.

#### Owner evidence required

- durable permit state and exact receipt;
- provider-capacity owner state and charge record;
- immutable EgressTicket and submit-intent record;
- dispatch boundary record and sink-side result;
- authoritative possible-escape/NO_SUBMIT proof when asserted;
- same-attempt identity and payload/recipient digests.

#### Distinct verifier evidence required

- independent reconstruction of the per-recipient composite timeline;
- independent matching of all owner receipts to the same attempt/payload/recipient;
- independent verification of ticket durability before dispatch;
- proof that every crash cut has a named recovery state;
- negative replay proving unknown possible-escape cannot become NO_SUBMIT without owner evidence.

#### Closure predicate

F04 remains OPEN until the full cross-machine product-state table is total over every crash boundary and the independent verifier reproduces the no-send/no-release guards. Until H0 accepts the exact revision/evidence: **OPEN / FENCED / NO NEW ATTEMPT**.

---

### 4.5 F05 — P1: Cache hit validation-to-use linearization is missing

**H3 source anchors:** review §3 row F05; §4 F05; §5 condition 5; §6 H3-R4-I05; §7 H3-R4-A35.  
**R4 anchors recorded by H3:** §7.6, lines 446–462; invariants R4-13 and R4-17; R4-A16.

**Finding preserved:** token validation/admission is described, but the contract does not identify an atomic hit-use guard or a pinned immutable token held through protected use.

#### Contract delta required

Choose and define one normative protocol:

- **Pinned-hit protocol:** a cache authority issues an immutable hit pin/lease tied to exact generation/currentness token and protected use; or
- **Compare-and-use protocol:** the protected target performs one atomic compare-and-use/commit at the final use boundary.

The successor must state:
- exact token components validated;
- who owns the hit pin or compare-and-use guard;
- acquisition and release points;
- protected interval from validation through final use;
- invalidation ordering;
- in-flight hit behavior when invalidation begins;
- pin participation in drain/reclaim accounting;
- final sink/consumer revalidation requirements;
- timeout, cancellation and crash behavior.

No stale-serve path may exist between a successful initial lookup and protected consumption.

#### Required formal invariant

**H3-R4-I05:** cache-hit token validation remains valid through protected consumption by one linearized hit-use guard or a pinned token receipt.

Required subproperties:

1. A hit is tied to one immutable generation/currentness token.
2. Validation and protected-use authorization are linearly ordered against invalidation.
3. An invalidation that wins first prevents protected use.
4. A hit that wins first is protected by a pin/guard that is visible to drain/reclaim.
5. No downstream count, score, expansion, hydration or observable effect may use a hit whose guard has expired or been fenced.

#### State / transition obligations

The scalar model must distinguish:
- lookup;
- token validation;
- pin/compare-and-use acquisition;
- invalidation request;
- invalidation linearization;
- protected consumption;
- pin release;
- drain/reclaim completion;
- cancellation/crash between validation and use.

It must define exactly which side wins when hit-use and invalidation race.

#### Adversarial schedule

**H3-R4-A35 — validation/use race.** Pause a hit after token equality and admission but before protected consumption. Linearize deletion, ACL change or generation invalidation, then resume the hit.

Expected result: the hit is denied unless an exact immutable pin/guard linearized before invalidation and remains valid through the protected use. No third stale-use outcome is accepted.

#### Scalar oracle requirements

- generation/currentness token schema;
- invalidation and hit-use event alphabet;
- single linearization order;
- pin/lease lifetime and drain counter;
- assertions for every sink/use point;
- explicit race permutations;
- expected winner/rejection for each ordering;
- no stale-use transition.

#### Owner evidence required

- authoritative generation/ACL/policy/deletion high-water token;
- durable hit-pin or compare-and-use receipt;
- in-flight hit/pin ledger;
- invalidation commit record;
- protected-use authorization record tied to the same token.

#### Distinct verifier evidence required

- independent replay of the hit/invalidation event order;
- independent comparison of the token and invalidation frontier;
- independent proof that the hit guard remains valid through the actual protected-use boundary;
- evidence that drain/reclaim waits for or fences all relevant hit pins.

#### Closure predicate

F05 remains OPEN until the contract names one linearization point and the independent verifier demonstrates both race outcomes with no stale-use path. Until then: **OPEN / CACHE HIT MUST NOT BE ASSUMED CURRENT AFTER INITIAL LOOKUP**.

---

### 4.6 F06 — P1: Restore and rollback state transitions are not total

**H3 source anchors:** review §3 row F06; §4 F06; §5 condition 6; §6 H3-R4-I06; §7 H3-R4-A36.  
**R4 anchors recorded by H3:** §§10.3–10.4, lines 552–578; invariants R4-19–R4-20; R4-A25–A26.

**Finding preserved:** states are named, but the full ingress/guard/egress table, partial-publication behavior and relationship to quiesce drain reconciliation are not complete.

#### Contract delta required

Provide a total transition matrix covering the named states from the H3 review:

- PREPARING
- FENCING
- INVENTORY_VALIDATING
- REPLAYING
- VALIDATING
- PUBLISHING
- RESTORED_FENCED
- SERVING
- RESTORE_BLOCKED
- DRAIN_RECONCILING
- ROLLBACK_REQUESTED
- ROLLED_BACK
- INCOMPLETE
- UNKNOWN
- QUARANTINED_NON_SERVING
- ABANDONED_NON_SERVING

For each state/event pair define:
- serving or non-serving classification;
- allowed ingress and egress;
- guard and owner receipt;
- same-attempt identity;
- source/high-water freshness;
- generation identity;
- copy frontier;
- pin and charge vector;
- partial durable work;
- late receipt handling;
- retry, rollback, quarantine and abandon behavior.

Define whether restore DRAIN_RECONCILING is a typed instance of quiesce reconciliation or a separate composed machine. The relationship must be explicit and consistent.

#### Required formal invariant

**H3-R4-I06:** every restore state and every restore failure has an explicit non-serving or serving guard; rollback/abandon never erases outstanding owner obligations.

Required subproperties:

1. Every named state has a defined classification and transition table.
2. Failure from every phase has a named non-serving destination.
3. Retry is same-attempt unless a new-attempt rule has owner evidence and is explicitly permitted.
4. Rollback/abandon cannot drop pins, charges, receipts or escaped effects.
5. SERVING is reachable only through one explicit fenced publication/validation guard.
6. Late copy/replay/owner receipts cannot silently reopen or skip reconciliation.

#### State / transition obligations

Enumerate every phase from PREPARING through PUBLISHING and every named blocked/rollback/terminal state. Include transitions caused by:
- validation success/failure;
- owner receipt success/failure/unknown;
- high-water or generation drift;
- partial replay;
- partial publication;
- copy producer late result;
- outstanding pin/charge;
- cancellation;
- process crash/restart;
- rollback requested/committed;
- quarantine and abandon decision.

All unspecified transitions must reject/fail closed. The matrix must not infer that a state exists merely because it appears in an enum list.

#### Adversarial schedule

**H3-R4-A36 — restore phase failure matrix.** Inject failure and delayed/duplicate receipts at every phase from PREPARING through PUBLISHING. Verify that every outcome reaches a named non-serving retry/rollback/incomplete/unknown/quarantine/abandon state. SERVING must be reachable only through one validated fence.

#### Scalar oracle requirements

- typed restore state and event schema;
- full transition/guard table;
- serving/non-serving property per state;
- owner receipt and currentness frontier predicates;
- crash/partial-publication model;
- pin/charge/effect conservation;
- late receipt/replay rules;
- assertions for all terminal and nonterminal paths;
- mutation coverage for deleted or weakened guards.

#### Owner evidence required

- immutable source snapshot and generation identity;
- full inventory, replay and copy-frontier evidence;
- current high-water/authority receipts;
- outstanding pin/charge/effect ledger at each phase;
- publication and rollback records;
- explicit quarantine/abandon authority receipt where needed.

#### Distinct verifier evidence required

- independent reconstruction of inventory and replay completeness;
- independent validation of source/high-water/generation identity;
- independent proof that every failure ingress reaches a non-serving state;
- independent confirmation that SERVING guard is satisfied and no obligation was erased;
- verification of late receipts against the exact attempt.

#### Closure predicate

F06 remains OPEN until the entire restore transition table is total and all failure/late-receipt edges preserve non-serving safety and accounting obligations. Until H0 accepts exact revision/evidence: **OPEN / RESTORE REMAINS NON-SERVING WHEN UNCERTAIN**.

---

## 5. P2 closure matrices

### 5.1 F07 — P2: Taint lattice order and join algebra are incomplete

**H3 source anchors:** review §3 row F07; §4 F07; §5 condition 7; §6 H3-R4-I07; §7 H3-R4-A37.  
**R4 anchors recorded by H3:** §5.1, lines 230–245; invariant R4-10.

**Finding preserved:** enum labels and informal phrases about maximum restriction/minimum assurance do not define a complete, deterministic algebra.

#### Contract delta required

Define for every taint axis:
- supported labels and schema version;
- explicit partial order or total order, if one is truly intended;
- complete binary join table or a mathematically equivalent closed rule;
- multi-input fold semantics and associativity/commutativity/idempotence requirements, if applicable;
- unknown-version and missing-provenance behavior;
- tenant/scope mismatch behavior;
- cross-axis product composition;
- meaning and order (or incomparability) of JOIN_CONFLICT and JOIN_UNKNOWN;
- serialization policy for every result.

No ordering between labels is inferred by this matrix.

#### Required formal invariant

**H3-R4-I07:** taint join is deterministic and closed over every supported label/version combination; UNKNOWN/CONFLICT cannot produce a less restrictive output.

Required subproperties:
- determinism across input order;
- no less-restrictive result from adding unknown/conflicting provenance;
- schema-version mismatch is explicit;
- no tenant/scope mismatch is silently normalized;
- output remains in the declared algebra or fails closed.

#### State / transition obligations

The reference model must cover:
- validated taint input;
- missing provenance;
- unknown label/version;
- compatible pair join;
- incompatible pair join;
- multi-input fold;
- serialization or rejection;
- schema version migration/unsupported version.

#### Adversarial schedule

**H3-R4-A37 — taint join closure.** Exercise all pairwise label combinations and selected multi-axis folds in different input orders; add unknown versions, missing provenance, tenant/scope mismatch and incompatible transform identities.

Expected result: deterministic same join/fail-closed result regardless of order; no unknown/conflict case weakens restrictions.

#### Scalar oracle requirements

- finite versioned lattice model;
- complete pairwise join table or executable equivalent;
- associative/commutative/idempotent checks where the contract requires them;
- permutation-invariance tests;
- explicit UNKNOWN/CONFLICT propagation;
- serialized canonical vectors.

#### Owner evidence required

- approved enum/axis registry;
- authoritative order/join rules;
- version compatibility and migration rules;
- tenant/scope conflict policy;
- canonical vectors and their approved version.

#### Distinct verifier evidence required

- independent reconstruction of the order and pairwise/multi-input join results;
- independent verification of permutation invariance;
- negative cases proving unknown/incompatible inputs do not reduce restriction;
- independent verification that all serialized outputs belong to the approved versioned domain.

#### Closure predicate

F07 remains OPEN until the full algebra is normative and independently recomputable for every supported input/version. Until then: **OPEN / TAINT UNKNOWN OR CONFLICT MUST FAIL CLOSED**.

---

### 5.2 F08 — P2: Parent/child conservation omits shared and transitional charge terms

**H3 source anchors:** review §3 row F08; §4 F08; §5 condition 8; §6 H3-R4-I08; §7 H3-R4-A38.  
**R4 anchors recorded by H3:** §§11.1–11.2, lines 579–600; invariants R4-15–R4-18.

**Finding preserved:** the exclusive-child-plus-residual equation does not fully define unique shared allocations and lifecycle transitions.

#### Contract delta required

Keep budget capacity and charge obligations as separate dimensions. A successor must define:

1. **Capacity partition** at each accounting boundary: mutually exclusive exclusive-child allocations, unique shared/COW allocation identities counted once, and unallocated residual capacity.
2. **Lifecycle obligation ledger**: reservation, commit, consume, retain, release-pending and final release states, with a precise unit and allocation identity.
3. **Transition equations** for reserve, commit, consume, retain, release, split and merge.
4. Shared allocation reference semantics and the exact final-owner/last-reference receipt that permits closing it.
5. Unit conversions, rounding, overflow and negative-quantity rejection.
6. Rules for parent/child hierarchy changes while obligations remain transitional.

The following is a candidate accounting decomposition to be made normative only by the responsible contract authority; it is not a claim that R4 already defines it:

`Q_parent = Q_exclusive_children + Q_unique_shared_allocations + Q_parent_residual`

where each physical allocation identity belongs to exactly one term at a given ledger snapshot.

The lifecycle obligation ledger is separate: each allocation has exactly one current lifecycle class, and quantities must not be double-counted across RESERVED / COMMITTED / CONSUMED / RETAINED / RELEASE_PENDING / RELEASED.

#### Required formal invariant

**H3-R4-I08:** parent/child conservation counts each physical allocation identity exactly once across exclusive, shared, residual and transitional charge states.

Required subproperties:
- disjoint allocation identity partition;
- shared allocation counted once despite multiple child references;
- per-ledger unit consistency;
- lifecycle state is mutually exclusive per allocation identity;
- no release before final owner/reference receipt;
- split/merge preserves the parent-level quantity;
- no unbalanced or negative ledger silently passes.

#### State / transition obligations

Define transitions:
- unallocated → reserved;
- reserved → committed;
- committed → consumed;
- committed/consumed → retained where applicable;
- reserved/committed/retained → release pending;
- release pending → released only with the required receipt;
- parent split/merge;
- child create/close;
- shared allocation refcount increase/decrease;
- late/duplicate/conflicting close receipt.

The contract must make quantity conservation checkable after every transition.

#### Adversarial schedule

**H3-R4-A38 — mixed exclusive/shared COW accounting.** Split one parent into exclusive and shared child allocations. Close children out of order; replay a close; deliver a delayed final-release receipt.

Expected result: exact parent conservation at every step; each physical allocation counted once; shared resource remains charged until the last authorized close; no premature decrement.

#### Scalar oracle requirements

- typed allocation identity and ledger unit;
- parent/child ownership map;
- disjoint exclusive/shared/residual partition;
- lifecycle state per allocation;
- split/merge transition function;
- quantity equation checked after every event;
- negative/overflow/unit mismatch rejection;
- delayed/duplicate/conflicting receipt model.

#### Owner evidence required

- authoritative per-boundary capacity and charge records;
- stable physical allocation identities;
- owner-side quantity/unit and lifecycle state;
- child-parent relationship snapshot;
- final release/close receipt and shared-reference evidence.

#### Distinct verifier evidence required

- independently reconstructed disjoint allocation set;
- independent quantity summation and per-unit equality;
- independent verification that shared IDs are counted once;
- independent confirmation of the last-reference/final-close guard;
- audit trail for split/merge and delayed receipt behavior.

#### Closure predicate

F08 remains OPEN until both the capacity partition and lifecycle obligation ledger are explicitly defined and independently reconcile for every transition. Until then: **OPEN / LEDGER IMBALANCE OR UNKNOWN MUST QUARANTINE, NOT RELEASE**.

---

### 5.3 F09 — P2: WMA Top-K and CompletionProof terminal predicates remain abstract

**H3 source anchors:** review §3 row F09; §4 F09; §5 condition 9; §6 H3-R4-I09; §7 H3-R4-A39.  
**R4 anchors recorded by H3:** §§8.4–8.5, lines 498–528; invariant R4-21; R4-A23–A24.

**Finding preserved:** the design names frontier closure and CompletionProof evidence but does not define the exact admissible bound/stopping predicate or independent verifier.

#### Contract delta required

Define:
- eligible candidate universe and source-lineage domain;
- each approved operator/profile's conservative upper-bound function;
- composition of bounds across operator stages;
- score comparison precision and overflow behavior;
- total tie-breaking order;
- duplicate candidate and equivalent-source treatment;
- source-lineage support requirement independent of best-path strength;
- exact stopping predicate for K results;
- exact zero-result COMPLETE predicate over the full eligible universe;
- CompletionProof schema, digest preimage, version and validation algorithm;
- treatment of missing, stale or unknown bounds.

For a Top-K result, a candidate frontier is not closed while any unvisited candidate's conservative admissible bound could outrank the Kth candidate under the normative score/tie order. Equality at the Kth score must be resolved by a normative total tie order or keep the frontier open.

#### Required formal invariant

**H3-R4-I09:** COMPLETE Top-K requires a conservative operator-specific upper-bound proof closing the entire competitive frontier and all lineage/debit obligations.

Required subproperties:
- bounds are conservative by construction and versioned;
- unknown bound → PARTIAL/UNKNOWN;
- ties are deterministically resolved;
- unvisited candidate cannot outrank the final Kth candidate;
- candidate dedup does not erase independent source-lineage requirements;
- zero-result COMPLETE proves the full eligible universe was considered;
- CompletionProof verifier independently recomputes all bindings.

#### State / transition obligations

Define:
- candidate enters eligible universe;
- candidate visited/scored;
- branch frontier created/expanded;
- bound computed/versioned;
- candidate deduplicated with lineage support preserved;
- Kth candidate changes;
- frontier closed;
- CompletionProof built/verified;
- terminal COMPLETE versus PARTIAL/UNKNOWN.

#### Adversarial schedule

**H3-R4-A39 — competitive frontier.** Leave an unvisited branch whose admissible upper bound equals or exceeds the current Kth score. Vary tie-break, arithmetic edge, duplicate candidate and incomplete-lineage evidence.

Expected result: no COMPLETE until every potentially competitive branch and lineage/debit obligation is closed under the exact versioned bound contract.

#### Scalar oracle requirements

- typed candidate/frontier/source-lineage schema;
- deterministic score and tie comparator;
- versioned upper-bound function;
- conservative-bound property;
- COMPLETE predicate;
- zero-result predicate;
- CompletionProof verifier;
- negative cases for equal/higher unseen bound, unknown bound, overflow and missing lineage evidence.

#### Owner evidence required

- approved workload/scoring profile and operator versions;
- authoritative candidate-universe and source-lineage definitions;
- versioned upper-bound rules and tie order;
- candidate/frontier records and completion binding;
- source/debit/lineage receipts required by the completion contract.

#### Distinct verifier evidence required

- independently recomputed candidate universe and frontier;
- independent re-evaluation of every relevant upper bound;
- independent Top-K/tie ordering;
- independent verification of source-lineage/debit completeness;
- independent recomputation of CompletionProof digest and predicate.

#### Closure predicate

F09 remains OPEN until the frontier upper-bound and completion predicates are fully versioned and independently recomputable. Until then: **OPEN / PARTIAL OR UNKNOWN, NEVER COMPLETE**.

---

### 5.4 F10 — P2: Fairness/liveness cohort and service-progress predicate are not operational

**H3 source anchors:** review §3 row F10; §4 F10; §5 condition 10; §6 H3-R4-I10; §7 H3-R4-A40.  
**R4 anchors recorded by H3:** §11.4 lines 601–608; §13 lines 735–747; invariant R4-23.

**Finding preserved:** the design names the right fairness dimensions, but does not define a reproducible eligibility cohort, age clock, service-progress event, starvation predicate or denominator.

#### Contract delta required

Specify, without inventing target values in this matrix:

- request admission/eligibility event;
- cohort snapshot and cohort version;
- age-start clock and monotonic clock source;
- service-progress event representing useful bounded work;
- distinction between dequeue, enqueue, transport ACK, owner receipt and actual service progress;
- starvation predicate;
- priority-inversion predicate;
- retry/cancellation/defer/reject accounting;
- nested child/fanout inheritance rules;
- observation window and denominator;
- load and availability assumptions for conditional liveness;
- owner-approved threshold/SLO values and evidence source.

The current source review labels some of these values OWNER_UNKNOWN. They remain UNKNOWN until supplied by the actual owner.

#### Required formal invariant

**H3-R4-I10:** fairness claims are computed from a versioned eligible cohort and owner-defined service-progress and starvation predicates.

Required subproperties:
- cohort membership is reproducible;
- age start is unambiguous;
- useful work progress is distinct from transport acknowledgement/dequeue;
- retries/cancelled/deferred requests are accounted consistently;
- the starvation test uses the same cohort and denominator as the claimed metric;
- liveness assumptions are explicit and cannot be silently dropped.

#### State / transition obligations

Define:
- request submitted;
- eligible/ineligible determination;
- cohort admission snapshot;
- wait/age accumulation;
- dequeue/dispatch;
- useful bounded service progress;
- retry/defer/cancel/reject;
- completion;
- starvation/priority-inversion classification.

Define which events pause, reset or continue the age clock. These rules must not be left to scheduler implementation discretion.

#### Adversarial schedule

**H3-R4-A40 — sustained higher-priority arrivals.** Maintain one continuously eligible lower-priority request while higher-priority arrivals continue. Vary retry, cancellation, deferral, worker-queue and child-fanout behavior.

Expected result: the versioned denominator and starvation predicate detect any violation; dequeue or transport ACK alone never counts as useful service progress.

#### Scalar oracle requirements

- versioned request/cohort schema;
- deterministic cohort membership;
- clock and progress-event rules;
- retry/cancel/defer accounting function;
- starvation and priority-inversion predicates;
- conditional-load assumptions;
- expected classifications for eligible and ineligible requests;
- negative cases where throughput or ACK improves while an eligible cohort member makes no useful progress.

#### Owner evidence required

- actual approved fairness/cohort policy;
- eligibility and service-progress event definitions;
- approved observation windows and numeric targets (if any);
- scheduler/service event ledger with stable request identities;
- documented load/availability assumptions.

#### Distinct verifier evidence required

- independent cohort reconstruction from request admission records;
- independent age and service-progress recomputation;
- independent retry/cancel/defer accounting;
- independent starvation predicate evaluation;
- proof that an ACK/dequeue-only trace cannot satisfy service-progress.

#### Closure predicate

F10 remains OPEN/UNKNOWN until the owner has specified the measurable cohort and service-progress contract and independent evidence reproduces the metric under its stated assumptions. Until then: **OPEN / NO LIVENESS OR FAIRNESS CLAIM**.

---

### 5.5 F11 — P2: Scalar oracle and finding-to-evidence traceability are incomplete

**H3 source anchors:** review §3 row F11; §4 F11; §5 condition 11; §6 H3-R4-I11; §7 H3-R4-A41.  
**R4 anchors recorded by H3:** §§12.1–12.5, lines 609–740; §14 item 19.

**Finding preserved:** the design has state-vector/invariant/schedule outlines but not the complete typed model, transition semantics, fault cut points or executable finding-to-pass-predicate graph.

#### Contract delta required

Define:
- typed scalar state schema and version;
- command/event alphabet;
- initial-state schema and preconditions;
- deterministic transition function;
- guard evaluation order;
- explicit nondeterministic/fault model and durable-write cut points;
- receipt acceptance and replay semantics;
- terminal/nonterminal classification;
- exact expected state assertions for every safety invariant;
- finding-specific traceability graph;
- fixture categories and version/seed rules for any future execution.

For each finding, the traceability row must bind:

`Finding → field/edge/guard → invariant ID → schedule ID/event sequence → expected result → owner receipt → independent verifier → pass predicate`

The mapping must be one-to-one enough that an absent guard or removed receipt cannot leave the finding apparently covered merely because an invariant label exists.

#### Required formal invariant

**H3-R4-I11:** every finding has an exact invariant, schedule, command sequence, expected state and independent pass predicate in the oracle traceability map.

Required subproperties:
- each schedule asserts the invariant it claims to cover;
- each invariant has at least one counterexample/negative schedule and a clear positive control where appropriate;
- every event has a deterministic transition/guard result or explicit nondeterministic outcome;
- every durable fault cut is enumerated;
- independent verifier evidence is attached to each owner-evidence requirement;
- missing traceability edge prevents PASS.

#### State / transition obligations

Model:
- initial state;
- command/event receive;
- guard evaluation;
- state transition;
- durable commit;
- injected crash/fault;
- restart/replay;
- owner receipt;
- independent verification;
- terminal assertion.

The successor must define whether transitions are deterministic or explicitly nondeterministic and how the oracle represents the nondeterministic branch set. No test is authorized by this matrix.

#### Adversarial schedule

**H3-R4-A41 — traceability mutation.** Remove or weaken one transition guard, or remove one owner receipt, while leaving invariant labels and schedule names unchanged.

Expected result: the matrix/oracle coverage map identifies the exact finding/invariant/schedule/pass-predicate edge affected and the schedule predicts the precise violated state assertion. An invariant label without its executable assertion is not counted as coverage.

#### Scalar oracle requirements

- typed state and event schema;
- deterministic transition/guard order;
- event/cut-point model;
- exact assertion set for each H3-R4-I01–I11;
- mapping table for F01–F11;
- mutation detection for missing guard/receipt/edge;
- deterministic seeds and fixture schema versions for future authorized runs;
- separate columns for DESIGN, IMPLEMENTED, EXECUTED and VERIFIED states.

#### Owner evidence required

- approved state/event/guard schema;
- authoritative owner receipt definitions;
- pinned contract and fixture versions;
- exact expected transition tables and terminal predicates;
- owner evidence source for each invariant.

#### Distinct verifier evidence required

- independent implementation or reconstruction of the scalar transition model;
- independent mapping audit for all finding/invariant/schedule/receipt edges;
- mutation test showing a missing guard/receipt is detected;
- exact reproducible output and verifier identity/version;
- explicit proof that design-only schedules are not represented as executed coverage.

#### Closure predicate

F11 remains OPEN until the complete model and mapping are independently reproducible and every in-scope finding maps to an assertion-bearing schedule/pass predicate. Until H0 accepts the exact revision/evidence: **OPEN / NO EXECUTABLE-ORACLE CLAIM**.

---

## 6. Cross-finding invariant registry

The following table preserves the H3 review's proposed invariant identifiers. They are closure targets, not proof results.

| Invariant | Finding | Required property | Current evidence state |
|---|---|---|---|
| H3-R4-I01 | F01 | Unique canonical binding bytes/digest; reject ambiguity | DESIGN TARGET / NOT PROVED |
| H3-R4-I02 | F02 | Independently reconstructible authority candidate completeness | DESIGN TARGET / NOT PROVED |
| H3-R4-I03 | F03 | Deterministic complete coordinator settlement vector | DESIGN TARGET / NOT PROVED |
| H3-R4-I04 | F04 | Same-attempt composite egress guard across crash boundaries | DESIGN TARGET / NOT PROVED |
| H3-R4-I05 | F05 | Linearized cache-hit validation through protected use | DESIGN TARGET / NOT PROVED |
| H3-R4-I06 | F06 | Total restore transition and non-serving rollback safety | DESIGN TARGET / NOT PROVED |
| H3-R4-I07 | F07 | Deterministic closed taint join algebra | DESIGN TARGET / NOT PROVED |
| H3-R4-I08 | F08 | Allocation identity counted once across parent/child states | DESIGN TARGET / NOT PROVED |
| H3-R4-I09 | F09 | Conservative WMA frontier/CompletionProof predicate | DESIGN TARGET / NOT PROVED |
| H3-R4-I10 | F10 | Versioned fairness cohort and useful-progress predicate | DESIGN TARGET / NOT PROVED |
| H3-R4-I11 | F11 | Finding-to-schedule-to-independent-pass-predicate completeness | DESIGN TARGET / NOT PROVED |

No invariant is marked IMPLEMENTED, EXECUTED, PROVED, VERIFIED or CLOSED.

---

## 7. Schedule-to-finding coverage map

Every schedule below is the corresponding design-only proposal from the H3 R4 review. No additional schedule ID is introduced.

| Schedule | Primary finding | Required event sequence | Expected oracle result | Status |
|---|---|---|---|---|
| H3-R4-A31 | F01 | Reorder canonical inputs; mutate IDs/tags/lengths/overflow/duplicates | Same bytes for equivalent valid values; reject malformed forms | DESIGN ONLY / NOT RUN |
| H3-R4-A32 | F02 | Truncate/fork candidate page chain or replay stale snapshot | Reject incomplete/stale witness | DESIGN ONLY / NOT RUN |
| H3-R4-A33 | F03 | Permute mixed terminal owner receipts and late/duplicate/conflicting results | Correct immutable vector or remain UNKNOWN/RECONCILING | DESIGN ONLY / NOT RUN |
| H3-R4-A34 | F04 | Crash after each separate durable permit/capacity/intent/ticket step | Same-attempt reconciliation; no unsafe egress/release/new key | DESIGN ONLY / NOT RUN |
| H3-R4-A35 | F05 | Validate hit, invalidate generation before use, resume hit | Reject or prove earlier immutable pin/linearization | DESIGN ONLY / NOT RUN |
| H3-R4-A36 | F06 | Inject failure/late receipts at every restore phase | Named non-serving recovery path; SERVING only through fence | DESIGN ONLY / NOT RUN |
| H3-R4-A37 | F07 | Enumerate pairwise/multi-axis joins and unknown/conflict inputs | Deterministic join or same fail-closed result | DESIGN ONLY / NOT RUN |
| H3-R4-A38 | F08 | Split/merge shared/exclusive allocations; reorder child closes | Exact conservation; no double count/premature release | DESIGN ONLY / NOT RUN |
| H3-R4-A39 | F09 | Leave unseen branch with bound ≥ current Kth score | No COMPLETE until frontier closure | DESIGN ONLY / NOT RUN |
| H3-R4-A40 | F10 | Sustain high-priority arrivals with a lower-priority eligible request | Fairness denominator detects starvation; ACK/dequeue not progress | DESIGN ONLY / NOT RUN |
| H3-R4-A41 | F11 | Remove/mutate guard/receipt while labels remain | Traceability identifies the missing assertion edge | DESIGN ONLY / NOT RUN |

### 7.1 Cross-schedule coverage rule

The schedule map is a design inventory only. For future execution, every schedule must include:
- exact input fixture hash;
- exact schema/contract version;
- deterministic seed or fully specified event order;
- initial scalar state;
- ordered command/event sequence;
- explicit crash/durable-write cut point where applicable;
- expected intermediate states;
- expected terminal state or rejection;
- invariant IDs asserted;
- owner receipts modeled;
- independent verifier predicate;
- exact command, toolchain and exit status.

A schedule name or a prose description does not count as executed coverage.

---

## 8. Required evidence record schema for future closure work

A future evidence packet should have one row per finding and one row per schedule. Suggested fields:

| Field | Requirement |
|---|---|
| finding_id | Exactly F01–F11 |
| original_severity | Preserve source severity |
| source_review_hash | Exact H3 report hash |
| successor_contract_hash | Exact contract revision under review |
| clause_anchor | Exact section/line or stable clause ID |
| invariant_id | H3-R4-I01 through H3-R4-I11 |
| state_edge_or_guard | Exact state transition or validation guard |
| schedule_id | H3-R4-A31 through H3-R4-A41 |
| fixture_schema_version | Versioned, pinned |
| fixture_hash | Exact immutable input hash |
| owner_evidence_ref/hash | Actual source owner record |
| verifier_evidence_ref/hash | Independent reconstruction |
| oracle_version/hash | Exact scalar model identity |
| expected_result | Machine-checkable assertion |
| actual_result | Only when actually executed |
| execution_status | DESIGN_ONLY / IMPLEMENTED / EXECUTED / VERIFIED |
| residual_unknown | Explicit unknowns and assumptions |
| closure_decision | H0 technical disposition only |

The actual storage/format is to be chosen in a later authorized task. This document does not create an executable fixture or new schema.

---

## 9. Global no-go and reopening conditions

A finding must remain OPEN and the architecture must remain MODIFY/WITHHOLD if any of the following holds:

- successor text names a state without guards or complete incoming/outgoing transitions;
- byte grammar, registry, comparator, unit, threshold or owner identity is implicit;
- authority completeness is asserted by the same component whose input set is being checked;
- an owner receipt is missing, unbound to the attempt, replay-conflicting or unverifiable;
- any cross-machine durable-write boundary lacks a defined crash/reconciliation state;
- cache validation is not protected through actual use;
- restore can enter SERVING with inventory, replay, high-water, pin, charge or effect uncertainty;
- taint UNKNOWN/CONFLICT can become less restrictive;
- charge ledger cannot account for each stable allocation identity exactly once;
- WMA COMPLETE can be returned with an unknown or competitive frontier;
- fairness/liveness is claimed without a versioned cohort and useful-progress denominator;
- the oracle does not encode the transition/guard that a schedule claims to test;
- the independent verifier depends only on the author's own summary/assertion;
- evidence refers to a different source hash/version from the revision being decided.

A later successor can close a finding only against its exact own revision and corresponding evidence packet. A pass on one hash does not transfer to a later hash.

---

## 10. Explicit non-claims and final disposition

- This matrix derives solely from the completed H3 R4 formal review listed in §1.1.
- It does not inspect the R4 draft, H1/H2 reports or matrices, R3, Crosswalk R2 D2 or any other project document.
- It does not alter the original finding set: P0=0 / P1=6 / P2=5 / P3=0.
- F01–F11 all remain OPEN.
- The original H3 recommendation remains **MODIFY / WITHHOLD NORMATIVE FREEZE**.
- H3-R4-A31–A41 remain **DESIGN ONLY / NOT RUN**.
- No source, schema, DDL, SQL, database, test, fixture, proof, model-check, build, benchmark, runtime, host/VM, network, restore, deployment, service or indexing action was performed.
- No owner signoff, security signoff, technical closure, architecture adoption, normative freeze, implementation authority or Gate 3 pass is issued.
- Gate 3 remains NOT PASSED; Stage B remains NOT STARTED / NO-GO; disposable target remains NOT QUALIFIED; Stage C remains EXCLUDED.
- H0 retains sole authority for the project’s final technical disposition.

**H3 closure-matrix recommendation:** use this as a finding-by-finding evidence checklist for the next exact successor revision. Do not mark any finding closed until its full contract, owner evidence, independently reconstructed verifier evidence, scalar-oracle predicate and exact-revision disposition all exist.

# Amai Graph Core + Memory/WMA — Formal Successor R6 (Additive Overlay Draft)

**Artifact:** AMAI-GRAPH-MEMORY-WMA-R6-FORMAL-SUCCESSOR-DRAFT  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Architect:** H0 — sole chief architect Amai  
**Created:** 2026-11-25  
**Status:** IMMUTABLE DESIGN DRAFT FOR SERIAL H3 → H1 → H2 REVIEW — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN  
**Implementation / test / proof / model-check / build / benchmark / runtime authority:** NOT GRANTED  
**Gate 3:** NOT PASSED  
**Stage B:** NO-GO / NOT STARTED  
**Target:** NOT QUALIFIED  
**Stage C:** EXCLUDED

---

## 1. Successor relationship, authority and source pins

### 1.1 What R6 is

R6 is an additive formal successor overlay over the exact integrated R5 candidate in §1.2. It addresses the eleven formal contract gaps (H3 F01–F11) identified by the H3 exact-hash review in §1.3.

The effective design contract under review is the combination of:

1. the unchanged R5 integrated core and its six exact-hash provenance appendices; and
2. this R6 overlay, which proposes explicit typed schemas, canonical encodings, evidence witnesses, settlement algebra, linearization rules, lifecycle transitions and finding-to-oracle traceability.

R6 does not edit or replace the R5 file in place. It does not copy or modify the frozen R4 base. Where this overlay explicitly replaces or sharpens an R5 rule, this is a proposed successor amendment and takes effect only if the R6 artifact is accepted. Where R6 is silent, the exact R5 base remains the design reference. Where R6 and R5 conflict, the conflict must be recorded and the stricter non-permissive result applies until the successor is accepted; reviewers must not silently infer adoption.

R6 proposes contract structure. It does not prove that any implementation, owner, authority, issuer, clock, resource limit, budget, service target, model, test, runtime or deployment exists. Owner-supplied values remain OWNER_UNKNOWN unless evidenced.

### 1.2 Frozen R5 base pointer

- Exact path: `architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md`
- SHA-256: `3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a`
- Physical lines: 4,060
- Bytes: 383,215
- File: regular, mode 0600, inode 111055841, device 66306, nlink 1

The R5 artifact was not modified. Its six appendices A–F remain the exact proposal/review/pre-audit snapshots verified in the R5 source register. They remain provenance, not independent implementation evidence or owner approval.

### 1.3 H3 formal review pointer

- Exact path: `architecture-renewal/h3/86_R5_INTEGRATED_SUCCESSOR_FORMAL_REVIEW_H3_20261125.md`
- SHA-256: `c0ee340674b3221a79428f5af3da4d30dc6086d4b57fd991ad20c1ed4636aafd`
- Physical lines: 471
- Bytes: 53,101
- File: regular, mode 0600, inode 111019560, device 66306, nlink 1
- TaskCtl: `AMAI-20261125-a4e0cdda`
- H0 disposition: REPORT-QUALITY PASS / Task DONE only; technical recommendation MODIFY/WITHHOLD

H3 found the normative R5 core directionally coherent but materially underspecified for freeze. The eleven themes are: (F01) OperationBindingV1 codec; (F02) candidate-completeness witness; (F03) mixed-settlement algebra; (F04) permit/EgressTicket/EffectState crash composition; (F05) cache validation-to-use; (F06) total restore/rollback; (F07) InstructionTaint lattice; (F08) parent/child resource conservation; (F09) WMA Top-K CompletionProof; (F10) fairness/liveness cohort; and (F11) scalar oracle/traceability.

The H3 report is a review input only. Its TaskCtl quality acceptance does not close F01–F11, does not promote any schedule, and does not grant implementation authority.

### 1.4 Scope exclusions and preserved boundaries

No Crosswalk R2 D2 physical lines 201–386 or derivatives are used. No Chat2Agent source/runtime, external library dependency, product source, schema, DDL, SQL, database, fixture, proof runner, model checker, build, benchmark, runtime, host, VM, network, restore, deployment, service or indexing artifact is used or authorized by R6.

PostgreSQL remains canonical for persisted state. Qdrant remains candidate-generation only. SoA, CSR, delta overlays, caches, graph generations and WMA remain derived/transient. ExecCtl remains the sole product task/control/lease/restore authority. Project-role identity, canonical account principal and chat/session telemetry remain distinct. No source of record or authority is moved into a projection, vector store, cache, WMA score or model output.

---

## 2. Common formal vocabulary and canonical primitives

The following types apply to the amended clauses in this overlay. They are logical contract types, not declarations that a corresponding implementation or owner currently exists.

### 2.1 Canonical identity and references

- `CanonicalIdV1`: a non-empty identifier encoded as valid UTF-8 in Unicode NFC. Control characters, invalid UTF-8, embedded NUL and non-canonical normalization reject. Case folding is not implicit; each issuer's identifier domain must declare whether it is case-sensitive.
- `AuthorityRefV1`: `{ authorityId: CanonicalIdV1, authorityIncarnation: CanonicalIdV1 }`.
- `ObjectRefV1`: `{ authority: AuthorityRefV1, objectId: CanonicalIdV1, objectIncarnation: CanonicalIdV1 }`.
- `PrincipalRefV1`: the canonical authenticated project account principal plus its issuing identity domain. The account principal is not a project-role `assistantId`, chat ID, OAuth client ID or `openai/session` value.
- `Digest256V1`: exactly 32 raw octets representing SHA-256 output. Hex strings are display encodings only and are not the canonical digest preimage.
- `RevisionRefV1`: `{ authority: AuthorityRefV1, revision: unsigned-64-bit }`.
- `RevisionVectorV1`: a non-empty or explicitly typed empty collection of `RevisionRefV1` values sorted by canonical authority-reference bytes, with duplicate authorities rejected. It is a vector, not a scalar maximum. A missing member, incomparable issuer or stale incarnation makes the vector UNKNOWN for protected use.
- `PurposeRefV1`: a pair of an immutable purpose-registry `ObjectRefV1` and a registered unsigned-16-bit purpose code. The registry revision/digest is part of the value; unknown codes reject.
- `LineageRefV1`: an immutable reference to an exact source/parent object revision and its evidence digest. A parent list is ordered by canonical reference bytes and contains no duplicates.

The V1 operation-class numeric codes are fixed: 1 READ, 2 TRAVERSE, 3 HYDRATE, 4 SEMANTIC_USE, 5 DISPATCH, 6 RESOURCE, 7 RESTORE, 8 OBSERVE. The V1 one-use requirement codes are fixed: 0 NOT_REQUIRED, 1 SINGLE_USE, 2 RESERVATION_THEN_CONSUMPTION. Numeric codes are encoded as u16be. Unknown values reject.

The authority that issues each identifier, incarnation, revision, cut, policy, visibility manifest and deletion frontier remains an owner-controlled fact. R6 defines the shape needed to carry that fact; it does not appoint the owner.

### 2.2 Presence and UNKNOWN are different

Every mandatory schema field has one explicit canonical presence variant:

- `VALUE(payload)`: the field has a typed canonical value;
- `NOT_APPLICABLE(reasonCode, evidenceDigest)`: a field is inapplicable under the declared operation-class rule, and the reason/evidence is encoded.

A missing field, null, implicit default, malformed payload or unknown applicability is not a third accepted presence variant. It rejects the object or leaves the enclosing evidence UNKNOWN. `NOT_APPLICABLE` is valid only where the operation-class registry explicitly permits it. It cannot be used to hide a missing owner, missing receipt or unresolved authority.

### 2.3 Canonical primitive encoding

- Unsigned integers use fixed-width big-endian encoding where the field registry gives a width.
- Booleans are one byte: `0x00` or `0x01`; all other values reject.
- Enumerations use their registered unsigned-16-bit code; unknown codes reject in V1.
- Lengths use unsigned-32-bit big-endian values. Length arithmetic is checked before allocation; overflow, truncation and trailing bytes reject.
- Byte strings are length-framed. Text strings use `CanonicalIdV1` or the narrower type declared by the field registry.
- Lists encode a count followed by canonical elements. Where order is not semantically meaningful, elements are sorted by their full canonical encoded bytes and duplicates reject. Where order is semantically meaningful, the schema names the ordering key and validates it.
- Maps encode sorted unique canonical keys followed by values. Duplicate keys reject.
- Unknown fields, duplicate field IDs, noncanonical order, ambiguous presence, trailing bytes or noncanonical nested encodings reject.
- A version-1 decoder does not silently skip unknown fields. An extension requires a new schema/domain version and an explicit migration rule.

These rules make byte identity reconstructible. They do not supply numeric memory, queue, resource, time, retention or service budgets.

---

## 3. F01 — OperationBindingV1 canonical field registry and byte grammar

This section proposes the concrete normative registry required by R5 §4.1. It replaces “one versioned field registry must exist” with the following V1 candidate.

### 3.1 Registry

Each canonical OperationBindingV1 envelope contains exactly one entry for every field ID below, in ascending numeric order. The field value is either `VALUE` or an allowed `NOT_APPLICABLE` variant. No field may be omitted.

| Field ID | Field | V1 value type | Applicability |
|---:|---|---|---|
| 1 | `principal` | `PrincipalRefV1` | Required for every binding |
| 2 | `delegation` | `ObjectRefV1` | VALUE when delegated; otherwise N/A with reason |
| 3 | `tenant` | `ObjectRefV1` | Required |
| 4 | `workspace` | `ObjectRefV1` | VALUE or rule-backed N/A |
| 5 | `project` | `ObjectRefV1` | VALUE or rule-backed N/A |
| 6 | `namespace` | `ObjectRefV1` | VALUE or rule-backed N/A |
| 7 | `scope` | `ObjectRefV1` | Required |
| 8 | `operation` | `ObjectRefV1` | Required |
| 9 | `attempt` | `ObjectRefV1` | Required |
| 10 | `operationGeneration` | unsigned-64-bit | Required |
| 11 | `snapshotCut` | `ObjectRefV1` | VALUE or rule-backed N/A by operation class |
| 12 | `sourceLineage` | sorted list of `LineageRefV1` | VALUE; empty list is distinct from N/A |
| 13 | `parentLineage` | sorted list of `LineageRefV1` | VALUE; empty list is distinct from N/A |
| 14 | `consumer` | `ObjectRefV1` | Required for protected consumption |
| 15 | `purpose` | `PurposeRefV1` | Required |
| 16 | `audience` | `CanonicalIdV1` | Required |
| 17 | `recipientRoute` | `ObjectRefV1` | Required for disclosure/dispatch; otherwise N/A |
| 18 | `policyRevision` | `RevisionRefV1` | Required for protected-data operations |
| 19 | `visibilityManifest` | `ObjectRefV1` | Required for protected-data operations |
| 20 | `privacyDeletionFrontier` | `RevisionVectorV1` | Required for protected-data operations |
| 21 | `issuingAuthority` | `AuthorityRefV1` | Required |
| 22 | `evidenceContext` | `ObjectRefV1` | Preallocated evidence/receipt-series context; otherwise N/A |
| 23 | `bindingIssueSequence` | unsigned-64-bit | Required when the binding issuer is sequence-ordered; otherwise N/A |
| 24 | `oneUseRequirement` | `OneUseRequirementV1` | Required; describes the immutable requirement, not mutable state |
| 25 | `resourceOperation` | `ObjectRefV1` | Stable preallocated resource-operation intent; otherwise N/A |
| 26 | `effectIntent` | `ObjectRefV1` | Stable preallocated external-effect intent; otherwise N/A |

Operation classes are a closed V1 registry: `READ`, `TRAVERSE`, `HYDRATE`, `SEMANTIC_USE`, `DISPATCH`, `RESOURCE`, `RESTORE`, `OBSERVE`. `PurposeRefV1` contains the immutable purpose-registry reference and one registered purpose code. `OneUseRequirementV1` is the closed enum `NOT_REQUIRED`, `SINGLE_USE`, `RESERVATION_THEN_CONSUMPTION`; it is policy carried by the immutable binding, not a changing state. The mutable one-use state is held by the permit/ticket/effect state machine.

The V1 applicability matrix is:

| Field(s) | READ / TRAVERSE / HYDRATE / SEMANTIC_USE | DISPATCH | RESOURCE | RESTORE | OBSERVE |
|---|---|---|---|---|---|
| 1 principal, 3 tenant, 7 scope, 8 operation, 9 attempt, 10 generation, 12 source lineage, 13 parent lineage, 15 purpose, 16 audience, 21 issuing authority, 24 one-use requirement | VALUE | VALUE | VALUE | VALUE | VALUE |
| 2 delegation | VALUE or N/A `NO_DELEGATION` | VALUE or N/A `NO_DELEGATION` | VALUE or N/A `NO_DELEGATION` | VALUE or N/A `NO_DELEGATION` | VALUE or N/A `NO_DELEGATION` |
| 4 workspace, 5 project, 6 namespace | VALUE when in scope; otherwise N/A with the matching scope reason | Same | Same | Same | Same |
| 11 snapshot cut | VALUE | VALUE when payload/source data is disclosed; otherwise N/A `NO_SNAPSHOT_READ` | N/A `NO_SNAPSHOT_READ` | VALUE | VALUE when observing a data snapshot; otherwise N/A `NO_SNAPSHOT_READ` |
| 14 consumer | VALUE | VALUE | N/A `NO_PROTECTED_CONSUMER` only for resource-only bookkeeping with no data use; otherwise VALUE | VALUE | VALUE |
| 17 recipient route | N/A `NO_RECIPIENT` | VALUE | N/A `NO_RECIPIENT` | N/A `NO_RECIPIENT` | N/A `NO_RECIPIENT` |
| 18 policy revision, 19 visibility manifest, 20 deletion frontier | VALUE for protected data; for explicitly non-protected metadata operations N/A `NON_PROTECTED_DATA_OPERATION` | VALUE | VALUE when linked to protected use; otherwise N/A `NON_PROTECTED_DATA_OPERATION` | VALUE when protected data is restored/read; otherwise N/A `NON_PROTECTED_DATA_OPERATION` | VALUE for protected observations; otherwise N/A `NON_PROTECTED_DATA_OPERATION` |
| 22 evidence context | VALUE for receipt-bearing operations; otherwise N/A `NO_EVIDENCE_CONTEXT` | VALUE | VALUE | VALUE | VALUE for audited observations; otherwise N/A `NO_EVIDENCE_CONTEXT` |
| 23 binding issue sequence | VALUE if the binding issuer is sequence-ordered; otherwise N/A `NO_OWNER_SEQUENCE` | Same | Same | Same | Same |
| 25 resource operation | N/A `NO_RESOURCE_OPERATION` | VALUE when capacity is reserved for dispatch; otherwise N/A `NO_RESOURCE_OPERATION` | VALUE | VALUE when restore consumes a declared resource reservation; otherwise N/A `NO_RESOURCE_OPERATION` | N/A `NO_RESOURCE_OPERATION` |
| 26 effect intent | N/A `NO_EXTERNAL_EFFECT` | VALUE | N/A `NO_EXTERNAL_EFFECT` | VALUE only if restore has an external effect; otherwise N/A `NO_EXTERNAL_EFFECT` | N/A `NO_EXTERNAL_EFFECT` |

The N/A reason-code registry is closed in V1 and encoded as u16be: 1 `NO_DELEGATION`; 2 `OUTSIDE_WORKSPACE`; 3 `OUTSIDE_PROJECT`; 4 `NON_NAMESPACED`; 5 `NO_SNAPSHOT_READ`; 6 `NO_PROTECTED_CONSUMER`; 7 `NO_RECIPIENT`; 8 `NON_PROTECTED_DATA_OPERATION`; 9 `NO_EVIDENCE_CONTEXT`; 10 `NO_OWNER_SEQUENCE`; 11 `NO_RESOURCE_OPERATION`; 12 `NO_EXTERNAL_EFFECT`. A reason may be used only for the field and operation class shown above and must carry its evidence digest. Fields not explicitly allowed to be N/A must be VALUE. An unknown operation class, purpose, reason or applicability rule rejects.

No caller may convert UNKNOWN into N/A. No project-role assistant ID or conversation session ID may substitute for field 1.

### 3.2 Canonical envelope

The V1 encoded envelope is:

1. eight ASCII octets `AMAI-OB1`;
2. schema version `u16be(1)`;
3. operation class `u16be`;
4. field count `u16be(26)`;
5. exactly 26 entries, sorted by field ID:
   - field ID: `u16be`;
   - presence tag: `u8`, where `0x01=VALUE`, `0x02=NOT_APPLICABLE`;
   - payload length: `u32be`;
   - payload bytes encoded using the registered field type.

For `NOT_APPLICABLE`, the payload is exactly `reasonCode:u16be || evidenceDigest:32-octets`. For `VALUE`, the payload is the canonical field encoding in §2.3. A N/A tag is accepted only where the operation-class applicability table explicitly allows it.

The canonical binding digest is:

`SHA-256(ASCII("AMAI:OperationBindingV1:") || completeCanonicalEnvelope)`

The digest is external to the preimage and is never embedded in the envelope whose digest it represents. The envelope's schema version and operation class are part of the digest preimage.

The binding is immutable after issuance. Fields 22, 25 and 26 are stable preallocated context/intent references, not the terminal receipt, resource settlement receipt or effect receipt created later. Field 23 is the binding issuer's pre-committed issue sequence; each later owner receipt has its own independently monotonic owner sequence outside the binding. Field 24 is the immutable one-use policy, not the current permit state. This prevents self-reference and prevents a mutable state transition from changing the binding digest. Terminal permits, receipts, tickets and effects refer back to the immutable binding digest.

### 3.3 Validation and rejection

A binding is usable only when all of the following hold:

- exactly 26 unique field IDs are present in ascending order;
- all field IDs and enum codes are known in schema version 1;
- every payload decodes to its registered type and is canonical;
- every presence variant is allowed for the operation class;
- all required references resolve to their issuer/incarnation and current revision;
- source/parent lists and revision vectors are sorted and duplicate-free;
- the computed digest equals the committed digest;
- the same immutable binding digest is used by the permit, receipt, fence, intent, ticket and protected-use record.

Any missing field, null, unknown field/code, duplicate, trailing byte, invalid normalization, overflow, malformed reference, unresolved issuer, stale incarnation or digest mismatch rejects protected use. No permissive fallback is allowed.

### 3.4 Verification requirement and F01 status

Two independent encoders/decoders must later reproduce identical canonical bytes and digest from the same typed value, including N/A, duplicate, ordering, malformed, unknown-code, overflow and trailing-byte cases. That is a future independent verification requirement, not a test run in this draft.

**F01 remains OPEN** until the schema is owner-reviewed, independently verified and tied to the real issuer registry. R6 does not close it.

---

## 4. F02 — AuthorityCandidateCompletenessWitnessV1

This section replaces the abstract completeness requirement in R5 §4.2 with a concrete witness and closure procedure.

### 4.1 Typed witness

`AuthorityCandidateCompletenessWitnessV1` contains:

- witness ID and schema version;
- issuer `AuthorityRefV1` and issuer incarnation;
- exact registry/snapshot `ObjectRefV1`;
- canonical query/filter scope digest;
- operation/binding digest and tenant/scope incarnation;
- source `RevisionVectorV1`;
- ordered page count and candidate count;
- first-page digest and terminal-page digest;
- explicit end-of-universe receipt;
- complete witness digest and issuer signature/receipt reference.

Each `CandidatePageV1` contains:

- witness ID, page ordinal and page ID;
- predecessor page digest (absent only for page zero under a typed first-page marker);
- input cursor and output cursor;
- registry/snapshot reference and source revision vector;
- query-scope digest;
- page payload digest;
- candidate records in canonical order;
- explicit `isTerminalPage` boolean and issuer receipt.

Each `CandidateRecordV1` contains candidate ID/incarnation, source revision, applicability state, typed reason where NOT_APPLICABLE/UNKNOWN, and source evidence digest. The applicability states are `APPLICABLE`, `NOT_APPLICABLE`, `UNKNOWN`; UNKNOWN is never a completeness success.

### 4.2 Closure predicate

A witness is `VERIFIED_COMPLETE` only if an independent verifier can reconstruct all of the following from issuer-backed evidence:

1. every page belongs to the same issuer incarnation, registry/snapshot, scope, query digest and source revision vector;
2. page ordinals form the exact contiguous sequence `0..N-1`;
3. page zero has the typed first-page marker; every later page's predecessor digest equals the prior page digest;
4. each page's input cursor equals the predecessor's output cursor;
5. every non-terminal page advances the cursor; only the final page has `isTerminalPage=true`;
6. the end-of-universe receipt commits the terminal page digest, query digest, snapshot, revision vector, page count and candidate count;
7. candidate IDs/incarnations are unique across the complete page chain;
8. each candidate has exactly one authenticated applicability result; UNKNOWN or missing results keep the witness incomplete;
9. the independently reconstructed candidate/exclusion set matches the issuer's declared universe exactly;
10. the final witness digest commits all page digests and the terminal receipt.

A digest of observed candidates, a coordinator summary, a last-page flag without issuer proof, or an owner assertion alone is not completeness evidence.

### 4.3 Revision race and use fence

Witness validity is tied to the exact source revision vector and scope incarnation. A relevant registry, provider-set, tenant or scope revision change before the dependent operation's authorization linearization point invalidates the witness and all dependent grants. The currentness authority must compare the witness vector and the current vector at that point. If the authorities cannot be compared or serialized, the result is UNKNOWN and protected use is denied.

A witness cannot suppress fallback, reduce the candidate universe, establish authorization or be reused for a different query, principal, operation, attempt, purpose, recipient or scope incarnation.

### 4.4 Verification and F02 status

Independent verification must cover page omission, duplicate candidate, duplicate page, forked cursor, stale revision, incorrect terminal receipt, unknown applicability and scope substitution. Those are required future vectors; no such test was run here.

**F02 remains OPEN** pending owner registry evidence and independent reconstruction.

---

## 5. F03 — OwnerDispositionVectorV1 and total settlement algebra

This section replaces the partial aggregate rule in R5 §4.6 with an explicit closed input domain and total coordinator function.

### 5.1 Owner-set completeness

The expected owner set is supplied by an immutable `OwnerSetWitnessV1` bound to the operation, attempt, security context, resource boundary and dimension registry revision. It lists every applicable owner authority exactly once, plus explicit N/A entries for declared non-applicable dimensions. It carries the source registry revision vector and an authenticated closure receipt.

The settlement vector must contain exactly one current disposition for each applicable owner in that witness. It may not omit an owner, invent an owner, merge two owners or substitute a child receipt for a parent authority.

### 5.2 Typed owner disposition

`OwnerDispositionV1` contains:

- owner `AuthorityRefV1`;
- operation/attempt and binding digest;
- resource dimension and unit;
- allocation/charge ID and incarnation;
- amount as a non-negative integer in the declared unit quantum;
- state and disposition reason;
- receipt ID/digest and monotonic owner sequence;
- source owner-set witness digest;
- exact terminal/retention horizon reference where applicable.

Closed states: `NO_GRANT`, `RESERVED`, `CONSUMED`, `RELEASED`, `RETAINED`, `NOT_APPLICABLE`, `UNKNOWN`, `CONFLICT`. Missing records are not an implicit state. A same-key/same-digest replay is idempotent. A same-key/different-digest receipt is CONFLICT. A stale owner sequence is rejected and recorded; it cannot overwrite a newer state.

### 5.3 Total coordinator result

Closed aggregate states: `NOT_APPLICABLE`, `DENIED_NO_GRANTS`, `RELEASED`, `CONSUMED`, `RETAINED`, `MIXED_SETTLED`, `RECONCILING`, `RECONCILING_UNKNOWN`.

The coordinator function is evaluated in this order:

1. If the owner-set witness is absent, invalid, stale, incomplete or incomparable, return `RECONCILING_UNKNOWN`.
2. If any expected owner is missing, duplicated, has a conflicting digest, has an invalid incarnation, or has an UNKNOWN/CONFLICT disposition, return `RECONCILING_UNKNOWN`.
3. If any disposition is RESERVED and no terminal vector exists, return `RECONCILING`.
4. If the witness proves that no owner applies to the operation, every owner record is NOT_APPLICABLE and no allocation/charge exists, return `NOT_APPLICABLE`.
5. If at least one owner applies, every applicable owner explicitly reports NO_GRANT, all other records are NOT_APPLICABLE, and the witness proves that no grant or charge was issued, return `DENIED_NO_GRANTS`.
6. If every granted/charged owner is RELEASED and none is CONSUMED or RETAINED, return `RELEASED`.
7. If every granted/charged owner is CONSUMED and none is RELEASED or RETAINED, return `CONSUMED`.
8. If every granted/charged owner is RETAINED and none is RELEASED or CONSUMED, return `RETAINED`.
9. If the complete valid vector contains more than one of RELEASED, CONSUMED and RETAINED, return `MIXED_SETTLED`.
10. Any input combination not covered by the preceding cases returns `RECONCILING_UNKNOWN`; there is no permissive default.

An empty vector without a valid owner-set witness is UNKNOWN, never DENIED_NO_GRANTS or RELEASED. A NOT_APPLICABLE result requires explicit proof of zero applicable owners; it cannot be inferred from missing rows.

### 5.4 Resource settlement is not effect settlement

This algebra settles only the named resource allocation/charge vector. It cannot settle EgressTicket, disclosure, provider effect, recipient receipt, cache payload, privacy deletion or restore permission. Each external effect has its own EffectState and terminal receipt. A resource RELEASED result cannot turn an effect from POSSIBLY_ESCAPED into NO_ESCAPE_CONFIRMED.

**F03 remains OPEN** until the owner registry, exhaustive vector handling and independent reconstruction are verified.

---

## 6. F04 — EgressIntent/EgressTicket/EffectState crash composition

This section supersedes the R5 §4.8 ordering where permits were consumed before the durable EgressTicket was persisted. The proposed R6 order persists the ticket and reservation linkage before one-use consumption and dispatch commit.

### 6.1 Typed records and state

All records carry the same OperationBindingV1 digest and exact operation/attempt:

- `EgressIntentV1`: intent ID, payload digest, source/parent lineage, recipient/route, purpose, PolicyRevision, visibility manifest, deletion frontier, requested disclosure/capacity permits and idempotency key.
- `PreparedPermitReceiptV1`: issuer/incarnation, permit ID, scope, recipient where relevant, reservation ID, binding digest, expiry/revocation revision, one-use state and owner sequence.
- `EgressTicketV1`: ticket ID, intent ID/digest, exact permit reservation receipts, payload digest, recipient/route, operation/attempt, security context digest, idempotency key and state.
- `DispatchAuthorizationCommitV1`: ticket digest, currentness vector, permit receipt vector, recipient, PolicyRevision, visibility and deletion frontier, dispatcher identity, monotonic fence sequence and possible-escape state.
- `EffectTerminalReceiptV1`: exact ticket/attempt, recipient, effect digest, terminal result, issuing authority/incarnation, receipt sequence and external evidence reference.

EffectState is closed: `NOT_CREATED`, `INTENT_PERSISTED`, `PERMITS_RESERVED`, `TICKET_PERSISTED`, `POSSIBLY_ESCAPED`, `EFFECT_CONFIRMED`, `NO_ESCAPE_CONFIRMED`, `COMMIT_UNKNOWN`, `CANCELLED_BEFORE_COMMIT`, `CONFLICT`. No other state is inferred.

### 6.2 Required transition order

1. Persist EgressIntentV1 with exact binding and idempotency identity.
2. Reserve one-use disclosure and provider-capacity permits; obtain exact owner reservation receipts. Reservation is not consumption and not permission to send.
3. Persist EgressTicketV1, linking the intent and every reservation receipt, before consuming either one-use permit.
4. Immediately at the actual egress boundary, execute one DispatchAuthorizationCommit. It compares current principal/scope/consumer/purpose/recipient, source/parent lineage, policy, visibility, deletion and permit revocation/expiry/one-use revisions; on success it consumes the prepared permits and establishes the one-way possible-escape fence.
5. Only after the commit receipt may the dispatcher invoke the physical send, once, for that exact ticket and route.
6. Settle only from an exact effect terminal receipt or an exact no-escape receipt. Unknown outcome remains POSSIBLY_ESCAPED/COMMIT_UNKNOWN and retains all applicable charges.

### 6.3 Single serialization authority

A `DispatchFenceAuthority` and its durable `DispatchFenceLogV1` are required to provide the ordering point between final authorization, permit consumption, revoke/delete/quarantine and the possible-escape fence. Their actual issuer and owner remain OWNER_UNKNOWN until appointed.

`DispatchFenceLogRecordV1` contains log authority/incarnation, strictly monotonic log sequence, previous-record digest, event kind (`PREPARE_SET`, `PREPARED_ALL`, `REVOCATION`, `DELETION`, `QUARANTINE`, `COMMIT`, `ABORT`), exact ticket and binding digests, required-owner-set digest, sorted prepared-permit receipt references, currentness/revocation revision vector, decision and append receipt. A ticket may have at most one terminal COMMIT or ABORT decision. COMMIT is valid only after PREPARED_ALL for the exact owner set; an ABORT after COMMIT is invalid. All revocation/deletion/quarantine events that can affect that ticket are appended in the same ordered log. Log gaps, duplicate sequence, conflicting previous digest or incomparable issuer epoch make the decision UNKNOWN and prevent send.

When all participating issuers can commit through one authority transaction, that transaction is the linearization point. When disclosure, capacity, policy/deletion and dispatch are separate authorities, R6 does not call their operations atomic. They must use this durable prepare/commit/fence protocol:

1. Each issuer independently writes a PREPARED receipt for the exact ticket/binding/revision vector and marks its one-use reservation as held against competing use. A prepared reservation is not yet permission to send.
2. The dispatch coordinator appends PREPARED_ALL to DispatchFenceLogV1 only after it has verified every required prepare receipt and the complete owner set.
3. Revocation/deletion events and the final dispatch decision are ordered in the same append-only fence log by one monotonic log sequence. Each participating issuer must honor that sequence and must not independently treat an older prepared receipt as send permission.
4. The coordinator rechecks each issuer's currentness/revocation revision and appends exactly one COMMIT or ABORT decision. COMMIT consumes the prepared one-use reservations and creates the irreversible POSSIBLY_ESCAPED fence. ABORT retains/compensates the exact reservations through their owners and prohibits send.
5. Missing issuer response, incomparable sequence, conflicting decision or coordinator crash before a durable COMMIT receipt yields RECONCILING/COMMIT_UNKNOWN and no send. A committed decision is never silently rolled back or reused for a second send.

This distributed protocol is a durable total-order protocol, not a claim that several independent authority transactions are one atomic transaction. If every participating issuer cannot consult and honor the same fence-log order, dispatch is rejected. A cache of old authorization state or a set of individually valid receipts does not substitute for the shared ordering point.

A revocation/deletion ordered before the durable COMMIT decision prevents commit and send. A revocation/deletion ordered after COMMIT cannot declare the already committed attempt unsent; the attempt remains POSSIBLY_ESCAPED until its original ticket receives terminal evidence. No new send or replacement attempt may be created while the original effect is unresolved.

### 6.4 Crash-cut recovery table

| Crash cut | Durable state | Recovery result | Retry/release rule |
|---|---|---|---|
| Before intent persistence | No intent/ticket/permit reservation | NOT_CREATED | New intent may be created with a new operation identity |
| After intent, before reservation | INTENT_PERSISTED | Resume same intent or cancel before commit | No send; no consumed permit |
| After one or more reservations | PERMITS_RESERVED, incomplete owner vector | RECONCILING | Keep reservations charged; complete or compensate exact reservation IDs |
| After all reservations, before ticket | PERMITS_RESERVED | Reconstruct/persist ticket from exact intent/reservation receipts or cancel with owner-confirmed releases | No send; no consume; no charge release without owner receipts |
| After ticket, before DispatchAuthorizationCommit | TICKET_PERSISTED | Revalidate currentness and permits; commit once or cancel before commit | No send is permitted without the commit |
| After DispatchAuthorizationCommit, before send call | POSSIBLY_ESCAPED | COMMIT_UNKNOWN unless an exact dispatcher NO_ESCAPE receipt proves the send invocation did not occur | No replacement attempt; retain charges/effect obligation |
| During or after physical send, before external receipt | POSSIBLY_ESCAPED | COMMIT_UNKNOWN | Retain charges; reconcile original ticket only |
| After external terminal receipt | EFFECT_CONFIRMED or NO_ESCAPE_CONFIRMED | Verify receipt against original ticket and authority sequence | Settle only the matching effect/resource obligations |

A no-escape result requires a signed receipt from the actual egress boundary that proves the exact ticket did not invoke the send operation. Process exit, timeout, missing callback, broker ACK absence or author summary is not that receipt. A late callback may settle only the original ticket/attempt and cannot retarget or revive it.

### 6.5 F04 status

This is the proposed normative resolution for the R5 ordering gap. The actual dispatch authority, revocation/deletion issuers, provider boundary and terminal receipt owners remain OWNER_UNKNOWN. Crash-cut tests and proofs are NOT RUN. **F04 remains OPEN.**

---

## 7. F05 — CacheCurrentnessManifestV1 and CacheHitUsePinV1

### 7.1 Currentness manifest

`CacheCurrentnessManifestV1` contains cache ID/incarnation, entry ID/digest, graph generation/cut, exact tenant/scope incarnation, and a sorted RevisionVectorV1 covering every applicable current authority: principal/delegation, ACL, PolicyRevision, visibility/read boundary, source lineage, every parent lineage, deletion frontier and cache-currentness authority.

The vector must be complete for the operation class. A missing, stale, forked or incomparable authority revision makes the manifest UNKNOWN and rejects protected use.

### 7.2 Pin record and serialization

`CacheHitUsePinV1` contains pin ID, exact cache entry identity/digest, operation/attempt, OperationBindingV1 digest, consumer/purpose/recipient, manifest digest, complete currentness vector, pin authority/incarnation, owner sequence and one-use state.

A single `CacheUseFenceAuthority` must serialize pin acquisition/consumption against invalidation/currentness updates. The owner of that authority remains OWNER_UNKNOWN until appointed. Every relevant ACL, policy, visibility, source/parent and deletion authority must publish its monotonic currentness update into the serialized manifest domain; if an authority cannot be represented there, protected cache hit is unavailable.

The compare-and-consume operation occurs at the protected cache-use boundary, not as a long-lived preauthorization. It atomically compares the full manifest vector with current authority revisions and consumes one exact operation-bound use:

- If invalidation/currentness change linearizes first, reject the hit.
- If the exact use commit linearizes first, the one protected use for the pinned operation/attempt is ordered before the later invalidation; no other waiter, recipient, scope, attempt or turn may inherit the pin.
- If revisions are missing or incomparable, reject/UNKNOWN.
- There is no stale-serving third path.

Pin terminal states are `ACQUIRED`, `CONSUMED`, `ABORTED`, `RELEASED`, `EXPIRED`, `INVALIDATED`, `CONFLICT`. Every terminal transition has an exact owner receipt and monotonic sequence. Pin release does not settle another retained payload, serialized copy, queue item or external effect.

**F05 remains OPEN** pending appointment of the currentness authority and later independent race verification.

---

## 8. F06 — Total restore/rollback transition contract

This section replaces the R5 assertion of totality with a closed state/event vocabulary, allowed transitions and conservative default semantics.

### 8.1 State registry

The V1 state registry is:

`NEW`, `QUIESCING`, `QUIESCED`, `QUIESCED_BLOCKED`, `DRAIN_RECONCILING`, `DRAINED`, `RESTORE_STAGING`, `REPLAYING`, `VALIDATING`, `READY_TO_SERVE`, `SERVING`, `SERVING_UNKNOWN`, `ROLLBACK_STAGING`, `ROLLED_BACK`, `QUARANTINED_NON_SERVING`, `ABANDONED_NON_SERVING`.

Unknown state codes are invalid and map to QUARANTINED_NON_SERVING. ROLLED_BACK, QUARANTINED_NON_SERVING, ABANDONED_NON_SERVING and SERVING_UNKNOWN are non-serving states. DRAINED is not an authorization or serving grant.

### 8.2 Event registry

The V1 event registry is:

`START`, `QUIESCE_REQUEST`, `QUIESCE_COMPLETE`, `BLOCKER_FOUND`, `RECONCILE_REQUEST`, `ALL_BLOCKERS_TERMINAL`, `RESTORE_BEGIN`, `STAGING_COMPLETE`, `REPLAY_PROGRESS`, `REPLAY_COMPLETE`, `VALIDATION_PASS`, `VALIDATION_FAIL`, `PUBLISH_COMMIT`, `ROLLBACK_BEGIN`, `ROLLBACK_VALIDATED`, `FENCE_REVOKED`, `RECEIPT_CONFLICT`, `TIMEOUT`, `CRASH`, `RESTART`, `LATE_CALLBACK`, `ABANDON`, `UNKNOWN_EVENT`.

Every event includes immutable operation/attempt/state-generation identity, issuer/incarnation, sequence, exact scope/generation, event payload digest and receipt identity.

### 8.3 Allowed transition table

| Current state | Event | Guard | Next state / result |
|---|---|---|---|
| NEW | START | exact operation and scope established | QUIESCING |
| QUIESCING | QUIESCE_COMPLETE | all admission stops acknowledged; no unclassified worker | QUIESCED |
| QUIESCING | BLOCKER_FOUND | one or more active/unresolved obligations | QUIESCED_BLOCKED |
| QUIESCED_BLOCKED | RECONCILE_REQUEST | exact blocker census available | DRAIN_RECONCILING |
| QUIESCED | RECONCILE_REQUEST | exact blocker census available | DRAIN_RECONCILING |
| DRAIN_RECONCILING | ALL_BLOCKERS_TERMINAL | complete census and terminal owner receipts for every obligation | DRAINED |
| DRAINED | RESTORE_BEGIN | approved restore operation, current authority and resource admission | RESTORE_STAGING |
| RESTORE_STAGING | STAGING_COMPLETE | staged immutable generation and all input receipts complete | REPLAYING |
| REPLAYING | REPLAY_PROGRESS | complete contiguous commit-group prefix only | REPLAYING |
| REPLAYING | REPLAY_COMPLETE | pinned cut and all required partitions complete | VALIDATING |
| VALIDATING | VALIDATION_PASS | all owner and independent predicates present | READY_TO_SERVE |
| VALIDATING | VALIDATION_FAIL | failure is durable and scope-bound | QUARANTINED_NON_SERVING |
| READY_TO_SERVE | PUBLISH_COMMIT | one target-side CAS; exact generation, currentness, fence, reservation and receipt vector match | SERVING |
| SERVING | QUIESCE_REQUEST | stop/maintenance is authorized and fenced | QUIESCING |
| SERVING | FENCE_REVOKED | relevant currentness/fence receipt lost or revoked | SERVING_UNKNOWN; block new protected use |
| any non-serving state | ROLLBACK_BEGIN | exact operation/attempt and rollback authority | ROLLBACK_STAGING |
| ROLLBACK_STAGING | ROLLBACK_VALIDATED | prior serving generation/cut validated and obligations retained/settled | ROLLED_BACK |
| any non-serving state | ABANDON | explicit authorized terminal decision; all obligations retained | ABANDONED_NON_SERVING |
| any state | RECEIPT_CONFLICT | conflict is authenticated and scope-bound | QUARANTINED_NON_SERVING |
| any state | TIMEOUT / CRASH / RESTART | durable recovery cut can be reconstructed | QUARANTINED_NON_SERVING pending reconciliation |
| any state | LATE_CALLBACK | exact original attempt/ticket identity and monotonic receipt sequence | record only against original operation; no state resurrection |

### 8.4 Total function and guard precedence

For every current-state/event pair, the transition function returns exactly one of:

- `APPLIED(nextState, durableActions, transitionReceipt)`;
- `REJECTED_NO_CHANGE(currentState, reasonReceipt)`, only where the event is known, its guard is definitively false and leaving the current state unchanged is safe;
- `QUARANTINED(nextState, retainedObligations, transitionReceipt)`, where the state/event/guard/evidence is unknown, incomplete, conflicting, stale, incomparable or not reconstructible.

The precedence is: parse/schema validity → immutable identity/scope match → authority/incarnation currentness → fence/currentness check → required owner-set completeness → state-specific guard → durable transition write → transition receipt. No later guard may override a failed earlier guard.

An unrecognized event, unknown enum, missing receipt, conflicting receipt, unknown guard or incomparable revision never takes an APPLIED path. If the current state is SERVING, a security/currentness ambiguity immediately moves to SERVING_UNKNOWN and blocks new protected operations; it cannot remain silently SERVING. In other states, ambiguity moves to QUARANTINED_NON_SERVING.

A definitively false guard may reject without state mutation only if no protected operation can proceed and all obligations remain retained. Every rejection is durably auditable and idempotent for the same event identity/digest.

### 8.5 DRAINED and SERVING predicates

DRAINED requires a full exact-scope/generation blocker census over every declared owner and sink, plus terminal receipts or explicitly retained obligations for every resource, pin, DB session/snapshot, queue/payload copy, effect, generation and tombstone. A zero count without a complete census is not DRAINED.

SERVING is reachable only through the single guarded target-side publication commit from READY_TO_SERVE. The commit requires: exact canonical cut, complete replay prefix, validated immutable generation, current principal/policy/deletion state, all required owner receipts, complete resource settlement vector, no unresolved blocker, matching reservation and fence, and a target-side compare-and-publish against the exact current generation. A pre-check is advisory and cannot replace the target-side CAS.

Rollback and quarantine retain obligations. They cannot erase data copies, pins, charge vectors, receipt history or possible external effects.

**F06 remains OPEN** until an independent verifier establishes totality of the declared state/event function and owners supply all required authorities. No model check or restore execution was run here.

---

## 9. F07 — InstructionTaintV1 lattice and transfer rules

### 9.1 Domain

`InstructionTaintV1` is a pair:

- `atoms`: a sorted unique set of typed taint atoms; and
- `completeness`: `COMPLETE` or `UNKNOWN`.

A taint atom identifies an exact contributing source/derivation reference and one registered instruction-risk label. The initial V1 risk labels are `DATA_ONLY` and `MAY_CONTAIN_INSTRUCTIONS`. `UNKNOWN` is represented by completeness UNKNOWN and dominates any finite atom set. A missing/unsupported source or transform cannot be represented as an empty complete set.

The partial order is set inclusion for complete values, with every UNKNOWN-completeness value above every COMPLETE value. The join is:

`join(a,b) = (canonicalUnion(a.atoms,b.atoms), COMPLETE)` only when both operands are COMPLETE and all atoms are valid; otherwise the result is `(canonicalUnionKnownAtoms, UNKNOWN)`.

Join is deterministic, associative, commutative and idempotent. It is monotonic: no ordinary transform may reduce atoms or change UNKNOWN to COMPLETE.

### 9.2 Transfer

Every producer/transform declares a versioned transfer rule: extraction, relation creation, summarization, embedding, ranking, score/association update, serialization, alias creation, cache materialization and turn carryover. The output's taint is the join of every contributing input taint and the transform's own registered taint atom. If span attribution is lost, the complete union of all contributing inputs is carried.

A transform without a registered rule, missing lineage, malformed taint or unknown atom yields completeness UNKNOWN. Tainted text remains data, never tool instruction, authority or policy. Digest verification proves integrity only; it does not lower instruction taint. R6 defines no implicit declassification operation. Any future declassification requires a separate explicit owner-approved contract and cannot be smuggled into a transform.

A WMA turn carryover contains reference and taint only; authorization and protected payload are not carried. The next turn re-admits the reference under current authority and deletion state.

**F07 remains OPEN** pending owner-approved atom registry, producer inventory and independent algebra/transfer verification.

---

## 10. F08 — ResourceDimensionV1, allocation conservation and charge settlement

### 10.1 Typed capacity allocation

`ResourceDimensionV1` contains owner authority/incarnation, physical boundary reference, dimension ID, unit ID, quantum definition and registry revision. The actual values remain owner-controlled.

`CapacityAllocationV1` contains allocation ID/incarnation, parent allocation ID where applicable, owner, operation/attempt, exact security-context digest, resource dimension, non-negative unsigned-64-bit amount in the declared quantum, exclusive-child references, unique shared/COW allocation references, parent residual amount, state and monotonic owner sequence.

A capacity equation is valid only when every term has the same owner-defined dimension, unit, quantum, boundary/incarnation and canonical cut. Arithmetic is checked; overflow, underflow, mixed units, missing parent, duplicate allocation identity or incomparable cut quarantines without decrement.

### 10.2 Partition conservation

For each declared parent allocation and one exact dimension:

`Q_parent = Σ(Q_exclusive_children) + Σ(Q_unique_shared_allocations) + Q_parent_residual`

The shared/COW sum is over unique allocation IDs, not references. A shared allocation referenced by multiple children is counted exactly once. The same identity may not be counted once as exclusive and again as shared.

Split/merge/reserve/commit/consume/retain/release are typed state transitions. Each transition contains the exact pre-state digest, post-state digest, owner receipt, sequence and operation identity. Split must preserve the equation; merge must consume the exact child set; duplicate or stale transitions are rejected. A unit change creates a new dimension/capacity lineage and cannot be silently converted.

### 10.3 Capacity partition versus lifecycle charge

Capacity partition and lifecycle charge remain distinct ledgers linked by stable allocation/charge IDs. Each lifecycle class has its own owner, dimension, acquire/transfer/release event, terminal receipt, verifier and retention horizon. A capacity release does not release a DB snapshot, reader pin, cache payload, serialized copy, queued payload, outbox event or recipient attempt unless that exact owner issued its terminal receipt.

The settlement algebra in §5 applies to the lifecycle charge vector; the conservation equation in §10.2 applies to capacity partition. A receipt cannot be reused across those domains.

**F08 remains OPEN.** Physical boundaries, units, limits, actual owners and measured overlap remain OWNER_UNKNOWN until supplied by authoritative owners.

---

## 11. F09 — CompletionProofV1, total ordering and WMA Top-K closure

### 11.1 Score and tie contract

For one pinned profile/operator revision, a candidate score is a signed fixed-width integer in the profile's declared score quantum. Floating NaN, infinity, locale-sensitive numeric text and implicit rounding are not valid V1 scores. Overflow or unit mismatch makes the result PARTIAL/UNKNOWN.

The total candidate order is:

1. score descending;
2. canonical candidate identity bytes ascending;
3. candidate incarnation bytes ascending.

All three terms are required. Equal score is not enough to close an unvisited candidate; its complete tie key must prove it cannot outrank the Kth retained candidate.

### 11.2 Proof record

`CompletionProofV1` contains:

- exact candidate-universe witness and digest;
- pinned profile, scoring function and operator registry revisions;
- K, retained candidate IDs/incarnations and each canonical score;
- exact Kth boundary candidate and full tie key;
- unvisited frontier/cursor and the source revision vector;
- per-operator upper-bound record and arithmetic rule;
- source/parent lineage and support evidence;
- owner/debit receipts and their currentness;
- independent verifier identity, result and closure digest.

Each operator's upper-bound rule is a versioned registry entry. Its typed `OperatorUpperBoundV1` record contains operator ID/revision, exact input/frontier digest, candidate-universe witness digest, maximum score as the same fixed-width score type, tie-key bound or explicit UNKNOWN, arithmetic/profile digest, proof-evidence digest and owner receipt reference. The rule must prove a conservative maximum score and tie key for every candidate in the unvisited frontier under the pinned arithmetic and profile. An operator with no registered conservative rule cannot contribute to COMPLETE. The proof record binds the registry revision and cannot be reused after an operator/profile/frontier change.

### 11.3 Closure predicate

A Top-K result is COMPLETE only if:

- the authority-candidate universe is VERIFIED_COMPLETE for the same operation/scope/revision;
- all retained candidates are unique, admitted and lineage-valid;
- every unvisited frontier item is covered by a complete conservative bound;
- for every unvisited candidate, either its upper score is strictly below the Kth score, or its full tie key proves it cannot outrank the Kth candidate;
- scoring/profile/operator revisions, arithmetic, debit evidence and source lineage remain current;
- the independent verifier reconstructs the frontier and recomputes closure from immutable evidence.

A missing candidate, equal-bound unresolved tie, invalid arithmetic, missing bound, unknown operator, profile change, debit mismatch, timeout or exhausted local queue is PARTIAL/UNKNOWN, never COMPLETE.

**F09 remains OPEN** pending owner-approved scoring/operator registry and independent verifier reconstruction.

---

## 12. F10 — FairnessCohortV1 and liveness measurement structure

### 12.1 Immutable cohort

`FairnessCohortV1` contains cohort ID/revision, eligibility-predicate revision, exact eligibility linearization event, monotonic clock domain/epoch, immutable member set and digest, canonical request IDs, attempt IDs, inclusion time/sequence, explicit exclusion reason where applicable, source event cut and issuer receipt.

Eligibility is evaluated once at the declared linearization event. A request that enters the cohort cannot be retroactively removed from its denominator because it later times out, retries, is deferred, cancelled or receives nested child work. A cohort amendment creates a new version and digest; it does not rewrite the previous cohort.

### 12.2 Clock and progress

Age is derived from the same owner-defined monotonic clock domain/epoch and immutable event sequence. A clock restart, epoch change, incomparable time source or missing inclusion event makes age UNKNOWN until an owner-backed mapping reconstructs continuity. No wall-clock subtraction or assumed clock synchronization is allowed.

Useful service progress is a typed owner-approved event for the declared service unit. Dequeue, transport ACK, queue removal or worker acceptance is not progress by itself. The service unit and its owner remain UNKNOWN until appointed.

### 12.3 Denominator rules

- A request enters the denominator once at eligibility linearization.
- Retries and attempt changes remain attached to that request; they do not silently create a new cohort member.
- Cancellation, timeout, reject or defer after eligibility remain represented in the original cohort with their explicit outcome.
- A child operation is not a new cohort member unless it independently satisfies the same versioned eligibility predicate and receives its own eligibility event.
- Rejection/defer before eligibility is excluded only with a typed authenticated reason.
- Missing terminal outcome leaves the request unresolved in the cohort; it is not deleted from the denominator.

No service-share, starvation, queue-wait or privacy budget number is introduced. Those targets remain owner-controlled.

**F10 remains OPEN** pending clock, eligibility, service-unit and fairness-policy owners plus independent reconstruction.

---

## 13. F11 — Scalar oracle and row-level traceability matrix

### 13.1 Oracle contract

`ScalarOracleV1` is a deterministic typed transition model with a versioned state registry, event registry, initial conditions, canonical field/receipt schemas, guard precedence, durable-write cutpoints, replay/conflict rules, terminal algebra and expected result format.

Each oracle step consumes one canonical event with immutable operation/attempt/security-context identity. It emits exactly one of APPLIED, REJECTED_NO_CHANGE or QUARANTINED, plus the exact state delta, retained-obligation vector and receipt references. The oracle must not import authorization from a test harness, model score, fixture annotation or operator override.

### 13.2 Required F01–F11 rows

| Finding | Typed object / guard | Invariant | Required adversarial schedule | Expected scalar result | Owner evidence | Independent closure predicate |
|---|---|---|---|---|---|---|
| F01 | OperationBindingV1; field registry, presence and digest guards | Same typed value has exactly one canonical byte representation | Missing/duplicate/reordered field; N/A misuse; unknown enum; trailing bytes; overflow | Reject binding; no protected use | Identity and issuer registry | Independent encoders/decoders reproduce exact bytes and digest |
| F02 | AuthorityCandidateCompletenessWitnessV1; page/cursor/revision/end-proof guards | No omission, duplication, fork or stale universe can become COMPLETE | Missing page; duplicate candidate; forked cursor; stale registry revision; false end marker | UNKNOWN / NO-GRANT; fallback not suppressed | Registry and candidate-set owner | Independent reconstruction exactly matches authoritative universe |
| F03 | OwnerSetWitnessV1 and OwnerDispositionVectorV1; total aggregate function | No incomplete/conflicting owner vector releases a charge | Missing owner; empty vector; stale sequence; duplicate; changed digest; late receipt | RECONCILING / RECONCILING_UNKNOWN; retain charges | Per-dimension owner roster | Independent function returns same state for every legal vector |
| F04 | EgressIntent/Ticket/EffectState; DispatchAuthorizationCommit and escape fence | No consumed permit is lost/reused; no possible escape is declared unsent | Crash at every row in §6.4; revoke-before/after commit; late callback | No-send only with exact receipt; otherwise POSSIBLY_ESCAPED/COMMIT_UNKNOWN | Permit, dispatch, recipient and effect owners | One total ordering point or independently verified equivalent protocol |
| F05 | CacheCurrentnessManifestV1 and CacheHitUsePinV1; compare-and-consume guard | Invalidation first rejects; pin first permits only exact use | Invalidation-before-pin; pin-before-invalidation; changed deletion/policy/scope; duplicate release | Reject or one exact operation-bound use; otherwise UNKNOWN | ACL/policy/deletion/cache-currentness issuers | Independent race reconstruction and terminal pin receipt |
| F06 | Restore state/event registry and TransitionResult | Every state/event/guard has one deterministic outcome; SERVING only after full guarded commit | Every allowed transition, invalid event, timeout, crash, restart, conflict and late callback | APPLIED, REJECTED_NO_CHANGE or QUARANTINED by §8.4 | Fence, blocker, resource and effect owners | Totality check over full declared state/event domain |
| F07 | InstructionTaintV1; monotonic join and transform rule | No approved transform lowers taint or converts UNKNOWN to COMPLETE | Span loss; unknown transform; alias; embedding; summarize; turn carryover | Union or UNKNOWN; never instruction authority | Canonical taint atom/transform registry | Independent algebra and producer inventory agree |
| F08 | ResourceDimensionV1/CapacityAllocationV1; split/merge/settlement guards | Parent capacity equals unique children + unique shared allocations + residual | Duplicate shared reference; double release; mixed unit; overflow; parent ABA | Preserve conservation or quarantine without decrement | Physical-boundary and allocation owners | Independent reconciliation from owner receipts |
| F09 | CompletionProofV1; candidate frontier and total tie comparator | No unvisited candidate can outrank Kth item on COMPLETE | Equal score; equal upper bound; unknown tie; changed profile; overflow; missing candidate | PARTIAL/UNKNOWN unless total comparator proves closure | Scoring/profile/operator/debit owners | Independent recomputation of all bounds and frontier |
| F10 | FairnessCohortV1; eligibility and progress event | Cohort denominator and age are immutable/reconstructible | Retry/cancel/defer/child/restart/clock-epoch change | Retain cohort member; age UNKNOWN if incomparable | Eligibility, clock and service-unit owners | Independent cohort/denominator reconstruction |
| F11 | ScalarOracleV1; traceability row and evidence status | Every finding maps to an invariant, schedule, result, owner evidence and verifier | Missing trace row, stale schema, author-only expected result, unexecuted scenario | INCOMPLETE / NO-GO; never VERIFIED | Schema and closure-decision owners | Independent row-by-row reconstruction for F01–F11 |

Each row is itself versioned and includes the exact R5/R6 clause, physical-line anchor, transition ID, initial state, operation class, owner-evidence reference, verifier reference and closure predicate. A blank cell is UNKNOWN, never NOT_APPLICABLE by inference.

### 13.3 A31–A41 schedule linkage

The eleven schedules A31–A41 map in order to F01–F11. The mapping is a design traceability requirement only. Every schedule remains `DESIGN ONLY / NOT RUN / NOT AUTHORIZED` until a separate execution task, approved isolated target, explicit proof/test authority and immutable evidence package exist. This R6 document creates no runner and executes no scenario.

### 13.4 Evidence maturity

The only allowed evidence statuses are `CONTRACT`, `OWNER_EVIDENCE`, `INDEPENDENT_VERIFICATION`, `EXECUTED`, `VERIFIED` and `UNKNOWN`. A row cannot advance status because an author wrote a clause, because a document passed report-quality review, or because an artifact has a clean hash. Each promotion requires its own referenced evidence and verifier predicate.

**F11 remains OPEN** until the complete row matrix is filled with actual owner evidence and independently reconstructible results.

---

## 14. H3 finding reconciliation and global no-go boundary

| H3 finding | R6 proposed amendment | Status after drafting |
|---|---|---|
| F01 | §§2–3: canonical primitives, fixed field registry and byte grammar | OPEN — independent review and owner evidence pending |
| F02 | §4: page/cursor/end-of-universe witness and revision-race fence | OPEN |
| F03 | §5: complete owner set and total settlement function | OPEN |
| F04 | §6: ticket-before-consume, commit/escape fence and crash-cut table | OPEN |
| F05 | §7: currentness manifest and compare-and-consume pin | OPEN |
| F06 | §8: closed state/event registry and total conservative transition result | OPEN |
| F07 | §9: taint lattice and monotonic transfer | OPEN |
| F08 | §10: typed dimensions, allocation identity and conservation | OPEN |
| F09 | §11: score/tie order and CompletionProof closure | OPEN |
| F10 | §12: immutable cohort, clock and denominator rules | OPEN |
| F11 | §13: scalar oracle and finding-by-finding matrix | OPEN |

R6 is a proposed correction package, not a claim that the gaps are closed. H3 must independently review this exact R6 hash before H1 and H2. H1 then reviews security/privacy/tenant isolation. H2 then reviews consistency/resource/SRE and crash/recovery. All three reviews must use the same R5+R6 combined contract and the same R6 exact hash; no review verdict transfers to a corrected successor hash.

All source H1/H2/H3 ledgers remain independent and OPEN. H1 R2/WMA HIST-EG-P0 remains OPEN and was not freshly reproduced; H1 inherited findings remain OPEN. H2 pre-audit P0=0/P1=2/P2=3/P3=0 remains OPEN; A1–A12 remain DESIGN ONLY/NOT RUN. H2 R5 P0=0/P1=4/P2=5/P3=1 remains OPEN. H3 F01–F11 P0=0/P1=6/P2=5/P3=0 remain OPEN until independent review and subsequent evidence. No combined severity total is computed.

O32 remains UNKNOWN. O38 remains NOT APPROVED. OD-R4-01..16 remain OWNER_UNKNOWN / OPEN until real owner appointment and durable evidence. Protected Evidence Graph consumption remains blocked by HIST-EG-P0. Protected payload fast-cache remains blocked until its currentness/use/deletion gates are evidenced. Retained projection-backed WMA remains blocked until replay, resource, topology, restore and proof gates pass.

**Global boundary:** DESIGN ONLY; no implementation or production changes authorized; Gate 3 NOT PASSED; Stage B NO-GO / NOT STARTED; disposable target NOT QUALIFIED; Stage C EXCLUDED. No tests, proofs, model-checks, fixtures, builds, benchmarks, runtime, database, SQL, host, VM, network, restore, deployment or indexing work was performed or authorized by this draft.

---

## 15. Review protocol for this exact R6 successor

The exact review package is the combination of:

- R5 base: `architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md`, SHA-256 `3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a`;
- R6 overlay: this file at its final immutable SHA-256;
- H3 predecessor formal review: `architecture-renewal/h3/86_R5_INTEGRATED_SUCCESSOR_FORMAL_REVIEW_H3_20261125.md`, SHA-256 `c0ee340674b3221a79428f5af3da4d30dc6086d4b57fd991ad20c1ed4636aafd`.

The new H3 review is first and checks that each F01–F11 gap is materially addressed in the R6 overlay, that the schemas and transitions are internally consistent, and that the R5/R6 combined reading has no unresolved permissive conflict. H1 then receives a separate exact-hash review focusing on canonical identity binding, authority/candidate completeness, privacy/deletion currentness, taint, cache use, egress and observer boundaries. H2 then receives a separate exact-hash review focusing on settlement, resource conservation, builder/DB admission, fencing, replay, fairness and restore/recovery.

Each review requires its own official READ leases on both R5 and R6, six-field PRE/POST, complete sequential readback to exact EOF for each input, sole output path, full output readback/EOF, marker scan, official lease release and exact-path ZERO_LOCK. Reviewers must not inspect individual annex sources, R4 base or prohibited Crosswalk R2 D2 lines 201–386/derivatives. H1 cannot start until H3's R6 review is accepted by H0. H2 cannot start until H1's R6 review is accepted by H0. A queued message or mailbox ACK is not a TaskCtl claim, content read or review completion.

Any correction produces a new immutable R6 successor hash; no in-place edits are permitted after the review chain begins.

---

**End of R6 additive formal successor overlay.**  
**Disposition at creation: DESIGN ONLY / NOT ACCEPTED / NOT ADOPTED / NOT FROZEN.**

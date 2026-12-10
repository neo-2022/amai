# H1 Proposal — R5 Security/Privacy Normative Amendments

**TaskCtl:** AMAI-20261124-12f9fdda  
**Parent:** AMAI-20261111-8091f46a  
**Role:** H1 — security, privacy, tenant isolation, trust boundaries  
**Date:** 2026-11-24  
**Document type:** design-only normative amendment proposal for successor R5  
**Status:** PROPOSED / NOT ADOPTED / NOT FROZEN / NOT IMPLEMENTED  
**Technical disposition carried forward:** MODIFY / WITHHOLD — NOT ACCEPTED  
**Findings carried forward:** P0=0 / P1=6 OPEN / P2=4 OPEN / P3=0

---

## 0. Purpose, authority and scope

This document proposes normative successor-contract text for the six P1 and four P2 findings recorded in the H1 R4 security/privacy report and its H1 closure evidence matrix. It is not a new audit, a revised severity assessment, an implementation specification approved by owners, a security signoff, an adoption/freeze decision, or an implementation authorization.

The proposed MUST/MUST NOT language below is draft material for H0 and the relevant functional owner classes to review. It has no operative force until the successor contract is explicitly reviewed and adopted through the project's governance process. This proposal does not assign named owners, invent OD identifiers, select numeric privacy parameters, or claim that any registry, receipt, state machine, control or verifier already exists in implementation.

### 0.1 Sole inputs and custody

Only these two H1-authored documents were used:

1. **H1 R4 report:** architecture-renewal/h1/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_H1_SECURITY_PRIVACY_REVIEW_20261123.md  
   SHA-256: d2c76c9bb54d379d97ceba7601058832c7f69b7b25797aeb7117eff757e25a3a  
   558 physical lines; 55 850 bytes; regular file; mode 0600; inode 113118851; device 66306.

2. **H1 R4 closure matrix:** architecture-renewal/h1/84_R4_SECURITY_FINDINGS_CLOSURE_EVIDENCE_MATRIX_20261124.md  
   SHA-256: 7a3711b0c7654832214ec8baf85dd8a30bda9d4d8031f27a235ef8fd8830a711  
   700 physical lines; 64 192 bytes; regular file; mode 0600; inode 111019391; device 66306.

Both inputs were leased atomically in one official claim operation. Each was read sequentially from line 1 through its final physical line; empty EOF was confirmed at offsets 559 and 701 respectively. PRE and POST fingerprints matched all six required fields for both inputs. Both leases were released using the official release procedure; independent exact-path lock census returned zero for each input.

No other project file, source, report, specification, owner docket or derivative was read. No Crosswalk R2 D2 blocked range was read.

### 0.2 Immutable disposition and non-claims

This proposal preserves, without regrading or closing any finding:

| Item | Carried-forward status |
|---|---|
| P0 | 0 |
| P1 | 6 — OPEN |
| P2 | 4 — OPEN |
| P3 | 0 |
| Technical disposition | MODIFY / WITHHOLD — NOT ACCEPTED |
| O38 | NOT APPROVED |
| Legacy reinforcement | LEGACY_DISABLED |
| ActualUse receipt | NOT IMPLEMENTED |
| H1 security signoff | NOT GRANTED |
| Owner adoption / freeze | NOT GRANTED |
| Implementation authority | NONE |
| Gate 3 | NOT PASSED |
| Stage B | NOT STARTED / NO-GO |
| Disposable target | NOT QUALIFIED |
| Stage C | EXCLUDED |

All adversarial schedules in the source report and all closure schedules in the matrix remain DESIGN ONLY / NOT RUN. This proposal itself has not been implemented, tested, proven, model-checked, benchmarked or exercised at runtime.

### 0.3 Finding-to-proposal mapping

| H1 finding | Severity | R4 report anchors | Proposed R5 treatment |
|---|---:|---|---|
| H1-R4-P1-01 authority candidate universe | P1 | §§3.2, 4.1–4.5; 12.2 R4-01/R4-02; 12.3 R4-A01–A04; §14 items 1–3 | New completeness, cross-source verification and registry-race clauses |
| H1-R4-P1-02 total taint/join and real sinks/producers | P1 | §§5.1–5.4; 12.2 R4-10/R4-11; 12.3 R4-A05–A08; §14 items 4–5 | New total join, transform, inventory and final-boundary clauses |
| H1-R4-P1-03 one-use EgressTicket and permit stages | P1 | §4.5; §§6.2–6.7; §8.2; 12.2 R4-03/R4-07–R4-09; 12.3 R4-A08–A14 | New one-use ticket state machine and independent permit-lifecycle clauses |
| H1-R4-P1-04 CopyFence and retained/remote copies | P1 | §5.4; §§10.1–10.2; 12.2 R4-11/R4-20; 12.3 R4-A06/R4-A07/R4-A18/R4-A26; §14 item 5 | New producer completeness, typed erasure receipt and restore-fence clauses |
| H1-R4-P1-05 ActualUse and legacy writers | P1 | §9; 12.2 R4-12/R4-25; 12.3 R4-A28/R4-A29; §14 item 18 | New consumer predicate, causal receipt, verifier separation and legacy cutover clauses |
| H1-R4-P1-06 cache hit/read-use race | P1 | §§7.5–7.6; §8.2; 12.2 R4-13/R4-14; 12.3 R4-A15–A17 | New atomic hit/read-use fence and invalidation ordering clauses |
| H1-R4-P2-01 O38 observer/equivalence/channels | P2 | §5.5; §8.2; 12.3 R4-A30; §13; §14 item 16 | New observer profile, public-equivalence and cumulative leakage clauses |
| H1-R4-P2-02 telemetry privacy accountant | P2 | §5.3; §13; §14 item 16 | New privacy-unit, adjacency, composition, budget and accountant clauses |
| H1-R4-P2-03 field/representation catalog | P2 | §5.2; 12.2 R4-10; §14 item 17 | Preserve existing R4 registry shape; owner evidence only unless H0 finds the shape insufficient |
| H1-R4-P2-04 external error/fallback equivalence | P2 | §5.5; §8.2; 12.3 R4-A30; §13 | New canonical public mapping, fresh fallback admission and observer-equivalence clauses |

No OD identifiers are assigned by this proposal. OD mapping remains TBD for H0 wherever the two sole inputs do not provide an authoritative mapping. The R4-Axx and R4-xx references above are source-report scenario/requirement references, not OD identifiers.

---

## 1. Cross-cutting normative rules proposed for R5

### 1.1 Typed evidence and fail-closed interpretation

**Proposed normative text**

1. Every security/privacy decision MUST resolve to an explicit typed result. The result domain MUST distinguish VALUE, NOT_APPLICABLE, UNKNOWN, DENY and INVALIDATED where those outcomes are meaningful to the relevant contract.
2. UNKNOWN MUST NOT be coerced into NOT_APPLICABLE, absence, empty set, successful verification, Allow, zero contribution, zero disclosure, complete inventory or terminal success.
3. An omitted required field, missing issuer, stale revision, unknown incarnation, unverifiable completeness receipt, absent owner evidence or unavailable independent verifier MUST produce the contract-defined fail-closed result.
4. A consumer MUST reject a receipt whose subject, operation, attempt, object, recipient, channel, field set, revision, fence epoch or boundary does not match the current binding.
5. A receipt MUST NOT be reused across operation attempts, object incarnations, recipients, channels, purposes, source revisions or boundary stages unless the relevant clause explicitly defines that reuse as valid and proves it does not widen authority.
6. An owner attestation is primary evidence; it MUST NOT be treated as independent verification. The independent verifier MUST be separate from the component, issuer or process whose completeness or effect is being verified.

### 1.2 Common receipt envelope

**Proposed normative text**

Every new R5 receipt defined by this proposal MUST carry the typed fields required by its clause and a common evidence envelope containing:

- receipt type and schema revision;
- issuer identity and issuer incarnation;
- exact subject/object scope and object incarnation;
- operation binding reference and operation-binding digest, where operation-scoped;
- attempt/effect reference, where attempt-scoped;
- relevant registry/source revision and fence epoch;
- state/result and the exact boundary or transition being attested;
- monotonic position or owner-defined ordering evidence sufficient to establish the relevant transition order;
- predecessor/lineage reference and evidence digest sufficient to bind the receipt to its source evidence;
- explicit completeness scope and exclusions, where the receipt asserts inventory or enumeration completeness.

A verifier receipt MUST additionally identify the verified evidence digest, verifier identity/incarnation, verification scope, decision and unresolved exceptions. An issuer MUST NOT self-issue an independent-verification receipt for its own evidence.

The common envelope does not prescribe a cryptographic primitive, numeric budget, registry revision format or global owner identity. Those values MUST be defined and approved by the relevant owner class before the dependent capability can be enabled.

### 1.3 Operation and attempt binding continuity

**Proposed normative text**

All authority, taint, field-set, read, disclosure, serialization, dispatch, sink, cache-use, deletion and effect evidence participating in one protected operation MUST refer to the same canonical OperationBinding and attempt. A binding change that changes source revision, recipient, sink, channel, purpose, field set, authority snapshot, generation, deletion frontier or payload digest MUST invalidate every dependent permit whose approved scope no longer matches.

No later stage may infer permission solely from an earlier-stage Allow. Each boundary MUST validate its own current permit and its exact binding.

---

## 2. Proposed R5 clause: Authority candidate universe completeness

**Finding:** H1-R4-P1-01 / P1 / OPEN  
**R4 anchors:** §§3.2, 4.1–4.5; 12.2 R4-01/R4-02; 12.3 R4-A01–A04; §14 items 1–3.

### 2.1 Proposed normative text

1. For every operation, resource and execution phase, the authority-resolution process MUST define an authoritative source set from which all applicable authority candidates are enumerated.
2. The candidate universe MUST be derived from that source set for the exact operation/resource/phase scope. A snapshot MUST NOT claim completeness merely because the snapshot itself is immutable.
3. The resolution MUST preserve every discovered candidate and assign exactly one authenticated applicability outcome: VALUE, NOT_APPLICABLE or UNKNOWN. No candidate may be silently omitted. Conflicting or missing outcomes MUST resolve to UNKNOWN and block the dependent grant, permit or effect.
4. The resolution MUST produce an AuthorityCandidateUniverseCompletenessReceipt that binds:
   - exact operation/resource/phase scope;
   - the authoritative source set and query/filter scope;
   - registry identities, incarnations and revisions consulted;
   - the candidate set and its digest;
   - each excluded candidate and an owner-approved reason for exclusion;
   - the per-candidate applicability vector;
   - the source-generation/canonical-cut values and their domain-specific interpretation;
   - the issuer and the independent verifier;
   - the monotonic position at which completeness was established.
5. The independent completeness verifier MUST compare the candidate universe with the authoritative domain-owner and issuer sources. Re-reading only the coordinator's derived snapshot or the same cache/index that created it is not an independent completeness check.
6. For every authority domain, the owner MUST define the type, incarnation, revision and applicability semantics of its source-generation/canonical-cut value. NOT_APPLICABLE is valid only where a domain owner has explicitly approved the relevant rule. Missing, stale or uninterpretable source-generation data MUST resolve to UNKNOWN.
7. The snapshot MUST record the revision vector used for enumeration and verification. If any source revision, registry incarnation or candidate-universe revision changes before grant fan-out or the protected commit/effect boundary, the snapshot MUST be INVALIDATED. A new complete resolution is required; old permits MUST NOT survive by inheritance.
8. A protected operation MUST NOT proceed until every required authority domain has a verified complete candidate universe and every candidate has an authenticated applicability outcome.

### 2.2 Proposed state/transition model

| State | Entry condition | Allowed transition | Forbidden interpretation |
|---|---|---|---|
| DISCOVERY_PENDING | Exact operation/resource/phase scope established | ENUMERATING | Not an empty candidate set |
| ENUMERATING | Authoritative source set is being enumerated | ENUMERATED or UNKNOWN | Partial enumeration is not complete |
| ENUMERATED | Candidate set and source revision vector captured | CROSS_CHECK_PENDING | Immutable does not mean complete |
| CROSS_CHECK_PENDING | Independent source comparison underway | VERIFIED_COMPLETE or UNKNOWN | Owner attestation alone is not verifier evidence |
| VERIFIED_COMPLETE | Independent verifier confirms source-backed completeness and per-candidate outcomes | RESOLVABLE | Valid only for the exact revisions and scope |
| UNKNOWN | Source unavailable, candidate omitted, outcome unresolved or verification incomplete | New discovery after source repair | Never maps to Allow or NOT_APPLICABLE |
| INVALIDATED | Relevant revision/incarnation changes before dependent effect | New discovery | Old snapshot and dependent permits cannot be reused |

### 2.3 Proposed registry and receipt fields

Authority candidate record:
- authority-domain type;
- issuer identity/incarnation;
- candidate identity and candidate incarnation;
- operation/resource/phase applicability scope;
- source-generation/canonical-cut type and value;
- applicability state: VALUE, NOT_APPLICABLE or UNKNOWN;
- reason and evidence reference;
- registry revision.

Completeness receipt:
- authoritative source set and exact enumeration scope;
- consulted revision/incarnation vector;
- discovered candidate set digest;
- explicit exclusions and reasons;
- per-candidate result digest;
- independent cross-check references;
- verifier identity, result and evidence digest;
- monotonic completeness position.

### 2.4 Owner evidence and independent verification

**Owner evidence class:** owners of the authority domains and issuer registries; coordinator/fence owner for the aggregate snapshot. This proposal does not assign named owners.

Minimum owner evidence:
- approved authoritative source set per domain/scope;
- issuer/incarnation/revision semantics;
- complete candidate enumeration and per-candidate result vector;
- authenticated completeness receipt and exclusion reasons;
- domain-specific source-generation/canonical-cut semantics.

Independent verification evidence:
- cross-source completeness comparison;
- omitted-candidate and stale-replica detection;
- delayed authority response and changed-incarnation checks;
- registry-revision race evidence proving invalidation before protected effect;
- verifier result bound to the exact receipt and revision vector.

**Default:** UNKNOWN or INVALIDATED means no dependent grant, permit or effect. Missing candidates, sources, exclusions or verifier evidence leave this P1 finding OPEN.

---

## 3. Proposed R5 clause: Total taint join, transform propagation and actual sink/producer enforcement

**Finding:** H1-R4-P1-02 / P1 / OPEN  
**R4 anchors:** §§5.1–5.4; 12.2 R4-10/R4-11; 12.3 R4-A05–A08; §14 items 4–5.

### 3.1 Proposed normative text — total join

1. Every value and derived representation MUST carry the complete set of applicable security labels, provenance and typed policy bindings through all transformations to every output boundary.
2. The taint join MUST be a total, deterministic function for all supported input combinations. R5 MUST define the approved ordering and conflict behavior for each supported label axis and typed policy binding.
3. For confidentiality and integrity assurance, the join MUST preserve the most restrictive applicable requirement under the owner-approved ordering. Where inputs are incomparable, incompatible or lack a defined ordering, the result MUST be UNKNOWN and MUST block the protected output.
4. Influence kind MUST preserve the union of all influence kinds that can affect value, control flow, metadata or observable output. A transform MUST NOT downgrade control or metadata influence to ordinary explicit content merely because the resulting payload is syntactically a value.
5. Provenance MUST preserve all source and parent lineage needed to identify the exact inputs and transformations. Missing or contradictory lineage MUST be UNKNOWN.
6. Tenant and scope bindings MUST be exact and compatible. A derivation combining incompatible tenant/scope identities MUST be rejected unless an explicitly owner-approved cross-domain operation defines the exact permitted relation. No generic union may widen tenant or scope authority.
7. Purpose, consumer, recipient, channel and sink restrictions MUST combine conservatively. R5 MUST specify the exact composition operator for each binding class; where the allowed sets conflict, are empty, or cannot be compared, output MUST be denied or remain UNKNOWN. Combining inputs MUST NOT enlarge any input's permissions.
8. Every supported transform, alias, serialization, aggregation, nesting operation and schema revision MUST have an owner-approved, versioned transfer rule. An unknown transform or representation MUST block serialization and egress.
9. Taint transfer MUST include derived identifiers, hashes, scores, ordering, counts, cursor/frontier values, error metadata, pagination, cache keys, timing-relevant branches and other metadata that may be influenced by protected inputs.
10. Declassification or label removal MUST require a distinct immutable permit bound to exact source lineage, output digest, field set, purpose, consumer, recipient, channel, sink and current authority/fence revisions. A transform declaration alone is not declassification authority.

### 3.2 Proposed normative text — actual sinks and producers

1. Every real output sink and copy producer MUST be enumerated in owner-attested, revisioned registries. Candidate inventories MUST include final response paths and non-response paths such as diagnostic, logging, debug, spool, crash, cache, replay, repair, backup, replica, export and restore paths where those surfaces exist.
2. A SinkRegistry entry MUST identify the actual callsite/artifact, route, destination, recipient/channel, final enforcement boundary, owner, registry revision and the applicable taint/permit checks.
3. A CopyProducerRegistry entry MUST identify the producer, object/copy class, target, route, persistence/retention semantics, fence boundary, owner, registry revision and required deletion/restore receipts.
4. Each registry MUST include a completeness receipt that describes its discovery scope, source set, revisions, candidates, exclusions, in-flight census and independent verifier. Registry presence alone MUST NOT be treated as proof that every real path is listed.
5. Every output MUST be checked at the actual final enforcement boundary against the current OperationBinding, authority resolution, taint state, field-set binding, disclosure permit, deletion frontier, recipient/channel and effect state.
6. Unknown, unregistered, stale or unverifiable output paths MUST be blocked at the final boundary. Such paths MUST NOT be silently omitted from inventory or treated as NOT_APPLICABLE.
7. Each derived or nested output MUST retain source/control/metadata lineage and the exact field/representation revision through serialization and egress.

### 3.3 Proposed transform registry semantics

Each transform record MUST bind:
- transform identity and immutable revision;
- input schema/representation revisions;
- output schema/representation revision;
- field/alias mapping;
- transfer rule for every label axis;
- tenant/scope compatibility rule;
- purpose/consumer/recipient/channel/sink compatibility rule;
- metadata side effects and observable outputs;
- declassification status and the separate permit type required, if any;
- owner approval and independent verification evidence.

A missing transfer rule, newly introduced schema revision, unregistered alias or representation ambiguity MUST invalidate dependent permits and produce UNKNOWN.

### 3.4 Proposed owner evidence and independent verification

**Owner evidence class:** security/classification policy owner; transform/schema owners; each real sink and copy-producer owner. This proposal does not name or appoint an owner.

Minimum owner evidence:
- approved total join table, including conflicts and incomparable bindings;
- versioned transform/alias/schema registry with transfer functions;
- actual SinkRegistry and CopyProducerRegistry;
- inventory completeness receipts for all discovery surfaces and in-flight producers;
- declassification permits and payload/recipient-bound receipts.

Independent verification evidence:
- discovery comparison against actual callsites, artifacts and routes;
- cross-tenant and conflicting-purpose join checks;
- nested/serialized/derived metadata propagation checks;
- unknown transform and unregistered sink denial;
- final-boundary verification for exact operation, field set, recipient and payload digest.

**Default:** Unknown label, transform, schema, alias, tenant/scope relation, sink, producer or lineage blocks protected output. This finding remains OPEN until both normative totality and real inventory completeness are evidenced.

---

## 4. Proposed R5 clause: One-use EgressTicket and independent permit-stage lifecycle

**Finding:** H1-R4-P1-03 / P1 / OPEN  
**R4 anchors:** §4.5; §§6.2–6.7; §8.2; 12.2 R4-03/R4-07–R4-09; 12.3 R4-A08–A14.

### 4.1 Proposed normative text — separate authorization stages

1. R5 MUST treat source read authorization, semantic authorization, disclosure authorization, serialization authorization, dispatch authorization and final sink authorization as separate boundary-specific decisions.
2. The following permissions MUST have distinct immutable bindings and lifecycle evidence:
   - AuthorizedReadPermit — authority to read the exact source/object under the exact operation and purpose;
   - Lsemantic — authorization for the exact semantic operation and its accepted purpose/consumer;
   - DisclosurePermit — authorization to disclose the exact field set and lineage;
   - serialization permit — authorization to serialize the exact representation and schema revision;
   - Ldispatch — authorization for the exact recipient, channel and route incarnation;
   - Lsink — authorization at the exact final sink boundary.
3. Each permission MUST bind to the same canonical operation/attempt and relevant object, source revision, field set, payload/representation digest, recipient, channel, sink and current fence/authority revisions.
4. Validation of one permission MUST NOT imply or inherit another permission. A stale, absent, revoked, mismatched or invalidated permission MUST block only by explicit fail-closed behavior; it MUST NOT be replaced by an earlier-stage Allow.
5. Any change to recipient, route incarnation, channel, field set, payload digest, purpose, source revision, authority snapshot or fence epoch MUST invalidate every affected downstream permission and require fresh admission at that boundary.

### 4.2 Proposed normative text — EgressTicket

1. EgressTicket MUST be a one-use authorization object for one exact operation/attempt, effect, payload/field-set digest, recipient, route incarnation and sink boundary.
2. EgressTicket MUST contain an owner-issued ticket identity, one-use nonce, exact sender identity/incarnation, recipient/route identity and incarnation, sink boundary identity, operation/attempt binding, owner fence epoch, consume position and terminal disposition.
3. The transition that consumes a ticket MUST be owner-serialized and MUST establish one unique linearization point tied to the exact physical send boundary. The implementation mechanism is owner-defined, but it MUST make a second consume or second sender impossible for the same ticket.
4. A ticket MUST NOT authorize a changed payload, field set, recipient, route, channel, sink, attempt or sender. Any mismatch MUST reject the consume and MUST NOT create a replacement send authority implicitly.
5. Once consumed, a ticket MUST never return to UNUSED and MUST never be replayed. Replays, concurrent consumers and duplicate senders MUST be rejected and recorded as evidence.
6. The ticket MUST be bound to a fenced sender identity/incarnation. A detached worker MUST NOT continue or initiate a send after its fence, route incarnation or authorization has become invalid.
7. If the send boundary may have been crossed, the ticket/effect MUST remain in a possible-escape state until the appropriate owner issues terminal same-attempt evidence. Timeout, missing ACK, process loss or coordinator restart MUST NOT imply NO_SUBMIT or NO_EFFECT.
8. COMMIT_UNKNOWN and FENCED_PENDING_RECONCILIATION MUST remain distinct from COMMITTED, NO_EFFECT and NO_SUBMIT. Only the responsible owner for the corresponding boundary may issue the applicable terminal receipt.
9. A possible escape MUST NOT be retried using a new ticket, key, attempt or payload while the original effect remains unresolved, unless the owning effect protocol explicitly proves that a retry cannot create a duplicate or unauthorized disclosure.
10. ProviderCapacityPermit MUST be recipient-specific and MUST remain held while the corresponding recipient effect may have escaped. Capacity settlement MUST be bound to the matching terminal effect receipt; unknown effect MUST NOT release or make the capacity reusable.

### 4.3 Proposed ticket lifecycle

| State | Meaning | Permitted next state | Prohibited transition |
|---|---|---|---|
| ISSUED_UNUSED | Owner issued the ticket for one exact binding; no consume occurred | CONSUMED_AT_BOUNDARY, EXPIRED_UNUSED or INVALIDATED_UNUSED | Rebinding to another sender/recipient/payload |
| CONSUMED_AT_BOUNDARY | Unique consume linearization point bound to one sender and exact boundary | SUBMISSION_MAY_HAVE_ESCAPED or owner-proven NO_SUBMIT | Returning to UNUSED or second consume |
| SUBMISSION_MAY_HAVE_ESCAPED | Physical boundary may have been crossed | COMMITTED, NO_EFFECT, NO_SUBMIT where valid owner evidence exists, or COMMIT_UNKNOWN | Inferring no effect from local timeout/ACK absence |
| COMMIT_UNKNOWN | Possible escape has no authoritative terminal disposition | Same-attempt reconciliation to a valid owner disposition | New key/attempt/ticket as an assumed safe retry |
| FENCED_PENDING_RECONCILIATION | Sender/route/attempt is fenced but prior escape remains possible | Same-attempt terminal reconciliation | Treating fence as proof that no send occurred |
| TERMINAL | Correct owner issued the terminal receipt for the exact effect/recipient | No further transition | Reopening or replaying the ticket |

### 4.4 Proposed permit and effect receipts

Each permit receipt MUST identify:
- permit type and boundary;
- issuer and issuer incarnation;
- exact operation/attempt binding;
- object/source revision and lineage;
- field set and representation digest;
- purpose and consumer;
- recipient, channel, route incarnation and sink, where applicable;
- current authority/fence revisions;
- admission/consume position;
- expiry/revocation/invalidation state;
- predecessor permit references and evidence digest.

EgressTicket receipt MUST additionally identify ticket/nonce, sender identity, one-use consume position, exact physical boundary, payload digest, recipient/route incarnation and terminal ticket state.

Effect and capacity receipts MUST identify the exact recipient, effect, ticket, payload digest, provider/sink incarnation, terminal outcome and capacity settlement. NO_SUBMIT evidence and NO_EFFECT evidence MUST remain separately typed and issuer-scoped.

### 4.5 Owner evidence and independent verification

**Owner evidence class:** egress/network boundary owner; disclosure/permit owner; serialization owner; sink/provider owner; recipient/route owner; provider-capacity owner.

Minimum owner evidence:
- approved EgressTicket schema and one-use lifecycle;
- atomic consume/send-boundary semantics and sender-fencing rules;
- distinct permit schemas and lifecycle receipts for every boundary;
- per-recipient terminal effect and capacity receipts;
- detached-worker and restart/reconciliation semantics.

Independent verification evidence:
- linearization proof or equivalent owner-verifiable ordering evidence for consume/send;
- concurrent-consumer and replay rejection;
- detached sender after route/sender fence;
- changed recipient/route/payload after permit issuance;
- COMMIT_UNKNOWN retention and no premature capacity release;
- terminal receipt issuer/recipient/effect/capacity consistency.

**Default:** If any permit stage is absent or stale, dispatch is denied. If a ticket may have crossed the boundary, the effect remains UNKNOWN/COMMIT_UNKNOWN until the responsible owner provides terminal evidence. This finding remains OPEN until one-use semantics and all separate permit lifecycles are specified and independently verified.

---

## 5. Proposed R5 clause: CopyProducer completeness, typed erasure outcomes and restore fencing

**Finding:** H1-R4-P1-04 / P1 / OPEN  
**R4 anchors:** §5.4; §§10.1–10.2; 12.2 R4-11/R4-20; 12.3 R4-A06/R4-A07/R4-A18/R4-A26; §14 item 5.

### 5.1 Proposed normative text

1. Every process capable of creating, retaining, replicating, transforming, exporting, restoring or serving a protected copy MUST be represented in an owner-attested CopyProducerRegistry.
2. The registry completeness scope MUST include retained generations and pins; caches; snapshots; replicas; derived indexes; backups and PITR chains; off-host restore paths; archived snapshots; recipient-held copies; detached copy/replay/repair workers; administrative export paths; and every additional producer identified by the actual owner inventory.
3. Registry completeness MUST be established using authoritative source sets and an independent census of in-flight and detached workers. A list of candidate categories without actual route/callsite inventory is not a completeness receipt.
4. Every producer/target/copy record MUST bind exact object and tenant identity, object incarnation, source revision, producer identity/incarnation, target identity/incarnation, copy class, retention state, deletion high-water, fence epoch and monotonic position.
5. A CopyFence MUST be monotonic. A new producer, target, copy boundary or late-arriving copy discovered after inventory closure MUST reopen the affected completeness obligation and MUST keep the copy non-serving until it receives the required typed disposition.
6. R5 MUST define distinct receipt types for:
   - logical deletion;
   - serving disablement;
   - physical purge;
   - cryptographic erasure;
   - backup/PITR expiry;
   - recipient erasure;
   - operating-system/storage reclaim.
7. A receipt for one outcome MUST NOT be represented as evidence for another outcome. In particular, logical deletion or serving disablement MUST NOT be described as physical purge, cryptographic erasure, backup expiry, recipient erasure or OS reclaim.
8. Every typed receipt MUST identify the exact object/copy/target, tenant/incarnation, source revision, deletion high-water, producer, fence epoch, monotonic position, outcome and responsible issuer.
9. Restore MUST import and verify the current deletion high-water before any restored copy becomes serving. A generation/copy without a current high-water proof or a required terminal disposition MUST remain non-serving.
10. UNKNOWN producer, target, copy, in-flight writer, erasure outcome or restore frontier MUST prevent inventory closure and MUST keep affected copies non-serving.
11. Deletion completion MUST NOT be claimed while any retained/remote copy or required erasure outcome remains UNKNOWN.

### 5.2 Proposed CopyFence state model

| State | Meaning | Allowed transition | Required proof |
|---|---|---|---|
| INVENTORY_OPEN | Producers/targets are being enumerated | INVENTORY_COMPLETE or UNKNOWN | Source-backed producer/target inventory |
| INVENTORY_COMPLETE | Independent verifier confirms completeness for exact revision/scope | FENCE_ESTABLISHED | Completeness receipt and in-flight census |
| FENCE_ESTABLISHED | Monotonic deletion high-water and fence epoch are fixed for the operation | PRODUCERS_DRAINING | Owner-issued fence position |
| PRODUCERS_DRAINING | In-flight/detached producers are reconciled | TARGET_DISPOSITION_PENDING | Producer terminal and per-copy census |
| TARGET_DISPOSITION_PENDING | Each retained/remote copy requires its own typed result | DISPOSITIONS_COMPLETE or UNKNOWN | Per-copy typed terminal receipts |
| DISPOSITIONS_COMPLETE | All required copy targets have distinct terminal dispositions | RESTORE_GATE_PENDING or VERIFIED | Complete target vector |
| RESTORE_GATE_PENDING | Restore path imports current high-water and verifies retained state | VERIFIED or NON_SERVING_UNKNOWN | Restore fence receipt |
| NON_SERVING_UNKNOWN | Any producer/target/copy/receipt/high-water is missing or ambiguous | Reopen after evidence repair | No serving transition while unknown |
| VERIFIED | Independent verifier confirms complete anti-resurrection evidence for the exact scope | Terminal for that evidence revision | Verifier receipt and digest |

### 5.3 Owner evidence and independent verification

**Owner evidence class:** deletion authority; storage and generation owners; cache/replica owners; backup/PITR owners; restore owners; recipient/export owners; OS/storage reclaim owners.

Minimum owner evidence:
- complete actual CopyProducerRegistry and source scope;
- in-flight/detached producer census;
- monotonic CopyFence issuer and high-water evidence;
- per-target and per-copy typed receipts;
- separate evidence for each claimed erasure outcome;
- restore fence receipt proving high-water import before serving.

Independent verification evidence:
- producer/target completeness comparison;
- late producer and detached writer checks;
- stale PITR/off-host restore rejection;
- surviving cache/snapshot/replica checks;
- per-outcome erasure verification;
- restore race with a newer deletion high-water.

**Default:** Unknown copies remain non-serving; deletion remains incomplete. Logical deletion does not imply physical, cryptographic, backup or recipient erasure. This finding remains OPEN until all required producer/target inventory and typed terminal evidence are independently verified.

---

## 6. Proposed R5 clause: Trusted ActualUse predicate and legacy writer cutover

**Finding:** H1-R4-P1-05 / P1 / OPEN / LEGACY_DISABLED  
**R4 anchors:** §9; 12.2 R4-12/R4-25; 12.3 R4-A28/R4-A29; §14 item 18.

### 6.1 Proposed normative text — accepted semantic use

1. Each supported memory consumer MUST have a finite, owner-approved SemanticUsePredicate that defines the observable accepted action/outcome for which memory may be treated as semantically used.
2. Retrieval, activation, ranking, cache hit, candidate selection, context inclusion, prompt insertion, presentation, delivery, generated repetition of memory text, tool-argument inclusion and transport ACK MUST NOT, individually or collectively, qualify as ActualUse without the approved consumer predicate and its required action/outcome evidence.
3. The predicate MUST define both positive and negative cases. A consumer with no approved finite predicate MUST NOT emit an accepted ActualUse receipt.
4. An ActualUseReceipt MUST bind:
   - exact memory/card/item identity and incarnation;
   - source revision and digest;
   - complete parent/provenance lineage;
   - operation/attempt;
   - consumer and purpose;
   - predicate identity and revision;
   - accepted action identity and immutable outcome evidence;
   - causal evidence sufficient to connect the exact source revision to the accepted action;
   - issuer identity/incarnation and independent verifier result.
5. Causal evidence MUST be independent of retrieval, ranking, cache, context composition, presentation, transport ACK and reinforcement-writer events. A generated statement that a memory was useful, a tool argument containing the memory, or the mere presence of the memory in a later action MUST NOT self-attest causation.
6. The issuer and independent verifier MUST be separated from the retriever/ranker/context composer/transport handler/reinforcement writer whose behavior is being evaluated. A component MUST NOT both create the claimed action and independently attest that the action proves its own use predicate.
7. Replay of the same operation and evidence digest MUST be idempotent. A changed source revision, digest, parent lineage, predicate revision or action outcome MUST be treated as a distinct or invalidated claim under the approved predicate; it MUST NOT inherit the earlier accepted result.
8. Rejected, contradicted, duplicate, stale-source or unverified uses MUST NOT produce an accepted-use receipt.
9. Only a verified accepted-use receipt for the exact predicate and source revision may enter any future reinforcement path. This clause does not itself authorize a reinforcement cutover.

### 6.2 Proposed normative text — legacy reinforcement writers

1. Every actual legacy reinforcement writer MUST be inventoried in an owner-attested LegacyWriterRegistry with exact callsite/artifact, source path, write target, identity/incarnation, authority boundary and fence state.
2. Legacy writer completeness MUST be independently verified against real discovery surfaces and actual write paths.
3. Every legacy writer MUST be fenced before any new reinforcement path is considered enabled.
4. Legacy reinforcement MUST remain LEGACY_DISABLED while any writer, target, route, fence state or completeness evidence is UNKNOWN.
5. Enabling legacy or replacement reinforcement requires a separate explicit cutover decision from the authorized project decision-maker. Completion of the ActualUse predicate clause or a report-quality PASS MUST NOT be treated as cutover authority.

### 6.3 Proposed ActualUse receipt states

| State | Meaning | Permitted transition |
|---|---|---|
| USE_CLAIMED | Consumer submitted a candidate claim with exact source and predicate | EVIDENCE_PENDING or REJECTED |
| EVIDENCE_PENDING | Independent evidence for action/outcome and lineage is being verified | ACCEPTED_VERIFIED, REJECTED or UNKNOWN |
| ACCEPTED_VERIFIED | Independent verifier accepted the exact approved predicate and action/outcome evidence | Eligible for the separately authorized downstream workflow |
| REJECTED | Predicate not met, use contradicted, action absent or evidence invalid | Terminal for this claim |
| UNKNOWN | Evidence incomplete, issuer/verifier unavailable or lineage ambiguous | No reinforcement; no automatic conversion to accepted |

A changed source revision, predicate revision, attempt or evidence digest MUST NOT silently transition an existing claim to ACCEPTED_VERIFIED.

### 6.4 Owner evidence and independent verification

**Owner evidence class:** Memory/WMA owner; each consumer owner; legacy writer owners; independent semantic-use verifier; H0 as separate cutover authority. This proposal does not appoint named owners.

Minimum owner evidence:
- finite predicate registry for every real consumer;
- positive and negative accepted-use examples;
- action/outcome evidence schema and exact memory lineage;
- distinct issuer and independent verifier;
- complete LegacyWriterRegistry and fencing evidence;
- explicit separate cutover decision before any enablement.

Independent verification evidence:
- retrieval-only/context-only/presentation-only/ACK-only negative cases;
- generated-output self-attestation rejection;
- exact source revision/digest and causal attribution check;
- replay/changed-source/contradiction/duplicate-action handling;
- independent legacy writer inventory completeness and fenced-writer negative verification.

**Default:** No approved predicate or independent action/outcome evidence means no ActualUse receipt. Legacy reinforcement remains LEGACY_DISABLED. This finding remains OPEN until predicate, receipt, verifier and writer completeness requirements are met.

---

## 7. Proposed R5 clause: Atomic cache hit/read-use fence against invalidation

**Finding:** H1-R4-P1-06 / P1 / OPEN  
**R4 anchors:** §§7.5–7.6; §8.2; 12.2 R4-13/R4-14; 12.3 R4-A15–A17.

### 7.1 Proposed normative text

1. A cache hit MUST validate the current CacheGenerationToken and acquire an owner-serialized CacheHitReadFence before any protected observation or use of cached state.
2. Protected observation/use MUST include candidate existence, candidate count, traversal frontier, ordering, rank, resource debit, hydration, serialization, recipient selection and any output or side channel whose value can be influenced by the cached object.
3. The read-use fence MUST bind exact cache identity/incarnation, generation/cut, ACL frontiers, deletion high-water, invalidation epoch, registry/resource revisions, operation/attempt and the protected-use scope.
4. Token validation and every protected use covered by the fence MUST have one verifiable serialization order with invalidation, deletion, scope change, generation retirement and eviction.
5. If invalidation wins before the read-use fence is acquired, the hit MUST be rejected before any protected observation. If a read-use fence has already been acquired, invalidation MUST either wait for that fenced use to terminate or establish an ordering that prevents any new protected observation after the invalidation point.
6. A cached object MUST NOT continue to influence candidate count, ordering, rank, frontier, timing, hydration or output after its fence is invalidated.
7. A read-use receipt MUST identify the exact token digest, cache incarnation, generation/cut, ACL and deletion frontiers, invalidation epoch, use position, protected observations performed and fence release/terminal state.
8. Cache fill compare-and-publish MUST remain distinct from cache hit/read-use fencing. A successful fill CAS MUST NOT be accepted as evidence that a later hit is safe.
9. used_length, spare_capacity and allocated_slots MUST remain distinct resource measurements. None of these counters may substitute for membership, degree, completeness, current authority, invalidation ordering or protected-use proof.
10. An absent, stale, UNKNOWN, invalidated or unverifiable token/fence MUST produce miss/deny/UNKNOWN as defined by the owner-approved cache contract; it MUST NOT produce a protected observation.

### 7.2 Proposed read-use fence states

| State | Meaning | Allowed transition | Prohibited transition |
|---|---|---|---|
| TOKEN_VALIDATION_PENDING | Current token and relevant frontiers are being checked | FENCE_ACQUIRED or INVALIDATED_BEFORE_USE | Protected observation before acquisition |
| FENCE_ACQUIRED | Exact read-use fence has a serialization position | USE_ACTIVE or INVALIDATED_BEFORE_USE | Reusing for changed token/scope |
| USE_ACTIVE | Protected observations occur under the fence | USE_RELEASED | Unfenced continuation after invalidation |
| INVALIDATED_BEFORE_USE | Invalidation won before protected use | Terminal rejection or fresh hit attempt | Any use of stale cached state |
| USE_RELEASED | Protected use is complete and fence is released | Terminal for this read-use | Retrospective extension of fence |
| UNKNOWN | Token, ordering or fence evidence is incomplete | New validation after repair | Treating missing ordering as safe |

### 7.3 Owner evidence and independent verification

**Owner evidence class:** cache authority/owner; graph generation owner; ACL/deletion authority; independent cache concurrency/privacy verifier.

Minimum owner evidence:
- approved read-use fence and invalidation ordering contract;
- complete set of protected observation/use points;
- current token requirements per use point;
- exact token/read-use/invalidation receipts;
- distinct resource measurement receipts.

Independent verification evidence:
- hit-vs-invalidation and hit-vs-deletion order checks;
- hit-vs-scope change and eviction-vs-in-flight traversal checks;
- proof that invalidation winning the race prevents all later protected observations;
- paired-world count/order/rank/timing leakage evaluation;
- measurement review confirming counters do not substitute for completeness.

**Default:** No read-use fence or UNKNOWN ordering means no cache hit use. This finding remains OPEN until every protected hit/use point is serialized against invalidation.

---

## 8. Proposed R5 clause: O38 observer, public-input equivalence and cumulative channel policy

**Finding:** H1-R4-P2-01 / P2 / OPEN / O38 NOT APPROVED  
**R4 anchors:** §5.5; §8.2; 12.3 R4-A30; §13; §14 item 16.

### 8.1 Proposed normative text

1. An O38 evaluation MUST define an approved ObserverProfile before making any non-disclosure/equivalence claim.
2. ObserverProfile MUST enumerate observer classes, adversary capabilities, available public inputs, trust assumptions, environmental assumptions and observation window.
3. The contract MUST define PublicInputEquivalence for the exact operation and evaluation scope. A paired-world comparison MUST NOT treat two worlds as equivalent unless their approved public inputs and environmental controls satisfy that relation.
4. ObservableChannelRegistry MUST enumerate every channel in the approved scope, including at least response body, status, headers, response size, pagination, cursor/frontier, cache behavior, retry behavior, timing, error class and fallback behavior. Additional discovered channels MUST be added to the registry and evaluated before the relevant claim is accepted.
5. LeakagePolicy MUST define the permitted leakage function, observation window, cumulative composition across repeated and adaptive queries, and the budget/acceptance parameters approved by the responsible owner. This proposal does not select numeric values.
6. O38 MUST evaluate the joint observable vector, not only response body or status. All channels available to the declared observer MUST be included in the comparison or explicitly justified as unavailable under the approved profile.
7. The evaluator MUST account for repeated/adaptive queries and cross-operation observations within the declared composition scope. Independent single-request equivalence does not establish cumulative equivalence.
8. Unknown observer capability, public input, environment, channel, leakage function or budget MUST produce UNKNOWN and MUST NOT be interpreted as O38 acceptance.
9. O38 acceptance MUST require an independent O38EvaluationReceipt bound to exact profile revisions, channel inventory, paired-world inputs, observation evidence and leakage evaluation.
10. Until the required profile, inventory, policy and independent receipt are approved, O38 MUST remain NOT APPROVED.

### 8.2 Proposed O38 profile and receipt

ObserverProfile:
- profile identity/revision;
- observer class and capabilities;
- public-input equivalence relation;
- trust and environment assumptions;
- observation window;
- channel set revision;
- repeated/adaptive composition scope;
- approved leakage function and owner-defined budget parameters.

O38EvaluationReceipt:
- exact ObserverProfile and channel registry revisions;
- paired-world identities and approved public-input equivalence evidence;
- observed channel vectors and evaluation scope;
- repeated/adaptive observation accounting;
- leakage result and unresolved exceptions;
- independent evaluator identity and evidence digest;
- explicit ACCEPTED, REJECTED or UNKNOWN result.

### 8.3 Owner evidence and independent verification

**Owner evidence class:** project O38/profile authority and owners of observable channels; independent O38 evaluator. No named owner is assigned.

Minimum owner evidence:
- approved ObserverProfile and PublicInputEquivalence;
- complete ObservableChannelRegistry;
- environment controls and observation window;
- approved LeakagePolicy with repeated/adaptive composition and owner-set budget parameters;
- immutable profile revisions.

Independent verification evidence:
- paired-world checks differing only in protected count/topology/denial/cache state;
- joint comparison of body/status/headers/size/cursor/pagination/cache/timing/retry/error/fallback;
- repeated/adaptive observation evaluation;
- independent completeness review of channels and environment assumptions;
- O38EvaluationReceipt for the exact profile revision.

**Default:** Unknown profile/channel/environment/leakage budget means UNKNOWN and no O38-dependent acceptance. O38 remains NOT APPROVED. This finding remains OPEN until profile and independent evaluation are complete.

---

## 9. Proposed R5 clause: Telemetry privacy unit, adjacency and cumulative accountant

**Finding:** H1-R4-P2-02 / P2 / OPEN / OWNER_UNKNOWN  
**R4 anchors:** §5.3; §13; §14 item 16.

### 9.1 Proposed normative text

1. Every telemetry release MUST identify an approved privacy unit and adjacency relation. The unit and adjacency MUST be owner-approved for the specific data, release and threat model.
2. The release contract MUST define contribution bounds, sensitivity and supported mechanism parameters. These values MUST be explicit owner-approved parameters; an unspecified value MUST be UNKNOWN, not zero.
3. Every release MUST have a canonical query/release identity that accounts for equivalent, overlapping or adaptively related queries across invocation IDs, consumers, recipients, audiences and channels.
4. Query identity MUST bind the relevant query, filter, window, metric revision, cohort/unit set, projection, audience, recipient/channel and mechanism revision. A changed invocation ID alone MUST NOT reset composition.
5. The accountant MUST compute cumulative spend over the approved privacy-unit and query/release lineage. Overlap MUST be treated conservatively; unknown overlap MUST block release.
6. A release MUST obtain an atomic budget reservation/spend before disclosure. The reservation/spend receipt MUST bind the exact query identity, cohort/unit set, mechanism, audience/channel, budget epoch and prior-release lineage.
7. If a release may have occurred, a crash, lost response, retry or replay MUST NOT refund or erase the spend. The result MUST remain charged or UNKNOWN until the responsible owner supplies valid terminal evidence that no release occurred.
8. Numeric budget, accountant algorithm, reset/expiry policy and allowed audience MUST be explicit owner-approved configuration for the applicable privacy scope. R5 MUST NOT infer values or defaults.
9. The accountant verifier MUST be independent of the release issuer and MUST recompute the relevant cumulative composition from the authoritative ledger and release lineage.
10. Unknown privacy unit, adjacency, contribution bound, sensitivity, mechanism, accountant, budget, overlap or release status MUST block telemetry release.
11. A release ledger MUST preserve prior-release lineage across consumers, recipients, channels and equivalent query families within the approved composition scope.

### 9.2 Proposed telemetry release states

| State | Meaning | Allowed transition | Required disposition |
|---|---|---|---|
| QUERY_DEFINED | Canonical query and release scope established | PRIVACY_SCOPE_VERIFIED or UNKNOWN | No release yet |
| PRIVACY_SCOPE_VERIFIED | Unit, adjacency, contribution/sensitivity and mechanism are approved | BUDGET_CHECKED | Exact owner-approved parameters |
| BUDGET_CHECKED | Cumulative composition calculated against current ledger | SPEND_RESERVED or DENIED | Unknown overlap/budget denies |
| SPEND_RESERVED | Atomic spend receipt persisted before release | RELEASE_MAY_HAVE_OCCURRED | Reservation is durable |
| RELEASE_MAY_HAVE_OCCURRED | Disclosure may have happened | RELEASE_CONFIRMED, NO_RELEASE_OWNER_CONFIRMED or RELEASE_UNKNOWN | Spend remains charged/unknown |
| RELEASE_UNKNOWN | Possible release has no terminal owner evidence | Same-release reconciliation | No budget refund or replay assumption |
| RELEASE_CONFIRMED | Owner evidence confirms release and ledger lineage | Terminal for that release | Cumulative charge persists |
| NO_RELEASE_OWNER_CONFIRMED | Responsible owner proves no release occurred under the approved protocol | Terminal reconciliation | Only this evidence may settle a no-release outcome |

### 9.3 Owner evidence and independent verification

**Owner evidence class:** telemetry/data owner; privacy policy owner; accountant issuer; independent privacy-accountant verifier.

Minimum owner evidence:
- approved privacy unit and adjacency;
- contribution bounds, sensitivity and supported mechanism parameters;
- numeric budgets, budget epoch and reset/expiry policy;
- canonical query identity and cross-consumer/recipient/channel composition rules;
- durable spend/release ledger and crash/replay receipts.

Independent verification evidence:
- cumulative recomputation across overlapping cohorts/query families;
- equivalent/adaptive queries with different invocation IDs;
- changed recipient/projection and cross-channel composition;
- crash after spend before response;
- replay after possible release;
- verifier confirmation that unknown overlap/budget cannot be interpreted as zero spend.

**Default:** Unknown privacy parameters or possible release blocks a new release and preserves the charge/UNKNOWN state. This finding remains OPEN until the approved parameters and independent accountant verification are complete.

---

## 10. P2-03 treatment: Preserve the R4 field/representation registry shape; require owner evidence

**Finding:** H1-R4-P2-03 / P2 / OPEN / OWNER_UNKNOWN  
**R4 anchors:** §5.2; §12.2 R4-10; §14 item 17.

### 10.1 Proposed R5 treatment

No new normative R5 clause is proposed as a prerequisite for closing this finding. The H1 closure matrix records that R4 already proposes a registry shape containing field ID/revision, source schema, labels, lineage, transform/version, aliases, purpose/consumer/recipient/channel allowlists and sink allowlist. The gap is the absence of a complete owner-approved catalog and independent completeness evidence, not a demonstrated absence of a registry-shape requirement.

R5 SHOULD carry forward the existing R4 field/representation registry shape without weakening it. This carry-forward statement does not create a new field schema or claim that the registry has been populated.

### 10.2 Required owner evidence

The responsible data/schema/consumer owner classes MUST provide:
- complete canonical field IDs and immutable revisions;
- source schema and field labels;
- complete aliases and approved alias equivalence;
- all supported nested/derived representations and their full lineage;
- transform identities/revisions and input/output label mappings;
- purpose/consumer/recipient/channel/sink allowlists;
- migration and invalidation receipts for changed field/schema/alias/transform revisions;
- owner attestation of completeness for actual supported representations.

### 10.3 Independent verification and fail-closed condition

Independent verification MUST compare the catalog against actual supported schemas and representations, verify lineage closure, and demonstrate that unknown fields, aliases and transform revisions cannot be serialized. Registry changes MUST invalidate affected field-set bindings and permits.

Unknown field, alias, transform, lineage or revision MUST block serialization. The finding remains OPEN until owner evidence and independent verification are complete.

**R5 decision:** **NO normative clause change proposed.** Closure is owner-evidence-only within the existing R4 registry shape, provided the complete owner-approved catalog is expressible by that shape. If actual required data cannot be represented, H0 must separately decide whether a successor amendment is needed; this proposal does not presume that defect.

---

## 11. Proposed R5 clause: Canonical public error and fallback equivalence

**Finding:** H1-R4-P2-04 / P2 / OPEN / OWNER_UNKNOWN  
**R4 anchors:** §5.5; §8.2; 12.3 R4-A30; §13.

### 11.1 Proposed normative text

1. Every externally observable internal outcome MUST map to an owner-approved canonical public error/result class for the exact recipient and channel profile.
2. The mapping MUST define status, body, headers, size class, pagination/cursor behavior, cache behavior, retry behavior, timing treatment and fallback behavior. A body-only mapping is insufficient.
3. The mapping MUST be versioned and bound to the approved ObserverProfile, PublicInputEquivalence and ObservableChannelRegistry.
4. Outcomes that are equivalent under the approved public-input and observer profile MUST NOT be distinguishable through any channel declared observable by that profile beyond its approved leakage policy.
5. Internal reason codes, authority identities, private counts, candidate existence, source topology and other protected details MUST NOT be exposed unless an explicit owner-approved disclosure rule permits the exact field and channel.
6. A fallback operation MUST obtain a fresh AdmissionBinding for its exact operation, recipient, channel, purpose, sink and current authority/field/cache state. It MUST NOT inherit stale Allow, recipient, channel, cache data, cursor, permit or admission from the failed operation.
7. A change of recipient, route, channel, purpose, field set, scope or relevant revision MUST invalidate the fallback admission and require fresh authorization.
8. Error and fallback equivalence MUST be evaluated as part of O38. An error-envelope receipt MUST NOT be treated as independent O38 approval.
9. An unknown public class, channel, profile, fallback admission or equivalence result MUST block the external response/fallback or return only the explicitly owner-approved fail-closed outcome.

### 11.2 Proposed ExternalErrorEnvelope profile

The approved profile MUST contain:
- profile and envelope revisions;
- internal outcome category to public class mapping;
- permitted status/body/header fields;
- response size classes;
- pagination/cursor rules;
- cache and retry behavior;
- timing/observation treatment;
- recipient/channel applicability;
- fallback admission requirements;
- O38 profile and equivalence references;
- owner issuer and independent verifier evidence.

Every emitted response MUST carry internal evidence linking the response to the exact envelope revision, recipient/channel permit and fresh admission, while keeping internal binding/evidence fields inaccessible to unauthorized observers.

### 11.3 Owner evidence and independent verification

**Owner evidence class:** API/public-envelope owner; fallback owner; recipient/channel owners; independent O38 evaluator.

Minimum owner evidence:
- canonical public classes and exact mappings;
- complete status/body/header/size/cache/retry/cursor/pagination/timing profile;
- versioned recipient/channel profiles;
- fresh fallback AdmissionBinding and exact permits;
- envelope/observation profile linkage.

Independent verification evidence:
- different internal outcomes mapped to the same required public class;
- paired-world checks across all observable channels;
- fallback following recipient/scope/channel changes;
- detection of cursor/count, body-size, header, cache and timing differences;
- independent O38 evaluation of the error/fallback channel set.

**Default:** Unknown profile, public class, channel, recipient or fallback admission blocks the external response/fallback under this proposed contract. This finding remains OPEN until mappings and observer-equivalence evidence are approved and independently verified.

---

## 12. Integrated ordering, dependencies and release gates

### 12.1 Required ordering across clauses

The following order is proposed as a contract dependency model. It is not a claim that the runtime currently implements these stages.

1. Resolve exact operation, attempt and source/object revision.
2. Enumerate and independently verify the complete authority candidate universe (P1-01).
3. Establish total taint/lineage/typed-binding resolution and field-set binding (P1-02 and P2-03).
4. Establish current read and semantic admission, including accepted-use semantics where applicable (P1-05).
5. Establish deletion/CopyFence and retained-copy status for any memory/copy operation (P1-04).
6. For cache-mediated operations, validate and acquire the atomic hit/read-use fence before protected observation (P1-06).
7. Establish distinct disclosure, serialization, dispatch and sink permits for the exact payload and recipient (P1-03).
8. For external observability, apply approved O38 observer/channel/equivalence/leakage policy and canonical error/fallback profile (P2-01 and P2-04).
9. For telemetry release, complete independent privacy-unit/accountant composition and spend-before-release (P2-02).
10. Persist exact effect/copy/use receipts and reconcile each boundary using the responsible owner evidence.

The applicable ordering is per operation type; a step that is genuinely outside an operation's scope may be NOT_APPLICABLE only under an owner-approved rule. It may not be skipped merely because evidence is missing.

### 12.2 Dependency ledger

| Finding | Required prerequisite evidence |
|---|---|
| P1-01 | authoritative authority sources, source-generation semantics and independent candidate completeness verifier |
| P1-02 | P1-01 authority result; P2-03 field/representation catalog; actual sink/producer inventory |
| P1-03 | P1-01 authority result; P1-02 sink/taint/field binding; recipient/route incarnation evidence |
| P1-04 | P1-02 producer inventory; deletion high-water/fence authority; restore and target receipts |
| P1-05 | approved consumer predicates; exact source lineage; independent action/outcome verifier; complete legacy writer inventory |
| P1-06 | current authority/ACL/deletion/generation frontiers; invalidation authority; P2-01 channel evaluation where observations are external |
| P2-01 | complete sink/channel inventory; P1-06 cache-use semantics; P2-03 representation catalog; P2-04 error/fallback mappings |
| P2-02 | approved privacy unit/accountant and complete field/query/consumer/channel mapping |
| P2-03 | R4 registry shape carried forward; owner catalog and independent inventory comparison |
| P2-04 | approved O38 profile; P1-02 final sink enforcement; P1-03 recipient permit lifecycle; P2-03 field catalog |

### 12.3 Global no-go conditions

The successor contract MUST preserve these global no-go conditions:

- Any UNKNOWN required authority, label, transform, field, lineage, permit, recipient, route, producer, copy, cache token, observer channel, privacy parameter or receipt blocks the dependent protected action.
- A registry's existence, immutability or owner attestation alone never proves completeness.
- An independent verifier must compare against a source independent of the artifact being verified.
- Possible egress is not NO_SUBMIT or NO_EFFECT.
- A fence is not proof that a prior possible escape did not occur.
- Logical deletion, serving disablement, physical purge, cryptographic erasure, backup expiry, recipient erasure and OS reclaim remain distinct outcomes.
- Retrieval, context inclusion, generated repetition, presentation, delivery and transport ACK do not establish ActualUse.
- Cache fill publication CAS does not establish atomic hit/read-use against invalidation.
- O38 is NOT APPROVED until profile completeness and independent paired-world evaluation are accepted.
- Telemetry release is blocked when privacy unit, adjacency, contribution bounds, mechanism, accountant, budget or overlap is unknown.
- Legacy reinforcement remains LEGACY_DISABLED until all writers are inventoried/fenced and a separate explicit cutover decision is issued.
- Owner evidence and independent verifier results are both required wherever the relevant clause demands them.
- DESIGN ONLY schedules are not execution results and do not satisfy closure evidence.

---

## 13. Finding-specific amendment disposition

| Finding | Proposed normative R5 change | Owner evidence still required | Current status after this proposal |
|---|---|---|---|
| P1-01 | Yes — source enumeration, completeness receipt, cross-source verifier, applicability and revision race | Complete domain candidate sources and receipts | OPEN |
| P1-02 | Yes — total taint/policy join, transform transfer, final sink/producer boundary semantics | Actual complete inventories and owner approvals | OPEN |
| P1-03 | Yes — one-use EgressTicket, atomic consume/send, distinct permit lifecycles, per-recipient terminal mapping | Issuer, sink, route, effect and capacity evidence | OPEN |
| P1-04 | Yes — complete CopyProducer census, typed erasure outcomes, restore fence | Actual producer/target/copy inventory and typed receipts | OPEN |
| P1-05 | Yes — accepted-use predicate, causal receipt, independent verifier, legacy cutover contract | Actual consumer predicates, action receipts and complete legacy writer inventory | OPEN |
| P1-06 | Yes — CacheHitReadFence, protected-use scope and invalidation serialization | Cache owner receipts and independent concurrency/privacy verification | OPEN |
| P2-01 | Yes — ObserverProfile, public equivalence, channel registry and leakage composition | Approved profiles, channel owners and independent O38 evaluation | OPEN / O38 NOT APPROVED |
| P2-02 | Yes — privacy unit, adjacency, contribution bounds, accountant and budget state machine | Owner-approved parameters and independent accountant evidence | OPEN |
| P2-03 | No — preserve R4 registry shape | Complete owner-approved catalog and independent completeness evidence | OPEN |
| P2-04 | Yes — public error mapping, channel equivalence and fresh fallback admission | Owner profiles, receipts and independent O38 review | OPEN |

This table does not assert that any owner evidence exists. It records only the proposed contract amendment boundary.

---

## 14. Proposed independent verification package

Before any of the ten findings can be reconsidered for closure, the relevant verifier package MUST be scoped to exact contract/registry/receipt revisions and MUST include:

1. exact source, schema, registry, receipt and profile identities/digests;
2. responsible owner class and issuer identity/incarnation;
3. independent verifier identity/incarnation and independence basis;
4. positive acceptance evidence for the required state transition;
5. negative evidence for the specific omitted, stale, replayed, unknown, conflicting, revoked or invalidated condition;
6. evidence that all required inputs and inventory sources were covered;
7. evidence that every failure/default path remains fail-closed;
8. unresolved exceptions and an explicit UNKNOWN/OPEN disposition for any uncovered scope;
9. evidence digest and monotonic ordering sufficient to prevent replacement by stale or unrelated evidence.

The verifier package MUST NOT claim coverage of a different contract revision, object incarnation, recipient, channel, source revision or operation attempt.

All verification schedules described in this proposal remain DESIGN ONLY / NOT RUN until separately authorized and executed in an approved environment. This document records no completed test.

---

## 15. Governance, adoption and change control

1. H0 MUST decide where the proposed clauses map into the R5 successor structure and whether any proposed clause conflicts with other project roles' domains.
2. Relevant functional owner classes MUST supply the owner-approved semantic values, inventories and receipt issuers required by each clause. This proposal does not supply those owner values.
3. Independent verifier roles MUST be confirmed as independent of the owners and issuers they verify.
4. H2 resource/SRE and H3 formal-correctness review responsibilities remain outside this H1 proposal. No H2 or H3 verdict is expressed here.
5. Any proposed R5 amendment accepted by H0 remains a contract proposal until the project governance process records adoption and freeze. No implementation may be inferred from acceptance of this H1 proposal.
6. P2-03 MUST remain owner-evidence-only unless H0 determines from authorized evidence that the R4 registry shape cannot represent a required field/representation obligation.
7. OD identifiers and owner docket mappings remain TBD for H0 wherever not supported by these two inputs. No identifier or named owner is fabricated.
8. No clause in this proposal grants security signoff, owner acceptance, adoption, freeze, Gate 3 passage or Stage B authorization.

---

## 16. Final H1 position and non-claims

This is a proposed normative amendment package, not an accepted successor contract and not proof of implementation.

The carried-forward technical position remains:

- **P0=0 / P1=6 OPEN / P2=4 OPEN / P3=0.**
- **MODIFY / WITHHOLD — NOT ACCEPTED.**
- O38 remains NOT APPROVED.
- Legacy reinforcement remains LEGACY_DISABLED.
- ActualUse receipt remains NOT IMPLEMENTED.
- All source and proposed closure schedules remain DESIGN ONLY / NOT RUN.
- H1 security signoff is NOT GRANTED.
- Owner adoption/freeze is NOT GRANTED.
- Implementation authority is NONE.
- Gate 3 remains NOT PASSED.
- Stage B remains NOT STARTED / NO-GO.
- Disposable target remains NOT QUALIFIED.
- Stage C remains EXCLUDED.

The proposal supplies successor-contract language for the missing semantics while preserving P2-03 as an owner-evidence-only finding within the R4 registry shape. The ten findings remain OPEN until the successor contract is governed and the specified owner and independent verification evidence has been produced and reviewed.

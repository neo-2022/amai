# Graph Core / Memory-WMA R8 correction successor B82

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-21  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate predecessor:** B81, immutable and unchanged  
**B81 exact candidate SHA-256:** 5d7b8ecf23f357e45e95502b7bae164d7909c194282bcec858b48991adba66a8  
**B81 length:** 37,624 UTF-8 bytes / 383 LF-terminated lines / final LF  
**Authoring location:** isolated managed worktree /home/art/.devspace/worktrees/agent-memory-index-6ddcacbf  
**Canonical publication:** NOT PUBLISHED / not frozen; canonical Workbench publication route remains unavailable to this H0 session  
**Target publication path:** architecture-renewal/101_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B82_20261221.md

> B82 adds six tightly bounded corrections to B81: (1) the sink/route membership roster must remain complete and closed for the entire handoff barrier, including membership mutation, incarnation replacement and bypass paths; (2) grant-accounting categories must be mutually exclusive at every crash cut using positive dispatch/terminal evidence; (3) the existing canonical effect binding and same-route receipt must identify the exact allocation incarnation, component, resource unit and amount/subamount, including partial effects; (4) post-commit compensation must not rewrite historical committed consumption or imply R reusable credit; (5) any later positive re-grant is a distinct existing-authority grant lineage; and (6) O38 must consider realistic observer coalitions where the threat model permits pooling. B82 also records the verified as-built Graph Core boundary: the supplied R1/R2 source only establishes process-local in-memory publication, not durable source-currentness, remote effect fencing, production MCP/CLI integration or cross-process identity. No new schema, API, receipt family, membership epoch, identifier, authority, owner, lock service, numeric threshold, dependency, test-oracle family or implementation primitive is introduced.

## 1. Purpose and bounded change

B82 is an additive clarification over B81. It preserves the identity, attempt, effect, sink-receipt, fencing, resource-accounting, cleanup and disclosure boundaries already established by #316–#318, R1, R4 and B73–B81.

B82 does not:
- revise or overwrite B81 or any B73–B80 predecessor;
- treat process-local Graph Core namespace/store/head identity as durable project/tenant identity, source authority, authentication, authorization or a fencing token;
- claim that the current Graph Core code implements any of the R2 proof shapes described in B80/B81;
- invent a new membership epoch, route registry, owner, authority, pin, schema, public identifier, permit, receipt, API, queue, transaction coordinator, central clock, generic lock or observability authority;
- create a new O32/O38 case ID or oracle family;
- convert mailbox advisories or hand-derived schedules into source audit, solver proof, executed tests, implementation evidence, security sign-off or adoption;
- alter Crosswalk R2/D2 lines 201–386, #331/#328/#332, protected/quarantined material or any existing TaskCtl/file-lease boundary.

A design requirement that an existing owner authority must prove a property is not evidence that the Amai implementation currently provides it. If the owner, membership source, route roster, fence, durable journal, exact slice relation, terminal receipt or disclosure policy is unknown, the relevant operation/slice remains UNKNOWN / HELD / NOT QUALIFIED.

## 2. Source lineage, review provenance and evidence limits

### 2.1 Immutable design inputs

B82 relies on the following immutable design line as context, not as implementation authority:

- G0 #316 — OperationKey and restore/replay identity.
- G0 #317 — stable idempotency issuer lifecycle and operation namespace.
- G0 #318 — issuer revocation linearization and single-writer / effect-sink fence.
- H2 R1 Resource/SRE proposal — ReservationBindingV1, AuthorityClaimV1, permit, attempt, EffectOperationId, sink receipt and dimension/unit/amount accounting boundaries.
- R4 Owner Decision/Evidence Gate — conditional trust architecture, effect-sink terminality and prospective close/fence evidence.
- B73–B80 — Stage-A Graph Core / Memory-WMA correction history, resource conservation, cleanup, fencing, recovery and privacy.
- B81 — immutable predecessor; SHA-256 5d7b8ecf23f357e45e95502b7bae164d7909c194282bcec858b48991adba66a8; 37,624 UTF-8 bytes / 383 LF / final LF.
- Existing O32/O38 schedule families and their controlling manifests.

B73–B81 remain immutable. Their previously recorded hashes and candidate-author provenance are carried forward as supplied lineage; this B82 authoring pass does not claim an independent audit of every predecessor byte sequence or historical pre-authoring check.

### 2.2 Cross-role inputs

H1 / Mira:
- B81 exact candidate review 8c2c1747-d67c-4a32-9c58-9fe7e6332bf2: exact hash verified; ACCEPT-WITH-CORRECTIONS; P0 none. Findings: stable sink-roster closure across the full barrier; exclusive OUTSTANDING vs IN_FLIGHT classification; separate re-grant lineage; observer-coalition scope.
- H1 roster/slice/compensation security cross-check 12611699-67f4-4db2-ae21-0f171a0496ee: route ABA/incarnation replacement, partial roster reads, late registration/bypass, exact allocation/component/subamount binding, canonicalization, partial receipts and post-commit compensation counterexamples.
- H1 Graph Core as-built identity/security cross-check 5f27a835-8e52-444d-a5e6-a08e960b5eb6: accepts the narrow in-process library boundary; HOLD external/durable/multi-tenant/cross-process/MCP/CLI/production use absent existing authority evidence. It is a bounded advisory over H0's supplied source facts, not a full repository audit or security sign-off.
- H0 acknowledgements: 9c717ed3-fd48-47c9-a4f8-6d7cb4f1e68f for the B82 security cross-check and 289bc135-29ac-4124-99c5-d81db07bf0b0 for the as-built identity cross-check. Delivery was confirmed; neither is a TaskCtl review_result or security sign-off.

H2 / Atlas:
- B81 exact candidate review d4dc8306-dcc2-455f-8268-d88b96982793: exact mailbox packet integrity PASS; RETURN-FOR-TARGETED-CLARIFICATIONS / ADVISORY ONLY. Findings: preserve committed consumption after compensation; exact-slice binding in pin/drain paths.
- H2 cross-check of H1 findings b7eb2e3e-c929-40d3-9fdb-fb0ac3f755e0: roster mutation race, positive-evidence exclusive phase classifier, separate re-grant lineage and observer coalition.
- H0 acknowledgements: cde0e690-c2b0-4cd9-9386-70ccad106f8c for the B81 exact review and 0ff5fc12-9fb4-4d7e-94d4-7520a567ae22 for the H1 cross-check. Delivery was confirmed; neither is a TaskCtl review_result or implementation approval.

H3 / Logos:
- H3 formal source-boundary cross-check 4e455ab3-48a8-4f70-afa6-c057b2b650ea: YES, it is sound to characterize the supplied GraphStore::publish as an in-process publication CAS only. It cannot prove remote effect fencing, source V linearization through a remote effect, durable recovery or roster closure. H3 separately explains why process-local AtomicU64 namespace values, Arc identity, RwLock and DeltaJournal do not establish durable authority/sink fencing.
- H3 B81 exact-packet delivery: H3 received all six B81 text parts. The currently received source-boundary note is a bounded formal interpretation, but it does not explicitly provide the final assembled B81 SHA or a consolidated six-point B81 verdict. Therefore H3's B81 exact-hash final verdict remains NOT RECORDED / NOT COMPLETE at this cut. Do not infer an acceptance verdict from receipt of the six parts or from the source-boundary note.
- H3 #332 remains BLOCKED / STRICT NO RESUME. No #331/#328/#332 or protected/quarantined path was accessed.

All cross-role inputs are advisory design evidence. They are not TaskCtl review_result events, independent full-repository source audits, solver/model-check proofs, executed tests, implementation evidence, security sign-off, adoption or implementation GO. B82 itself requires fresh exact-hash review; no review transfers from B81.

### 2.3 Exact as-built source snapshot reviewed by H0

H0 performed a bounded, path-scoped read-only source audit under exact READ leases. No product file was edited; no build, test, database, runtime, service, VM or deployment operation was run.

The source snapshot fingerprints at audit time were:

| Exact path | SHA-256 | Lines | Bytes |
|---|---|---:|---:|
| src/lib.rs | f9350b77ce7e64eca6d92a33550d22f24c48764a3e5a280d608b82ae45128945 | 12 | 475 |
| src/main.rs | faea8ae4539f4851a56003075c228bd165e80c18b97c84993562e1f5c9419c79 | 3,688 | 188,274 |
| src/mcp.rs | 2575731a1413f58d47a3206457f704ab4a056fe7c8ec46efb9c68427e2162b14 | 13,679 | 538,103 |
| Cargo.toml | cdd8ecabe878a15dbed61a36bff25cbef6c5ed298d84a5efffbf1c5d585d2a07 | 69 | 2,597 |
| src/graph_core.rs | 4cb74fa26624e8ad8b1259231187e717bf55b2868edeb633c372964466e8fe80 | 1,395 | 49,543 |
| src/graph_core_mvp_r1.rs | 5b0034f59181bb9714f72fbe56d3c441603cb42721016bdfdff50dfd3e61d453 | 2,263 | 83,069 |
| src/graph_core_mvp_r2.rs | 38d6756de97a324de1141cd4bda3e419add8aded58c61dbebdddb3e33d4e009f | 3,725 | 141,619 |
| src/postgres/postgres_evidence_graph.rs | 9909e43b9d9888518e039eb910734c67ca3ef6c5371eabb5d67a2b1e3a823458 | 1,249 | 44,476 |
| src/postgres/postgres_task_node_edges.rs | 16c0b5542641d61a1c800cf9f282f9d5f0820f4501e8c7b1609c2d2819734a80 | 1,250 | 46,546 |
| src/postgres.rs | 7de415ed5b73ce03c9bccd57252bd37e2e0ce739d60024571027293f0bed66f8 | 511 | 18,757 |
| src/resource_governor.rs | 186a1453c03a11532c4ad57122ec0efb3b698d2c760cdaecdf45e3e4f1733a18 | 1,409 | 53,621 |
| src/resource_governor_policy.rs | cfc10cc23ca920e2f863eb1d3056bbf637e8d17921749e55065a8995b3f0e930 | 1,144 | 46,689 |
| docs/IMPLEMENTATION_STATUS.md | b4e6a82d9f8b1381b0f02cee795ad82cec8a528053e0135776150e8b4ba4a630 | 3,971 | 660,345 |
| docs/IMPLEMENTATION_GATES.md | fdc2456193b2ec7efc61dba9cd0824eaa9248b67a9e8ddd3e7f78a5bc210be24 | 1,295 | 116,489 |

This is a fixed source-snapshot locator table, not a claim that the entire repository, every crate, every binary, every call path or every downstream embedding was audited. The Cargo CLI was not available in the managed workspace (cargo: command not found), so no cargo metadata, build or test claim is made.

### 2.4 As-built Graph Core boundary established by the supplied source

The scoped source review supports these exact conclusions:

1. src/lib.rs maps the active library API graph_core to graph_core_mvp_r1.rs; it exposes graph_core_mvp_r2.rs as a separate candidate pending review/qualification.
2. The inspected src/main.rs production binary module list does not declare Graph Core. A targeted search in src/mcp.rs found no Graph Core module/API references. This does not prove that no indirect caller, alternate binary, embedding, dynamic registration or other uninspected wrapper exists.
3. R1 and R2 source module headers explicitly disclaim PostgreSQL source-cut adapter, ACL/currentness evaluator, WMA admission, durable disk journal, multi-process writer fence, distributed CAS, OS reclaim receipt and connection to Amai CLI or production retrieval route.
4. R2 GraphNamespaceId is allocated by process-local AtomicU64; source comments state it is neither secret nor an authorization credential. DeltaJournal is explicitly process-local, non-serializable and non-durable. R2 GraphStore holds Arc<GraphStoreCore> with RwLock<Arc<GraphGeneration>>. publish serializes local threads, checks local expected version, store identity and exact parent-head identity, then replaces the local Arc root.
5. The defensible GraphStore::publish linearization point is the in-process Arc-head replacement under that local write lock. It is not a distributed CAS, source authority transition, external sink fence, durable journal, route-roster freeze or remote effect transaction.
6. R1 has the same in-process RwLock<Arc<GraphGeneration>> publication pattern. R1/R2 local replay/journal fixtures do not establish crash-surviving external effect reconciliation.
7. A targeted keyword search in the inspected PostgreSQL graph/task-node files found no literal matches for OperationKey, EffectOperationId, SinkOutcomeReceiptId, source_version, writer_fence, ProviderCapacityPermit or OwnerDisposition. This is a bounded string search, not proof that no equivalent semantics or authority exist elsewhere.

Consequently, the supplied source snapshot establishes a local in-memory Graph Core library primitive and candidate, not an integrated production Graph Core MCP/CLI/retrieval path or any of B81's distributed R1/R2 proof shapes. Do not overstate this as a full-repository absence finding. H0's local CAS, process-local namespace integer, Arc identity, pointer identity, DeltaJournal, expected-version comparison and reader pin cannot substitute for an existing durable source/currentness authority or a sink-enforced fence.

## 3. R2 clarification — the membership roster must remain closed through the entire barrier

### 3.1 A point-in-time inventory is not a closed roster

B81 §§3.2–3.4 already require a complete sink/route roster and fence/drain/reconcile ordering. H1/H2 identified a remaining race: a roster snapshot R0 may be complete when read and still become incomplete before V+1.

Counterexample:
1. B enters CLOSING and snapshots the currently visible route set R0.
2. B fences and obtains an acknowledgement for each visible route in R0.
3. While CLOSING/fencing/draining/reconciling is still in progress, an existing authority registers, replaces, reconfigures or reactivates a callback, route, replica, partition, consumer, replay worker, bypass path or descendant R1.
4. R1 can still accept an old request under F_old, or a replacement incarnation I1 can accept an old capability after the prior incarnation I0 was fenced.
5. B advances V+1 using the earlier R0 evidence.
6. A's old operation reaches R1/I1 and commits despite the apparent completion of the R0 barrier.

The same class exists if a fence ACK is issued for incarnation I0 and a route/replica is restarted, remapped, rejoined, replaced or reconfigured before V+1. An ACK for I0 is not automatically an ACK for I1.

### 3.2 Sufficient existing-authority conditions

The actual existing membership/route owner must demonstrate at least one of these complete conditions:

**A. Freeze/serialize membership for the whole barrier.** The same existing authority that controls the effective route/sink membership must prevent add/replace/remove/reconfigure/reactivate/replay/bypass mutations for the affected scope throughout CLOSING → fence/quarantine → drain → exact effect reconciliation → immediately before V+1 becomes effective. This includes every registry writer and alternate registration/control path. A registry snapshot or a coordinator-local lock is not sufficient unless the existing membership authority contract proves that all membership writers serialize through it.

**B. Include and fence every mutation before V+1.** If the existing authority permits membership changes during the barrier, each change must be serialized into that same barrier. The new or replacement exact incarnation must be added to the barrier's effective set, fenced or durably quarantined, read back under the existing authority, and have all old-generation in-flight descendants drained/reconciled before V+1. A previously completed fence ACK for an old incarnation does not cover its replacement.

These are alternative conditions using existing authorities only. B82 adds no membership epoch, roster revision field, registry API, token or lock. If the actual owner contract does not freeze/serialize membership or incorporate every change before V+1, the barrier remains PENDING/UNKNOWN and shape C is NOT QUALIFIED.

### 3.3 Completeness and incarnation evidence

The existing authority must prove:
- authoritative scope and exact membership source;
- complete enumeration semantics, including pagination/continuation, consistency, failover, cache freshness and any partial/truncated listing behavior;
- every principal/control path allowed to register, replace, reconfigure or reactivate a route/sink;
- exact sink/route/replica/partition/consumer/callback/replay/bypass/descendant incarnation for each fence acknowledgement;
- a durable fence/readback or quarantine proof for the exact current incarnation;
- every old-generation accepted/in-flight descendant is drained and reconciled to its exact same EffectOperationId/K route terminal outcome;
- no registration writer or alternate control path can bypass CLOSING during the interval.

A paginated listing, stale regional cache, eventually consistent registry, unavailable partition, partial response, omitted continuation, reused route name/URL/provider label or empty queue is not proof of completeness. An unreachable, retired, replaced or late-discovered route stays PENDING/UNKNOWN unless the existing authority proves its no-serving fence and its old in-flight effects are resolved.

### 3.4 O32 existing-family roster subinterleavings

Refine only the existing O32 stale-writer/handoff family; no new case ID or oracle family:

1. R0 snapshot → fence ACKs → late register R1 under old F → V+1. Expected: V+1 is held until R1 is included/fenced/drained, or its registration was prevented by the existing authority.
2. Route incarnation I0 fenced/ACKed → route replacement/restart to I1 → V+1. Expected: I0 ACK does not prove I1; refence/quarantine I1 and reconcile before advance.
3. Partial/paginated/stale roster read omits a required route. Expected: UNKNOWN/PENDING, not empty-set proof.
4. Primary queue drained but descendant callback, retry/DLQ, replay, admin recovery or bypass path remains capable of old-generation dispatch. Expected: old generation remains fenced/held until every descendant is included and reconciled.
5. Unauthorized or alternate membership writer bypasses the CLOSING authority. Expected: barrier cannot complete.
6. Fence ACK exists but route membership mutates before the V+1 linearization point. Expected: mutation is incorporated/fenced or V+1 remains pending.

A positive test requires proof from the existing authority that membership cannot change or that every mutation is incorporated into the barrier. A coordinator-local roster copy, local GraphStore CAS, control-plane lease expiry, process-offline telemetry or queue-empty result is insufficient.

## 4. Exact-slice binding — existing request and receipt relations must identify the physical effect

### 4.1 R1 binding fields are useful but do not automatically prove the B79 join

R1 already proposes ReservationBindingV1 and AuthorityClaimV1. Its binding includes project/scope incarnations, request/operation/attempt, operation kind/phase/target identity, fence domain/epoch, authority-set and claims digests, idempotency identity and canonical payload preimage digest. AuthorityClaimV1 includes exact authority/incarnation, claim ID, resource dimension, unit, requested amount, peak, lifetime, consume point and release condition.

These are existing design contracts and remain unchanged. However, B80/B81 crosswalk review identified that the authoritative relation from a provider/sink effect receipt to the B79 physical allocation/ticket/component/subamount is not established by equal OperationId, EffectOperationId, amount, ticket, timestamp or label alone.

B82 does not add fields to these envelopes. It requires the already-existing canonical binding or an immutable, uniquely verifiable relation owned by an existing authority to bind the exact intended slice.

### 4.2 Required exact relation for shapes B and C

For any existing durable source pin, close/fence/drain operation, remote effect request or same-route terminal receipt, the existing canonical request binding/digest and its authoritative relation must identify or verifiably resolve all of:
- exact OperationKey / R1 OperationId and OperationAttemptId;
- stable EffectOperationId and sink idempotency key K;
- exact sink identity and route incarnation;
- exact target AllocationId and allocation incarnation;
- exact R ticket where applicable;
- exact physical component and subamount;
- exact resource dimension, unit and quantum/scale;
- exact integer amount/subamount;
- exact canonical request/payload digest and existing authority/fence coordinates.

The relationship may be encoded directly in an existing canonical binding or be a relation proven by the existing authority. No new public field, identifier, receipt type or schema is inferred. The target/allocation/component mapping and its issuer remain OWNER_UNKNOWN until existing source/authority evidence proves the relation.

A source pin that identifies only OperationId/EID/K but does not bind the exact physical slice is not enough to prevent cross-component or cross-incarnation reuse. A sink receipt that identifies only EID/K/amount but has no verifiable mapping to the target allocation/component is not proof that the intended R8 slice committed.

### 4.3 Canonicalization and mismatch rules

The exact binding must use the existing canonical encoding and typed semantics. The following differences cannot collapse to the same semantic slice:
- unit or quantum/scale mismatch, integer width/sign or conversion basis;
- decimal presentation/rounding mismatch;
- null versus omitted field;
- duplicate object keys or map-order ambiguity;
- Unicode-normalization or serializer-version drift;
- missing/changed target incarnation, component, subamount or amount;
- route/sink incarnation mismatch;
- reuse of K/EID for a changed binding.

If the existing source/sink contracts cannot verify identical canonical request semantics or an immutable join, reject as conflict or retain UNKNOWN/HELD. Never use a new key, successor EID or a “latest status” lookup to escape a changed binding or missing receipt. Current authentication/authorization must precede ledger inspection; current disclosure authorization must precede returning receipt details. Cross-tenant conflict must remain non-oracular.

### 4.4 Partial/component effect terminality

Where an existing operation can produce multiple physical components or partial effects, each exact irreversible slice must be separately reconciled to the extent that the existing authority's records support it.

Examples:
- A ten-unit logical dispatch creates component slices 4 and 6. A terminal receipt for the exact 4-unit slice proves only that slice, not the entire ten-unit operation.
- Replaying the 4-unit receipt against a second component, another allocation incarnation or a different resource unit is rejected.
- A receipt for one component cannot be reused as proof of the aggregate or a sibling component.
- If the 4-unit slice commits and the 6-unit slice remains COMMIT_UNKNOWN, only the first slice is COMMITTED_CONSUMPTION; the unresolved remainder remains IN_FLIGHT_OR_UNKNOWN. The aggregate operation is not fully terminal.
- If a single existing receipt is intended to settle an all-or-nothing multi-component effect, its existing contract must prove that the entire exact slice set is bound and terminal. A caller-level “all done” boolean is not enough.

If the existing receipt/binding relation is operation-level only and no immutable existing authority maps it to the exact physical slices, the affected slice remains UNKNOWN/HELD. Do not infer a join from matching amount, timestamp, ticket, address or owner label.

### 4.5 O32 existing-family exact-slice subinterleavings

Refine existing O32 same-effect, receipt non-substitution, partial-release and owner-transfer schedules only; no new case ID/family:

1. Same K/EID, same logical request, but target allocation incarnation changes. Expected: binding mismatch/conflict; no cross-incarnation receipt reuse.
2. Same K/EID and numeric amount, but component, dimension or unit changes. Expected: reject/hold the changed slice.
3. Split an effect into 4+6 slices; receive a terminal receipt for 4 only. Expected: 4 terminal, 6 held, aggregate remains incomplete.
4. Duplicate or reorder a receipt for the 4-unit slice and replay it to the 6-unit slice or a sibling allocation. Expected: exact-slice deduplication and no sibling settlement.
5. Lose receipt after effect may have committed; query exact same K and route incarnation only. Expected: COMMIT_UNKNOWN/HELD until authoritative same-effect terminality.
6. Partial source pin or route-drain binding omits one component/subamount. Expected: transition/aggregate effect remains UNKNOWN; no release or V+1 based on a subset.

## 5. Gross-grant conservation — exclusive phase classification and immutable committed history

### 5.1 Gross equation, per exact grant lineage

For every exact gross grant and its own immutable lineage, preserve B81's analytical conservation equation:

GROSS_GRANTED =
    COMMITTED_CONSUMPTION
  + OUTSTANDING_CHILD_ENCUMBRANCE
  + UNSPENT_AVAILABLE
  + IN_FLIGHT_OR_UNKNOWN
  + TERMINALLY_RETURNED_OR_RELEASED

The five terms are mutually exclusive and exhaustive for that exact original grant. They refer to the same grant lineage, allocation incarnation, component/subamount, resource dimension, unit/quantum and amount basis. For multiple grants, evaluate the equation per grant lineage or sum only compatible, separately proven grants. Never net unrelated parent residuals or unlike dimensions.

### 5.2 Exclusive category classifier at every crash cut

B81 stated that the categories are mutually exclusive; B82 specifies the positive-evidence precedence needed to make them operationally disjoint.

For each exact subamount:

**OUTSTANDING_CHILD_ENCUMBRANCE** applies only while:
- the existing authority positively identifies the exact child reservation/allocation and grant lineage;
- authoritative phase/attempt evidence shows dispatch has not begun;
- the evidence also proves that dispatch cannot still occur under that attempt (for example, the applicable existing pre-dispatch terminal/closure condition is satisfied);
- no external effect may already have linearized.

A child reservation record by itself, a local phase cache or the absence of an observed dispatch log does not prove “dispatch never began”.

**IN_FLIGHT_OR_UNKNOWN** applies as soon as:
- dispatch may have occurred or was accepted;
- an irreversible effect may have committed;
- an ACK/receipt was lost;
- the process crashed between dispatch and durable result;
- phase/authority records conflict, are missing or cannot prove that dispatch is impossible;
- the same-effect outcome is COMMIT_UNKNOWN / OPERATOR_UNKNOWN.

When the exact slice enters this condition, classify it only as IN_FLIGHT_OR_UNKNOWN. Do not keep it simultaneously in OUTSTANDING_CHILD_ENCUMBRANCE merely because a reservation/child record still exists. It remains held until exact authoritative reconciliation.

**COMMITTED_CONSUMPTION** applies only after positive exact sink terminal evidence proves the irreversible effect for that exact slice. A logical caller result, transport ACK, producer ACK, local journal entry or uncorrelated aggregate receipt is not enough.

**UNSPENT_AVAILABLE** applies only to the exact residual positively proven:
- not consumed;
- not encumbered by a child reservation;
- not dispatched and not possibly in flight;
- still eligible under the existing grant authority.

A missing phase record, empty local queue, timeout, lost ACK or stale cache is not positive proof of unspent availability.

**TERMINALLY_RETURNED_OR_RELEASED** applies only to an exact grant slice that has an affirmative terminal return/release disposition from the existing authority. It is not inferred from physical free, absence of reusable-credit receipt, compensation, timeout or record expiry.

If two independent authority writes disagree about phase, or a crash occurs between them and the current exact disposition cannot be determined, classify the affected slice once as IN_FLIGHT_OR_UNKNOWN. No gap may make it UNSPENT, and no overlap may count it twice.

### 5.3 Partial slices, split/merge and crash atomicity

For a parent grant split into child/component subamounts, maintain a disjoint partition of the exact amount in the same dimension/unit/quantum and grant lineage at every crash cut.

- A split is accepted only when the existing authority's records show the resulting subamounts are disjoint and their sum equals the exact predecessor amount.
- A partial terminal result changes only the exact slice it identifies; the unresolved remainder remains in its prior conservative category, usually IN_FLIGHT_OR_UNKNOWN after possible dispatch.
- A merge cannot erase the original slice lineage or combine unlike dimensions/units/incarnations.
- A crash between separate phase/ledger writes cannot cause the same subamount to remain in OUTSTANDING and IN_FLIGHT simultaneously, nor make it disappear from the gross total.
- Reordered/duplicated terminal receipts cannot transition a sibling or already-terminal slice.
- If the existing authority cannot prove a unique per-slice phase at a crash cut, keep that slice IN_FLIGHT_OR_UNKNOWN / HELD.

This is an analytical classifier over existing owner records, not a request for a new schema or lifecycle state. The concrete phase authority, transaction/journal and source relation remain OWNER_UNKNOWN.

### 5.4 Post-commit compensation must not rewrite committed consumption

A positively committed exact subamount remains in COMMITTED_CONSUMPTION in the original gross-grant lineage. A later refund, compensation, beneficiary correction, liability settlement or other post-commit action does not retroactively:
- turn the original committed slice into UNSPENT_AVAILABLE;
- move it into TERMINALLY_RETURNED_OR_RELEASED in the original grant equation;
- erase the historical committed effect;
- create global R reusable-admission credit;
- prove physical free or OwnerDisposition/parent-capacity settlement.

If an existing owner authority permits a post-commit compensation, it is a separate, explicitly authorized effect/accounting event with its own existing exact binding/lineage and durable terminal outcome. It must bind the predecessor committed slice, beneficiary/liability where applicable, exact component/subamount, dimension/unit/amount and current owner/source policy. Same-effect retries reuse that compensation effect's existing identity/K and exact sink/route; lost acknowledgement stays COMMIT_UNKNOWN and is reconciled, never retried under a new key.

A compensation receipt does not substitute for:
- physical-free evidence at the exact allocator boundary;
- OwnerDisposition settlement;
- parent-capacity settlement;
- global R reusable-admission credit or terminal-no-reuse disposition;
- exact cleanup-obligation closure.

A partial compensation affects only its exact subamount and cannot erase the remainder of COMMITTED_CONSUMPTION. If no existing authority/policy explicitly authorizes compensation and its exact relation, compensation and any downstream release remain OWNER_UNKNOWN / HELD. Whether OWNER_POLICY permits or forbids return-after-commit remains UNKNOWN until evidenced.

### 5.5 Separate re-grant lineage

A later positive grant after a prior terminal return/release is a distinct grant decision from the existing grant authority and has its own existing grant lineage and gross-conservation equation.

The original grant equation remains unchanged:
- the original returned slice stays in TERMINALLY_RETURNED_OR_RELEASED;
- the original committed slice stays in COMMITTED_CONSUMPTION;
- the original grant is not reopened, netted down or rewritten;
- a later grant cannot be counted simultaneously as both an original returned value and a new active slice in the original equation.

Do not infer a re-grant from ParentChargeId/ChildChargeId equality, matching amount, ticket, owner label, physical free, compensation, queue pressure or an unrelated sibling receipt. If the existing authority does not prove a separate positive grant decision/lineage, no re-grant is permitted and the value remains unavailable.

The exact re-grant issuer, decision identity, source currentness, and mapping (if any) to R reusable/nonreusable disposition remain OWNER_UNKNOWN. B82 adds no grant identifier, regrant API or policy.

### 5.6 O32 accounting/compensation refinements

Within existing O32 conservation, partial-release, COMMIT_UNKNOWN, same-key and receipt non-substitution schedules, add:
- reserved child with positive pre-dispatch proof → OUTSTANDING only;
- same child after possible dispatch/lost ACK/crash → IN_FLIGHT_OR_UNKNOWN only;
- conflicting/missing phase records at any crash cut → exactly one UNKNOWN slice;
- split 10 into 4+6, receipt for 4 only → one exact committed slice and one held remainder;
- commit 10 then compensate 3 → original 10 remains committed; separate 3-unit compensation effect/lineage, no automatic R credit/free;
- compensation commit with lost ACK/retry → same compensation identity and same exact sink result, no double refund;
- a later authorized grant after terminal return → second gross equation; original equation remains unchanged;
- duplicate/reordered receipt or compensation cannot settle another allocation/component/beneficiary.

No new O32 case IDs/oracle family. All are PLANNED/NOT RUN.

## 6. O38 observer coalitions and combined disclosure histories

### 6.1 Coalition is part of the observer where the threat model permits pooling

B81's W0/W1 paired-world observer-equivalence applies to the complete observable history. B82 clarifies that the observer may be a coalition of principals who can realistically share or combine individually authorized outputs under the actual threat model.

Potential coalition transcripts include:
- separate tenant/project dashboards or scoped views;
- individually authorized metric/alert subscriptions;
- support bundles, exports, traces/exemplars and diagnostic attachments;
- admin or operator outputs from different scopes;
- repeated queries by multiple principals whose outputs can be pooled;
- alert timing, cache refresh, retry/backpressure behavior and known external tenant events.

Two views that are individually non-isolating may become singleton-revealing when joined or differenced. An observer's effective view is the combined transcript available to that coalition, not merely each principal's isolated API response.

### 6.2 Paired-world test over coalition transcripts

For each coalition allowed by the actual threat model, compare:
- W0: no protected obligation/slice/route exists;
- W1: identical except for one protected tenant/operation/route/component/compensation event.

The combined coalition transcript must be indistinguishable across all permitted members, query histories, overlapping filters/windows, caches, timing, alerts, backpressure, dashboards, logs/metrics/traces, exports/support and downstream recipients.

If the owner-approved threat model intentionally excludes a coalition or forbids a sharing path, that exclusion and the allowed sharing/recipient model must be explicit in existing OWNER_POLICY/threat-model authority. Separate credentials alone are not proof that outputs cannot be pooled.

If coalition membership, recipient roster, query history, scope authorization or sharing model is incomplete, non-isolation is not established; withhold the affected projection for that coalition using the same policy-defined unavailable/UNKNOWN behavior in both worlds. Do not expose a suppression marker, missing-series difference, changed timing or alert cadence that reveals the protected fact.

### 6.3 Roster and slice evidence are also sensitive disclosures

Exact route membership, incarnation, fence ACK, registration time, failed-member list, allocation/component mapping, compensation receipt, issuer identity and correlation digest are themselves potentially sensitive operational facts. They remain subject to existing audience authorization, least privilege and audited disclosure.

Do not expose them as broad metric labels, support lookups, stable hashes, debug errors, dashboard drill-down or cross-tenant trace correlation. Current auth must precede inspection; current disclosure authorization must precede returning detail. A conflict response must not disclose whether another tenant has the same K, route or receipt.

### 6.4 O38 existing-family coalition subinterleavings

Refine existing O38 paired-world/differencing schedules only:
- principal A sees an aggregate and principal B sees a different authorized aggregate; coalition subtraction isolates one protected tenant;
- combine a dashboard with alert timing, support bundle, trace exemplar or export to identify a singleton;
- combine separately authorized route/fence ACK views to infer membership change or hidden sink existence;
- combine exact compensation and tenant/beneficiary outputs to infer a protected committed operation;
- repeated overlapping filters/windows and known external events isolate a component amount or age;
- coalition sees a suppression, missing-series, empty-vs-non-empty, latency/cache or retry difference in W1 only.

No new O38 case ID/oracle family, cohort threshold, DP budget, query-window size, numeric suppression floor or new owner policy is invented. All schedules remain PLANNED/NOT RUN.

## 7. As-built Graph Core — exact local boundary, no production authority inferred

### 7.1 Local publication CAS only

The supplied source snapshot establishes one in-process Graph Core publication boundary:
- R1 and R2 GraphStore use a local RwLock<Arc<GraphGeneration>>;
- local publish validates expected local version and exact store/parent-head identity before replacing the local immutable head;
- readers holding an Arc pin retain the prior local generation;
- R2 GraphNamespaceId is allocated via process-local AtomicU64;
- R2 DeltaJournal is explicitly process-local, non-serializable and non-durable.

The defensible linearization point is the Arc-head replacement under that process-local write lock. If all relevant callers/readers use that one GraphStore instance in that one process, it provides local generation publication ordering and stale local-head rejection among those threads.

It is not:
- a durable graph/project/tenant/DB incarnation identity;
- a credential, capability, permission or authorization proof;
- a cross-process or distributed CAS;
- a source-version authority or a pin preventing external V→V+1;
- a remote sink fence validated at effect linearization;
- a durable journal or crash-surviving same-effect resolver;
- a closed or frozen external sink/route/replica/consumer/bypass roster;
- OS/physical memory reclaim, external allocation free or remote drain proof.

### 7.2 Restart/fork/clone/replay ABA boundary

Process-local AtomicU64 values can be reissued after restart or independently allocated by another process. Forked/cloned processes can begin from the same counter state. Arc pointer/object identity is local to an address space and cannot be used as a durable cross-process parent identity. Two local GraphStore instances can independently publish divergent local successors from similar numeric versions without a shared external authority.

A process-local DeltaJournal disappears as an authoritative recovery record with process loss. Its absence is not NO_EFFECT; its presence is not a durable terminal receipt. Reconstructing a graph generation from a local fixture cannot prove that an external effect did not already commit.

Do not export local namespace number, pointer identity, parent-head identity, local sequence or debug store address as a tenant label, source authority, receipt correlation identity or authorization token. If an external wrapper maps the local store into a durable tenant/project identity, that mapping must be proven by the existing authenticated authority and its current ACL/source/disclosure contract; no such mapping was demonstrated by the scoped audit.

### 7.3 Production reachability and evidence boundary

The scoped source facts:
- src/lib.rs maps active library API graph_core to graph_core_mvp_r1.rs and declares graph_core_mvp_r2_candidate separately;
- the inspected src/main.rs production binary root module list contains no Graph Core module;
- targeted search of src/mcp.rs found no Graph Core module/API references;
- R1/R2 source headers expressly disclaim PostgreSQL source-cut, ACL/currentness, WMA, durable disk journal, multi-process writer fence, distributed CAS, OS reclaim receipt and CLI/production retrieval integration.

This supports the statement that the supplied source snapshot does not establish a production executable/MCP/retrieval Graph Core path. It does not prove that no indirect caller, alternate binary, embedding, dynamic registration or other uninspected wrapper exists. cargo metadata was attempted read-only but could not run because cargo was absent from the managed workspace PATH; no cargo metadata/build/test result is asserted.

A bounded keyword search in the two inspected PostgreSQL graph/task-node modules did not find literal OperationKey, EffectOperationId, SinkOutcomeReceiptId, source_version, writer_fence, ProviderCapacityPermit or OwnerDisposition strings. This is not a complete semantic audit and does not prove equivalent relations are absent elsewhere.

Until a full, authorized source/call-path audit and existing authority evidence establish otherwise, the Graph Core R1/R2 modules are characterized only as local in-memory library primitive/candidate. No external, durable, multi-tenant, cross-process, MCP, CLI or production effect/retrieval use is qualified by this source snapshot.

### 7.4 O32/O38 source-boundary acceptance predicates

Within existing O32/O38 suites, preserve the following source-derived expectations:
- same process/store: local GraphStore expected-version + exact parent/store identity may serialize local head publication;
- second process/store: local Arc/RwLock/AtomicU64 identity does not serialize or fence it;
- restart/fork/clone: process-local namespace/head/journal identity cannot prove durable uniqueness or effect terminality;
- remote effect: a local GraphStore publish before/after an external call does not prove current V or current F at the remote sink;
- roster: local GraphStore does not freeze or enumerate remote membership;
- reader-pin drop: proves only process-local reference release, not OS/allocator/remote sink reclamation.

These are source-derived design boundaries and manual review predicates, not tests run or formal proof. Do not present them as evidence of a current production exploit or full repository call-graph coverage.

## 8. Updated acceptance matrix

| # | B82 acceptance predicate | Design classification at this cut |
|---:|---|---|
| 1 | Existing membership/route authority keeps the effective sink roster closed throughout CLOSING→fence/quarantine→drain→reconcile→V+1, or every mutation is included/fenced before V+1 | Required safety condition; actual authority, enumeration completeness, mutation serialization, bypass writers and per-incarnation receipts remain OWNER_UNKNOWN. |
| 2 | Route/replica/callback replacement after fence ACK invalidates that ACK unless the existing authority proves the new exact incarnation inherits/enforces the current fence | Required; exact incarnation source and readback/transfer evidence remain UNKNOWN. |
| 3 | Existing request binding/immutable relation and same-route receipt identify exact allocation incarnation/component/subamount/dimension/unit/amount as well as EID/K/route | Required; R1 binding/claim envelopes exist as design, but exact join to B79 AllocationId/R_ticket/component and deployed sink proof are not established. |
| 4 | Partial/component effects are reconciled per exact slice; aggregate terminality waits all required slices | Required; partial-effect topology/receipt contract remain OWNER_UNKNOWN. |
| 5 | Five gross-grant categories are exclusive at every crash cut using positive phase/dispatch/terminal evidence | Analytical classifier explicit here; exact phase authority and transition serialization remain OWNER_UNKNOWN. |
| 6 | Post-commit compensation never reclassifies historical committed consumption or creates R reusable credit by itself | Required; any permitted compensating authority/policy/lineage remains OWNER_UNKNOWN. |
| 7 | Later positive re-grant is separate existing-authority grant lineage and separate gross equation; original grant is not reopened | Required; actual re-grant authority/policy remains OWNER_UNKNOWN. |
| 8 | O38 includes realistic coalitions pooling separately authorized outputs where threat model permits; any exclusion is explicit under existing authority | Required privacy model; actual observer/recipient/share/query topology and OWNER_POLICY remain UNKNOWN. |
| 9 | Graph Core local namespace/store/head identity is not treated as durable auth/currentness/fence; local CAS remains local | Source-supported boundary for the inspected snapshot; no broader call-graph or production embedding audit is claimed. |
| 10 | Gate 3/Stage B/POC-1 remain unchanged absent their separate evidence and authorization | Gate status unchanged; this document grants no implementation/test/runtime permission. |

An explicit design predicate is not implementation evidence. No matrix entry implies that any authority, membership freeze, exact-slice relation, compensation policy, re-grant path, coalition observer control, test, proof or runtime adapter exists.

## 9. Explicit UNKNOWN / unresolved owner evidence

The following remain UNKNOWN / OWNER_UNKNOWN until exact existing contracts, source and authority evidence prove them:
- actual source-version owner, source scope/incarnation and V transition semantics;
- whether any current source CAS/conditional transition is serialized with the actual irreversible sink effect;
- whether an existing durable source pin/claim exists, its authority, scope, restart durability, expiration/release, sink enforcement and relation to EID/K;
- actual sink/route/replica/partition/consumer/callback/replay/bypass/descendant roster and authoritative completeness/listing/mutation history;
- every writer/control path that can add/replace/reconfigure/reactivate a sink or route while CLOSING is active;
- whether existing membership authority freezes/serializes all mutations or incorporates every mutation before V+1;
- exact route/sink incarnation and current fence issuer/readback/quarantine evidence;
- complete old-generation in-flight descendant drain and exact same-route terminal reconciliation;
- exact OperationKey↔R1 OperationId and command→EffectOperationId cardinality/minting authority;
- reservation/action idempotency identity versus sink K mapping in ProviderCapacityPermitV1/resolver;
- canonical binding/digest semantics and immutable relation to AllocationId/incarnation/R_ticket/component/subamount/dimension/unit/amount;
- whether effects are partial/component/multi-slice and how each exact slice is terminally represented;
- gross-grant bucket phase authority and positive proof that dispatch did not begin/cannot still occur;
- post-commit compensation authority, permission, binding, beneficiary/liability, currentness and terminal receipt;
- whether owner policy permits or forbids return-after-commit and how any separate compensation maps to parent/global-R accounting;
- exact existing positive re-grant authority and separate grant-lineage mapping;
- all real operator audiences, coalition/sharing model, scope authorization, metrics/alert/notification/export/support/backup/downstream roster;
- authoritative timestamps, age origins, clock source/comparability and retries/restart semantics for each phase/cleanup obligation;
- repeated query/filter/cache history, low-cohort membership and non-isolation evidence;
- whether local Graph Core is embedded/referenced by any other binary/service/caller outside the inspected source paths;
- any wrapper mapping local GraphStore identity to durable tenant/project/source identity;
- actual ACL, principal/delegation, currentness and disclosure enforcement outside the R1/R2 source modules;
- any persistence, snapshot/restore, replication or cross-process CAS/fence in other uninspected components.

No missing evidence authorizes inference, new authority, invented membership epoch, compensating effect or admission eligibility. Conservative hold is the required disposition.

## 10. Non-goals, gates and acceptance boundary

B82:
- is design-only and not a production implementation or full repository audit;
- does not adopt a source pin, new token, membership epoch, distributed lock, new transaction coordinator, new API/schema/receipt or new observability role;
- does not claim current Graph Core runtime implements R1/R2, exact slice binding or roster closure;
- does not claim any production MCP/CLI/retrieval Graph Core path in the supplied source snapshot;
- does not close Gate 3, Stage B, POC-1 or any TaskCtl custody blocker;
- does not modify #316–#318, R1, R4, B73–B81, product source or protected/quarantined artifacts;
- does not claim executed O32/O38 tests, solver/model checking, formal proof, benchmark or runtime evidence.

At this cut:
- Graph Core + Memory/WMA remains P0;
- Gate 3 remains NO-GO / NOT PASSED;
- Stage B implementation remains NOT ACCEPTED / NOT QUALIFIED; the inspected source contains local in-memory library code, but no production Graph Core integration is evidenced;
- POC-1 remains PRE-EXECUTION HOLD / NO TEST RUN;
- Stage C remains excluded;
- Crosswalk R2/D2 201–386 remains PARTIAL / BLOCKED / NOT READ;
- H1 #6293, H2 #41 and H3 #332 retain their existing blocked TaskCtl statuses and epochs;
- H3 #332 remains STRICT NO RESUME.

B82 is only an additive candidate. It can be considered for design acceptance after exact canonical publication/readback and independent H1 security/privacy, H2 resource/SRE and H3 formal/oracle reviews of the same final bytes. Any further edit creates another immutable successor and invalidates reviews of the previous hash. Even after design review, implementation requires separate applicable gates and controlled execution evidence. No design review alone closes Gate 3 or Stage B.

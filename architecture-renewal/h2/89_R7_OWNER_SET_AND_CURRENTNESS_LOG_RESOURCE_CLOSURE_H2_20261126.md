# Amai Graph Core + Memory/WMA — R7 Owner-Set and Currentness-Log Resource Closure Overlay (H2)

**Artifact:** AMAI-GRAPH-MEMORY-WMA-R7-H2-OWNERSET-CURRENTNESS-RESOURCE-CLOSURE  
**TaskCtl:** AMAI-20261126-d2bb0b18  
**Parent workline:** AMAI-20261111-8091f46a  
**Role:** H2 — data consistency, concurrency, resource accounting, performance, SRE and recovery  
**Created:** 2026-11-26  
**Status:** ADDITIVE DESIGN-ONLY OVERLAY — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN  
**Implementation / test / proof / model-check / benchmark / build / runtime / deployment authority:** NOT GRANTED  
**Gate 3:** NOT PASSED  
**Stage B:** NO-GO / NOT STARTED  
**R17.1 disposition:** MODIFY / WITHHOLD — NOT ACCEPTED

---

## 0. Executive disposition and exact boundaries

This document closes three documentary gaps identified by H2's R7 review, without changing the R5, R6, R7 drafts or the prior H2/88 review:

1. It defines **OwnerSetWitnessV1** as an independently reconstructible proof of the complete applicable owner universe, rather than a signed digest of a coordinator-selected list.
2. It corrects the **F04** trace so that the optional authority-change barrier is not confused with the mandatory per-attempt egress lifecycle, and makes each durable crash cut explicit.
3. It defines a proposed owner-controlled resource, admission, retention, replay, archival and recovery lifecycle for **AuthorityCurrentnessFenceLogV1**.

It also carries forward **H2-R8R3-01..05** with evidence packages and pass/fail closure predicates, repairs the full **FindingTraceRowV1** field set for F04, and makes cross-parent shared/COW conservation unambiguous.

This is a documentary proposal only. It does not assert that any owner registry, currentness log, topology, backend, replication arrangement, queue, quota, clock, resource unit, numeric profile, retention period, service-level objective or deployment exists. Every such fact remains **OWNER_UNKNOWN / TBD** until an authoritative owner supplies evidence and an independent verifier reconstructs it.

No actual owner names, service names, DB limits, queue bounds, lock timeout, clock source, retry count, retention horizon, replication target, fairness weight, tenant share, throughput or SLO is invented. PostgreSQL and NATS are not introduced as Amai dependencies by this overlay. PostgreSQL's role as canonical persisted state and ExecCtl's role as the sole Amai task/control/lease/restore authority remain as stated in the source drafts; this document does not move those authorities.

No source code, schema, DDL, SQL, database, test, fixture, proof runner, model checker, build, benchmark, runtime, host, VM, network, restore, deployment, service or indexing surface was accessed or executed. All proposed vectors are **DESIGN_ONLY / NOT_RUN**. No finding is technically closed; no SRE sign-off, normative adoption, freeze, Gate 3 passage, Stage B readiness or implementation authority is claimed.

## 1. Sole inputs, fingerprints and custody

Only the following four exact input files were used. Each was verified against its TaskCtl-pinned six-field fingerprint before content reading; each was read sequentially through empty EOF; and each post-read fingerprint matched its pre-read fingerprint.

| # | Exact project-relative path | SHA-256 | Physical lines | Bytes | Type / mode | Inode / device / nlink |
|---:|---|---|---:|---:|---|---|
| 1 | architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a | 4060 | 383215 | regular / 0600 | 111055841 / 66306 / 1 |
| 2 | architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40 | 709 | 63986 | regular / 0600 | 111019254 / 66306 / 1 |
| 3 | architecture-renewal/88_GRAPH_CORE_MEMORY_WMA_CORRECTIVE_SUCCESSOR_R7_DRAFT_20261125.md | b26a559b17e065a63a381458fabe15bfdd4c1c674fb3b51724ed0c4cafd07d8f | 659 | 59394 | regular / 0600 | 111019364 / 66306 / 1 |
| 4 | architecture-renewal/h2/88_R7_RESOURCE_SRE_REVIEW_H2_20261125.md | 8e22cf1f3b106c59881dd7cc2bd8dd9acb0cd3c3c446b54ee87ad55be77433a3 | 299 | 33618 | regular / 0600 | 111020896 / 66306 / 1 |

**Read protocol result:** R5 reached empty EOF at offset 4061; R6 at 710; R7 at 660; H2/88 at 300. No trailing content was returned at those EOF positions. PRE=POST for all four inputs across SHA-256, line count, byte count, type, mode, inode, device and link count.

**Sole output:** architecture-renewal/h2/89_R7_OWNER_SET_AND_CURRENTNESS_LOG_RESOURCE_CLOSURE_H2_20261126.md. It was absent at output PRE before the write. No other output path is authorized.

**Exclusions:** no H1 or H3 report/output was read; no H3/122 or H3/123 integrity incident artifact was read; no quarantined R17.1 candidate or similarly quarantined candidate was opened, inspected, stat'ed, hashed, copied, diffed or modified; no R4 base, annex source documents, Crosswalk R2 D2 lines 201–386 or derivatives, Chat2Agent source/runtime or peer output was used.

## 2. Normative vocabulary and common invariants

### 2.1 Typed unknowns and evidence maturity

The following distinctions are mandatory:

- **OWNER_UNKNOWN:** the actual responsible owner/authority has not been authoritatively named and evidenced.
- **NOT_CREATED:** a required evidence object or independent verifier does not yet exist.
- **UNKNOWN:** the proposition cannot safely be determined from current, comparable evidence.
- **INCOMPLETE:** a required field, record, page, owner or receipt is absent.
- **STALE:** a source revision, authority incarnation or observation cut no longer matches the current one.
- **CONFLICT:** two records for the same immutable identity disagree or reuse an idempotency identity with different content.
- **RECONCILING_UNKNOWN:** owner-universe or settlement completeness cannot be proved; no terminal aggregate may be emitted.
- **DESIGN_ONLY:** normative proposal text exists, but no operational implementation or owner proof is asserted.
- **NOT_RUN:** no test, proof, model check, benchmark or runtime exercise was performed.

Absence is not zero. Missing pages, owners, acknowledgements, units, limits, receipts or source revisions never become a valid empty set, no-grant result, release, terminal state or permission.

### 2.2 Authority and scope separation

A project graph, cache, vector index, model score, projection, resource permit, fairness position or log record does not create task ownership, tenant membership, ACL permission, disclosure permission, trust, retention authority or restore authority.

A resource settlement receipt settles only the exact resource allocation/charge to which it is bound. It does not settle a provider effect, EgressTicket, recipient receipt, cache payload, privacy deletion, DB snapshot, queued copy or another resource dimension. An authority-currentness record orders only the named currentness domain; it is not itself a grant to read or dispatch.

### 2.3 Exact identity and replay

Every witness, page, owner record, disposition, log record and receipt is bound to the exact immutable identity set applicable to that object: schema revision, operation and attempt where applicable, binding/security-context digest, tenant/scope/object incarnation, resource boundary, dimension/unit, registry/source revision vector, authority incarnation, and the relevant parent/child/shared allocation domain.

Same idempotency key plus same immutable digest is an idempotent replay. Same key with a different digest is a conflict. Stale sequence, changed incarnation, digest mismatch, incomparable revision, duplicate identity or missing terminal receipt cannot overwrite or silently repair a prior state.

## 3. H2-R7-P1-01 — complete and independently verifiable OwnerSetWitnessV1

### 3.1 Requirement

**OwnerSetWitnessV1** is the authoritative proof of the complete universe of owner authorities applicable to one exact resource-settlement operation. It is not a coordinator-generated roster, a signed selected list, a digest of records already observed, or a completeness claim based on the number of receipts received.

The witness MUST establish both:

1. **Universe completeness:** every owner authority that can own, reserve, retain, transfer, consume, release or otherwise account for a charge within the named boundary/dimension/cut was included in the enumeration or explicitly classified as not applicable.
2. **Disposition completeness:** the subsequent owner-disposition vector contains exactly one current disposition for every applicable owner in that proved universe, with no omitted, duplicated, substituted or out-of-scope record.

A complete disposition vector relative to an incomplete roster is incomplete. A signature authenticates the signer and bytes; it does not, by itself, prove that the selected list exhausts the owner universe.

### 3.2 Proposed typed schema

The following is a design schema, not a claim that the registry or implementation exists.

**OwnerSetWitnessV1 header**

Required fields:

- schema identifier OwnerSetWitnessV1 and immutable schema revision;
- unique witness ID and immutable witness digest;
- exact operation ID, attempt ID and OperationBindingV1 digest;
- immutable security-context/principal digest and tenant/scope/object incarnation references;
- exact resource-boundary reference and physical-boundary incarnation reference;
- ResourceDimensionV1 reference, unit reference, quantum definition reference and dimension-registry revision;
- parent allocation, child allocation and shared-allocation-domain references, including explicit NOT_APPLICABLE where the operation has no such relationship;
- authoritative owner-registry AuthorityRefV1, authority incarnation and authority key/verification reference;
- owner/dimension/boundary registry root reference and root digest;
- immutable registry snapshot object/reference, snapshot identity, snapshot epoch/revision and source RevisionVectorV1;
- canonical enumeration query/filter/scope digest, with the exact inclusion and exclusion rules committed by digest;
- first-page digest, terminal-page digest, page count and enumerated-record count;
- terminal end-of-universe receipt reference and digest;
- witness creation cut, monotonic registry sequence and any validity/currentness reference required at the consuming authorization point.

The owner registry root MUST cover the authoritative inventory of owner authorities and the dimensions/boundaries in which they may hold obligations. The snapshot MUST be immutable for the enumeration. The witness MUST not splice pages from different roots, snapshots, authority incarnations, query digests or revision vectors.

**OwnerSetPageV1**

Each page contains:

- witness ID, page ordinal, page ID and page schema revision;
- registry authority and incarnation;
- immutable registry root and snapshot references;
- exact query/scope digest and source revision vector;
- typed first-page marker for page zero, or predecessor page digest for every later page;
- input cursor and output cursor;
- canonical ordered record payload and its digest;
- explicit terminal-page indicator;
- page count/record count contribution and issuer receipt.

Cursor enumeration MUST be non-forked and non-skipping: the first page uses the typed start marker; every subsequent input cursor equals the preceding output cursor; every non-terminal page advances; one and only one terminal page closes the sequence. A repeated cursor, forked cursor, page ordinal gap, duplicate page identity, two terminal pages, premature terminal page or page from another revision makes the witness incomplete.

**OwnerSetRecordV1**

Each enumerated registry record contains:

- canonical owner AuthorityRefV1 plus owner authority incarnation;
- owner class/category, as registered by the authoritative registry;
- registry entry identity and revision;
- exact boundary and resource-dimension applicability;
- unit/quantum reference where applicable;
- parent/child/shared allocation-domain applicability;
- applicability state: APPLICABLE, NOT_APPLICABLE or UNKNOWN;
- typed reason and source evidence reference for NOT_APPLICABLE;
- exact scope/operation/attempt binding where the owner record is operation-specific;
- source registry revision and record digest.

UNKNOWN is never a successful closure classification. NOT_APPLICABLE requires a positive, owner-authenticated exclusion predicate tied to the exact operation, boundary and dimension; omission from a page is not an N/A classification. No concrete Amai owner identity is supplied by this schema.

**OwnerSetTerminalReceiptV1**

The terminal receipt commits to:

- registry authority and authority incarnation;
- registry root and immutable snapshot/revision;
- exact canonical query/scope digest and source revision vector;
- first-page and terminal-page digests;
- contiguous page count and total unique record count;
- terminal cursor/end-of-universe marker;
- digest of the complete ordered page chain and enumerated owner set;
- explicit closure decision and issuer sequence.

A page's terminal-page flag without this receipt is not a closure proof. A digest over an observed owner list without an authoritative root/snapshot and terminal end-of-universe receipt is not a closure proof.

### 3.3 Complete-universe closure predicate

An independent verifier may classify the witness VERIFIED_COMPLETE only when all checks below pass:

1. The authoritative registry root, authority incarnation, immutable snapshot and source revision vector are valid and comparable to the exact operation cut.
2. The canonical query/filter defines the complete relevant owner universe for the named boundary, dimension, unit and allocation domain; no caller-controlled narrowing can omit an owner capable of holding an obligation.
3. Page ordinals are exactly contiguous from zero through the declared final page.
4. The first-page marker is valid; each later predecessor digest equals the immediately prior page digest.
5. Every input cursor equals the previous output cursor; every non-terminal page advances; exactly one final page is terminal.
6. Every page agrees on registry root, snapshot, authority incarnation, query digest and source revision vector.
7. The end-of-universe receipt commits the terminal page, page-chain digest, root, snapshot, revision vector, page count and record count.
8. Owner registry entry identities and owner authority incarnations are unique within the complete enumeration; duplicate IDs, same-ID/different-digest records or duplicated page content fail closure.
9. Every enumerated owner/dimension/boundary record has exactly one authenticated applicability classification. Unknown or absent classification fails closure.
10. The set of APPLICABLE and NOT_APPLICABLE entries is independently reconstructed from the authoritative registry and exactly matches the enumerated universe. The verifier checks exclusions as well as inclusions.
11. The subsequent disposition vector has exactly one current entry for every applicable owner and no disposition for an unproven owner. Every entry binds the witness digest and exact operation/attempt/security/boundary/dimension/unit/allocation identity.
12. The witness digest commits to the complete ordered page chain, terminal receipt, classifications and all scope bindings.

A coordinator summary, record count, signature on a selected owner list, last-page boolean, receipt count or digest of observed dispositions is insufficient.

### 3.4 Revision races and currentness

The witness is valid only for the root, snapshot, authority incarnation and source revision vector it names. A registry change, newly registered owner, dimension/boundary change, authority reincarnation or applicability-rule revision before the dependent authorization/settlement linearization point invalidates the witness.

The consuming authority MUST compare the witness's revision vector and root/incarnation with the current authoritative state at the common currentness point. If the authorities cannot be synchronously compared or serialized, the result is RECONCILING_UNKNOWN; no protected operation or terminal settlement proceeds.

A witness cannot be reused for another operation, attempt, security context, tenant/scope incarnation, resource boundary, dimension, unit, parent/child/shared domain, purpose or recipient unless a separately versioned contract explicitly proves equivalence. No equivalence is inferred here.

### 3.5 Omission, duplicate, new-owner and empty-set handling

| Condition | Required result | Forbidden interpretation |
|---|---|---|
| Missing root, snapshot, terminal receipt or page | RECONCILING_UNKNOWN | Empty/complete owner set |
| Incomplete page chain, cursor fork/gap or missing terminal proof | RECONCILING_UNKNOWN | Complete because record count matches |
| Duplicate owner/page or same ID with different digest | RECONCILING_UNKNOWN / CONFLICT | Deduplicate silently |
| New owner or changed registry revision before commit | Invalidate witness; rebuild exact same operation's witness or remain unknown | Reuse the old witness |
| Unknown applicability or unproven N/A | RECONCILING_UNKNOWN | Treat as non-applicable |
| Disposition omitted for an applicable owner | RECONCILING_UNKNOWN | Aggregate remaining owners |
| Disposition supplied by an owner outside the witness | CONFLICT / RECONCILING_UNKNOWN | Expand the set silently |
| Zero applicable owners | NOT_APPLICABLE only when the complete witness independently proves zero applicable owners and all records are valid N/A | Infer no owners from an empty vector |
| Applicable owners all explicitly prove no grant | DENIED_NO_GRANTS only under R6 total coordinator predicate | Infer no grant from absent receipts |
| Any missing/stale/incomparable/unknown/partial owner result | RECONCILING_UNKNOWN; retain maximum proven obligation | Zero, release, DRAINED or reclaim |

### 3.6 Settlement binding and objective closure test

The settlement vector MUST reference one witness digest and include one disposition per applicable owner. The R6 state/amount/receipt checks still apply: NO_GRANT, RESERVED, CONSUMED, RELEASED, RETAINED, NOT_APPLICABLE, UNKNOWN and CONFLICT retain their existing semantics. The coordinator MUST NOT rewrite a missing disposition into NO_GRANT or RELEASED.

**Pass predicate:** an independent verifier, using the authoritative registry root and immutable source snapshot, reconstructs the complete owner universe for the exact operation/attempt/boundary/dimension/unit/cut; verifies non-forked enumeration and terminal closure; independently reproduces all applicability/N/A classifications; and obtains a one-to-one match between the applicable owner set and current disposition entries. The source revision remains current at the settlement linearization point.

**Fail predicate:** any missing, duplicated, stale, forked, unclassifiable, unenumerated, incomparable or mismatched item; any source change after the witness cut and before authorization; or any disposition mismatch. Fail maps to RECONCILING_UNKNOWN, with all unresolved charges retained.

**Evidence required before closure:** authoritative registry identity and owner appointment; registry/root/snapshot proof; issuer receipts; raw page/cursor chain; independent verifier implementation and result; adversarial omission/duplication/fork/revision-race cases; exact witness and verifier digests; and owner-approved resource-boundary/dimension dictionary. All are OWNER_UNKNOWN / NOT_CREATED until supplied. No verifier or test was run for this overlay.

## 4. H2-R7-P2-01 — corrected F04 optional mutation branch and mandatory egress attempt

### 4.1 Two distinct protocols

R7's source-authority mutation barrier and R6's egress-attempt lifecycle solve related but different problems. They MUST be represented as distinct branches in the F04 trace.

**Optional authority-change branch** — included only when a relevant authority mutation exists for the exact affected scope/operation:

AUTHORITY_CHANGE_INTENT_PERSIST  
→ AUTHORITY_CHANGE_HOLD_APPEND  
→ SOURCE_HOLD_ACK  
→ AUTHORITY_CHANGE_APPLIED  
→ PARTICIPANT_ACK_VECTOR_COMPLETE  
→ AUTHORITY_CHANGE_BARRIER_RELEASED.

This branch is not manufactured for an ordinary dispatch when no relevant authority change is pending. If a relevant hold exists, dispatch/cache use remains blocked until the exact barrier release is durably observed. The branch must use the single common AuthorityCurrentnessFenceLogV1 order from R7; a source mutation may not become effective before its global hold is appended. Missing participant acknowledgement leaves the hold active.

**Mandatory egress-attempt branch** — required for every external dispatch attempt, regardless of whether the optional mutation branch ran:

EGRESS_INTENT_PERSIST  
→ PER_ISSUER_PERMIT_PREPARE  
→ INDIVIDUAL_PREPARED_RECEIPTS  
→ EGRESS_TICKET_PERSIST  
→ PREPARED_ALL  
→ DispatchAuthorizationCommit  
→ EXACT_ONE_USE_CONSUMPTION_ACKNOWLEDGEMENTS  
→ POSSIBLY_ESCAPED_FENCE  
→ PHYSICAL_SEND  
→ EXACT_TERMINAL_EFFECT_RECEIPT.

The mandatory order preserves R6's rule that permit preparation is not permit consumption and that the durable ticket is persisted with the exact issuer reservation receipts before the final commit. PREPARED_ALL is a common-log aggregate event, not a substitute for any individual issuer receipt.

### 4.2 Mandatory typed records and binding

Every record in the mandatory branch binds to one immutable OperationBindingV1 digest, exact operation ID and exact attempt ID.

- EgressIntentV1: exact payload digest, source/parent lineage, recipient/route, purpose, policy revision, visibility manifest, deletion frontier, requested permit classes and stable idempotency identity.
- PermitPrepareRequestV1: exact issuer authority/incarnation, requested one-use permit, exact scope/recipient where applicable, operation/attempt and binding digest, resource dimension/unit where a capacity reservation is involved.
- PreparedPermitReceiptV1: exact issuer/incarnation, permit and reservation IDs, scope/recipient, binding digest, expiry/revocation revision, owner sequence and prepared/held state.
- EgressTicketV1: exact intent ID/digest, all and only required prepared receipt references, payload digest, recipient/route, operation/attempt, security-context digest and idempotency identity.
- PreparedAllReceiptV1: complete owner-set witness digest, required issuer set, sorted individual prepared receipt references, exact ticket/binding identity, currentness vector, log authority/incarnation/sequence and append receipt.
- DispatchAuthorizationCommitV1: ticket digest, currentness head/vector, exact prepared-permit vector, recipient/route, policy/visibility/deletion revisions, dispatcher identity, decision sequence and durable commit receipt.
- PermitConsumptionAckV1: exact issuer/incarnation, permit/reservation ID, ticket and binding digests, exact commit authority/incarnation/sequence, consumed one-use state and owner sequence. A generic broker ACK or transport acknowledgement is not this receipt.
- PossibleEscapeFenceReceiptV1: exact ticket/attempt/recipient/route, common log authority/incarnation/sequence, dispatch authorization commit reference, one-way possible-escape state and exact egress-boundary identity.
- EffectTerminalReceiptV1: exact original ticket/attempt, recipient, route and effect digest, terminal result, authority/incarnation, monotonic receipt sequence and external evidence reference.

No receipt may be reused across attempts, recipients, routes, tickets, bindings, resource dimensions or authority incarnations.

### 4.3 Mandatory ordering and state guards

1. **Persist intent.** Persist EgressIntentV1 with exact binding, attempt, route, recipient, policy, visibility and deletion references.
2. **Prepare each issuer.** Every required permit issuer independently reserves/holds its one-use permit and returns an individual PreparedPermitReceiptV1. Preparation is not consumption and grants no right to send. A missing issuer receipt means the set is not prepared.
3. **Persist the ticket.** Persist EgressTicketV1 only after the exact required prepared receipts are available; bind the ticket to those receipts and the complete owner-set witness. Do not persist a ticket that silently omits a required issuer.
4. **Append PREPARED_ALL.** Append the aggregate PREPARED_ALL event to the common currentness/dispatch log only after the complete owner set is verified and every required individual prepared receipt is validated. It commits the sorted full receipt vector and exact ticket/binding identity.
5. **Commit dispatch authorization.** At the actual authorization boundary, execute one DispatchAuthorizationCommit against the common current AuthorityCurrentnessFenceLogV1 head. It rechecks principal/scope/consumer/purpose/recipient/route, source/parent lineage, policy, visibility, deletion, permit revocation/expiry/one-use revisions and all relevant holds. One exact ticket receives at most one COMMIT or ABORT decision.
6. **Acknowledge one-use consumption.** Each permit issuer must either treat the durable COMMIT sequence as its authoritative one-use consumption transition and return an idempotent exact PermitConsumptionAckV1, or write a separate exact consumption receipt keyed to that commit sequence. The dispatcher MUST wait for all required acknowledgements before invoking physical send. If any issuer cannot honor or acknowledge the exact commit, no send occurs and the attempt remains in reconciliation.
7. **Establish possible-escape fence.** Immediately before the one permitted physical invocation, append/confirm the exact POSSIBLY_ESCAPED fence for the original ticket and attempt in the common ordered domain. No later revoke/delete/quarantine event may retroactively declare the already fenced attempt unsent.
8. **Send once.** Invoke the physical send once for that exact ticket, recipient and route. The fence is not permission for another attempt. If the physical boundary cannot prove the fence and all one-use acknowledgements, it must not send.
9. **Settle from terminal evidence only.** Accept only the exact external effect terminal receipt or exact actual-egress-boundary no-escape receipt. Timeout, process exit, missing callback, missing broker ACK, absent log entry or an operator statement is not terminal evidence.

The common DispatchAuthorizationCommit is the durable authorization/one-use decision. The separate POSSIBLY_ESCAPED fence is the final one-way boundary immediately preceding physical send. This decomposition makes the required issuer-acknowledgement interval explicit: after COMMIT but before the fence, no physical invocation is allowed; if recovery cannot determine whether the fence/send boundary was crossed, it remains COMMIT_UNKNOWN / POSSIBLY_ESCAPED as appropriate and MUST NOT create a replacement attempt.

### 4.4 Same-attempt crash and recovery table

| Durable cut | State/recovery classification | Permitted recovery | Prohibited action |
|---|---|---|---|
| Before intent persistence | NOT_CREATED | A new operation may be created because no attempt identity or reservation exists | Reuse an unpersisted intent as evidence |
| After intent, before any permit prepare | INTENT_PERSISTED | Resume the exact intent/attempt or cancel before commit | Send or claim a reservation |
| During issuer preparation, with some receipts missing | RECONCILING | Query/complete/compensate the exact outstanding reservation IDs under the same attempt | Treat missing issuer as N/A or create another ticket |
| After all individual prepared receipts, before ticket persistence | PERMITS_RESERVED | Reconstruct/persist the ticket from the exact intent and receipt vector, or obtain exact owner release receipts before cancellation | Consume a permit or send |
| After ticket persistence, before PREPARED_ALL | TICKET_PERSISTED / preparation reconciliation | Revalidate exact owner-set witness and individual receipts, then append PREPARED_ALL once | Rebuild with a different owner set or omit a receipt |
| After PREPARED_ALL, before DispatchAuthorizationCommit | PREPARED_ALL | Recheck currentness/holds; commit once or abort through the exact owners | Treat PREPARED_ALL as send permission |
| During/after DispatchAuthorizationCommit but before durable decision is independently confirmed | COMMIT_UNKNOWN | Read/reconstruct the same common-log decision and exact ticket; reconcile same attempt | Create a replacement ticket, recipient, route or attempt |
| After durable COMMIT, before all issuer consumption acknowledgements | COMMIT_UNKNOWN / consumption reconciliation | Obtain each exact ack keyed to the commit sequence; if unavailable, remain unavailable and charged | Invoke send or infer an ack from a broker/transport response |
| After all consumption acknowledgements, before POSSIBLY_ESCAPED fence | COMMIT_UNKNOWN until the boundary is reconstructed | Reconcile the same attempt and append/confirm the exact fence only if the physical invocation is still prevented and the owner protocol proves that fact | Start another attempt or infer that the send did not happen from a crash |
| After POSSIBLY_ESCAPED fence, before/during/after physical call | POSSIBLY_ESCAPED / COMMIT_UNKNOWN | Query only the original ticket at the actual egress/effect authority; accept exact terminal evidence | Re-send, retarget, change recipient/route, reset the fence or release charges |
| After physical send, before terminal receipt | POSSIBLY_ESCAPED / COMMIT_UNKNOWN | Reconcile the original effect receipt; late callbacks may settle only the original ticket | Interpret timeout or missing callback as no-send |
| After exact terminal effect receipt | EFFECT_CONFIRMED or exact no-escape terminal state | Validate receipt against original ticket, attempt, recipient, route and authority sequence; settle only matching obligations | Reuse the receipt for another resource or attempt |

A no-escape terminal result requires an exact owner-authenticated receipt from the actual physical egress boundary proving that the send invocation did not occur for the original ticket. A process exit, cancellation request, timeout, broker ACK absence or owner narrative is insufficient.

If a crash occurs after the durable COMMIT and the system cannot prove whether the one-way possible-escape boundary was crossed, conservative recovery is COMMIT_UNKNOWN / POSSIBLY_ESCAPED; the same attempt remains the only reconciliation target. No replacement ticket, recipient, route or attempt retry is permitted while the original outcome is ambiguous.

### 4.5 Optional authority-change interaction

When a relevant source-authority mutation exists, the optional R7 branch MUST complete its hold/apply/participant-ack/barrier-release protocol before the egress authorization commit can pass. A still-open hold blocks the exact affected scope. If no relevant authority mutation exists, that branch is explicitly marked NOT_APPLICABLE_NO_PENDING_AUTHORITY_CHANGE with a currentness check; it is not silently omitted from the trace.

Authority-change branch crash handling remains R7's: before hold append no source mutation is effective; after hold append the scope remains held; source application cannot precede source-side hold acknowledgement; incomplete propagation keeps the hold; barrier release requires the complete exact receipt vector; unknown head, previous digest, sequence or issuer incarnation makes protected use UNKNOWN.

### 4.6 Objective F04 closure predicate

**Pass:** a row starts in INTENT_NOT_CREATED; the mandatory event chain contains exactly one intent persistence, every required per-issuer prepare and individual prepared receipt, ticket persistence after those receipts, PREPARED_ALL only after verified owner-set completion, one common-log DispatchAuthorizationCommit, every exact one-use consumption acknowledgement, one possible-escape fence, one physical send for that exact ticket, and one exact terminal effect/no-escape result. The optional authority-change branch is separately indicated as required or explicitly not applicable. Each durable cut has a deterministic same-attempt recovery rule. The verifier proves no reorder, omission, duplicate, second ticket or replacement attempt.

**Fail:** any missing/duplicate event, permit receipt after ticket, PREPARED_ALL without complete owner set, commit against stale currentness, send without all exact one-use acknowledgements, send without the possible-escape fence, unconditional authority-change branch, ambiguous recovery that creates a replacement attempt, or non-exact terminal receipt. Failure remains COMMIT_UNKNOWN / POSSIBLY_ESCAPED / RECONCILING, retaining all applicable charges.

**Evidence:** immutable row and transition schema, owner/issuer/egress appointments, complete owner-set witness, individual prepare and consumption receipts, common-log commit and escape receipts, actual boundary receipt, independent event-order reconstruction, and all crash-cut vectors. All implementation/verifier evidence is currently NOT_CREATED; no vector ran.

## 5. H2-R7-P2-02 — AuthorityCurrentnessFenceLogV1 resource and lifecycle contract

### 5.1 Resource-owner register entry

AuthorityCurrentnessFenceLogV1 is a proposed common critical-path authority. It is not available or qualified merely because the R7 draft names it. Before any protected consumer may rely on it, an owner-controlled immutable resource register MUST identify:

- authoritative log owner AuthorityRefV1, owner incarnation and delegated operational responsibilities;
- log authority identity, signing/verification authority, root/current head and predecessor digest;
- actual storage authority and durable failure domain;
- deployment topology and actual participants/replicas, including which acknowledgements constitute durable append and current-head visibility;
- append, read/head-check, replication, recovery, archive and compaction operations;
- each resource dimension, unit, quantum, physical boundary and ownership/accounting rule for those operations;
- admission and capacity policy, including queueing/backpressure/rejection behavior;
- retention, unresolved-obligation pinning, archival and compaction policy;
- replay, checkpoint, backup/PITR, restore, authority-incarnation and sequence-continuity policy;
- failure detection, availability classification, recovery ownership, observer authorization and evidence retention;
- independent verifier for the head/previous-digest chain, currentness vector and unresolved obligation set.

Actual owner, backend, topology, storage, replicas, units, capacity, quotas, SLOs, queue limits, retention periods, replication targets and failure-domain count remain OWNER_UNKNOWN/TBD. This register defines the information an owner must supply; it does not select or assert those values.

### 5.2 Resource dimensions and separate charge classes

The owner MUST enumerate the log's own resource classes; at minimum the register must consider, without assuming that each class is separately deployed:

1. durable record storage and retained segment bytes;
2. append and commit work, including serialization, digest and durable-write work;
3. current-head and sequence reads used by protected paths;
4. replication/fan-out work and its acknowledged durable state;
5. in-memory buffers, pending append queues and backpressure state;
6. indexing/checkpoint/reconstruction work where an owner uses such structures;
7. archival/compaction work and temporary overlap/scratch storage;
8. replay and restore staging, including verification against the predecessor chain;
9. evidence receipts and retained references needed by unresolved tickets, pins and authority changes;
10. monitoring/audit data and observer-only evidence.

Each declared dimension has exactly one owner-defined unit and physical boundary per registry revision. Unlike dimensions cannot be summed, compared or settled as if they were one capacity pool. A CPU/work budget, a storage byte budget, an append queue, a replication resource and retained evidence are separate charges unless the owner explicitly proves a shared physical allocation and defines its single-count treatment.

The log's own storage and work charges MUST NOT be accounted by pretending that the log is free because it is an authority. Nor may a consumer's append/read be charged to an unrelated resource owner without an explicit allocation/charge record.

### 5.3 Admission, append and read semantics

The owner-defined admission decision MUST occur before an append or protected path is allowed to depend on a new log state. An append request is bound to the log authority/incarnation, expected current head, operation/attempt or change/ticket/pin identity, event digest and idempotency identity.

An append is accepted only when the owner can guarantee the declared durability and ordering semantics. The returned receipt identifies the exact log incarnation, sequence, predecessor digest, event digest and durability/replication acknowledgement state. A response that only confirms enqueue/receipt by a front-end is not a durable append receipt.

The current-head read used at a protected boundary MUST provide a comparable authority incarnation, sequence, digest and revision vector. It must not return an older cached head as current. A read receipt is bound to the exact caller operation/attempt/scope and an owner-defined freshness/currentness contract. No numeric freshness interval is assigned here.

The admission contract MUST distinguish at least:

- accepted and durably appended;
- accepted but not yet durably committed (not usable as current);
- rejected before append;
- pending/unknown after a timeout or interrupted response;
- conflicting idempotency replay;
- stale expected head / predecessor;
- unavailable or incomparable authority incarnation.

Only an owner-backed durable result may advance the current head. Pending, timeout, conflict, unavailable and incomparable states are not success.

### 5.4 Backpressure and fail-closed behavior

The log is a dependency for protected reads/cache hits, authority changes, dispatch authorization and serving/quarantine fences. If a relevant path cannot synchronously compare against and honor the same current head, that path is unavailable.

The owner MUST define admission before resource consumption, bounded waiting/queue policy, overload behavior, fair admission policy where shared bottlenecks exist, and exact rejection/retry identity. Because no numeric capacity, wait bound or queue size is supplied, this overlay does not invent one. Until an owner-approved bounded contract exists, any queue/capacity uncertainty is UNKNOWN and new protected work fails closed rather than waiting indefinitely or bypassing the log.

Required behavior:

- append unavailable or durability uncertain → do not claim the event committed;
- head read delayed, stale, unavailable or incomparable → protected operation denied/unavailable;
- capacity exhausted or queue at owner-defined limit → reject/hold new work before its dependent operation; preserve already accepted obligations;
- caller timeout after possible append → reconcile the same idempotency identity and expected head; never generate a second event identity to evade ambiguity;
- replication acknowledgement incomplete under the declared durability rule → do not expose the new head as current;
- owner/replica/incarnation conflict or chain gap → FENCE_UNKNOWN / protected use unavailable;
- overload must not evict, drop, reorder or silently compact unresolved obligations.

No local cache, alternate log, fallback authority or eventual read path may be used to serve a protected operation when the common currentness head cannot be checked.

### 5.5 Chain, head and independent reconstruction

Every record retains the canonical authority/incarnation, strictly monotonic sequence, previous-record digest, event kind, exact scope/incarnation and relevant change/ticket/pin references, source revision vector, payload digest and append receipt.

An independent verifier MUST be able to reconstruct:

1. the authority identity and incarnation in force for each segment;
2. the initial/root anchor for the verified chain;
3. contiguous sequence order and unique sequence ownership;
4. each previous-record digest link to the immediately preceding record or verified checkpoint;
5. each record payload digest and append/durability receipt;
6. the current head sequence/digest and currentness vector;
7. every unresolved authority-change hold, dispatch ticket/effect, cache-use pin and serving/quarantine fence that still depends on historical records;
8. the relation between the current head and the full retained/archived chain required by those unresolved obligations.

A summary of the last sequence, a signed head without a verified predecessor chain, a replication ACK without record identity or an archive index without the original committed digests is insufficient.

If records are segmented or checkpointed, the checkpoint MUST itself commit to the prior segment's terminal sequence/digest, the next segment start and the completeness inventory. The verifier must be able to traverse the checkpoint chain back to the required retained root and to the present head. Checkpointing does not excuse a gap or permit an unresolved obligation's evidence to disappear.

### 5.6 Retention floor, archival and compaction

Retention is obligation-driven, not a guessed time-to-live.

The owner MUST maintain a verifiable set of unresolved dependencies on log history, including at least:

- egress intents, prepared reservations, tickets, commits, possible-escape fences and terminal effect/no-escape receipts;
- cache-use pins, in-progress uses, incomplete use-completion receipts and retained output/queue copies whose currentness depends on a prior head;
- authority-change intents, global holds, source-applied receipts, participant acknowledgements and barrier releases;
- serving, quarantine, drain and restore fences that still govern protected paths;
- restore/PITR/replay checkpoints whose correctness depends on the sequence and predecessor chain;
- any owner-approved audit/evidence obligation that requires the original record or a verifiable archive proof.

For each record, the owner must know which unresolved obligations depend on it. A record is eligible for archival/compaction only after every dependent obligation is terminal under its own owner-issued receipt, every required participant has advanced to a verifiable later checkpoint, and the archive preserves the exact record digest and chain continuity.

The effective retention floor is determined by the oldest still-unresolved dependency and the owner-approved legal/operational retention rule. This document assigns no duration. A timer or age alone cannot release an unresolved ticket, pin, source-change hold, serving fence or external-effect obligation.

Archival must preserve:
- original event digest and exact sequence;
- authority incarnation and previous digest;
- append and durability receipt references;
- segment/checkpoint boundary proofs;
- unresolved-obligation reference set at archive time;
- independent verification instructions and the evidence needed to reproduce the current head.

Compaction cannot delete the only evidence that a ticket may have escaped, that a cache use remains pinned, that a source mutation hold is unresolved or that a prior sequence was committed. If the archive cannot be independently checked, the currentness domain becomes FENCE_UNKNOWN; protected use remains unavailable.

### 5.7 Replay, restore, PITR and reincarnation

Restore/PITR MUST preserve sequence and authority-incarnation continuity or establish a new, explicitly fenced incarnation whose predecessor is cryptographically/evidentially linked to the last verified head.

A restored snapshot that contains an older head cannot resume protected serving merely because its own chain is internally valid. Before any protected read, cache hit, dispatch or mutation:

1. identify the restored authority incarnation and snapshot cut;
2. reconstruct the restored chain and its last verifiable head;
3. discover the latest known predecessor/current head from the authoritative recovery owner;
4. account for every event and unresolved obligation after the restored cut;
5. replay or otherwise reconcile all required records in order;
6. establish a new incarnation only through an owner-authorized fencing transition that prevents the old incarnation from writing or serving;
7. verify sequence continuity, previous-digest linkage, currentness revisions and unresolved obligation references;
8. publish the recovered head only after independent verification and owner-approved acknowledgements.

If the recovered authority cannot distinguish a stale restored head from the current head, or cannot fence an older writer, return FENCE_UNKNOWN / SERVING_UNKNOWN, retain all uncertain obligations and deny protected use. No latest-cursor shortcut, timestamp guess or process-start marker is a continuity proof.

A new incarnation MUST NOT reset sequence in a way that permits an old log writer or old receipt to be accepted as current. The incarnation transition record must identify the prior authority/incarnation/head, the new authority/incarnation, the fencing proof and owner-approved sequence mapping. If this evidence is missing or incomparable, no protected operation resumes.

### 5.8 Objective currentness-log closure predicate

**Pass:** an appointed owner supplies an immutable authority/resource register with actual owner, backend, topology, physical boundaries, dimensions/units, capacity/admission and failure semantics, retention/archival/compaction rules, replication/durability contract, restore/reincarnation and sequence-continuity contract. Independent verification reconstructs the complete current head and predecessor chain, including archived segments, and demonstrates that every unresolved ticket, pin, source-change hold and serving/quarantine fence remains represented until its own terminal evidence is verified.

**Fail:** owner or topology unknown; missing unit/boundary; append/read can bypass the common head; delay/unavailability/capacity exhaustion permits stale protected use; unresolved obligations can be archived away; compaction lacks predecessor proof; restore can resume an old sequence without fencing; current head or previous-digest chain cannot be independently reconstructed. Fail leaves the currentness log OWNER_UNKNOWN / FENCE_UNKNOWN and affected protected paths unavailable.

**Evidence required:** signed owner appointment and register, exact resource/unit/boundary dictionary, actual topology and replica inventory, durability/append/read contract, failure/backpressure behavior, retention and archive proofs, restore/PITR/reincarnation evidence, unresolved-obligation inventory, independent chain/head reconstruction and exact evidence digests. None is claimed to exist by this overlay.

## 6. H2-R8R3-01..05 — carried-forward evidence docket

All five findings remain OPEN. The material below refines their evidence packages and pass/fail criteria; it does not select actual owners, numeric values or deployment mechanisms.

### 6.1 H2-R8R3-01 — builder lease and project-wide DB reservation atomicity/linearization

**Problem retained:** R5/R6/R7 distinguish process WMA capacity, retained cache, total RSS, project-wide DB/read-pressure reservation, builder lease and generation publication. They do not prove that builder ownership and project-wide DB reservation are one atomic operation or a safe distributed prepare/commit protocol.

**Required evidence package:**
- owner/authority map for builder lease, DB/read-pressure reservation, backend/session/snapshot/pool and generation publication;
- owner decision whether builder lease and DB reservation share one linearizable transaction/authority;
- if separate authorities, exact ordered prepare/commit protocol with durable intermediate states, idempotency identities, compensation, timeout and recovery behavior;
- evidence that no builder enters DB-consuming work until both required admissions are committed;
- evidence that stale/expired/replaced builders cannot publish or release against a successor;
- exact DB query/session/transaction/MVCC/snapshot/pool drain receipts and target generation CAS validation;
- independent reconstruction of the charge state before and after crash/takeover.

**Pass:** one appointed authority proves a single atomic operation, or an owner-approved multi-authority protocol proves that no half-admitted builder can consume resources or publish, and no charge is released before exact backend/resource drain. Stale builder fencing and recovery are independently reconstructed.

**Fail:** atomicity is asserted but not mapped to one authority; a half-admitted builder can enter DB work; stale builder can publish or release; lease expiry is treated as proof of DB/session drain; compensation or crash ambiguity permits a zero/release result. Keep charges and builder/DB admission blocked.

### 6.2 H2-R8R3-02 — O32 shared-bottleneck topology and fairness

**Problem retained:** GTEA, PPG and DBG name responsibilities, not proof of complete builder/host/worker topology or non-bypassable enforcement at every shared bottleneck.

**Required evidence package:**
- complete owner-attested builder/process/host/worker topology and incarnation inventory;
- actual shared-bottleneck inventory for DB connection/lock/IO pools, worker pools, cache, compaction, hydration, queue and dispatch spend points where present;
- owner-to-enforcement-point mapping showing where every admitted unit is charged and blocked;
- immutable eligibility cohort, eligibility linearization event, monotonic clock domain/epoch, service-unit definition, useful-progress event, retry/cancel/defer/reject denominator treatment and owner-approved fairness policy;
- actual cross-host and reentrant-child coverage, including bypass attempts;
- protected measurement/telemetry policy preventing ordinary consumers or other tenants from observing cohort membership, queue depth, topology, contention, remaining capacity or hidden work.

**Pass:** the complete real topology is inventoried and every actual shared bottleneck has an identified owner and non-bypassable enforcement point; the approved cohort and service unit are reconstructible; measured evidence verifies the owner-approved service-share/starvation/queue-wait policy under declared load/availability assumptions; raw telemetry remains observer-authorized.

**Fail:** missing builder/host or bottleneck; policy exists only at API/process level; aggregate semaphore is presented as tenant fairness; queue/DB/worker resource can be consumed without the relevant admission; clock/cohort/service unit is unknown; measurements or raw topology leak to unauthorized consumers. O32 remains UNKNOWN; no fairness guarantee is claimed.

### 6.3 H2-R8R3-03 — approved numeric stage/profile mapping

**Problem retained:** type-safe units and arithmetic do not supply a selected compatible stage profile, measured overlap or resource caps.

**Required evidence package:**
- immutable owner-approved profile revision and all candidate/inspection/edge/operation identity references;
- explicit map from each stage to physical dimension, unit, quantum, boundary, owner and enforcement point;
- separate entries for WMA transient activation, hydration, retained cache, serialized output, queue payload, scratch/compaction, DB/read-pressure and total RSS where applicable;
- representative end-to-end allocation/copy/retention traces and measured peak overlap;
- overflow, saturation, reject/partial/unknown and cleanup behavior for every stage;
- source revision and evidence digests plus independent recomputation of the mapping and overlap.

**Pass:** an owner selects a compatible stage/profile mapping, all dimensions and enforcement points are explicit, peak overlap is measured for declared workloads, and each overflow/failure mode is bounded by an owner-approved result. Independent verifier reproduces the mapping and measured quantities.

**Fail:** a profile is selected by inference, units/boundaries are incomparable, a process cap substitutes for project-wide DB or total RSS authority, overlapping copies are omitted, or measured values are presented as approved budgets. No numeric values are invented here; until owner selection, mapping remains OWNER_UNKNOWN/TBD.

### 6.4 H2-R8R3-04 — lifecycle settlement across DB sessions, snapshots, pins, queues and payload copies

**Problem retained:** pin/use lifetime improvement does not provide one owner-approved cross-surface lifecycle map for all retained resources and copies.

**Required evidence package:** an owner-approved lifecycle crosswalk with one row per actual resource class, including where present:
- DB query/session/transaction/snapshot/pool slot;
- builder lease and DB reservation;
- active/retired generation and reader pin;
- cache entry and cache-use pin;
- WMA transient activation and hydrated payload;
- serialized response/copy and queued payload;
- dispatch attempt, provider/recipient effect and outbox/event/tombstone;
- backups, replicas, PITR and off-host copies where those surfaces exist.

Each row must identify its owner/incarnation, exact resource dimension/unit/boundary, acquire/transfer/release events, stable allocation/charge identity, terminal receipt, verifier, retention/replay horizon and conservative missing-evidence state. The map must show which receipts settle only one resource class and how obligations interact without cross-class substitution.

**Pass:** every actual retained resource/copy has one owner and a complete acquire/transfer/terminal lifecycle, each release is backed by that exact owner's terminal receipt, late ACK/callback and cancellation/crash paths retain charges until independently verified, and replay/archive cannot erase unresolved copies/effects.

**Fail:** a pin release settles a payload or queue; DB reservation release is inferred from builder TTL; broker ACK is treated as business/effect completion; an outbox/tombstone is compacted while a copy/consumer remains; an owner or copy producer is omitted. All affected obligations remain charged/unknown.

### 6.5 H2-R8R3-05 — canonical cross-scope lock order and resource admission

**Problem retained:** R5 offers alternatives—reserve capacity before DB locks/snapshot, or include governor rows in the same global lock order—without an owner-selected interaction sequence.

**Required evidence package:**
- one owner-approved canonical lock/admission diagram covering governor/entitlement state, registry/incarnation, sorted scope rows, slot/range, occurrence/endpoint, parent/commit group, operation/journal/publication and outbox as applicable;
- exact sequence for capacity reservation, DB transaction/locks, snapshot acquisition, builder lease, publication CAS and release;
- if governor rows share a transaction, their exact position in the global lock order; otherwise a durable pre-admission protocol with compensation and recovery;
- proof/evidence that no actor waits unboundedly for capacity while holding scope/row locks or a long-lived MVCC snapshot;
- bounded restart/retry rule preserving operation identity and exact owner charges;
- crash/deadlock/starvation review and independent lock-order verification across SQL-only and retained-projection paths.

**Pass:** one canonical owner-approved order exists for every actual path; resource admission is acquired at the declared point; no path waits for capacity while holding forbidden locks/snapshots; retries are bounded and same-operation; independent analysis finds no order cycle in the declared lock graph.

**Fail:** two paths acquire the same resources in conflicting orders, capacity wait occurs under scope/row locks or long-lived snapshots, governor participation is ambiguous, or failed retries release/duplicate charges. No actual deadlock is claimed by this design review.

## 7. Cross-parent shared/COW identity: one physical allocation, one equation

R6's capacity partition rule is preserved:

**Q_parent = Σ(Q_exclusive_children) + Σ(Q_unique_shared_allocations) + Q_parent_residual**

The shared/COW sum is over unique canonical allocation identities, not the number of references. The same allocation identity cannot be counted as exclusive and shared, and cannot be credited in more than one parent conservation equation.

There are exactly two acceptable design choices for cross-parent sharing:

**Choice A — canonical shared allocation pool.** A shared/COW physical allocation is owned by one canonical shared allocation pool with one owner, one physical boundary/dimension/unit, one allocation identity, one conservation equation and explicit reference records from each parent. Parent equations account for references/claims against that pool only through a defined non-duplicating rule; they do not each add the full physical allocation as if it were independently owned bytes.

**Choice B — no cross-parent shared allocation.** A shared/COW allocation identity is scoped to one parent conservation domain. Cross-parent references are rejected or materialized as distinct physical allocations with distinct identities and separate charges. No cross-parent sharing credit is allowed.

The owner must select and evidence one choice. Until selected, any identity observed in more than one parent equation is CONFLICT / RECONCILING_UNKNOWN; no aggregate capacity release or reclaim follows.

**Pass:** an independent reconstruction proves every physical shared identity is owned and charged exactly once under the selected choice, parent equations conserve their exact dimension/unit/cut, and references cannot multiply the physical credit.

**Fail:** a shared identity contributes its full amount to two parents; the same identity appears as exclusive and shared; pool ownership is absent; or a reference is mistaken for another allocation. Keep all affected parent residuals/charges unreleased.

## 8. Corrected F04 FindingTraceRowV1 and full row-schema completion

R7 §10.1's mandatory row schema applies to every row. The former F04 row did not explicitly supply all of its own mandatory fields and conflated two event branches. The following complete corrected row is proposed as the replacement F04 design record; it does not close F04.

| Required field | Corrected F04 value |
|---|---|
| finding_id | F04 |
| row_schema_revision | FindingTraceRowV1 / overlay revision H2-R7-F04-1 |
| R5_anchor | R5 §4.5 physical lines 129–144 and §4.8 physical lines 168–175 |
| R6_anchor | R6 §6.1–6.5 physical lines 330–393 |
| R7_anchor | R7 §2.2–2.5 physical lines 72–141 and §4.1–4.4 physical lines 205–247 |
| typed_object_schema | EgressIntentV1, PreparedPermitReceiptV1, EgressTicketV1, PreparedAllReceiptV1, DispatchAuthorizationCommitV1, PermitConsumptionAckV1, PossibleEscapeFenceReceiptV1, EffectTerminalReceiptV1, AuthorityCurrentnessFenceLogV1 |
| transition_id | F04.AUTHORITY_CHANGE_OPTIONAL_AND_EGRESS_MANDATORY_V2 |
| initial_state | INTENT_NOT_CREATED |
| operation_class | DISPATCH |
| optional_branch | Relevant authority mutation: intent → global hold → source hold ACK → source apply → participant ACK vector → barrier release. If no relevant mutation exists: explicit NOT_APPLICABLE_NO_PENDING_AUTHORITY_CHANGE plus current-head validation. |
| mandatory_ordered_event_sequence | EGRESS_INTENT_PERSIST → PER_ISSUER_PERMIT_PREPARE → INDIVIDUAL_PREPARED_RECEIPTS → EGRESS_TICKET_PERSIST → PREPARED_ALL → DispatchAuthorizationCommit → EXACT_ONE_USE_CONSUMPTION_ACKNOWLEDGEMENTS → POSSIBLY_ESCAPED_FENCE → PHYSICAL_SEND → EXACT_TERMINAL_EFFECT_RECEIPT |
| invariant_id | F04-I01-SAME-ATTEMPT-COMMIT-AND-ESCAPE-ORDER |
| scalar_assertion | For one immutable attempt, physical send is permitted iff the exact intent and ticket are persisted, the complete owner set and every individual prepare receipt are verified, PREPARED_ALL and one currentness-log DispatchAuthorizationCommit are durable, every required one-use consumption acknowledgement is exact, and the exact possible-escape fence is durable; otherwise send_allowed = false. After the possible-escape boundary, no replacement attempt is permitted until exact terminal evidence settles the original attempt. |
| expected_result | Exact terminal receipt yields terminal effect result; pre-commit ambiguity yields RECONCILING / no send; post-commit or post-escape ambiguity yields COMMIT_UNKNOWN / POSSIBLY_ESCAPED, retaining charges. |
| fail_closed_default | No send without complete exact evidence; unknown/ambiguous state retains reservations and effect obligation; never infer no-send from timeout/process/broker state. |
| owner_evidence_ref | OWNER_UNKNOWN:dispatch-fence-permit-issuer-currentness-recipient-egress-and-terminal-effect-owners |
| independent_verifier_ref | NOT_CREATED:independent-F04-order-crash-cut-and-same-attempt-reconstruction |
| evidence_maturity | DESIGN_ONLY / NOT_RUN |
| closure_predicate | Independent verifier reconstructs every required event and exact crash cut, proves mandatory ordering and conditional optional branch, verifies exact one-use and terminal receipts, and proves no new ticket/recipient/route/attempt is created while original effect is unresolved. |
| evidence_digest_state | NOT_CREATED; a digest is to be recorded only for the exact immutable evidence package after it exists and is independently checked. No placeholder digest is evidence. |

The row's scalar assertion is a design predicate, not an executed oracle. F04 remains OPEN. All R7 F01–F11 rows continue to carry their own exact row-schema revision, invariant ID, scalar assertion, maturity, closure predicate, owner evidence reference and per-row evidence-digest state; this overlay does not modify peer rows or peer severities.

## 9. Evidence packages and independent verification discipline

A future owner/independent verifier package for any section above must be immutable and identify:

- exact source document fingerprints/line anchors and schema revisions;
- actual owner identities and authority incarnations, not responsibility labels;
- registry/root/snapshot or log/head chain digest and exact revision vector;
- raw issuer records, receipts, cursors, allocation IDs and disposition vectors;
- operation/attempt, security context, scope, boundary, dimension and unit bindings;
- exact negative cases and crash cuts covered;
- verifier identity, verifier input digest, verifier version and deterministic outcome;
- maturity (OWNER_ATTESTED, INDEPENDENTLY_RECONSTRUCTED, DESIGN_ONLY, NOT_RUN or other explicitly defined state);
- residual UNKNOWN/NOT_CREATED dependencies and the exact predicate that keeps the system unavailable.

A signed owner assertion without source evidence is not independent reconstruction. A verifier report without exact input digests is not reproducible evidence. A vector schedule is not a test result. A test result on one boundary is not evidence for an unenumerated boundary.

No evidence package described here was executed or manufactured in this overlay. The output itself is a documentary proposal and cannot be used as evidence that the underlying owners, services or controls exist.

## 10. Finding ledgers and boundaries preserved

The following independent H2 ledgers remain unchanged and OPEN:

| Ledger | P0 | P1 | P2 | P3 | State |
|---|---:|---:|---:|---:|---|
| H2 R5 ledger | 0 | 4 | 5 | 1 | All OPEN |
| H2 pre-audit ledger | 0 | 2 | 3 | 0 | All OPEN |
| H2 current R7 local ledger | 0 | 1 | 2 | 0 | All OPEN |

The current R7 local findings are H2-R7-P1-01, H2-R7-P2-01 and H2-R7-P2-02; this overlay supplies documentary closure proposals only. It does not mark them closed.

H2-R8R3-01..05 remain separate OPEN carry-forward findings; they are not added to the current R7 local severity count. H3 F01–F11 remain OPEN in H3's separate ledger. H1 findings remain OPEN in H1's separate ledger. No aggregate severity arithmetic is performed.

A1–A12 and A31–A41 remain DESIGN_ONLY / NOT_RUN. No independent oracle, proof, model-check, test fixture, race harness, crash/recovery exercise, resource measurement, reproducible build or runtime was created or run.

All actual owners, physical boundaries, units, quotas, resource profiles, fairness/SLO values, clocks, topology, replication, retention periods, backend/service implementation and currentness-log deployment remain OWNER_UNKNOWN/TBD. O32 remains UNKNOWN. O38 remains NOT APPROVED. The historical Protected Evidence Graph boundary remains blocked. Qdrant remains candidate-generation only; SQL-only and retained-projection paths do not acquire one another's authority by this overlay.

## 11. No-go, adoption and implementation boundary

This overlay does not:

- accept or freeze R5/R6/R7 or the R17.1 candidate;
- change any prior H0 decision or owner gate;
- close H2, H1 or H3 findings;
- establish any owner appointment, registry, issuer, backend, log service, database configuration or replica topology;
- establish numeric limits, units, budgets, rates, retention, retry or clock policy;
- qualify O32 fairness or O38 observer/noninterference;
- grant ACL, data-read, disclosure, restore, retention or service authority;
- pass Gate 3, qualify the disposable VM, start Stage B or authorize implementation;
- perform source/schema/DDL/SQL/DB/test/proof/build/benchmark/runtime/network/restore/deployment/indexing work.

R17.1 remains MODIFY / WITHHOLD — NOT ACCEPTED. Missing or conflicting owner/currentness evidence remains fail-closed. Protected use, dispatch, serving, restore and release remain unavailable wherever the corresponding owner/currentness proof is absent, stale, incomplete or incomparable.

## 12. H2 recommendation to H0

Retain this artifact as an additive R7 documentary overlay for independent review. The proposed corrections make the three H2 gaps structurally testable:

1. completeness is defined as authoritative root + immutable snapshot + non-forked enumeration + terminal closure + independent reconstruction;
2. F04 now separates optional authority mutation from mandatory egress and identifies each same-attempt crash cut;
3. the common currentness log is treated as a real shared resource with an owner-controlled admission, retention, chain, replay and restore lifecycle.

Do not infer technical closure from the existence of this text. H0 should decide whether the overlay is accepted, returned or superseded after reviewing this exact output fingerprint and its evidence limitations. Any future closure requires actual owner appointments and independent evidence as enumerated above.

**Final H2 disposition:** DESIGN-ONLY PROPOSAL; all findings OPEN; all vectors NOT RUN; no owner facts or numeric limits inferred; R17.1 MODIFY/WITHHOLD; Stage B NO-GO / NOT STARTED; Gate 3 NOT PASSED; implementation authority NOT GRANTED.

# Amai Graph Core + Memory/WMA — Corrective Formal Successor R7 (Additive Overlay Draft)

**Artifact:** AMAI-GRAPH-MEMORY-WMA-R7-CORRECTIVE-FORMAL-OVERLAY  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Architect:** H0 — sole chief architect Amai  
**Created:** 2026-11-25  
**Status:** IMMUTABLE-DRAFT CANDIDATE AFTER CONTENT FREEZE — SERIAL H3 → H1 → H2 REVIEW REQUIRED  
**Technical disposition of predecessors:** R5 MODIFY/WITHHOLD; R6 MODIFY/WITHHOLD  
**Implementation / tests / proof / model-check / build / benchmark / runtime authority:** NOT GRANTED  
**Gate 3:** NOT PASSED  
**Stage B:** NO-GO / NOT STARTED  
**Disposable target:** NOT QUALIFIED  
**Stage C:** EXCLUDED

---

## 1. Successor scope and immutable source pins

### 1.1 Effective proposed contract

R7 is an additive corrective overlay over the unchanged R5 integrated base and R6 formal overlay. The effective design package under review is:

1. R5 — integrated Graph Core + Memory/WMA successor base;
2. R6 — formal schemas and first response to H3 F01–F11;
3. R7 — corrective clauses for the residual formal gaps identified by the H3 exact-hash review of R5+R6.

R7 does not modify R5 or R6 in place. It sharpens or replaces only the clauses named below. All unmodified R5/R6 clauses remain the design reference. Where an R7 clause expressly supersedes an earlier R5/R6 rule, the R7 clause is the proposed successor rule, subject to independent review and acceptance. Where any conflict remains, the stricter non-permissive result applies; no reader may infer permission, settlement, drain, serving, closure or implementation authority from ambiguity.

### 1.2 R5 base

- Path: `architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md`
- SHA-256: `3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a`
- 4,060 physical lines; 383,215 bytes; regular file; mode 0600; inode 111055841; device 66306; nlink 1.

### 1.3 R6 formal overlay

- Path: `architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md`
- SHA-256: `5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40`
- 709 physical lines; 63,986 bytes; regular file; mode 0600; inode 111019254; device 66306; nlink 1.

### 1.4 H3 R6 formal review

- Path: `architecture-renewal/h3/87_R6_FORMAL_SUCCESSOR_REVIEW_H3_20261125.md`
- SHA-256: `702666b46dbe192dd2fcf7c5cbe7a4dc2418ecc1327ff9d137933fad598bad86`
- 312 physical lines; 36,097 bytes; regular file; mode 0600; inode 111019239; device 66306; nlink 1.
- TaskCtl: `AMAI-20261125-87702972`; state DONE after H0 report-quality PASS only.
- H3 technical disposition: MODIFY/WITHHOLD. F01/F02/F10 addressed at contract-text level only; F03/F04/F05/F06/F07/F08/F09/F11 partially addressed. Every F01–F11 remains OPEN.

The H3 report did not identify a reproduced runtime exploit, unsafe ALLOW, implementation defect, successful proof or passing test. Its findings are formal-contract gaps and owner-evidence limitations.

### 1.5 R7 scope

R7 addresses only the residuals called out by H3:

- F03 — state/amount/allocation/receipt consistency for owner dispositions;
- F04 — atomic coupling of authority mutation with the common dispatch-fence order;
- F05 — atomic currentness publication and the complete cache protected-use lifetime;
- F06 — fence-backed quarantine, strict DRAINED, explicit FENCE_UNKNOWN and total event handling;
- F07 — a total taint lattice with one explicit UNKNOWN top;
- F08 — a closed capacity-allocation state registry and transition table;
- F09 — a fixed score-domain descriptor and exact arithmetic rules;
- F11 — an instantiated, row-complete F01–F11 traceability matrix.

F01, F02 and F10 carry forward as ADDRESSED at contract-text level only. They remain OPEN pending actual owner evidence and independent verification. R7 does not create owner appointments, resource limits, clocks, targets, budgets, fixtures, tests, proofs or runtime evidence.

### 1.6 Product and project boundaries preserved

PostgreSQL remains canonical for persisted MemoryItem, MemoryCard, relation, task, evidence and provenance state. Qdrant remains candidate-generation only. SoA, CSR, delta overlays, adjacency caches, graph generations and WMA remain derived/transient. ExecCtl remains the sole product task/control/lease/restore authority. Chat2Agent remains outside Amai product scope and is used only as the existing project identity/mailbox transport. Third-party libraries are not added as Amai dependencies. No independent indexing workstream is introduced.

---

## 2. R7 common rule — authoritative mutation and publication must share a safety barrier

This rule applies to F04 dispatch authorization and F05 cache currentness. It also applies to any protected-use authority named by R5/R6: principal/delegation, tenant/scope, ACL, policy, visibility, source/parent revision, privacy deletion, recipient, quarantine and serving fence.

### 2.1 The stale-publication race is prohibited

A common log or manifest is not authoritative merely because it orders the events that have reached it. R7 prohibits a window in which an underlying issuer has made a revoke/delete/policy/ACL/source change effective in its own store while the common dispatch/cache serialization domain still exposes the preceding revision as current.

A monotonic log sequence, a valid signature or a complete set of individually valid receipts does not by itself prove that the source authority's mutation is coupled to that sequence.

### 2.2 Typed change records

`AuthorityChangeIntentV1` contains:

- immutable change ID and issuer `AuthorityRefV1`;
- exact affected tenant/scope/object incarnations;
- operation and attempt identity where the change is operation-scoped;
- change class: `PRINCIPAL_REVOKE`, `DELEGATION_REVOKE`, `ACL_CHANGE`, `POLICY_CHANGE`, `VISIBILITY_CHANGE`, `SOURCE_REVISION_CHANGE`, `PARENT_REVISION_CHANGE`, `PRIVACY_DELETE`, `RECIPIENT_REVOKE`, `QUARANTINE`;
- old revision digest and proposed new revision digest;
- source-authority mutation intent digest;
- exact affected consumers/fences/manifest domains;
- idempotency key and monotonic issuer sequence.

`AuthorityChangeHoldReceiptV1` contains the exact intent digest, affected scope/incarnation, issuer, common-log sequence, previous/current revision references, source-side hold acknowledgement and owner receipt. It binds the source issuer's hold to the globally ordered hold record; a local hold without the matching log receipt is not sufficient evidence.

`AuthorityChangeAppliedReceiptV1` contains the same change ID and intent digest, the common-log sequence, resulting source revision, mutation digest, issuer sequence and owner receipt.

`AuthorityChangeBarrierReceiptV1` contains the single common-log head/sequence, all required issuer-applied receipts, all affected cache/read/dispatch fence acknowledgements, the exact scope and revision vector, and the barrier-release decision.

`AuthorityCurrentnessFenceLogV1` is the one canonical total-order log for authority changes, dispatch commits, cache-use commits and serving/quarantine fence changes. It contains one authority/incarnation, monotonic sequence, previous-record digest, event kind, exact scope/incarnation, change/ticket/pin ID and digest, source revision vector, hold set, payload digest and append receipt. R6's DispatchFenceLogV1 and CacheCurrentnessManifestV1 are views/consumers of this same canonical log head. R7 does not permit separate DispatchFenceLog and CacheCurrentnessLog instances to make independent ordering decisions. If an affected path cannot synchronously check and honor the same head, that path is unavailable.

Closed R7 log event kinds are `AUTHORITY_CHANGE_HOLD`, `AUTHORITY_CHANGE_APPLIED`, `AUTHORITY_CHANGE_BARRIER_RELEASED`, `DISPATCH_COMMIT`, `CACHE_USE_COMMIT`, `FENCE_REVOKED`, `FENCE_EXPIRED`, `QUARANTINE`, `EFFECT_TERMINAL` and `ABORT`. Unknown critical event kinds reject and make affected protected use UNKNOWN.

### 2.3 Required staged mutation protocol

The only permitted source-authority change sequence is:

1. **Persist intent.** The issuer persists the immutable AuthorityChangeIntentV1. No source ACL/policy/deletion/visibility/revision mutation becomes effective at this step.
2. **Append the global hold first.** Append `AUTHORITY_CHANGE_HOLD` to AuthorityCurrentnessFenceLogV1. This append is serialized against DISPATCH_COMMIT and CACHE_USE_COMMIT in the same log. From this sequence onward, every protected operation in the exact affected scope must observe the hold and reject. Dispatch/cache consumers that cannot read the current log head fail closed. The append receipt is the global hold linearization point.
3. **Install source-side hold.** The source issuer acknowledges the exact hold sequence and marks its local affected state as held. It may not apply the underlying source mutation until it has verified the global hold receipt. If local hold installation fails, the global hold remains and the path stays unavailable.
4. **Apply the source revision.** The issuer applies the exact intended mutation and emits AuthorityChangeAppliedReceiptV1 tied to the hold sequence. The global hold remains active; no consumer may use the old revision or assume the new revision is fully propagated.
5. **Propagate and acknowledge.** Every affected currentness manifest, dispatch fence, cache fence and relevant reader/serving boundary acknowledges the same AuthorityCurrentnessFenceLogV1 head and the new revision vector. A participant that cannot acknowledge remains held/unavailable.
6. **Release the global hold.** Append AUTHORITY_CHANGE_BARRIER_RELEASED only after the complete issuer and participant receipt vector is verified. The release record references all receipts and the new currentness vector. Protected operations may resume only after observing this release record and current head.

The common log is the sole serialization authority. A dispatch/cache commit ordered before AUTHORITY_CHANGE_HOLD is before the change; one ordered after that record is rejected until the barrier-release record is visible. There is no interval in which a source mutation is effective but its hold is absent from the common order. If the common log cannot be synchronously consulted at the protected-use boundary, the protected path is unavailable. R7 does not claim two independent eventual-consistency logs are atomic.

### 2.4 Recovery and conflict behavior

- Crash before AUTHORITY_CHANGE_HOLD append: no source mutation may occur; no new common hold is assumed.
- Crash after the hold append but before source-side acknowledgement: the scope remains globally held; no protected read/cache/dispatch can proceed; retry the same change ID/digest.
- Crash after source application but before participant propagation: the global hold remains; missing acknowledgements cannot be inferred.
- Crash during barrier release: consumers without a verified release record remain held; replay of the same release record is idempotent.
- Conflicting same-ID/different-digest changes: keep the scope held; if the hold/fence cannot be proven current, move the operational state to FENCE_UNKNOWN and retain all obligations.
- Missing/incomparable issuer sequence, log gap, stale log head or invalid previous digest: UNKNOWN; no dispatch or cache use.
- A later event cannot retroactively reorder a previously committed dispatch or use. An already committed possible escape remains POSSIBLY_ESCAPED/COMMIT_UNKNOWN until the original ticket has terminal evidence.

### 2.5 F04/F05 enforcement predicate

A DispatchAuthorizationCommit or CacheHitUseCommit is valid only if:

- it atomically appends to or compares against the current AuthorityCurrentnessFenceLogV1 head;
- it proves no unresolved AUTHORITY_CHANGE_HOLD applies to the exact operation/scope/recipient/cache entry;
- it compares the full source revision vector and log sequence;
- it uses the same log authority/incarnation as authority changes;
- the exact operation/attempt and immutable binding digest match.

If any participant, issuer, manifest or sequence cannot synchronously be compared, deny the protected operation. Do not infer that a manifest is fresh merely because it is internally contiguous.

---

## 3. F03 — OwnerDispositionV1 state/amount/allocation invariants

This section sharpens R6 §5.2–5.3. It defines the consistency checks that must occur before the total coordinator function can consume a disposition.

### 3.1 Typed amount fields

For one exact owner, resource dimension, unit, quantum, allocation incarnation and operation/attempt:

- `originalAmount`: immutable non-negative unsigned-64-bit quantity admitted by the owner;
- `outstandingAmount`: non-negative unsigned-64-bit quantity not yet terminally settled;
- `amountUnit`: exact ResourceDimensionV1 unit/quantum reference;
- `allocation`: exact allocation ID/incarnation, or a typed absence only where permitted below;
- `state`: one closed OwnerDisposition state;
- `receipt`: exact issuer receipt for the transition represented by the state;
- `ownerSequence`: strictly monotonic sequence within the issuer incarnation;
- `retentionHorizon`: required only for RETAINED.

The immutable original amount and the current outstanding amount are distinct. A terminal RELEASED or CONSUMED record must not be represented by silently changing originalAmount to zero.

### 3.2 State-to-amount matrix

| State | originalAmount | outstandingAmount | Allocation | Required receipt / rule |
|---|---:|---:|---|---|
| NOT_APPLICABLE | exactly 0 | exactly 0 | absent | explicit applicability reason and evidence; owner-set witness proves inapplicable |
| NO_GRANT | exactly 0 | exactly 0 | absent | owner receipt proves no reservation/grant/charge was issued |
| RESERVED | greater than 0 | equal to originalAmount | present | exact active reservation receipt; no terminal receipt |
| CONSUMED | greater than 0 | exactly 0 | present | exact consumption receipt; terminal for the named charge, not a release of another resource |
| RELEASED | greater than 0 | exactly 0 | present | exact full release receipt; terminal sequence and exact amount match originalAmount |
| RETAINED | greater than 0 | exactly equal to originalAmount | present | exact retention receipt and horizon; remains an outstanding blocker/charge |
| UNKNOWN | unknown or conservatively bounded | never treated as 0 | present or unresolved | no settlement; retain the maximum proven obligation |
| CONFLICT | conflicting | never treated as 0 | conflicting or unresolved | quarantine; no overwrite or decrement |

A partially consumed/partially released charge is not represented by silently reusing CONSUMED or RELEASED. Until a separately versioned partial-settlement state is defined, any partial amount transition is UNKNOWN/CONFLICT and remains charged. This prevents one verifier from treating a partial settlement as terminal while another treats it as outstanding.

### 3.3 Validation order

Before aggregation, validate in this order:

1. OwnerSetWitnessV1 is complete and current for the exact operation and dimension set.
2. The owner, dimension, unit, quantum, allocation ID/incarnation and binding digest match the witness.
3. originalAmount and outstandingAmount are valid unsigned-64-bit values in the same unit.
4. The state-to-amount row above is satisfied exactly.
5. Receipt identity, digest, issuer incarnation and owner sequence are valid and non-conflicting.
6. A terminal receipt covers the exact original amount and exact allocation incarnation.
7. Retention horizon is present and current for RETAINED.
8. Duplicate/same-key replay is idempotent only for the same immutable digest; changed digest is CONFLICT.

Any invalid combination maps to RECONCILING_UNKNOWN. A missing amount, missing allocation for a charged state, zero amount for a charged state, nonzero amount for NO_GRANT/NOT_APPLICABLE, partial terminal settlement or receipt mismatch cannot be “fixed” by the coordinator.

### 3.4 Per-dimension coordinator function

R6's total settlement function is evaluated independently for each homogeneous resource dimension, owner set and unit. It must never compare, sum, subtract or settle unlike dimensions. The output is a `CoordinatorDispositionVectorV1`, keyed by exact ResourceDimensionV1 identity, whose values use the R6 aggregate enum.

The DENIED_NO_GRANTS predicate requires every applicable owner to have a valid NO_GRANT receipt and originalAmount=0/outstandingAmount=0, with no allocation or prior reservation. NOT_APPLICABLE requires explicit proof that there are no applicable owners and no allocation. RELEASED and CONSUMED each require every applicable granted charge to be terminal in that exact state. RETAINED and MIXED_SETTLED preserve their exact outstanding/terminal vectors. Any missing, invalid or conflicting record yields RECONCILING_UNKNOWN.

Resource settlement does not settle EgressTicket, disclosure, provider effect, recipient receipt, cache payload, deletion, restore permission or a different resource dimension.

### 3.5 F03 status

The table and validation rules are proposed normative structure. Owner-set registry, dimensions, units, allocation issuers and terminal receipts remain OWNER_UNKNOWN. No exhaustive vector model check or test was run. **F03 remains OPEN.**

---

## 4. F04 — DispatchFenceLog revision mutation coupling

This section extends R6 §6.3 and replaces any interpretation in which a common append-only log can lag an already-effective authority mutation.

### 4.1 DispatchFenceLogV1 records

The R6 DispatchFenceLogRecordV1 fields remain required as a typed projection, but the authoritative sequence is AuthorityCurrentnessFenceLogV1 from §2.2. The dispatch view adds:

- source AuthorityChangeIntentV1 digest;
- source AuthorityChangeHoldReceiptV1 digest;
- old and proposed new RevisionRef/RevisionVector;
- exact affected scope/recipient/cache/dispatch fence set;
- common-log hold/commit sequence;
- source AuthorityChangeAppliedReceiptV1 references;
- propagation acknowledgement vector;
- unresolved hold flag.

The canonical event kinds are the closed AuthorityCurrentnessFenceLogV1 registry in §2.2. R6 PREPARE_SET/PREPARED_ALL/COMMIT/ABORT permit events remain part of the ticket's own prepare/dispatch state, but they must reference the canonical common-log head and cannot define a second revocation/currentness order. Unknown event kinds reject and make dependent protected use UNKNOWN.

### 4.2 Ordering between change and dispatch

The dispatch commit and an authority change use one AuthorityCurrentnessFenceLogV1 sequence:

- If DispatchAuthorizationCommit obtains sequence (s_d) before AUTHORITY_CHANGE_HOLD (s_h), where (s_d < s_h), the dispatch attempt is ordered before the change. It still becomes POSSIBLY_ESCAPED at the send boundary and requires its own terminal effect receipt.
- If AUTHORITY_CHANGE_HOLD obtains sequence (s_h) before the dispatch commit (s_d), where (s_h < s_d), the hold blocks dispatch; no COMMIT or send may follow until AUTHORITY_CHANGE_BARRIER_RELEASED is appended and observed.
- A hold record with no release record remains blocking even if the source issuer has not yet applied its new revision. The source cannot make the revision effective before the global hold record.
- If a source authority has applied the new revision but any common-log/manifest participant has not acknowledged it, the hold remains. No protected dispatch or cache use may proceed.
- If sequence order, previous digest, issuer incarnation or currentness cannot be proved, both new dispatch and cache use reject. A previously possibly escaped attempt remains unresolved and charged.

### 4.3 Permit consumption and send receipt

Permit preparation and EgressTicket persistence remain before DispatchAuthorizationCommit. The commit record is the one-use decision for the exact ticket and permit set. Each issuer must either:
- treat the durable COMMIT sequence as its authoritative one-use consumption transition and return an idempotent owner acknowledgement; or
- write its own consumption receipt keyed to the exact COMMIT sequence before the dispatcher can invoke send.

The dispatcher may send only when all required issuer acknowledgements are present and the current change barrier is clear. If the dispatcher cannot prove this condition, no send occurs. After COMMIT, there is no retry under a different ticket, recipient, route, attempt or binding. Crash after COMMIT but before the physical send is COMMIT_UNKNOWN unless the actual egress boundary issues the exact NO_ESCAPE receipt.

### 4.4 F04 status

The mutation/hold/log/apply/propagate sequence is the proposed correction for the R6 stale-log window. Actual authorities and the physical dispatch boundary remain OWNER_UNKNOWN. No cross-authority implementation, crash-cut test or proof was run. **F04 remains OPEN.**

---

## 5. F05 — Cache currentness mutation barrier and complete use lifetime

This section extends R6 §7 and applies the common change barrier in §2.

### 5.1 Currentness barrier

Every ACL, PolicyRevision, visibility, source/parent, principal/delegation and privacy-deletion mutation affecting a cache entry must first append AUTHORITY_CHANGE_HOLD to AuthorityCurrentnessFenceLogV1. The source issuer may not make the mutation effective before it acknowledges that exact hold sequence. The CacheCurrentnessManifestV1 must commit to:

- the exact AuthorityCurrentnessFenceLogV1 head sequence and authority incarnation;
- the full per-authority revision vector;
- every relevant authority incarnation;
- all unresolved change holds for the scope (which must be none to permit protected use);
- the exact cache key/entry digest, graph generation/cut, tenant/scope and operation binding.

A manifest is current only if its acknowledged sequence equals or is provably at least the common log head relevant to that scope and no unresolved hold affects it. An older manifest, missing participant acknowledgement or uncomparable revision is UNKNOWN and rejects the hit. A local manifest refresh is not allowed to override a source authority hold.

### 5.2 Pin/use state machine

The R6 CacheHitUsePinV1 is retained and its lifecycle is made explicit:

| State | Meaning | Can serve new payload? | Charge/blocker |
|---|---|---|---|
| ACQUIRED | Exact operation-bound pin acquired against the current manifest | Not by itself | Charged |
| USE_COMMITTED | One exact protected-use operation has won the compare-and-consume fence | Only the exact operation/attempt | Charged until terminal use receipt |
| USE_COMPLETED | Exact protected use completed and owner receipt is durable | No new use | Await release receipt if a separate retained copy exists |
| ABORTED | Protected use definitively did not occur; exact abort receipt exists | No | Retains any separate copy obligation |
| RELEASED | Exact pin released after terminal use/abort and owner receipt | No | Pin charge terminal; other copies remain independent |
| EXPIRED | Expiry observed but no terminal-use proof exists | No | Still charged/UNKNOWN until reconciled |
| INVALIDATED | Currentness barrier won before use commit | No | No protected payload served; reconcile pin receipt |
| CONFLICT | Conflicting identity/sequence/digest | No | Quarantine/retain |

The exact compare-and-consume commit is serialized against invalidation through the common currentness log. If invalidation wins first, the hit rejects. If USE_COMMITTED wins first, only that operation/attempt may continue; its pin remains a blocker until a ProtectedUseCompletionReceiptV1 or ProtectedUseAbortReceiptV1 is durably verified. A use commit is not a release receipt.

### 5.3 ProtectedUseCompletionReceiptV1

The receipt contains pin ID/incarnation, entry digest, operation/attempt/binding digest, consumer/purpose/recipient, exact use start and completion sequence, payload-copy disposition, owner authority/incarnation, owner sequence and terminal digest. It distinguishes:
- use completed with no retained output copy;
- use completed but a separately accounted output/queue/serialized copy remains;
- use aborted before consumption;
- outcome UNKNOWN.

A pin may be RELEASED only when the exact use is terminal and all pin-owned obligations are settled. A different queue, payload, recipient, cache or effect owner still requires its own receipt. Release never proves another resource class is terminal.

### 5.4 F05 status

Actual currentness and cache owners, log authority, change issuers and copy-terminal owners remain UNKNOWN. Independent invalidation/use race verification is still required. **F05 remains OPEN.**

---

## 6. F06 — Fence-backed quarantine, strict DRAINED and total state/event result

This section supersedes the R6 §8.1, §8.3–8.5 rules wherever needed to close the H3 residuals.

### 6.1 State registry V1.1

The state registry V1.1 is:

`NEW`, `QUIESCING`, `QUIESCED`, `QUIESCED_BLOCKED`, `FENCE_UNKNOWN`, `QUARANTINED_NON_SERVING`, `DRAIN_RECONCILING`, `DRAINED`, `RESTORE_STAGING`, `REPLAYING`, `VALIDATING`, `READY_TO_SERVE`, `SERVING`, `SERVING_UNKNOWN`, `ROLLBACK_STAGING`, `ROLLED_BACK`, `ABANDONED_NON_SERVING`.

The event registry V1.1 retains the R6 events and adds `GLOBAL_NON_SERVING_FENCE_CONFIRMED`, `AUTHORITY_CHANGE_HOLD`, `AUTHORITY_CHANGE_APPLIED`, `AUTHORITY_CHANGE_BARRIER_RELEASED` and `FENCE_EXPIRED`. Every event carries exact scope/generation, state incarnation, issuer/incarnation, monotonic sequence and digest. Unknown state codes, missing state incarnations or malformed state receipts map to FENCE_UNKNOWN, never to QUARANTINED_NON_SERVING. FENCE_UNKNOWN and SERVING_UNKNOWN are explicit non-authoritative uncertainty states: they make no claim that actual serving/writer/dispatch paths are contained. New protected use is blocked in both.

### 6.2 GlobalNonServingFenceReceiptV1

QUARANTINED_NON_SERVING is a verified containment claim and requires a current GlobalNonServingFenceReceiptV1. The receipt contains:

- exact project/tenant/scope/generation/incarnation;
- fence issuer/incarnation and strictly monotonic sequence;
- complete enforcement-owner and process/host inventory witness;
- stop/reject evidence for ingress, protected reads, builders/writers, publication, allocator/reclaimer, queue/worker, callbacks, dispatch and restore paths;
- exact fence action and result for each declared enforcement boundary;
- current source/serving generation and revocation/currentness vector;
- exact blocker census cut and digest;
- expiry/renewal rule and terminal/revoke receipt;
- owner-signed digest and independent verifier result.

The inventory must be complete for the exact scope. Missing owner, host, process, queue, callback or enforcement path makes the receipt invalid. A local process stop, database snapshot, restart marker or coordinator statement is not a global non-serving receipt.

### 6.3 State meaning and fence requirements

- `FENCE_UNKNOWN`: no current complete proof that all relevant protected-use/serving paths are contained. Deny new protected use; retain every charge, pin, copy, generation and effect.
- `QUARANTINED_NON_SERVING`: a current GlobalNonServingFenceReceiptV1 proves containment for the exact scope/generation. This is not DRAINED, not released, not restore permission and not a data-read grant.
- `DRAIN_RECONCILING`: exact-scope blocker census and owner receipts are being reconciled while the non-serving fence remains current.
- `DRAINED`: exact-scope census is complete and there are no LIVE, RESERVED, RETAINED, UNKNOWN, conflicting or missing in-scope blockers; every required owner has supplied an exact terminal receipt.
- `SERVING_UNKNOWN`: a formerly serving scope lost a current fence/currentness proof; immediately block new protected use until reconciled.
- `READY_TO_SERVE`: all inventory, replay, currentness, fence, owner receipt and blocker predicates have independently passed; still non-serving until the single target-side publication CAS.
- `ROLLED_BACK` and `ABANDONED_NON_SERVING`: non-serving terminal outcomes; obligations are retained or separately terminally settled and never erased by state change.

### 6.4 Total fault and global-event mapping

The following global rules apply before the state-specific transition table. They apply to every current state, including terminal states, unless a more restrictive result is specified:

| Event class | Guard/evidence | Deterministic result |
|---|---|---|
| FENCE_REVOKED / FENCE_EXPIRED | Any dependent serving/quarantine/currentness fence lost, expired, revoked or scope coverage changed | SERVING or READY_TO_SERVE → SERVING_UNKNOWN; any other state → FENCE_UNKNOWN. In both cases block new protected use and reconcile the fence ledger |
| RECEIPT_CONFLICT | Authenticated same-key/different-digest or incompatible sequence | QUARANTINED_NON_SERVING only if a current GlobalNonServingFenceReceiptV1 already covers the exact scope; otherwise FENCE_UNKNOWN |
| TIMEOUT / CRASH / RESTART | Any nonterminal durable transition incomplete or recovery cut uncertain | QUARANTINED_NON_SERVING only if the complete current non-serving receipt is independently valid; otherwise FENCE_UNKNOWN |
| UNKNOWN_EVENT / unknown enum / unknown critical field | Event cannot be fully classified and authenticated | FENCE_UNKNOWN |
| LATE_CALLBACK | Exact original ticket/attempt and monotonic receipt sequence match | Record only against that original obligation; no state resurrection, no new send, no release of unrelated blocker |
| LATE_CALLBACK with identity/digest/sequence mismatch | Identity is conflicting or not comparable | QUARANTINED_NON_SERVING if current global fence exists; otherwise FENCE_UNKNOWN |

A valid fence is required to assert QUARANTINED_NON_SERVING. If fence validity is itself UNKNOWN, the result is FENCE_UNKNOWN, not quarantine.

### 6.5 Complete default for every unlisted state/event pair

After applying §6.4 global-event rules, consult the explicit state-specific transition table inherited from R6 §8.3 as refined by this section:

- A state/event pair explicitly listed in the refined table may apply only if every guard and receipt is valid.
- A known, authenticated, non-global event that is not listed for the current state returns REJECTED_NO_CHANGE with a durable reason receipt; it causes no side effect and cannot authorize protected use.
- A malformed, unknown, unauthenticated, conflicting or incomparable event returns FENCE_UNKNOWN, unless a current GlobalNonServingFenceReceiptV1 proves exact-scope containment, in which case QUARANTINED_NON_SERVING.
- No unlisted event is silently ignored, treated as success, or mapped to DRAINED/SERVING.
- A failure while already SERVING never leaves the system silently SERVING if the failure affects security/currentness/fence integrity; it moves to SERVING_UNKNOWN or FENCE_UNKNOWN according to the global event rule.

This rule gives every state/event pair one deterministic result without requiring permissive transitions for nonsensical pairs.

### 6.6 Fence establishment and recovery from FENCE_UNKNOWN

The only transition from FENCE_UNKNOWN to QUARANTINED_NON_SERVING is `GLOBAL_NON_SERVING_FENCE_CONFIRMED`, with a current independently verified GlobalNonServingFenceReceiptV1 covering the exact scope/generation and all serving, writer, allocator, dispatch and callback paths.

The only transition from SERVING_UNKNOWN to QUARANTINED_NON_SERVING is the same event and proof, plus a complete serving-generation and path inventory. A local recovery cut alone does not satisfy this condition.

From QUARANTINED_NON_SERVING, RECONCILE_REQUEST may enter DRAIN_RECONCILING only while the global non-serving fence remains current. If the fence expires/revokes at any point, transition to FENCE_UNKNOWN and restart reconciliation only after a new receipt is verified.

### 6.7 Strict DRAINED predicate

R6's phrase “terminal receipts or explicitly retained obligations” is superseded. A retained, live, unknown, conflicting, missing or incomplete in-scope blocker is incompatible with DRAINED.

DRAINED requires all of the following simultaneously:

1. exact scope/generation inventory witness is complete and current;
2. every required owner, sink, reader, writer, builder, queue, worker, cache, copy, pin, snapshot, generation, callback, dispatch attempt, tombstone and external effect is enumerated;
3. every in-scope blocker is absent or has the owner-specific terminal receipt required by its class;
4. no LIVE, RESERVED, RETAINED, UNKNOWN, CONFLICT or missing obligation remains in scope;
5. the owner settlement vector is complete per dimension and no dimension has unresolved charge;
6. no payload, serialized copy, queue item, recipient attempt or possible external effect is unaccounted;
7. the GlobalNonServingFenceReceiptV1 is current for the census cut;
8. an independent verifier reconstructs the census and receipts.

Retained obligations may be carried into a separate non-serving/quarantined retention state; they do not permit the exact scope to be called DRAINED. The census may separately report out-of-scope retained obligations, but it must not omit them from the project-wide docket.

### 6.8 SERVING predicate

SERVING is reachable only from READY_TO_SERVE by one target-side compare-and-publish commit. The commit checks exact generation/cut, source and parent lineage, policy/deletion revision vector, complete receipts, per-dimension settlement, no unresolved blocker, current fence, reservation and owner identity. A pre-check cannot replace target-side CAS. Any lost currentness/fence receipt moves to SERVING_UNKNOWN and blocks new protected use.

### 6.9 F06 status

The revised vocabulary, receipt structure and default mapping are normative proposals. Actual fencing owners, complete topology inventory, receipt issuers and independent totality verification remain absent. **F06 remains OPEN.**

---

## 7. F07 — Total InstructionTaintV1 lattice

This section supersedes R6 §9.1's incomplete ordering on UNKNOWN-completeness values.

### 7.1 Exact domain

The lattice domain is:

`TaintValueV1 = COMPLETE(Set<TaintAtomV1>) | UNKNOWN_TOP`.

- `COMPLETE(S)` is a complete, canonical sorted unique set of valid taint atoms.
- `UNKNOWN_TOP` is one unique top element, not a family of incomparable UNKNOWN values.
- The bottom element is `COMPLETE(∅)`.
- TaintAtomV1 identifies an immutable source/derivation reference and one registered label, including at least `DATA_ONLY` or `MAY_CONTAIN_INSTRUCTIONS`.
- Any diagnostics about known atoms observed while completeness is UNKNOWN are non-authoritative metadata and are not a second lattice value. They cannot lower UNKNOWN_TOP.

### 7.2 Partial order and join

For complete values:

`COMPLETE(A) ≤ COMPLETE(B)` iff `A ⊆ B`.

For every complete set A:

`COMPLETE(A) ≤ UNKNOWN_TOP`.

There is no value greater than UNKNOWN_TOP. UNKNOWN_TOP is comparable only to itself above all complete values.

Join is total:

- `COMPLETE(A) ⊔ COMPLETE(B) = COMPLETE(A ∪ B)`;
- `COMPLETE(A) ⊔ UNKNOWN_TOP = UNKNOWN_TOP`;
- `UNKNOWN_TOP ⊔ COMPLETE(A) = UNKNOWN_TOP`;
- `UNKNOWN_TOP ⊔ UNKNOWN_TOP = UNKNOWN_TOP`.

This is the least upper bound for every pair in the declared domain. Join is deterministic, associative, commutative and idempotent. It is monotonic under the full order.

### 7.3 Transfer and enforcement

Every approved producer/transform declares a versioned transfer rule. The result is the join of all contributing input taint values and the transform's own registered atom. Span attribution loss joins the complete set of all contributing inputs. Unknown source, missing lineage, unregistered transform, malformed atom, absent label or unsupported schema yields UNKNOWN_TOP.

`MAY_CONTAIN_INSTRUCTIONS` and UNKNOWN_TOP are never tool authority, policy, task ownership or executable instructions. They may only be handled as untrusted data under the current source/purpose/recipient authorization. No content derived from either state may be promoted into system/developer instructions, executable tool arguments or a control-plane decision. A protected output consumer must preserve taint metadata and abstain from instruction execution; if the consumer cannot preserve it, deny that path.

No implicit declassification exists. Any future declassification requires a separate owner-approved transition with an independent receipt and a new schema/version; it cannot be implemented as a summarization, embedding, ranking, alias, cache or carryover side effect.

### 7.4 F07 status

The lattice is now mathematically defined at contract level. The canonical atom/transform registry, all producer paths and downstream enforcement owners remain UNKNOWN. Independent algebra-property verification is not executed. **F07 remains OPEN.**

---

## 8. F08 — CapacityAllocationStateV1 and complete transition table

This section supersedes R6 §10.2's unenumerated capacity-allocation lifecycle.

### 8.1 Typed capacity states

The closed CapacityAllocationStateV1 registry is:

`RESERVED`, `ALLOCATED`, `SPLIT`, `RETAINED`, `RELEASE_PENDING`, `RELEASED`, `CONSUMED`, `QUARANTINED`.

Every allocation includes allocation ID/incarnation, exact owner, parent ID/incarnation, operation/attempt/binding digest, ResourceDimensionV1, immutable amount, state, state sequence, predecessor state digest and exact owner receipt. A new allocation incarnation is required for reuse; released or consumed IDs are never reopened.

### 8.2 Transition table

| Current state | Event | Required guard | Next state | Capacity/accounting effect |
|---|---|---|---|---|
| absent | RESERVE | Parent residual covers amount; exact unit/boundary/cut; owner receipt; unique new allocation ID | RESERVED | Move exact amount from parent residual into one reserved child; conservation unchanged |
| RESERVED | COMMIT | Exact reservation receipt current; target identity and operation match | ALLOCATED | No amount change; child is active and counted once |
| RESERVED | CANCEL_RESERVATION | Owner proves no spend/use; exact terminal cancel receipt | RELEASED | Return amount to parent residual exactly once |
| ALLOCATED | SPLIT | One complete child set; unique IDs/incarnations; sum children + explicit shared allocations equals parent amount | SPLIT | Parent ceases to be spendable; child/shared partitions replace it exactly |
| SPLIT | MERGE | Exact complete child set; every merge-eligible child is RELEASED; same dimension/unit/boundary/cut | RELEASED | Retire child IDs; return exact released amount to parent residual; new future allocation needs a new ID |
| ALLOCATED | RETAIN | Exact live resource/retention owner receipt and horizon | RETAINED | Amount remains allocated; no residual increase |
| RETAINED | RELEASE_REQUEST | Owner begins terminal process; exact scope and receipt | RELEASE_PENDING | Amount remains charged and unavailable |
| ALLOCATED | RELEASE_REQUEST | Exact owner release intent | RELEASE_PENDING | Amount remains charged and unavailable |
| RESERVED | RELEASE_REQUEST | Exact reservation owner release intent; no spend | RELEASE_PENDING | Amount remains reserved/charged |
| RELEASE_PENDING | RELEASE_CONFIRM | Terminal owner receipt covers exact allocation ID/incarnation and full amount | RELEASED | Return exact amount to parent residual once; terminal |
| ALLOCATED | CONSUME | Owner evidence proves named physical/capacity use | CONSUMED | Amount remains spent/terminal in the parent conservation ledger; never reused as residual |
| any nonterminal state | QUARANTINE | Conflict, unknown unit/boundary, owner receipt or invalid transition | QUARANTINED | No decrement, no residual increase, retain maximum proven amount |
| RELEASED / CONSUMED | any mutation except exact duplicate receipt | Terminal ID/incarnation cannot be reopened | unchanged terminal or conflict quarantine | No capacity recreation or double release |
| any state | duplicate same-key/same-digest event | Exact same identity and digest | unchanged | Idempotent no-op with replay receipt |
| any state | same-key/different-digest or stale sequence | Conflicting identity/order | QUARANTINED | Retain; no decrement |

A merge creates a new parent allocation incarnation or returns capacity to the exact original parent residual only when the original parent identity and cut remain current. No ABA reuse of allocation IDs is allowed.

### 8.3 Conservation rules

For every exact parent, boundary, dimension, unit, quantum and cut:

`Q_parent = Σ(Q_exclusive_children) + Σ(Q_unique_shared_allocations) + Q_parent_residual`.

Each shared/COW allocation identity is counted exactly once regardless of the number of references. SPLIT validates the complete child set before retiring the parent spendable state. MERGE validates the complete child set before returning residual. RELEASE_CONFIRM and CANCEL_RESERVATION can increase residual only once, under the exact terminal owner receipt. CONSUMED capacity is not residual. RETAINED, RELEASE_PENDING and QUARANTINED amounts remain counted.

Checked arithmetic uses the declared unsigned-64-bit amount domain. Overflow, underflow, unit mismatch, duplicate identity, missing parent, stale cut, invalid transition or conflicting receipt moves the allocation to QUARANTINED without decrement/release.

### 8.4 Capacity allocation is not lifecycle charge settlement

The capacity partition ledger and the lifecycle charge ledger remain distinct. Every capacity transition references the corresponding stable charge lineage, but cannot settle that charge. A CapacityAllocation RELEASED receipt cannot close a DB session, snapshot, cache payload, queue item, dispatch ticket, reader pin or recipient obligation unless the exact owner of that lifecycle class issues its own terminal receipt. Conversely, a lifecycle charge receipt cannot alter parent capacity residual without the matching capacity-allocation transition.

### 8.5 F08 status

This closes the missing state/event/amount table at contract-text level only. Physical boundaries, actual units, owners, limits, overlap measurements and terminal receipts remain OWNER_UNKNOWN. No partition/property test was run. **F08 remains OPEN.**

---

## 9. F09 — ScoreDomainV1 and deterministic fixed-point arithmetic

This section sharpens R6 §11.1 and §11.2. The width is a schema representation choice, not a service budget or product threshold.

### 9.1 Score domain

The V1 score representation is a signed 64-bit two's-complement integer:

- minimum: (-2^{63});
- maximum: (2^{63}-1);
- canonical wire encoding: exactly 8 octets, big-endian two's complement;
- no NaN, infinity, locale-formatted numeric strings or implicit floating conversion.

`ScoreDomainV1` contains the immutable profile ID/revision, score quantum ID, exact positive rational quantum numerator/denominator, width code 64, signedness code, range, input-scale conversion rule, intermediate arithmetic rule, overflow behavior and digest. The profile must pin this descriptor; a score cannot be compared across different profile revisions or quantum IDs.

### 9.2 Arithmetic

- Every source score contribution is converted exactly into integer score ticks under the pinned quantum.
- A non-integral conversion is invalid; no silent rounding or truncation is allowed.
- Intermediate arithmetic uses signed 128-bit two's-complement exact integer operations with checked overflow. Any intermediate overflow is UNKNOWN/PARTIAL.
- The final score must fit the declared signed 64-bit range. Out-of-range values are UNKNOWN/PARTIAL; wraparound and saturation are prohibited.
- Upper bounds use the same ScoreDomainV1 and checked arithmetic. A bound expressed under another width, quantum or profile is invalid.
- Tie ordering remains score descending, candidate identity ascending, candidate incarnation ascending. A score bound alone cannot close a tie frontier unless the full total tie key proves non-outranking.

### 9.3 CompletionProof binding

CompletionProofV1 must include the full ScoreDomainV1 digest, arithmetic implementation/schema version, exact profile/operator registry revisions, candidate-universe witness, Kth boundary, all unvisited frontier proofs and independent verifier result. A change in width, range, quantum, conversion, arithmetic, profile, operator, universe or tie rule invalidates the prior proof.

### 9.4 F09 status

The score wire/domain and overflow behavior are now explicit at contract level. Profile/quantum/operator owners and conservative upper-bound proof evidence remain UNKNOWN. No arithmetic tests or independent frontier verification were run. **F09 remains OPEN.**

---

## 10. F11 — Instantiated FindingTraceRowV1 matrix

This section supersedes R6 §13.2's broad traceability table. Every row must contain all required trace fields. An UNKNOWN value is explicit and named; no column may be silently omitted.

### 10.1 Typed row schema

`FindingTraceRowV1` contains:

- finding ID and row schema revision;
- exact R5 physical section/line anchor;
- exact R6 physical section/line anchor;
- exact R7 clause/section anchor;
- typed object/schema and transition ID;
- initial state and operation class;
- ordered event sequence (not only a scenario name);
- invariant ID and scalar assertion;
- expected result and fail-closed default;
- owner evidence reference or explicit OWNER_UNKNOWN dependency;
- independent verifier reference or explicit NOT_CREATED dependency;
- evidence maturity status;
- closure predicate and exact evidence digest once available.

A blank field is invalid. If no authoritative reference exists yet, the row must contain a typed UNKNOWN reference with the owner/dependency class. A row cannot reach VERIFIED while any required field is UNKNOWN, NOT_CREATED, DESIGN_ONLY or NOT_RUN.

### 10.2 F01–F11 matrix

| Finding / Row | R5 physical anchor | R6 physical anchor | R7 corrective clause | Typed transition ID | Initial state | Operation class | Ordered event sequence / invariant | Expected scalar result / default | Owner evidence reference | Independent verifier reference |
|---|---|---|---|---|---|---|---|---|---|---|
| F01 | §4.1 lines 87–101 | §§2–3 lines 64–213 | §1.5 lines 51–65 (carry-forward and explicit OPEN status) | `F01.BINDING_VALIDATE_V1` | BINDING_UNBOUND | READ/TRAVERSE/HYDRATE/SEMANTIC_USE/DISPATCH/RESOURCE/RESTORE/OBSERVE | DECODE → FIELD_SET_VALIDATE → PRESENCE_VALIDATE → ISSUER_RESOLVE → CANONICAL_REENCODE → DIGEST_COMPARE; invariant: one typed value has one canonical byte sequence | VALID_BINDING only on exact match; otherwise REJECT / no protected use | `OWNER_UNKNOWN:principal-delegation-tenant-scope-policy-purpose-recipient-issuer-registries` | `NOT_CREATED:independent-codec-conformance-vectors` |
| F02 | §4.2–4.3 lines 103–119 | §4 lines 214–276 | §1.5 lines 51–65 (carry-forward and explicit OPEN status) | `F02.CANDIDATE_UNIVERSE_CLOSE_V1` | UNENUMERATED | READ/TRAVERSE/HYDRATE | SNAPSHOT_OPEN → PAGE_0 → PAGE_CHAIN → TERMINAL_RECEIPT → SOURCE_REVISION_COMPARE → INDEPENDENT_RECONSTRUCT; invariant: no omission/fork/stale universe becomes COMPLETE | VERIFIED_COMPLETE only on exact reconstruction; otherwise UNKNOWN / fallback not suppressed | `OWNER_UNKNOWN:registry-snapshot-candidate-set-authority` | `NOT_CREATED:independent-universe-reconstruction` |
| F03 | §4.5–4.6 lines 129–156 | §5 lines 277–329; §10.3 lines 542–551 | §3 lines 142–204 | `F03.DISPOSITION_VALIDATE_AND_AGGREGATE_V1` | SETTLEMENT_UNSETTLED | RESOURCE | OWNER_SET_WITNESS → OWNER_DISPOSITION_SET → STATE_AMOUNT_VALIDATE → RECEIPT_SEQUENCE_VALIDATE → PER_DIMENSION_AGGREGATE; invariant: no inconsistent vector yields zero/release/deny | Aggregate per dimension only; invalid/missing/conflict → RECONCILING_UNKNOWN and retain charge | `OWNER_UNKNOWN:owner-roster-dimension-unit-allocation-terminal-receipts` | `NOT_CREATED:exhaustive-disposition-vector-checker` |
| F04 | §4.5 lines 129–144; §4.8 lines 168–175 | §6 lines 330–393 | §2 lines 72–141; §4 lines 205–247 | `F04.AUTHORITY_CHANGE_AND_DISPATCH_FENCE_V1` | INTENT_NOT_CREATED | DISPATCH | AUTHORITY_CHANGE_HOLD → SOURCE_HOLD_ACK → AUTHORITY_CHANGE_APPLIED → PARTICIPANT_ACK → AUTHORITY_CHANGE_BARRIER_RELEASED; then TICKET_PERSIST → PREPARE_ALL → DISPATCH_COMMIT → SEND → EFFECT_RECEIPT; invariant: source mutation and order cannot diverge | Pre-commit uncertainty → NO_SEND/RECONCILING; post-commit uncertainty → POSSIBLY_ESCAPED/COMMIT_UNKNOWN, retain charges | `OWNER_UNKNOWN:dispatch-fence-permit-revocation-deletion-recipient-egress-issuers` | `NOT_CREATED:independent-log-order-and-crash-cut-verifier` |
| F05 | §4.8 lines 164–166 | §7 lines 394–420 | §2 lines 72–141; §5 lines 248–296 | `F05.CURRENTNESS_PIN_AND_USE_LIFETIME_V1` | CACHE_UNPINNED | READ/HYDRATE/SEMANTIC_USE | AUTHORITY_CHANGE_HOLD → SOURCE_HOLD_ACK → AUTHORITY_CHANGE_APPLIED → MANIFEST_ACK → AUTHORITY_CHANGE_BARRIER_RELEASED → PIN_ACQUIRE → CACHE_USE_COMMIT → USE_COMPLETE/ABORT → PIN_RELEASE; invariant: stale manifest cannot race effective source mutation | Invalidation first → REJECT; use commit first → exact use only; incomplete receipt → retain pin/copies | `OWNER_UNKNOWN:ACL-policy-visibility-source-parent-deletion-cache-fence-issuers` | `NOT_CREATED:cache-invalidation-use-race-verifier` |
| F06 | §4.9 lines 177–183 | §8 lines 421–492 | §6 lines 297–396 | `F06.TOTAL_RESTORE_FENCE_DRAIN_V1` | NEW | RESTORE | START → QUIESCE → GLOBAL_NON_SERVING_FENCE_CONFIRMED → BLOCKER_CENSUS → RECONCILE → DRAINED or RESTORE → REPLAY → VALIDATE → TARGET_CAS; fault events map via §6.4–6.5; invariant: no false quarantine/drain/serving | Missing fence → FENCE_UNKNOWN; retained/unknown blocker → not DRAINED; SERVING only after CAS | `OWNER_UNKNOWN:global-nonserving-fence-blocker-census-serving-publication-owners` | `NOT_CREATED:full-state-event-totality-and-recovery-checker` |
| F07 | §4.4 lines 121–127 | §9 lines 493–521 | §7 lines 397–447 | `F07.TAINT_JOIN_AND_TRANSFER_V1` | COMPLETE(∅) or UNKNOWN_TOP | WMA/SEMANTIC_USE/OUTPUT | SOURCE → DERIVE → TRANSFORM_JOIN → SPAN_LOSS_JOIN → OUTPUT_ENFORCEMENT; invariant: join is total/lub and never lowers taint | COMPLETE union or UNKNOWN_TOP; unknown/may-instruct never tool authority | `OWNER_UNKNOWN:taint-atom-transform-registry-producer-and-output-enforcement` | `NOT_CREATED:independent-lattice-property-and-transfer-checks` |
| F08 | §4.5–4.6 lines 129–156 | §10 lines 522–551 | §8 lines 448–501 | `F08.CAPACITY_ALLOCATION_TRANSITION_V1` | NO_ALLOCATION | RESOURCE | RESERVE → COMMIT → SPLIT/MERGE → RETAIN/RELEASE_PENDING → RELEASE_CONFIRM or CONSUME; invariant: same-unit parent equation preserved exactly once | Invalid state/receipt/arithmetic → QUARANTINED, no decrement | `OWNER_UNKNOWN:physical-boundary-dimension-unit-allocation-charge-owners` | `NOT_CREATED:independent-partition-and-transition-reconciliation` |
| F09 | §4.4 lines 121–127; §4.11 lines 191–197 | §11 lines 552–598 | §9 lines 502–535 | `F09.TOPK_SCORE_FRONTIER_CLOSE_V1` | FRONTIER_UNVISITED | WMA | PROFILE_PIN → SCORE_DOMAIN_VALIDATE → CANDIDATE_UNIVERSE → BOUND_EACH_OPERATOR → TOTAL_TIE_COMPARE → VERIFY_CLOSURE; invariant: every unvisited candidate cannot outrank K | COMPLETE only with exact universe/bounds/arithmetic/tie proof; else PARTIAL/UNKNOWN | `OWNER_UNKNOWN:score-profile-quantum-operator-bound-debit-universe-owners` | `NOT_CREATED:independent-score-bound-and-frontier-recomputation` |
| F10 | §4.10 lines 185–189 | §12 lines 599–627 | §1.5 lines 51–65 (carry-forward and explicit OPEN status) | `F10.FAIRNESS_COHORT_RECONSTRUCT_V1` | COHORT_NOT_OPEN | FAIRNESS/RESOURCE | ELIGIBILITY_EVENT → FREEZE_MEMBER_SET → AGE_TICK → PROGRESS_RECEIPT → OUTCOME_RECONCILE; invariant: membership/denominator cannot be retroactively reduced | Immutable cohort and age if clock comparable; else UNKNOWN/no guarantee | `OWNER_UNKNOWN:eligibility-clock-service-unit-fairness-policy` | `NOT_CREATED:independent-cohort-denominator-reconstruction` |
| F11 | §4.11 lines 191–197; §5.4 lines 228–230 | §13 lines 628–665 | §10 lines 536–600 | `F11.ORACLE_TRACE_ROW_VERIFY_V1` | ORACLE_UNINITIALIZED | ALL_DECLARED_CLASSES | SCHEMA_LOAD → INITIAL_STATE → EVENT_SEQUENCE → GUARD_EVAL → DURABLE_CUT → RECEIPT_REPLAY → ASSERTION → TRACE_CLOSE; invariant: every finding maps to one scalar result and evidence chain | Missing row field/reference → INCOMPLETE/NO-GO; never VERIFIED | `OWNER_UNKNOWN:oracle-schema-authority-transition-registry-closure-decision-owners` | `NOT_CREATED:independent-oracle-and-row-reconstruction` |

The R7 section anchors in the table refer to this R7 overlay. Physical line numbers are fixed by the final immutable file fingerprint and must be confirmed again in H3/H1/H2 exact-hash reviews before freeze. No OWNER_UNKNOWN or NOT_CREATED reference is a positive evidence claim.

### 10.3 A31–A41 exact schedule linkage

A31 through A41 map one-to-one and in order to F01 through F11:

- A31 → F01.BINDING_VALIDATE_V1;
- A32 → F02.CANDIDATE_UNIVERSE_CLOSE_V1;
- A33 → F03.DISPOSITION_VALIDATE_AND_AGGREGATE_V1;
- A34 → F04.AUTHORITY_CHANGE_AND_DISPATCH_FENCE_V1;
- A35 → F05.CURRENTNESS_PIN_AND_USE_LIFETIME_V1;
- A36 → F06.TOTAL_RESTORE_FENCE_DRAIN_V1;
- A37 → F07.TAINT_JOIN_AND_TRANSFER_V1;
- A38 → F08.CAPACITY_ALLOCATION_TRANSITION_V1;
- A39 → F09.TOPK_SCORE_FRONTIER_CLOSE_V1;
- A40 → F10.FAIRNESS_COHORT_RECONSTRUCT_V1;
- A41 → F11.ORACLE_TRACE_ROW_VERIFY_V1.

This is a traceability mapping only. All A31–A41 remain DESIGN ONLY / NOT RUN / NOT AUTHORIZED. Any execution requires a distinct task, approved isolated disposable target, explicit runner authority, fixtures, immutable cutpoint evidence and a separately identified independent verifier.

### 10.4 F11 status

The row schema and populated design matrix are proposed contract content. Owner and verifier references are explicitly UNKNOWN/NOT_CREATED rather than omitted. The scalar oracle has not been implemented or run. **F11 remains OPEN.**

---

## 11. Consolidated H3 finding reconciliation

| Finding | R7 corrective response | Contract-text state after R7 draft |
|---|---|---|
| F01 | Carry forward R6 canonical codec and registries | ADDRESSED at contract level; OPEN |
| F02 | Carry forward R6 completeness witness and revision guard | ADDRESSED at contract level; OPEN |
| F03 | State-to-amount/allocation/receipt matrix; per-dimension aggregation | ADDRESSED at contract structure level; OPEN |
| F04 | Source-side hold + common-log effective order + apply/propagate receipts | ADDRESSED at contract structure level; OPEN |
| F05 | Currentness hold/publication barrier + exact use lifetime receipts | ADDRESSED at contract structure level; OPEN |
| F06 | FENCE_UNKNOWN, global quarantine receipt, strict DRAINED, total default mapping | ADDRESSED at contract structure level; OPEN |
| F07 | COMPLETE(Set) / unique UNKNOWN_TOP lattice with total least-upper-bound join | ADDRESSED at contract level; OPEN |
| F08 | Closed capacity state enum and transition/amount conservation table | ADDRESSED at contract structure level; OPEN |
| F09 | Signed 64-bit ScoreDomain, exact quantum and checked 128-bit intermediate arithmetic | ADDRESSED at contract level; OPEN |
| F10 | Carry forward R6 frozen cohort/clock/denominator contract | ADDRESSED at contract level; OPEN |
| F11 | FindingTraceRowV1 schema and populated F01–F11 design matrix | ADDRESSED at trace-contract level; OPEN |

“ADDRESSED” means only that this draft contains a candidate normative structure. It does not close a finding. Every F01–F11 remains OPEN pending H3/H1/H2 exact-hash review, authoritative owner evidence, separate independent verification and any later authorized execution evidence.

### 11.1 H3 severity and schedule carry-forward

Preserve H3's original R5/R6 ledger without regrading: P0=0 / P1=6 / P2=5 / P3=0. H3 F01–F11 remain OPEN. H3-R4-A31..A41 remain DESIGN ONLY / NOT RUN. No severity is added, merged, downgraded or closed. Do not add H1/H2 severity counts into one synthetic total.

### 11.2 Other source ledgers

H1 R2/WMA HIST-EG-P0 remains OPEN and was not freshly reproduced; inherited H1 findings remain OPEN. H1 proposal ledger P0=0/P1=6/P2=4/P3=0 and cross-review local P1=2/P2=2 remain independent. O38 NOT APPROVED; legacy reinforcement LEGACY_DISABLED; ActualUse NOT IMPLEMENTED.

H2 R5 ledger P0=0/P1=4/P2=5/P3=1 remains independent and OPEN. H2 pre-audit P0=0/P1=2/P2=3/P3=0 remains OPEN; A1–A12 DESIGN ONLY / NOT RUN.

No owner, unit, clock, physical boundary, numeric target, resource limit, queue wait, service share, privacy budget or retention horizon becomes known merely because R7 defines a field to carry it. OD-R4-01..16 remain OWNER_UNKNOWN / OPEN.

---

## 12. Global NO-GO boundary and review protocol

### 12.1 Technical state

R7 remains DESIGN ONLY / NOT ACCEPTED / NOT ADOPTED / NOT FROZEN. R5 and R6 predecessor dispositions remain MODIFY/WITHHOLD. All H1/H2/H3 findings remain OPEN. O32 remains UNKNOWN. O38 remains NOT APPROVED. HIST-EG-P0 remains OPEN; protected Evidence Graph consumption remains blocked. Protected payload fast-cache remains blocked until currentness/use/deletion gates are evidenced. Retained projection-backed WMA remains blocked until event, snapshot, resource, topology, replay, restore, ODD and proof gates pass.

Gate 3 NOT PASSED. Stage B NO-GO / NOT STARTED. Disposable target NOT QUALIFIED. Stage C EXCLUDED. No implementation or production changes are authorized by this document.

### 12.2 Review order for the exact R7 hash

The combined review package is R5 + R6 + R7. The new serial chain must be:

1. H3 — formal correctness, transition totality, algebra, scalar-oracle and proof-readiness review;
2. H1 — security/privacy/tenant isolation/trust/taint/recipient/currentness review;
3. H2 — consistency/concurrency/resource accounting/performance/SRE/recovery review.

Each role receives a fresh TaskCtl card pinning the same exact R5, R6 and R7 hashes and its sole output path. H1 cannot start before H3 is DONE and H0 independently accepts the H3 report. H2 cannot start before H1 is DONE and H0 independently accepts the H1 report. Mailbox ACK is not a TaskCtl claim, read authorization or file lease.

Each review requires official exact-path READ leases on every assigned input, six-field PRE/POST, sequential full reads to explicit empty EOF, a distinct sole output WRITE lease, output fingerprint/readback/EOF, exact template-token scan, official releases and exact-path ZERO_LOCK, then TaskCtl submission and one review_result to H0. No reviewer may read outside its exact allowlist. Crosswalk R2 D2 lines 201–386 and derivatives remain blocked. R4 base, individual annex source files, Chat2Agent, code/schema/DDL/SQL/DB/tests/fixtures/proofs/model-check/build/benchmark/runtime/host/VM/network/restore/deploy/indexing remain excluded.

Any correction after the review chain begins creates a new immutable successor hash; no in-place editing is permitted.

---

**End of R7 corrective formal successor overlay.**  
**Disposition at creation: DESIGN ONLY / NOT ACCEPTED / NOT ADOPTED / NOT FROZEN.**

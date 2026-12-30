# Graph Core / Memory-WMA R8 correction successor B85

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-22  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate immutable predecessor:** B84, embedded verbatim in Appendix A and separately retained at its original path  
**B84 exact SHA-256:** 320adf1494878aa7c2a533e384e48f7dc0e23b97ff310682d0c457274cfbda78  
**B84 exact length:** 101,406 UTF-8 bytes / 882 LF / terminal LF  
**Canonical B85 publication:** NOT PUBLISHED / not frozen; this is a managed authoring-worktree candidate only  
**Authoring path:** architecture-renewal/104_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B85_20261222.md

> B85 is a new immutable successor. Appendix A reproduces the complete B84 source text byte-for-byte; §13 adds only the two remaining cross-role corrections identified against exact B84 hash. The original B84 file is not modified. Where §13 refines inherited compensation or sink-terminality statements, the more specific B85 predicates govern this candidate; all other B84 material is inherited unchanged. Review of B84 does not transfer to B85. This file remains design-only and grants no implementation, test, solver, build, database, runtime, publication or release authority.

## 13. B85 consolidated corrections from the exact-hash B84 reviews

### 13.1 Compensation preserves the exact predecessor beneficiary unless an existing authority explicitly authorizes transfer

B84 §11.7 (inherited from B83) already separates compensation permission from disclosure permission and requires a distinct compensation effect identity/K, exact predecessor binding, beneficiary/liability relation and terminal receipt. H1's exact-hash security review and H1/H3 cross-role challenge identify one remaining ambiguity: the phrase "where applicable, the same beneficiary/liability" does not define the fail-closed behavior when a caller, mutable mapping or retry changes the beneficiary.

The default is now explicit:

1. Compensation preserves the exact beneficiary and liability owner bound to the predecessor committed slice by the existing authoritative predecessor relation. "Same beneficiary" means equality under the existing authority's canonical identity, tenant/scope and authority-incarnation semantics for that exact predecessor slice. Display name, human-readable label, account alias, mutable profile, current allocation owner, email-like string, caller-supplied value, equal amount or operator identity is not proof of beneficiary identity.
2. The original committed slice and its beneficiary/liability attribution remain immutable. Compensation does not rewrite the predecessor, erase historical `COMMITTED_CONSUMPTION`, create a new beneficiary by inference, settle parent capacity/`OwnerDisposition`, prove physical free or create global reusable `R` credit.
3. A changed beneficiary or liability owner is a changed compensation binding, not an ordinary retry, alias refresh or equivalent request. An unresolved same-effect compensation must retain its original predecessor, canonical request binding, beneficiary, liability, amount, resource dimension/unit and existing compensation effect identity/`K`. A changed binding cannot be accepted under the old key, and a new key/effect identity cannot be minted merely to escape an unresolved or lost-ACK outcome.
4. A beneficiary/liability transfer is permitted only where the current existing `OWNER_POLICY` expressly permits that transfer class for the relevant compensation operation and scope, and an existing owner/beneficiary authority positively authorizes and attributes the exact transfer from the predecessor beneficiary to the target beneficiary for the exact committed predecessor slice and compensation effect. A generic permission to compensate, refund, administer, inspect, change an account alias or act as a delegated operator is not transfer permission.
5. The existing policy and authority evidence must establish, using only existing identities and relations:
   - the canonical source beneficiary and exact target beneficiary, each within the relevant tenant/scope/authority-incarnation semantics;
   - the exact predecessor committed effect, allocation identity/incarnation, component/subamount, resource dimension/unit/amount and lineage;
   - the existing compensation effect identity/`K` and immutable same-effect request binding;
   - the existing owner decision authorizing this exact source-to-target transfer, its issuer, scope, currentness and attribution to the authorized principal/delegation at the applicable decision/effect boundary;
   - the resulting liability disposition for both sides: which source liability is discharged or retained, which target liability is assumed or created, and why the transfer does not duplicate, orphan, over-transfer or count the same amount twice.
6. Delegation must explicitly cover the beneficiary/liability transfer and target scope. Permission to initiate ordinary compensation or inspect the predecessor does not imply permission to reassign liability to another beneficiary or tenant. The exact existing delegation chain, issuer, scope, revocation and currentness must be validated where applicable.
7. Compensation, transfer authorization and disclosure remain separate checks. Authenticate and authorize the initiating principal, tenant/scope and exact compensation operation before ledger/receipt inspection; separately prove transfer permission and the exact existing transfer decision; independently authorize disclosure of predecessor, source/target beneficiary, liability, transfer decision and receipt details before returning them. Apply existing O38 coalition semantics to combined dashboard, support, export, query, cache, trace and downstream outputs. An authorized compensation in one tenant must not reveal that a target beneficiary/receipt exists in another.
8. If the policy, canonical identity, transfer permission, owner decision, delegation, exact predecessor/slice binding, liability result, currentness or terminal evidence is absent, stale, revoked, ambiguous, cross-scope or conflicting, do not redirect, retry under a changed beneficiary, mint a replacement compensation identity or release the held obligation. Preserve `UNKNOWN / HELD` under the existing model. If the exact same beneficiary can be established and the existing compensation operation is otherwise authorized, the same-beneficiary path remains subject to all inherited B84 compensation and receipt requirements.

**Acceptance predicate:** the existing authority must prove that the compensation beneficiary/liability owner equals the canonical beneficiary bound to the exact predecessor slice. Any changed beneficiary is a changed binding. It is allowed only if current existing `OWNER_POLICY` expressly permits the exact transfer class and the existing owner authority positively authorizes an attributable, current, predecessor-bound source-to-target transfer for the exact slice and compensation effect identity/`K`, including the resulting liability disposition and applicable delegation. Same-effect retries preserve the same beneficiary/transfer decision and canonical binding. If any required fact is absent or conflicting, compensation and downstream release remain `UNKNOWN / HELD`. No new transfer authority, policy, identity, field, API, key, schema, ACL service or receipt family is implied.

**Minimal counterexample to exclude:** predecessor slice S is committed for beneficiary A under E0/K0. A compensation Ec/Kc is authorized for S and bound to A; its outcome is unresolved after a lost response. A mutable account/profile/allocation mapping now names B. A retry or resolver reads the current mapping and silently redirects compensation to B, or accepts the changed target under the same Ec/Kc because amount and predecessor are unchanged. This may reassign A's liability to B without authority, double-compensate if the first attempt committed, or expose B's existence through response/error/timing/support/trace differences. The required result is to preserve A and the original binding; reject/hold the changed request unless an existing current OWNER_POLICY and positive owner decision authorize the exact A→B transfer and liability result. Otherwise keep `UNKNOWN / HELD`.

### 13.2 NO_COMMIT and NO_LONGER_IN_FLIGHT are one same-attempt authoritative terminal outcome, not spliceable booleans

B84 §11.6 and §12.3 distinguish the sink/effect attempt from the upstream gross-grant disposition. H2's exact-hash consistency review identified a remaining terminology risk: `NO_COMMIT` and `NO_LONGER_IN_FLIGHT` are shorthand descriptions of the existing terminal outcome `DEFINITIVELY_NOT_COMMITTED_AND_NO_LONGER_IN_FLIGHT`; they must not be interpreted as separately sufficient booleans or combined across different attempts, route incarnations or request bindings.

The exact terminal conclusion is now constrained as follows:

1. `DEFINITIVELY_NOT_COMMITTED_AND_NO_LONGER_IN_FLIGHT` means one existing sink-authoritative terminal outcome for the same exact sink/effect attempt. Its two semantic facts—no commit and no remaining ability for that attempt to commit—must be atomically established or joined by an existing authoritative immutable relation/terminalization contract that proves both facts apply to the same exact tuple.
2. The tuple must preserve the stable effect identity `EID`, sink idempotency key `K`, immutable canonical request binding/digest, sink identity and authority incarnation, exact route/sink incarnation, and the exact attempt identity/lineage defined by the existing sink contract. Where the existing contract distinguishes `OperationAttemptId`, `SubmissionAttemptId` and `DeliveryAttemptId`, each remains separate and must be bound to the same stable effect without aliasing or substitution.
3. Both "NO_COMMIT" and "NO_LONGER_IN_FLIGHT" are prose descriptions of the one existing composite terminal outcome above. They are not new statuses, fields, enums, receipts or independent proof tokens. Neither fact alone is sufficient. Evidence for one attempt/route/request cannot be paired with the other fact from another attempt, route incarnation, sink authority or request binding.
4. A single authoritative outcome object is sufficient if that is what the existing sink contract already exposes. An already-existing immutable relation or terminalization contract is also sufficient if it authoritatively binds both facts to the same exact tuple and proves the required ordering. B85 does not require one physical database row or prescribe a new receipt shape; it requires one coherent authoritative terminal conclusion. A timestamp-proximity join, sequential status reads, common EID/K without attempt binding, matching integer attempt values, shared database row or cached "latest" view does not establish that relation by itself.
5. If the existing sink authority defines a stable effect across multiple operation/submission/delivery attempts or route generations, an outcome for one attempt cannot be promoted to a terminal no-effect conclusion for the whole stable effect unless the existing resolver/terminalization contract proves that every attempt or descendant still capable of committing that same effect is terminally unable to commit. A result for `A1/I0` cannot be combined with a result for `A2/I0` or `A1/I1` unless the existing sink authority explicitly proves the relevant equivalence/relation and no remaining attempt under the same effect can commit.
6. A route replacement, restart, replay, failover or new delivery attempt does not inherit another incarnation's ACK, fence readback, no-commit fact or no-flight fact. The exact attempt-to-route relation and any authorized transfer/retry semantics must be proven by the existing authority.
7. Absence of a receipt, timeout, lost ACK, process crash, transport acknowledgement, empty queue, no recent traffic, local outbox state, stale cache, process-local journal, unrelated route's drain marker or lack of a log entry proves neither no commit nor no longer in flight. If either constituent fact is unknown, stale, conflicting or belongs to a different tuple, the sink outcome remains `COMMIT_UNKNOWN / HELD` for the unresolved exact attempt/effect.
8. Retries preserve the stable `EID/K` and exact canonical request binding for the same effect. A new `K2` or compensation identity must not be minted to escape an unresolved attempt. If the existing same-`K` resolver cannot establish the exact terminal result, retain `COMMIT_UNKNOWN / HELD`.
9. Even after the exact sink attempt has a valid terminal no-effect outcome, the gross-grant slice remains a separate accounting obligation. If the existing grant/owner authority has not issued the exact terminal return/release or another already-defined disposition, the gross-grant slice remains `UNKNOWN / HELD` in the existing `IN_FLIGHT_OR_UNKNOWN` accounting bucket. That bucket does not mean sink work is physically in flight, and the sink no-effect outcome does not prove `UNSPENT_AVAILABLE`, terminal grant release or reusable `R` credit.

**Acceptance predicate:** both no-commit and no-longer-in-flight must be established as one coherent existing sink-authoritative terminal conclusion for the same stable `EID/K`, canonical request binding, sink authority/incarnation, route incarnation and exact attempt identity/lineage. This may be one authoritative outcome object or an already-existing immutable relation/terminalization contract that binds both facts and proves no other attempt/descendant of the same stable effect remains commit-capable. Facts from different attempts, routes, authorities, request bindings or stale observations cannot be spliced. If the exact tuple, same-effect attempt closure or authoritative relation is absent, the sink remains `COMMIT_UNKNOWN / HELD`; the upstream gross-grant disposition remains separately `UNKNOWN / HELD` until its own exact positive owner-authority transition.

**Minimal counterexample to exclude:** stable effect E/K/request D is dispatched through attempt A1 on route incarnation I0; its response is lost. A stale query for A1/I0 says NO_COMMIT, but does not prove A1 can no longer commit. A later or parallel attempt A2 on replacement route I1 says NO_LONGER_IN_FLIGHT. A resolver joins `NO_COMMIT(A1,I0)` with `NO_LONGER_IN_FLIGHT(A2,I1)` and fabricates a terminal no-effect result for A1/I0 or for E/K. A1/I0 can then commit after the resolver releases or reuses the upstream slice. The required result is `COMMIT_UNKNOWN / HELD` unless the existing sink authority proves both facts for the same exact tuple and closes every attempt that could commit the same effect. A correct sink terminal no-effect result still does not release the grant.

### 13.3 Consolidated B85 predicates and falsifiable oracles

| ID | Predicate | Falsifiable challenge / required positive control | Failure disposition |
|---|---|---|---|
| B85-A | Compensation preserves canonical predecessor beneficiary; changed beneficiary requires an explicit current existing OWNER_POLICY permission and positive predecessor-bound owner decision for the exact liability transfer | Change a mutable alias/current allocation owner from A to B while Ec/K remains unresolved; replay must retain A and reject the changed binding. A positive control may transfer only with an existing exact A→B authority decision and proven liability result. | No redirect, new key or release; compensation remains UNKNOWN/HELD. |
| B85-B | NO_COMMIT and NO_LONGER_IN_FLIGHT form one same-tuple authoritative terminal outcome | Pair NO_COMMIT(A1/I0/D1) with NO_LONGER_IN_FLIGHT(A2/I1/D2); resolver must refuse terminalization. Positive control: an existing authoritative outcome/relation binds both facts to the same exact tuple and proves no attempt remains commit-capable. | Sink remains COMMIT_UNKNOWN/HELD; grant disposition separately UNKNOWN/HELD. |

Both predicates are additive clarifications over existing policy, authority and identity relations. They do not create a beneficiary-transfer service, status/enum, attempt ID, schema, field, API, receipt family, lock, epoch, coordinator, clock, ACL policy or test framework. No O32/O38 family is minted. Any schedule remains PLANNED / NOT RUN until separately authorized and executed.

### 13.4 Explicit residual OWNER_UNKNOWN carried forward

B85 does not resolve or invent the following:

- current existing `OWNER_POLICY`, whether any beneficiary/liability transfer is permitted, its exact transfer classes, version/scope/issuer/currentness/revocation semantics;
- canonical beneficiary identity and predecessor-to-beneficiary relation, including tenant/scope/incarnation, aliases/reuse/ABA and exact source/target identity semantics;
- existing compensation issuer, operation permission, effect identity/`K`, durable same-effect binding, predecessor/beneficiary/liability relation, currentness and terminal receipt;
- whether an existing owner authority can positively authorize and attribute a source-to-target beneficiary/liability transfer for an exact committed slice and compensation effect; delegation scope/revocation/currentness; liability discharge/assumption, partial transfer, split/merge and duplicate/orphan prevention;
- actual sink terminal-outcome contract: whether NO_COMMIT and NO_LONGER_IN_FLIGHT are issued atomically or related through an existing immutable terminalization relation; issuer/incarnation, exact sink/route incarnation, `EID/K`, canonical request binding, attempt mapping and late/duplicate ACK semantics;
- exact cardinality and relation among `OperationAttemptId`, `SubmissionAttemptId`, `DeliveryAttemptId`, stable effect identity, sink idempotency key and terminal outcome; whether all attempts/descendants capable of committing are closed by the existing resolver;
- sink route replacement, restart/failover/replay behavior, outcome retention and same-`K` durability/linearizability;
- immutable exact slice to originating gross grant, `ReservationBinding`/`AuthorityClaim`/capacity permit, `PhysicalAllocationId`, `ChildChargeId`, `ParentChargeId`, B79 parent/capacity allocation, and separate `OwnerDisposition` / `CapacityAllocationState` evidence;
- exact grant-owner disposition after sink no-effect; compensation and separate re-grant authority; durable phase-entry time and cross-restart/transfer clock semantics;
- operator/beneficiary audiences, principal/delegation, disclosure permission, O38 coalition, share/query/cache/trace/support/export/downstream recipient topology and current OWNER_POLICY;
- actual source-version owner/membership serialization at V+1, full roster/bypass writers, per-incarnation fence/readback/drain and current-generation admission;
- uninspected Graph Core wrappers/alternate binaries/persistence/runtime/full production call paths and external ACL/currentness/disclosure authorities.

When any required policy, issuer, identity, attempt relation, currentness, beneficiary binding, liability result, terminalization relation or disclosure permission is absent, stale, cross-scope or conflicting, the affected operation/slice remains `OWNER_UNKNOWN / UNKNOWN / HELD / NOT QUALIFIED`. Silence, elapsed time, equal amount, mutable alias, common issuer/storage, transport ACK, broker PubAck, stale timestamp or local GraphStore CAS cannot fill the gap.

### 13.5 Gates, non-goals and current status

B85 is:
- an immutable design-only successor candidate, not an adopted normative contract;
- a correction overlay over exact B84 bytes; B84, B83, B82 and B73–B81 remain unchanged;
- not a new compensation/transfer authority, source authority, cross-service coordinator, identifier, schema, field, API, receipt family, status/enum, durable clock, lock, queue, ACL policy or third-party dependency;
- not code, SQL, schema or runtime implementation;
- not a complete repository/call-graph/source audit;
- not solver/model-check proof, executed O32/O38 evidence, tests, build, benchmark or VM qualification;
- not security sign-off or TaskCtl review_result acceptance.

Product and execution gates remain unchanged:
- Graph Core + Memory/WMA remains P0;
- Gate 3 remains NO-GO / NOT PASSED;
- Stage B remains NOT ACCEPTED / NOT QUALIFIED;
- POC-1 remains PRE-EXECUTION HOLD / NO TEST RUN;
- Stage C remains EXCLUDED;
- Crosswalk R2/D2 201–386 remains PARTIAL / BLOCKED / NOT READ;
- H1 #6293 and H2 #41 remain BLOCKED;
- H3 #332 remains BLOCKED / STRICT NO RESUME;
- no protected/quarantined task, file, lease or artifact was opened or changed.

The B84 review verdicts are not transferred. This exact B85 candidate requires its own H1 security/privacy, H2 resource/SRE and H3 formal/oracle exact-hash review before any design disposition. Even a future design acceptance would not authorize implementation, tests, build, solver, database, host, VM, runtime, publication or a Gate 3 pass.

---

## Appendix A — B84 immutable predecessor text (verbatim; SHA-256 320adf14…cfbda78)

# Graph Core / Memory-WMA R8 correction successor B84

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-22  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate immutable predecessor:** B83, embedded verbatim in Appendix A and separately retained at its original path  
**B83 exact SHA-256:** 7c4d17a1253d79c098b257d7610994e937f82426be4cd824800be9a5c4a5946e  
**B83 exact length:** 80,129 UTF-8 bytes / 724 LF / terminal LF  
**Canonical B84 publication:** NOT PUBLISHED / not frozen; this is a managed authoring-worktree candidate only  
**Authoring path:** architecture-renewal/103_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B84_20261222.md

> B84 is a new immutable successor. Appendix A reproduces the complete B83 source text byte-for-byte; §12 adds only the cross-role corrections identified by H1, H2 and H3 against the exact B83 hash. The original B83 file is not modified. Where §12 refines a B83 statement, the more specific B84 predicate governs this candidate; all other B83 material is inherited unchanged. Review of B83 does not transfer to B84. This file remains design-only and grants no implementation, test, solver, build, database, runtime, publication or release authority.

## 12. B84 consolidated corrections from the exact-hash B83 reviews

### 12.1 Evidence and disposition of the predecessor reviews

All three permanent-role reviewers reconstructed the same five-part RFC 4648 Base64 packet using declared contiguous byte ranges and per-part SHA-256. Each independently confirmed the full candidate length and hash, then verified the B82 predecessor embedded in B83 Appendix A.

| Reviewer | Exact result message | Exact-hash disposition | Evidence boundary |
|---|---|---|---|
| H1 — security/privacy/identity | b7c0a492-dd2d-4be6-83d4-fcd12a01f99b | ACCEPT-WITH-CORRECTIONS; P0 none; one conditional P1 and bounded P2 clarifications | Mailbox-only review; no full source audit, deployed-runtime verification or security sign-off. |
| H2 — consistency/concurrency/SRE | f71e6d17-1ee3-4224-8772-8c99498e486b | ACCEPT-WITH-CORRECTIONS; P0/P1 none; two P2 clarifications | Mailbox-only review; H2 did not independently inspect the supplied Resource Governor source files. |
| H3 — formal correctness/oracle | be0c6356-20fe-49d1-8a36-1f6e739fe8be | ACCEPT-WITH-CORRECTIONS; P0/P1 none; one P2 clarification | Mailbox-only hand-derived analysis; no solver/model checker, test, full source audit or formal sign-off. |

The exact B83 reviewed by all three was SHA-256 7c4d17a1253d79c098b257d7610994e937f82426be4cd824800be9a5c4a5946e, 80,129 UTF-8 bytes / 724 LF / terminal LF. Every reviewer independently reconstructed and verified B82 Appendix A as 50,477 bytes / 507 LF / terminal LF / SHA-256 e6899c5f8314e924fa2b33f27872a489dd67340ec3f6e89550aab17cb9377691.

**Integrated disposition:** B83 is a coherent, conservative Stage-A design candidate. The three roles found no P0. B84 preserves that design and clarifies three remaining proof/presentation boundaries. The H1 P1 is conditional on the actual source-owner/membership ordering contract: if the deployed system lacks the required serialization, the relevant V+1 transition remains unqualified. H2 and H3 found no new P1 textual defect in B83. All corrections below clarify obligations on existing authorities and existing identity relations; none proves that the named authority relations exist in the deployed Amai runtime.

### 12.2 The existing source-owner contract must prove one ordered V+1 transition

B83 §11.2 correctly requires the source-version owner to consume complete barrier evidence for the exact scope/incarnation and requires the membership freeze/serialization guard to remain effective at the actual linearization point that makes V+1 effective. H1 identified a remaining implementation-facing ambiguity: a guard read followed by an independent source CAS does not prove that the guard remained effective through that CAS.

The required condition is therefore:

1. The existing source-version owner remains the authority that makes the effective V → V+1 transition. A roster owner, coordinator, cache or membership status message cannot substitute for that source owner.
2. The evidence must establish an effective ordering between every in-scope membership mutation and the V+1 transition, under the exact existing authority contract and scope/incarnation.
3. It is not sufficient to read “guard active” or “barrier complete” and then independently issue a source CAS unless the existing contract proves that the mutation ordering remains serialized across the source transition. An allowed route/member mutation that linearizes after the guard read but before V+1 must either block/reopen the barrier or be incorporated, fenced and reconciled before that same ordered V+1 transition.
4. The proof may rely only on an already-existing contract that actually establishes the required order—for example, an existing serialization/transaction boundary that covers both the relevant membership predicate and source transition, or an existing transition predicate that revalidates the current membership/barrier condition as part of the actual V+1 linearization. These are acceptable descriptions of existing proof, not proposals to add a lock, transaction, CAS API or coordinator.
5. A shared database, common event timestamp, equal sequence number, cached membership snapshot, lease status, coordinator-local lock or sequential-looking log is not enough unless the existing authority contract makes that evidence authoritative and guarantees the required ordering.
6. If the deployed source owner and membership authority do not already expose such an ordering relation, do not synthesize one. Keep V+1 and shape C PENDING / UNKNOWN / HELD / NOT QUALIFIED.

**Acceptance predicate:** for the exact source scope/incarnation, prove either that all relevant membership mutations and V+1 are serialized by the same already-existing ordering contract, or that the existing source-owner transition itself revalidates the current barrier/guard as part of the V+1 linearization. A prior guard read followed by an unguarded independent source CAS fails this predicate. A late mutation must block/reopen V+1 or be incorporated and fenced before the same ordered transition. If the existing contract cannot prove this, V+1 remains PENDING / UNKNOWN and shape C remains NOT QUALIFIED.

**Minimal counterexample to exclude:** membership owner reports guard active for roster R0; an allowed registration/replacement mutation R1 linearizes immediately after that read; source owner commits V+1 from the stale R0 evidence; R1 then accepts an old-generation capability. B84 must reject that transition unless the mutation was ordered after V+1 under the existing contract or was incorporated, fenced and reconciled before V+1.

This is a conditional P1 evidence gate from H1, not a claim that the deployed runtime currently contains the defect. The actual source owner, membership mutation serialization and effective handoff relation remain OWNER_UNKNOWN.

### 12.3 Grant-accounting disposition and physical sink-attempt phase are separate facts in every derived view

B83 §11.6 correctly separates the sink/effect attempt from the upstream gross-grant disposition. H1 and H2 identify the remaining presentation risk: a correct internal accounting bucket can still mislead operators or leak lifecycle information if dashboards, alerts, support output, metrics or traces present the bucket as the physical status of the sink.

The existing model must preserve two separate semantic facts:

- **Sink/effect fact:** the authoritative outcome and phase of the exact sink attempt, scoped to its exact same-effect EID/K, request binding and route incarnation. For example, an authoritative DEFINITIVELY_NOT_COMMITTED_AND_NO_LONGER_IN_FLIGHT result means that exact sink attempt is terminal and no longer physically in flight.
- **Grant/accounting fact:** the disposition of the exact gross-grant slice under its existing grant/owner authority. If the sink has proved no effect but the grant owner has not issued the exact terminal return/release or another already-defined disposition, the slice remains UNKNOWN / HELD in the existing IN_FLIGHT_OR_UNKNOWN accounting bucket. That bucket does not mean that sink work is still physically in flight.

The presentation and disclosure rules are:

1. A sink-facing status, operator view or support statement must report the authoritative sink outcome using the existing sink semantics. A grant/accounting view may separately report unresolved gross-grant disposition using the existing accounting category.
2. When sink evidence positively says NO_COMMIT and NO_LONGER_IN_FLIGHT, never label or render the gross-grant IN_FLIGHT_OR_UNKNOWN bucket as “sink operation pending”, “sink still in flight” or an equivalent physical-effect claim.
3. Never present sink no-effect as evidence that the upstream grant was released, is unencumbered, is UNSPENT_AVAILABLE, has terminally returned, or creates reusable R credit.
4. When sink evidence is absent or not authoritative, sink phase itself remains UNKNOWN. Do not infer a terminal sink outcome from the grant bucket, or a terminal grant disposition from the sink outcome.
5. Preserve this distinction in all derived operator projections: dashboards, metrics, alerts, support bundles, export/report outputs, traces, exemplars, query history, caches and downstream recipients. A presentation may use only the existing vocabulary and facts actually proven by their respective authority.
6. Authorize the current principal/scope before inspecting a protected receipt or grant record, and independently authorize disclosure of sink outcome, allocation/beneficiary/grant details before returning them. Do not expose protected operation existence, tenant, route, key, receipt, beneficiary, component, hold or release state through response shape, status, error, timing, retries, alert names, support bundle keys, trace IDs/exemplars or stable digest labels.
7. Apply the existing O38 coalition rule to combined outputs. A coalition must not infer a protected operation or tenant by joining a sink-terminal view from one authorized surface with a still-held grant bucket from another. If the audience, recipient, share/query history or downstream sink is incomplete, keep the affected disclosure UNKNOWN / HELD under the existing OWNER_POLICY; do not invent a suppression threshold or new oracle family.

**Acceptance predicate:** each derived projection preserves the separation between (a) exact sink attempt phase/outcome and (b) exact gross-grant accounting disposition. A definitive sink NO_EFFECT result with unresolved grant release must be represented as sink terminal no-effect plus grant UNKNOWN / HELD; it must never be rendered as physical sink flight or as grant release. Any combined disclosure remains subject to existing principal/scope authorization, separate disclosure authorization and O38 coalition constraints. No new status, bucket, field, schema, API, authority or receipt is introduced.

### 12.4 D2 owner sequence O and D4 capacity coordinate C remain distinct even under one issuer or storage record

B83 §11.3 correctly separates D2 ownership decision and D4 resource/capacity state. H1, H2 and H3 explicitly require the same distinction to hold even if one existing authority issues both coordinates or stores them in one row, journal, transaction or event log.

Their meanings remain different:

- **D2 — owner decision:** OwnerDisposition and its owner-local sequence O order the relevant owner decisions only within the defined owner-authority scope/incarnation.
- **D4 — capacity/allocation state:** CapacityAllocationState and its own version/sequence C establish the relevant capacity/allocation currentness only within the defined capacity-authority scope/incarnation.

Same issuer, authority name, database, row, journal, transaction, event timestamp, numeric equality, monotonicity or adjacency does not merge these semantic domains. O cannot be substituted for C, and C cannot be substituted for O. A higher O does not prove a capacity transition; a higher C does not prove that an owner hold/disposition changed. A shared transaction may update both, but co-location or one commit identifier alone does not establish that both domain-specific predicates were satisfied.

The existing evidence requirement is:

1. Every assertion names the exact issuer/authority incarnation, scope and typed coordinate being checked.
2. Validate OwnerDisposition/O under the owner domain's own currentness and ordering semantics.
3. Validate CapacityAllocationState/C under the capacity/allocation domain's own currentness and ordering semantics.
4. Where a release/settlement transition requires both facts, the existing authority must prove an immutable relation from the exact OwnerDisposition decision to the exact CapacityAllocationState for the same allocation identity/incarnation and exact component/subamount, with currentness established in each domain at the relevant transition linearization point.
5. If the same existing transaction actually changes both domains, its evidence must establish that both independent predicates were fulfilled for that exact slice. A shared row, transaction ID, event timestamp or equal sequence numbers alone is insufficient.
6. The relation must be defined and enforced by an existing authority. Do not infer it from common storage, matching issuer name, arithmetic coincidence or record adjacency, and do not mint a substitute relation, field, sequence, identifier or API.

**Acceptance predicate:** O and C remain separate typed coordinates even when the issuer or storage is shared. Any transition requiring both must prove each coordinate's currentness and an already-existing immutable relation between the exact owner decision and capacity state for the same allocation incarnation/component/subamount. If the relation, scope, issuer, currentness or authorization is absent, stale, cross-scope or conflicting, the affected owner disposition, parent-capacity settlement, release and reusable-credit assertions remain OWNER_UNKNOWN / UNKNOWN / HELD.

**Minimal counterexamples to exclude:**
- One service emits O=73 for OwnerDisposition=BLOCKED while the capacity subsystem emits C=73 for CapacityAllocationState=ACTIVE. A generic version=73 field is used to infer that the owner hold has been cleared.
- O advances from 73 to 74 while C remains unchanged pending its own capacity transition, or C advances while O remains unchanged. An implementation treats the larger integer as proof of the other's transition.
- Both values occupy one database row/transaction; an update changes capacity but not OwnerDisposition, or vice versa, yet a shared transaction ID is treated as proof that both predicates were fulfilled.
- The same numeric O/C values belong to different authority incarnations, tenants or allocation scopes and are cross-joined by a projection or authorization helper.
- A principal authorized to read D2 is implicitly allowed to inspect or act on D4 through a helper keyed only by issuer name or sequence; shared issuer does not transfer ACL or disclosure rights.
- An authority restart/replay resets one coordinate while the other remains current; equality does not prove incarnation, predecessor/successor relation or currentness.

This is a typed interpretation and proof requirement over existing records/relations only. It adds no field, identifier, sequence, API, authority, lock or receipt family.

### 12.5 Consolidated B84 acceptance predicates

| ID | Predicate | Required existing evidence | Failure disposition |
|---|---|---|---|
| B84-A | Existing source owner proves one effective ordering between all relevant membership mutations and V+1 at the actual transition linearization | Existing source-owner/membership serialization or transition contract for exact scope/incarnation; no guard-read plus unguarded CAS gap | V+1 PENDING/UNKNOWN; shape C NOT QUALIFIED |
| B84-B | Sink phase and gross-grant disposition remain separate facts in every derived view | Exact sink-authoritative outcome plus exact grant-owner disposition; existing audience/disclosure/O38 proof for combined outputs | Preserve separate UNKNOWN/HELD facts; withhold unsafe projection |
| B84-C | D2 owner O and D4 capacity C stay distinct under common issuer/storage | Issuer/scope/incarnation and currentness of each domain plus existing immutable relation to the same exact allocation slice where both are required | Affected settlement/release/reusable-credit claim OWNER_UNKNOWN/HELD |

These predicates refine B83 §§11.2, 11.3 and 11.6 only. They do not introduce a new schema, status, queue, API, authority, receipt family, clock, threshold, lock, coordinator, ACL policy or test framework. No O32/O38 family or test case is minted. Any schedule remains PLANNED / NOT RUN until separately authorized and executed.

### 12.6 Explicit residual OWNER_UNKNOWN carried forward

B84 does not resolve or invent the following:

- actual source-version owner, exact scope/incarnation, V transition contract and proof that the existing owner consumes barrier evidence under a serialization order that covers membership mutations at the V+1 linearization point;
- complete effective membership roster, all registration/replacement/reconfiguration/reactivation/bypass writers, exact per-incarnation fence/readback/quarantine, current-generation admission and old-generation descendant drain;
- whether D2 and D4 are issued by one or different authorities in deployment; exact issuer incarnation, scopes, uniqueness, reset/restart/migration behavior, ordering and currentness semantics for O and C;
- whether an existing immutable relation links an exact OwnerDisposition to a CapacityAllocationState for the same allocation identity/incarnation/component/subamount, and whether a shared transaction actually satisfies both independent predicates;
- which principals/delegations may read or mutate each domain and whether disclosure permission is separately enforced;
- deployed attempt-to-effect mapping, same-K durability/linearizability and authoritative outcome-query/terminal-receipt contract;
- immutable exact slice to originating gross grant, ReservationBinding/AuthorityClaim/capacity permit, PhysicalAllocation/ChildCharge/ParentCharge/B79 parent-capacity allocation and separate current OwnerDisposition/CapacityAllocationState;
- exact grant-owner disposition after sink no-effect, compensation issuer/permission/identity/K/predecessor/beneficiary relation and separate re-grant authority;
- partial/component effect and receipt granularity; exact dispatch/no-dispatch phase authority;
- durable per-slice phase-entry time and documented cross-restart/transfer clock semantics;
- actual operator audiences, dashboards, metrics, alert, support, trace, export, share/query/cache and downstream recipient topology, current OWNER_POLICY and O38 W0/W1 evidence;
- uninspected Graph Core wrappers/alternate binaries/persistence/runtime/full production call paths and external ACL/currentness/disclosure authorities.

When any required relation, issuer, currentness, serialization or disclosure fact is absent, the affected operation/slice remains OWNER_UNKNOWN / UNKNOWN / HELD / NOT QUALIFIED. Silence, elapsed time, shared storage, common issuer, equal version values, transport ACK, broker PubAck, stale timestamp or local GraphStore CAS cannot fill the gap.

### 12.7 Gates, non-goals and current status

B84 is:
- an immutable design-only successor candidate, not an adopted normative contract;
- a correction overlay over exact B83 bytes; B83, B82 and B73–B81 remain unchanged;
- not a new source authority, cross-service coordinator, membership epoch, identifier, schema, API, receipt family, durable clock, lock, queue, ACL policy or third-party dependency;
- not code, SQL, schema or runtime implementation;
- not a complete repository/call-graph audit;
- not solver/model-check proof, executed O32/O38 evidence, tests, build, benchmark or VM qualification;
- not security sign-off or TaskCtl review_result acceptance.

Product and execution gates remain unchanged:
- Graph Core + Memory/WMA remains P0;
- Gate 3 remains NO-GO / NOT PASSED;
- Stage B remains NOT ACCEPTED / NOT QUALIFIED;
- POC-1 remains PRE-EXECUTION HOLD / NO TEST RUN;
- Stage C remains EXCLUDED;
- Crosswalk R2/D2 201–386 remains PARTIAL / BLOCKED / NOT READ;
- H1 #6293 and H2 #41 remain BLOCKED;
- H3 #332 remains BLOCKED / STRICT NO RESUME;
- no protected/quarantined task, file, lease or artifact was opened or changed.

The B83 review verdicts are not transferred. This exact B84 candidate requires its own H1 security/privacy, H2 resource/SRE and H3 formal/oracle exact-hash review before any design disposition. Even a future design acceptance would not authorize implementation, tests, build, solver, database, host, VM, runtime, publication or a Gate 3 pass.

---

## Appendix A — B83 immutable predecessor text (verbatim; SHA-256 7c4d17a1…a5946e)

# Graph Core / Memory-WMA R8 correction successor B83

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-22  
**Parent workline:** TaskCtl `AMAI-20261111-8091f46a` (H0 / Orin; remains IN_PROGRESS)  
**Immediate immutable predecessor:** B82, embedded verbatim in Appendix A and separately retained at its original path  
**B82 exact SHA-256:** `e6899c5f8314e924fa2b33f27872a489dd67340ec3f6e89550aab17cb9377691`  
**B82 exact length:** 50,477 UTF-8 bytes / 507 LF-terminated lines / terminal LF  
**Canonical B83 publication:** NOT PUBLISHED / not frozen; this is a managed authoring-worktree candidate only  
**Authoring path:** `architecture-renewal/102_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B83_20261222.md`

> B83 is a new immutable successor. Appendix A reproduces the complete B82 source text byte-for-byte; §11 adds only the cross-role corrections that were raised against the exact B82 hash. The original B82 file is not modified. Where §11 refines a B82 statement, the more specific B83 predicate governs this candidate; all other B82 material is inherited unchanged. Review of B82 does not transfer to B83. This file remains design-only and grants no implementation, test, solver, build, database, runtime, publication or release authority.

## 11. B83 consolidated corrections from the exact-hash B82 reviews

### 11.1 Evidence and disposition of the predecessor reviews

The following three independent permanent-role reviewers reconstructed the same seven-part B82 packet and confirmed the exact predecessor bytes:

| Reviewer | Exact message | Exact-hash disposition | Evidence boundary |
|---|---|---|---|
| H1 — security/privacy | `2270bd0e-2fed-4e7c-9d23-f05e3899119e` | `ACCEPT-WITH-CORRECTIONS`, bounded Stage-A advisory, no P0 | Mailbox-only review; not a full repository audit, security sign-off or TaskCtl result. |
| H2 — consistency/SRE | `b464b09d-0bf1-411d-ad43-80341865013d` | `ACCEPT-WITH-CORRECTIONS`, bounded Stage-A advisory, no P0 | Mailbox-only review; reviewer did not independently read the supplied resource-governor source files. |
| H3 — formal correctness | `71600323-65f6-44df-8a6e-3952d523934f` | `ACCEPT-WITH-CORRECTIONS`, bounded Stage-A advisory, no P0 | Mailbox-only formal interpretation; no solver/model checker, test, full source audit or formal sign-off. |

The reviewers' B82 hash was `e6899c5f8314e924fa2b33f27872a489dd67340ec3f6e89550aab17cb9377691`, with 50,477 UTF-8 bytes, 507 LF and terminal LF. H0 sent receipt acknowledgements to all three reviewers; H1 and H2 acknowledgements were delivered, and H3's acknowledgement was later confirmed delivered. These acknowledgements are not `TaskCtl review_result` events and do not adopt B82.

**Integrated disposition:** B82 is a coherent, conservative Stage-A design candidate, but it needs the refinements below before the next design adjudication. There was no P0 finding. All corrections below clarify obligations on existing authorities and existing identity relations. They do not prove that the named authorities or relations exist in the deployed Amai runtime.

### 11.2 Source-owner V+1 must consume the completed barrier

B82 §3 requires the effective route/sink membership to remain closed during the full `CLOSING → fence/quarantine → drain → reconcile → V+1` barrier. H1 identified a cross-authority gap: a membership authority can locally freeze or report its roster complete while the independent authority that makes source version `V+1` effective may still advance without consuming the barrier evidence.

The required condition is therefore:

1. The existing source-version owner for the exact affected scope and source incarnation is the authority that gates the effective `V → V+1` transition.
2. That source owner must validate authoritative evidence that the full applicable membership/fence/drain/reconcile barrier has closed for that exact scope and incarnation before making `V+1` effective.
3. The barrier evidence must cover the existing membership authority's complete effective roster and every in-scope writer, replacement incarnation, bypass and old-generation descendant required by B82 §3.
4. A local registry freeze, local “barrier complete” bit, R0 snapshot, old-incarnation acknowledgement, empty queue or coordinator-local lock is insufficient unless the existing source-owner contract explicitly consumes it as authoritative evidence and prevents an independent `V+1` advance.
5. If the current handoff owner already performs this conditional gate, the proof must identify that exact existing authority contract and its effective ordering. Do not invent a new cross-service API, authority, membership epoch, field or lock to fill the gap.
6. The barrier also establishes the post-transition admission boundary: a newly registered or replacement route/sink must not accept an old-generation capability after `V+1`. It must remain fenced against the old owner/generation until the existing authority's current-generation admission/fence protocol proves it safe to serve. A later registration is not allowed to bypass the closed old-generation handoff merely because the previous barrier completed.

**Acceptance predicate:** the existing source-version owner must accept complete, current barrier evidence for the precise scope and source incarnation, and the membership freeze/serialization guard must still be effective at the actual linearization point that makes `V+1` effective. A read of a previously complete roster followed by a membership mutation that linearizes before `V+1` is not sufficient: that mutation must block/reopen the barrier or be incorporated, fenced and reconciled under the same existing authority ordering before `V+1`. The source owner cannot classify the transition complete based on a snapshot whose closure ceased to hold before its linearization point. A newly admitted/replacement route must separately prove it cannot accept an old-generation capability and has passed the existing current-generation admission/fence condition. If any condition cannot be established, the source transition/route remains `PENDING / UNKNOWN / HELD`; shape C remains NOT QUALIFIED.

**Minimal counterexample to exclude:** membership owner freezes R0 and fences the known sinks; a missing fence receipt or late route R1 is not incorporated; an independent source owner commits V+1; R1 can still accept an old-F operation. B83 must classify this as an incomplete barrier, not a successful source transition.

### 11.3 Keep all authority and fence coordinates in separate typed domains

B82 §4.2 mentions authority/fence coordinates. H3 requires explicit typed separation of the following existing domains:

- **D1 — source currentness:** source authority incarnation/scope and source version `V`, issued and advanced by the existing source-version authority.
- **D2 — ownership decision:** owner-authority incarnation/scope and its authority-local owner sequence `O`, ordered only within that existing owner authority.
- **D3 — effect sink:** exact sink identity, route incarnation `I` and sink-enforced fence `F`; the fence and its acknowledgement are scoped to that exact incarnation.
- **D4 — resource/capacity:** capacity/owner authority incarnation and its own current version/sequence `C` for the exact allocation/slice.

These are not interchangeable counters. A numerical equality (for example, `V=O=F=C=12`), monotonic relationship, same integer value, timestamp proximity or matching label does not prove equivalence or cross-domain order. Each coordinate is validated by its own authority and relation. A protocol may require several of them to hold at once, but it must not combine them into one synthetic version or compare raw values from unrelated domains.

**Acceptance predicate:** every claim about currentness, owner state, source transition and sink rejection names the issuing authority, scope/incarnation and exact typed coordinate being checked. If any coordinate or issuer cannot be established, the corresponding claim remains `UNKNOWN / HELD`. B83 adds no new field or schema; this is a typed interpretation requirement on existing evidence.

### 11.4 Preserve distinct attempt identities through exact same-effect resolution

B82 §4.2 lists `OperationAttemptId`. H1 notes that the existing R1 same-sink resolution contract retains two additional attempt domains that must remain distinct wherever that contract requires them:

- `OperationAttemptId` — the operation-side attempt coordinate;
- `SubmissionAttemptId` — the submission attempt coordinate;
- `DeliveryAttemptId` — the delivery attempt coordinate.

These must not be aliased, collapsed or substituted for one another. A resolver may need to inspect multiple attempt coordinates to find the outcome of the same stable effect. An acknowledgement for one delivery attempt is not automatically terminal evidence for a different delivery attempt or a different submission attempt.

The stable same-effect `EID/K` identity remains unchanged across retries of that same effect. Attempt coordinates refine the lookup and explain the retry/transport history; they do not mint a new effect identity, create a different semantic payload or authorize a new key to escape a lost acknowledgement.

**Acceptance predicate:** the existing resolver and terminal receipt relation preserve each attempt coordinate separately and bind it to the same stable effect, sink and route incarnation. If the deployed resolver cannot prove the exact attempt-to-effect relation, the effect remains `COMMIT_UNKNOWN / HELD`; do not infer terminality from a different attempt's ACK.

### 11.5 Preserve parent-charge, capacity-allocation and owner-disposition provenance

B82's exact physical-slice relation does not by itself establish the upstream parent-capacity settlement or beneficiary liability relation. H1 requires the following existing identities and authority coordinates to remain explicitly distinct:

- `ParentChargeId`;
- `ChildChargeId`;
- `PhysicalAllocationId`;
- the B79 parent/capacity allocation identity and its incarnation;
- `OwnerDisposition`;
- `CapacityAllocationState`, including its owner sequence and capacity-version/currentness coordinates.

A canonical exact-slice binding must resolve the originating gross-grant lineage through an existing authority. That proof must cover the existing relation from the applicable `ReservationBinding` / `AuthorityClaim` / capacity permit and their issuer to the stable effect identity and original grant lineage, then to the exact physical allocation slice. This is a requirement to prove an existing relation, not to create a new binding field or authority. It must not infer that relation from equal amount, allocation label, component name, ticket, timestamp or the word “parent”. Where parent capacity or owner settlement is required, the relevant existing authority must prove its own immutable relation and currentness for that same exact slice. The evidence chain must be established edge-by-edge where applicable: exact sink terminal receipt → exact `PhysicalAllocationId` and incarnation → exact component/subamount → `ChildChargeId` → `ParentChargeId` and B79 parent/capacity allocation identity/incarnation. The relevant existing owner must separately establish current `OwnerDisposition` and `CapacityAllocationState`, including their own owner-sequence/capacity-version coordinates. This is a relation chain, not permission to infer one relation from coincident IDs or amounts.

A sink terminal receipt and an exact physical-slice join prove only the sink/effect slice that they actually identify. They do not, on their own, prove:
- parent-capacity settlement or release;
- `OwnerDisposition` or `CapacityAllocationState`;
- beneficiary liability `Q`;
- a global reusable `R` credit or a no-reuse disposition;
- physical free at another allocator boundary;
- cleanup-obligation closure.

**Acceptance predicate:** original gross-grant identity, child charge, physical allocation and owner/capacity settlement can be independently resolved through their existing authorities without substituting one relation for another. Missing or conflicting links leave the affected parent/child settlement, liability and reusable-credit assertions `OWNER_UNKNOWN / UNKNOWN / HELD`. No new mapping authority or ID is introduced.

### 11.6 Dispatch eligibility is not proof of no dispatch

B82 §5.2 makes `OUTSTANDING_CHILD_ENCUMBRANCE` conditional on positive evidence that dispatch has not begun and cannot still occur. H2 makes the remaining boundary explicit:

- A child reservation that has not yet been observed as dispatched, but is still eligible to be dispatched under the current attempt, belongs only to `IN_FLIGHT_OR_UNKNOWN`.
- “No dispatch observed yet”, a local queue snapshot, no current log row, an unexpired reservation or a caller-side pending marker is not positive proof that dispatch cannot still occur.
- `OUTSTANDING_CHILD_ENCUMBRANCE` is permitted only when the exact existing authority proves both that dispatch has not begun and that it cannot still begin under that exact attempt (for example, an authoritative pre-dispatch terminal/closure condition).
- Once dispatch may occur, has been accepted, an ACK is lost, the process crashes in the dispatch window or the phase records are incomplete/incomparable, classify the exact slice only as `IN_FLIGHT_OR_UNKNOWN`.
- Do not count that same slice simultaneously as outstanding and in-flight. Do not reclassify it as `UNSPENT_AVAILABLE` until the existing authority proves the exact no-dispatch/no-effect terminal condition and continued grant eligibility.

**Acceptance predicate:** at every crash cut, the exact subamount appears in exactly one of the five B82 gross-grant categories. If the authority cannot distinguish a still-dispatch-eligible reservation from a terminally unstarted reservation, choose `IN_FLIGHT_OR_UNKNOWN`.

For an effect that may already have reached the sink, retries retain the original stable `EID/K` and exact canonical request binding. A local timeout, lost receipt, process crash or pending local ledger row does not authorize a new `K2` while the old `K` may still commit. `COMMITTED` requires an authoritative sink-side same-`K` terminal outcome bound to the exact request digest/binding and route incarnation. `IN_PROGRESS / UNKNOWN`, a lost acknowledgement or an unresolved same-`K` query remains `IN_FLIGHT_OR_UNKNOWN`. A `DEFINITIVELY_NOT_COMMITTED_AND_NO_LONGER_IN_FLIGHT` disposition is acceptable only when the existing sink/phase authority positively proves both no commit and no remaining ability for the same attempt to commit. This resolves the sink/effect attempt only; it does not by itself settle or release the gross-grant slice. If the original dispatch began and the existing grant authority has not yet issued an exact terminal return/release or another already-defined disposition, the gross-grant allocation remains `UNKNOWN / HELD`. Because dispatch began, it cannot be counted as `OUTSTANDING_CHILD_ENCUMBRANCE`; while still encumbered it cannot be `UNSPENT_AVAILABLE`; without affirmative exact-slice return/release evidence it cannot be `TERMINALLY_RETURNED_OR_RELEASED`. The five-category model remains unchanged: in this unresolved grant-disposition interval, `IN_FLIGHT_OR_UNKNOWN` is the conservative accounting bucket, and its `UNKNOWN` component does not assert that a sink effect is still physically in flight. Only the existing grant/owner authority's positive exact-slice transition can move the slice to another applicable existing category. A producer/outbox acknowledgement, local precheck or absence of a log entry is not proof of sink terminality or grant release.

### 11.7 Compensation has its own existing effect identity and predecessor binding

B82 §5.4 separates compensation from historical committed consumption. H1 requires a more precise identity rule:

1. A permitted compensation is its own existing authorized operation/effect, with its own existing compensation effect identity and same-effect `K` for retries.
2. That identity and `K` are distinct from the original committed effect's `EID/K`; do not overwrite or reuse the original commit's terminal receipt identity to represent a refund or compensation.
3. The compensation must be predecessor-bound to the exact original committed slice and, where applicable, the same beneficiary/liability and owner policy. It must preserve the allocation/component/subamount, resource dimension/unit/amount and route/authority relations that the existing contract requires.
4. Retries of the same compensation reuse the compensation identity and resolve its own exact same-effect outcome. A lost compensation ACK is `COMMIT_UNKNOWN`, not permission to mint a new compensation identity or issue a second refund.
5. Compensation does not erase the original `COMMITTED_CONSUMPTION`, prove physical free, settle parent capacity or `OwnerDisposition`, or create global R reusable credit.

Permission to perform compensation and permission to disclose its receipt/details are separate checks. Authenticate and authorize the relevant principal, tenant/scope and compensation operation before ledger/receipt inspection; independently authorize disclosure of predecessor, beneficiary/liability and receipt details before returning them. Unauthorized, absent, cross-tenant and changed-binding outcomes must not reveal whether another tenant has the operation, key, beneficiary or receipt through response shape, status code, error text, timing, retries, alerts, support output or trace correlation. Apply the existing O38 coalition rule to combined permitted outputs; do not expose a stable cross-tenant digest or receipt label.

**Acceptance predicate:** an existing compensation authority and its distinct effect identity, predecessor binding, beneficiary/liability relation, currentness, separate operation/disclosure authorization and terminal receipt must all be evidenced. If any is absent, compensation and downstream release remain `UNKNOWN / HELD`; no compensation policy or new receipt family is invented.

### 11.8 Resource telemetry is not the grant ledger or a durable UNKNOWN clock

H2's supplemental review distinguishes three existing concepts:

- `ResourceSnapshot` is normalized environmental telemetry (CPU/memory/PSI/cgroups/accelerator/provider state and capture timestamps).
- `ResourceBudgetDecision` is an aggregate policy/admission output (for example, heavy-task or infrastructure admission and computed budget ratios).
- The `OnceLock<Instant>` monotonic time origin described in the supplied resource-governor source is process-local.

Neither snapshot nor aggregate budget decision is an authoritative per-operation gross-grant ledger, exact per-slice phase record, dispatch authority, terminal receipt or compensation/re-grant relation. They may close future admission under existing policy, but cannot move an existing slice into `COMMITTED_CONSUMPTION`, `UNSPENT_AVAILABLE` or `TERMINALLY_RETURNED_OR_RELEASED`, settle a parent/child liability, prove cleanup closure or create reusable capacity.

A process-local monotonic clock can measure an interval only within its own process/clock domain. It cannot establish a durable phase-entry time comparable across process restart, process transfer or another process. A wall-clock telemetry capture timestamp is not automatically the authoritative phase-entry timestamp or the source authority's clock.

**UNKNOWN safety-age rule:** use only the existing authority's durable phase/obligation entry time and documented clock semantics/comparability for that exact slice. If the entry time is absent, lost, incomparable after restart/handoff or not attributable to the exact phase/slice, age is `UNKNOWN`. Retry, scrape, refresh, re-read or restart never resets the phase age and never converts UNKNOWN into NO_EFFECT. Age metrics support investigation only; they do not release or settle an obligation.

**Backpressure and liveness:** unresolved UNKNOWN consumes real held capacity and can reduce future admission or strand capacity. This is a liveness cost, not permission to free the slice by elapsed time, telemetry, compensation or a local timeout. Pressure may close or reduce new admission under the existing Resource Governor/owner policy; it must not rewrite the ledger bucket or discard unresolved authoritative evidence. Reconciliation may be bounded and deduplicated against the same `EID/K`, exact slice and route; bounded-work exhaustion must stop/reject further admission or surface pressure rather than drop UNKNOWN state, evict its evidence or manufacture release. Any fairness/order for reconciliation must come from an already-authorized durable ordering source, not a process-local monotonic clock, incidental timestamp or local node revision. No new queue, scheduler, fairness authority or numeric limit is introduced.

**Acceptance predicate:** no Resource Governor telemetry, budget decision or process-local monotonic timestamp is used as proof of grant phase, exact consumption, terminal release, compensation, reusable credit or cross-restart UNKNOWN safety age. Missing authoritative phase/clock evidence stays `UNKNOWN / HELD`. No new clock service, authority, field or numeric threshold is added.

### 11.9 Consolidated acceptance predicates and exact evidence still required

The following predicates amend the B82 acceptance matrix; they do not promote design requirements into implementation proof.

| ID | B83 predicate | Required existing evidence | Failure disposition |
|---|---|---|---|
| B83-A | Source owner gates effective V+1 on completion of the full exact-scope membership/fence/drain/reconcile barrier | Existing source-owner contract and exact accepted barrier evidence for the same scope/incarnation | V+1 PENDING/UNKNOWN; shape C NOT QUALIFIED |
| B83-B | Source V, authority-local owner sequence, sink F/route incarnation, owner/capacity version/sequence remain typed and independent | Issuer, scope/incarnation and currentness evidence from each respective existing authority | Affected transition/claim UNKNOWN/HELD |
| B83-C | Operation, submission and delivery attempts remain distinct in same-effect resolution | Existing R1 resolver/receipt contract and exact same-effect/route relation | COMMIT_UNKNOWN/HELD |
| B83-D | Physical slice resolves to its exact original gross-grant lineage and separate charge/capacity/owner relations | Existing immutable allocation/charge/owner relations and their source/currentness proofs | Parent settlement, liability and reusable-credit claims UNKNOWN |
| B83-E | A still-dispatch-eligible slice is IN_FLIGHT_OR_UNKNOWN even when dispatch has not yet been observed | Exact authoritative phase evidence proving dispatch impossible before OUTSTANDING is allowed | IN_FLIGHT_OR_UNKNOWN |
| B83-F | Compensation has a distinct existing effect identity/K and exact predecessor/beneficiary/liability binding | Existing compensation issuer, identity, permission, binding and same-effect terminal receipt | Compensation/release UNKNOWN/HELD |
| B83-G | Resource telemetry and process-local monotonic clocks never substitute for exact phase/grant authority or durable UNKNOWN age | Existing authority's durable phase entry and documented clock domain/comparability | Age and affected obligation UNKNOWN/HELD |

The existing O32/O38 families are refined only by these predicates and by B82's schedules. Do not mint new case IDs, oracle families, thresholds, queue types, disclosure policy or test framework. Every schedule remains PLANNED / NOT RUN until the separate applicable authorization and execution evidence exist.

### 11.10 Prior-art cross-check — protocol facts, not Amai implementation evidence

A bounded review of current official/primary documentation supports the separation above:

- PostgreSQL transaction isolation documentation describes serializable execution as equivalence to some serial order among the transactions participating in that PostgreSQL database. It does not, by itself, enlist a remote sink or an external provider effect in the same transaction. Source: https://www.postgresql.org/docs/19/transaction-iso.html (accessed 2026-12-22).
- Apache Kafka 4.4's design documentation distinguishes committed producer/broker records, idempotent producer retry, transactions over Kafka records/consumer offsets and writes to external systems; it states that exactly-once behavior for other destination systems generally requires cooperation with those systems. A Kafka transaction does not automatically make an unrelated external side effect atomic. Source: https://kafka.apache.org/44/design/design/ (accessed 2026-12-22).
- NATS JetStream publisher acknowledgement confirms acceptance/storage by the stream; consumer delivery and consumer acknowledgement are separate lifecycle steps. A PubAck is not proof that the application committed its domain effect. Source: https://docs.nats.io/learn/jetstream/publishing and https://docs.nats.io/concepts/jetstream (accessed 2026-12-22).
- AWS Builders' Library guidance on idempotent APIs emphasizes stable caller request identity, semantic equivalence, atomic persistence of the idempotency record with the mutating outcome and careful treatment of late-arriving retries. This is relevant prior art, not a reason to adopt AWS-specific services or API patterns. Source: https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/ (accessed 2026-12-22).

**Amai disposition:** ADAPT only the protocol lessons that match the existing Amai authority model: a transaction, queue acknowledgement, provider acknowledgement, local journal entry or telemetry sample proves only the boundary that issued it. Do not promote it to a cross-system effect receipt, source-owner transition, route fence, grant settlement or reusable-credit proof without an existing authority relation that explicitly joins those domains. No external graph library, broker, storage service, cloud service or third-party runtime is added as an Amai dependency.

### 11.11 Explicit residual OWNER_UNKNOWN carried forward

B83 does not resolve or invent the following:

- source-version owner, exact source scope/incarnation and V transition contract;
- whether that source owner already consumes authoritative complete-barrier evidence before V+1;
- complete membership roster, all mutation/bypass writers, per-incarnation fence/quarantine/readback and descendant drain;
- distinct owner/authority issuers and comparable source V, owner sequence, sink F/route incarnation and capacity-version coordinates;
- deployed mapping and cardinality among OperationKey, OperationId, OperationAttemptId, SubmissionAttemptId, DeliveryAttemptId, EID/K and terminal receipt, including the sink's same-K durability/linearizability and authoritative outcome-query contract for committed, in-progress/unknown and definitively-not-committed/no-longer-in-flight results;
- immutable exact slice to originating gross-grant, ParentCharge/ChildCharge/PhysicalAllocation and B79 parent/capacity settlement;
- actual partial/component effect topology and receipt granularity;
- exact positive phase evidence proving dispatch cannot still occur;
- existing compensation permission/issuer/identity, predecessor and beneficiary/liability relation;
- existing separate re-grant authority and gross equation;
- durable authoritative phase-entry clock and its cross-restart/transfer semantics;
- audience/recipient/share/query topology and current OWNER_POLICY for O38;
- uninspected Graph Core wrappers, alternate binaries, persistence, runtime and full call paths.

When any of these are absent, the affected operation/slice remains `OWNER_UNKNOWN / UNKNOWN / HELD / NOT QUALIFIED`. Silence, time elapsed, an empty preview, a transport acknowledgement, a broker PubAck, a stale timestamp or a local GraphStore CAS cannot fill the gap.

### 11.12 Gates, non-goals and current status

B83 is:
- an immutable design-only successor candidate, not an adopted normative contract;
- a correction overlay over exact B82 bytes; B82 and B73–B81 remain unchanged;
- not a new source authority, cross-service coordinator, membership epoch, identifier, schema, API, receipt family, durable clock, lock, queue, policy or third-party dependency;
- not a code, SQL, schema or runtime implementation;
- not a complete repository/call-graph audit;
- not solver/model-check proof, executed O32/O38 evidence, tests, build, benchmark or VM qualification;
- not security sign-off or `TaskCtl review_result` acceptance.

Product and execution gates remain unchanged:
- Graph Core + Memory/WMA remains P0;
- Gate 3 remains NO-GO / NOT PASSED;
- Stage B remains NOT ACCEPTED / NOT QUALIFIED;
- POC-1 remains PRE-EXECUTION HOLD / NO TEST RUN;
- Stage C remains EXCLUDED;
- Crosswalk R2/D2 201–386 remains PARTIAL / BLOCKED / NOT READ;
- H1 #6293 and H2 #41 remain BLOCKED;
- H3 #332 remains BLOCKED / STRICT NO RESUME;
- no protected/quarantined task, file, lease or artifact was opened or changed.

The B82 review verdicts are not transferred. This exact B83 candidate requires its own H1 security/privacy, H2 resource/SRE and H3 formal/oracle exact-hash review before any design disposition. Even a future design acceptance would not authorize implementation, tests, build, solver, database, host, VM, runtime, publication or a Gate 3 pass.

---

## Appendix A — B82 immutable predecessor text (verbatim; SHA-256 e6899c5f…9377691)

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

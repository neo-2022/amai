# Graph Core / Memory-WMA R8 correction successor B81

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-21  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate predecessor:** B80, immutable and unchanged; this document is a new additive successor candidate  
**B80 exact candidate SHA-256:** 7eeed71a4aba5311685f6f2697dce1d05782547f7f0efc1bb30bcd064d644ede  
**Authoring location:** isolated managed worktree /home/art/.devspace/worktrees/agent-memory-index-6ddcacbf  
**Canonical publication:** NOT PUBLISHED / not frozen; canonical Workbench is read-only to the current session and no supported publisher has been confirmed  
**Target publication path:** architecture-renewal/100_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B81_20261221.md

> B81 clarifies three B80 issues: source-currentness must remain valid through an external effect's irreversible linearization point; gross-grant conservation must explicitly include terminal returns/releases; and operational visibility for indefinitely UNKNOWN obligations must not disclose protected singleton existence or timing. It also corrects the prior-art maturity wording. B81 adds no public schema, API, receipt family, authority, owner, queue, dependency, lock service, numeric threshold, implementation primitive or test-oracle family. All mechanisms below are conditional proof shapes using existing authorities. If no existing authority demonstrates one of the required shapes, the affected operation remains UNKNOWN / HELD / NOT QUALIFIED.

## 1. Purpose and bounded change

B81 is an additive clarification over B80. It preserves the identity, attempt, effect, sink-receipt, fencing, resource-accounting, cleanup and disclosure boundaries already established by #316–#318, R1, R4 and B73–B80.

B81 does not:
- revise or overwrite B80 or any B73–B79 predecessor;
- choose an actual Amai source-version owner, owner-sequence issuer, effect sink, route roster, currentness pin, journal or atomic transaction topology;
- create a new state, schema, public identifier, permit, receipt, API, queue, transaction coordinator, central clock, generic lock or observability authority;
- introduce a new O32/O38 case ID or oracle family;
- convert a mailbox advisory, hand-derived schedule or prior-art comparator into implementation/source evidence;
- alter Crosswalk R2/D2 lines 201–386, #331/#328/#332, protected/quarantined material or any existing TaskCtl/file-lease boundary.

The central distinction remains: a design statement that an existing authority must prove a property is not evidence that the Amai implementation currently provides it. Unknown topology, missing owner mapping, incomplete sink roster, missing fence receipt or unproven serialization must remain UNKNOWN.

## 2. Source lineage, review provenance and evidence limits

### 2.1 Immutable design inputs

B81 relies on the following immutable design line as context, not as implementation authority:

- G0 #316 — OperationKey and restore/replay identity.
- G0 #317 — stable idempotency issuer lifecycle and operation namespace.
- G0 #318 — issuer revocation linearization and single-writer / effect-sink fence.
- H2 R1 Resource/SRE proposal — reservation/action idempotency, claim/permit, attempts, EffectOperationId, sink receipt and accounting boundaries.
- R4 Owner Decision/Evidence Gate — conditional trust architecture, effect-sink terminality and prospective close/fence evidence.
- B73–B80 — Stage-A Graph Core / Memory-WMA correction history, resource conservation, cleanup, fencing, privacy and recovery.
- Existing O32/O38 schedule families and their controlling manifests.

B73–B79 and B80 remain immutable. Their previously recorded hashes and candidate-author provenance are carried forward as supplied lineage; this B81 authoring pass does not claim an independent audit of every predecessor byte sequence or historical pre-authoring check.

### 2.2 Cross-role inputs

H1 / Mira:
- B80 exact candidate review message 60b37e3b-9055-41e2-bc85-93c172fc9e79, disposition ACCEPT-WITH-CORRECTIONS, bounded Stage-A advisory, exact B80 hash 7eeed71a....
- H1 identified a P1 gross-grant equation closure gap; P2 IETF draft / etcd documentation maturity wording; and P3 provenance limitation: B73–B79 hashes and cross-role provenance remain candidate-author-reported to H1, not independently source-audited by her.
- H1 B81 observability/privacy red-team message 10417678-fe0a-4a92-a2ed-45f81b8940fe, disposition CLARIFY; hold singleton-revealing or exact-granularity broad observability until O38 paired-world evidence and OWNER_POLICY authorization exist. It requires equivalent outputs for worlds with and without a protected singleton across repeated queries and every observable sink.
- H0 ACKs: 3b7c6bd0-8cf5-4295-b7e3-848f796edf58 for B80 and 7b6e5825-bb95-44a6-9774-fb23c2a56026 for the observability cross-check. These are mailbox acknowledgements/adjudications, not TaskCtl review_result or security sign-off.

H2 / Atlas:
- B80 exact candidate review message 82c7a831-a162-4107-a961-f94397a6df50, disposition RETURN-FOR-TARGETED-CLARIFICATIONS / ADVISORY ONLY; exact candidate bytes/hash independently reconstructed by H2.
- H2 follow-up message be70ac65-7a54-4d5d-add6-c18812d7da49: bounded R2 source-version / remote effect-sink analysis and phase-specific UNKNOWN/SRE observability. It describes three alternative sufficient proof shapes, but does not claim any one exists in the deployed Amai topology.
- H0 adjudication/ACK messages a9f7be04-7214-446e-b15c-c8e932a2be14 and f360b654-26d9-4e71-8e00-3d573b7d3bdc. These accept the findings as design input only; #41 and protected resource state remain untouched.

H3 / Logos:
- H3 interim formal note fdd18f87-f037-4ecc-8a4b-4625bed7372e identifies an additional race before the old sink fence is installed: source V can advance while sink still accepts the old fence F. H0 accepts this as a bounded formal design observation.
- H3 explicitly stated that this was not a final verdict and not an exact-hash review. His exact B80 packet reconstruction remained mismatched at the last report; H0's subsequent source comparison localized the remaining packet differences to P4/P5/P6 terminators. Therefore H3 exact-hash review status for B80 is NOT COMPLETE / NOT A VERDICT.
- H3 #332 remains BLOCKED / STRICT NO RESUME. No #331/#328/#332 or protected/quarantined path was accessed.

All cross-role inputs are advisory design evidence. They are not TaskCtl review_result events, independent source audits, solver/model-check proofs, executed tests, implementation evidence, security sign-off, adoption or implementation GO. B81 itself requires fresh exact-hash review; no review transfers from B80 to B81.

## 3. R2 clarification — source currentness must hold through effect linearization

### 3.1 Independent coordinates and guarantees

Keep the following coordinates distinct:
- source identity/scope and source version/generation V;
- issuer namespace and authority incarnation/lifecycle revision;
- authority-local owner sequence within its issuer namespace and authority incarnation;
- current owner/actor/delegation/ACL revisions where applicable;
- database incarnation and database writer epoch;
- sink identity and route incarnation;
- sink fence epoch/token F;
- logical OperationKey, R1 OperationId and OperationAttemptId;
- stable EffectOperationId and sink idempotency key K;
- SubmissionAttemptId, DeliveryAttemptId and sink-issued terminal receipt.

No numeric maximum, equality or ordering across these domains is meaningful. A source version proves source currentness only at the authority and transition that checked it. An owner sequence orders owner decisions only in its own domain. A sink fence is effective only where the actual sink validates it. None substitutes for another.

R1 (same-effect terminality) and R2 (current owner/source fencing) remain logically independent:
- R1 requires exact same-effect key K, exact request binding, deduplication and a durable/authoritative terminal result for the exact sink/route incarnation and attempt.
- R2 requires the current source/owner/fence facts to be validated at the irreversible effect boundary, or requires a complete close/fence/quarantine/drain/reconcile barrier that prevents the old attempt from committing.

A source CAS or conditional transition at time t0 does not by itself prove that V remains current at a later remote sink effect at t1. If V can advance between those points while the old sink fence F is still accepted, a stale attempt may commit even though its earlier source check succeeded. Do not describe a source precheck, request-admission check or prior CAS as a lasting pin unless an existing authority contract explicitly gives it that property.

### 3.2 Sufficient proof shape A — one actual atomic authority

One authority may close source-currentness and remote-effect ordering together only if the exact currentness state and the actual irreversible effect share one real atomic commit/linearization boundary.

Within that same actual transaction or already-proved same-authority crash-safe journal, the authority must:
1. compare the current source identity/scope and expected source version V against the immutable operation binding;
2. compare any applicable owner sequence only in its own issuer/authority-incarnation domain;
3. validate the current owner/issuer and sink-route fence F at the effect linearization point;
4. bind the stable EffectOperationId and sink key K to the exact canonical request/payload digest, resource dimension/unit/amount and route incarnation;
5. consume the exact existing permit/claim, perform the irreversible effect E(K), and persist the durable terminal result/receipt atomically or within the same proved journal.

The source update/CAS and E(K) must serialize in that same authority:
- If A's effect transaction linearizes first, E(K) and its receipt commit under V/F before B's source advance. B must reconcile that exact committed effect; it cannot retroactively classify it as NO_EFFECT, erase the receipt or reclaim consumed credit.
- If B's V→V+1/current-owner transition linearizes first, A's effect transaction observes the new current source/fence state and rejects before E(K).

This shape can satisfy R1 and R2 together only if same-K deduplication, exact binding, E(K), terminal receipt, current V and current F really are participants in that single atomic authority. A local database transaction followed by an outbox/remote call is not this shape. A durable local ACK preceding remote sink commit is not this shape. Actual topology, journal participants and transaction boundaries remain UNKNOWN until source/owner evidence proves them.

### 3.3 Sufficient proof shape B — an existing durable source pin / serialization

If source authority and effect sink are separate, an existing authority mechanism may be sufficient only if it durably prevents source-version/ownership advancement from overtaking the exact in-flight effect.

The already-existing pin/claim/serialization, if one is defined by the owner contract, must bind the exact:
- source authority incarnation and scope;
- expected source version V;
- applicable owner sequence and current owner/issuer incarnation;
- sink/route incarnation and sink fence F;
- operation/attempt and stable EffectOperationId/K;
- request/payload binding.

While the pin is active, the source authority must be unable to make V+1 or a conflicting owner transfer effective until:
- the exact same-effect sink result is terminally resolved; or
- the complete existing close/fence/drain/reconcile protocol proves the old attempt can no longer commit.

The guarantee must survive process restart and lost acknowledgements. A lease TTL or wall-clock expiry alone is not protection. If the existing pin is lease-based, the sink must reject a stale monotonic fence after transfer, and source advancement cannot infer that time expiry means effect terminality. A signed permit or token is insufficient unless its existing contract guarantees current source-version applicability through its use and the actual sink validates it at E(K).

B81 does not create, name, or assume a source-pin API, token, schema, receipt or authority. The issuer, semantics, non-expiry, sink enforcement, recovery and release conditions are OWNER_UNKNOWN until the existing contract demonstrates them.

### 3.4 Sufficient proof shape C — fence every sink before source/owner advancement

A source owner may instead rely on the already-existing close/fence/quarantine/drain/reconcile protocol, but the protocol must order the source-version/ownership advance itself behind the complete sink barrier.

Required order, where the existing authority supports it:
1. Enter CLOSING for the affected source/scope so no new old-generation effect permits are admitted.
2. Pin the complete existing set of effect sinks, routes, replicas, partitions, consumers and bypass/replay paths relevant to the affected operation/scope.
3. Install/enforce the new monotonic fence at every required irreversible sink boundary; unreachable or retired sinks must be durably quarantined under the existing authority or remain a blocker.
4. Drain all old-generation in-flight requests and descendants; a queued, accepted or possibly-dispatched operation remains in scope until terminal.
5. Reconcile every exact old EffectOperationId/K at its exact sink/route to COMMITTED or DEFINITIVELY_NOT_COMMITTED_AND_NO_LONGER_IN_FLIGHT. An unresolved COMMIT_UNKNOWN keeps the affected operation/amount held.
6. Only after the barrier is complete may the existing source/owner authority make V+1 or the new ownership generation effective.

This is stronger than “issue a new sink fence eventually.” It specifically forbids making V+1 effective while an old sink route can still accept an effect under F. If source V advances first and sink fencing happens later, the stale window remains open.

The barrier must account for every relevant sink and descendant route, not only the primary producer or visible queue. Queue-empty, process-offline telemetry, expired lease, old-holder absence, timeout, missing ACK or a registry row marked REVOKED are not proofs of sink fencing or drain. Missing sink/route/replica/consumer roster, fence receipt, accepted/drained watermark or exact terminal receipt leaves the transition PENDING/UNKNOWN.

### 3.5 Insufficient evidence / mandatory hold

The following do not close R2:
- source CAS at t0 followed by an unfenced remote call;
- reading V immediately before dispatch without serializing source advance against effect commit;
- local authorization or current-owner precheck followed by an unfenced sink operation;
- an outbox/inbox record, producer ACK, transport ACK or source-side journal that does not contain the irreversible remote effect and its terminal receipt;
- a lease or TTL expiry without sink-side stale-token rejection;
- installing B's fence after V+1 has already become effective while A could still commit;
- treating B's later fence or source update as retroactive repair of an effect that already linearized.

If no existing authority demonstrates one of §§3.2–3.4 for the real source/sink topology, the affected effect remains UNKNOWN / HELD / NOT QUALIFIED. Do not create K2, a new EffectOperationId, refund, compensation, capacity release, successor credit or a replacement reservation to recover liveness. After dispatch may have occurred, R1 same-K terminality remains separately necessary even if R2 fencing is sound.

### 3.6 Existing O32 subinterleaving — source advance before sink fence

Refine only the existing O32 stale-writer-after-handoff schedule family. Do not create a new case ID or oracle family.

Bind exact A identity: source authority incarnation/scope/V, applicable owner sequence, owner/issuer identity, sink route incarnation/F, OperationAttemptId, EffectOperationId/K and request digest.

Interleaving:
1. A validates or conditionally transitions against source V at t0 and pauses immediately before remote E(K).
2. Source authority advances V→V+1 or initiates a new owner generation.
3. The old sink fence F has not yet been installed/enforced at every required sink.
4. A resumes while the remote sink may still accept F and attempts E(K).
5. B's fence/drain/reconcile process continues or reports a partial result.

Expected safe outcomes:
- For shape A, A's effect and B's source transition are ordered by the same actual atomic authority: either A committed first under V/F with exact receipt and B reconciles it, or B's advance won and A is rejected.
- For shape B, the existing durable pin prevents V/ownership advance until the exact effect is terminal or safely drained; a stale pin cannot be released by TTL.
- For shape C, V+1 is not effective until all relevant sinks are fenced/quarantined and every old in-flight effect is reconciled; if B's fence wins, A is rejected.

Negative controls:
- remove the actual sink-side fence/currentness check;
- permit V+1 to become effective before sink fence installation;
- replace the exact sink receipt with a transport ACK, empty queue or offline telemetry;
- omit one route/replica/callback/bypass sink;
- lose the terminal receipt after a possible effect commit.

If any unsafe trace remains possible and no existing owner authority serializes it, outcome is UNKNOWN/HELD/NOT QUALIFIED. This is a refinement of the existing O32 stale-writer family, PLANNED/NOT RUN.

## 4. Corrected gross-grant conservation — include terminal returns/releases

B80 §7.3 correctly separated four disjoint active credit slices but placed explicit terminal returns/releases outside the stated equation while still describing the equation as the grant conservation identity. That leaves gross accounting open whenever the existing owner authority can return/release a granted subamount.

For each exact gross grant and its own immutable lineage, use the following analytical conservation equation:

GROSS_GRANTED =
    COMMITTED_CONSUMPTION
  + OUTSTANDING_CHILD_ENCUMBRANCE
  + UNSPENT_AVAILABLE
  + IN_FLIGHT_OR_UNKNOWN
  + TERMINALLY_RETURNED_OR_RELEASED

The five terms are mutually exclusive, exhaustive for the exact gross grant, and expressed in the same resource dimension, unit/quantum, allocation incarnation, physical component/subamount and grant lineage. Where there are multiple grants, apply the identity per grant/lineage or sum only compatible, separately proven grants; do not net unrelated parent residuals or unlike dimensions.

Definitions:
- COMMITTED_CONSUMPTION: already irreversible successor/child consumption charged exactly once against the original grant lineage.
- OUTSTANDING_CHILD_ENCUMBRANCE: reserved/allocated child exposure whose terminal disposition is not yet established.
- UNSPENT_AVAILABLE: only the exact residual positively evidenced as not consumed, not encumbered and still eligible under the existing grant authority.
- IN_FLIGHT_OR_UNKNOWN: possible dispatch/commit histories or incomplete reconciliation whose exact outcome remains unresolved.
- TERMINALLY_RETURNED_OR_RELEASED: exact subamount with an affirmative terminal return/release disposition from the existing authority, bound to the same grant and lineage. It is no longer an active slice, but remains part of the gross amount's conservation total.

A returned/released subamount:
- is not UNSPENT_AVAILABLE merely because it is no longer outstanding;
- is not automatically global R reusable-admission credit;
- cannot be re-added to active available credit without a separate positive decision from the existing authority bound to the exact lineage;
- cannot be silently netted out of GROSS_GRANTED or counted twice;
- cannot be inferred from age, timeout, missing ACK, stale local data, physical free alone or absence of a receipt.

Keep this equation separate from:
- R1 ParentCharge/ChildCharge accounting by dimension/boundary;
- B79 A_held / R_unavailable admission accounting;
- A_terminal_settled_nonreusable;
- physical residency / R_phys / RSS/PSS;
- OwnerDisposition / parent-capacity settlement;
- Q beneficiary liability/attribution;
- provider permit consumption and sink terminal receipts.

In particular, B81 does not infer that TERMINALLY_RETURNED_OR_RELEASED equals B79 A_terminal_settled_nonreusable or that either creates an R reusable grant. Any mapping between those existing owner-defined dispositions is UNKNOWN until the relevant authority proves the exact relation. B79's rule remains: a terminal non-reusable amount can stay in R_unavailable with zero resident bytes; missing reusable-credit evidence alone is not an affirmative terminal no-reuse decision.

If the actual OWNER_POLICY/authority contract makes terminal return/release impossible for this grant class, that impossibility must be proven by the existing contract. Until then, hold use of an equation omitting the terminal-return slice as an incomplete gross-conservation claim.

## 5. UNKNOWN observability — operational need with O38 privacy boundary

### 5.1 Three distinct evidence/retention classes

Carry forward B79 §5 without collapsing:
1. Operational metrics/aggregates: derived measurements governed by existing audience, scope, sampling, retention and disclosure policy.
2. Raw audit/forensic evidence: exact operation/incarnation/component/receipt and beneficiary/owner mapping held under least privilege, integrity protection and audited access.
3. Durable cleanup-responsibility obligation: the obligation for one exact resource operation, closed only by matching authoritative physical-free/settlement/terminal evidence, never by ordinary metric/log TTL.

A metric is not a terminal receipt, effect proof, owner decision, cleanup obligation or source of truth. Expiring a metric does not close an obligation; retaining an obligation does not require exporting its raw identifiers to dashboards.

### 5.2 Operational need and phase/age provenance

The operational need is valid: a safety hold may remain UNKNOWN indefinitely, and an authorized operator needs to distinguish an intentional hold from a neglected reconciliation/cleanup obligation. This does not justify exposing exact per-operation or singleton-revealing data.

At existing observability boundaries, the minimum operational measurements to evaluate under existing policy are:
- coarse phase-level UNKNOWN/held health;
- an age distribution or coarse age bucket, with an explicit authoritative age origin and time-source provenance;
- oldest pending same-effect/sink reconciliation or cleanup-obligation age only for an audience and cohort already authorized to see it;
- held amount only within an existing authorized scope and exact compatible dimension/unit, and only where demonstrably non-isolating;
- reconciliation/cleanup progress and backpressure health at a coarseness that passes the observer model.

Use only an existing authoritative timestamp for the relevant phase/obligation. Its age origin, clock authority, time semantics and restart comparability must be source-proven. Retries, polling, repeated scrape, cache refresh, handoff and a new process do not reset the original safety age. Do not derive safety age from log-ingestion time, scrape time, last-seen telemetry, another service clock or a process-monotonic clock across restart. If the authoritative timestamp or comparability is absent, age is UNKNOWN.

### 5.3 Default projection and audience restrictions

For a broad/shared/multi-tenant audience, the default is no exact per-tenant, per-project, per-sink, per-route, per-component or per-operation visibility. In particular, do not expose by default:
- exact per-scope counts, held amounts or queue/retry deltas;
- exact oldest timestamps, top-1 records or per-sink oldest reconciliation;
- exact p95/p99/maximum age for small, filterable or isolatable cohorts;
- high-cardinality labels, raw IDs, stable hashes, truncated IDs or reusable pseudonyms;
- cross-scope or cross-sink join keys, operation/effect/attempt/receipt/ticket/allocation/route/issuer labels;
- per-obligation or singleton-triggered alert bodies, links, recipient changes or notification timing;
- a public “suppressed” marker or response distinction revealing that the hidden operation exists.

An existing OWNER_POLICY may authorize a narrower operator/investigator audience to see more detailed information within an already-defined scope. The role, audience, tenant/project scope and exact authority for seeing presence, phase, age, amount, sink progress and raw evidence remain OWNER_UNKNOWN until evidenced. B81 does not create a new operator role, audience or disclosure permission.

Even a coarse or globally labelled aggregate is not automatically safe. A singleton may be isolated by rare dimension/unit, amount, overlapping scopes, nested filters, adjacent time windows, repeated queries, known external actions or joins with another metric. p95/p99 are not privacy controls; with one item, oldest, max and all quantiles may reveal that item's age. Hashing or removing names is not anonymization if the value remains correlatable.

### 5.4 O38 paired-world observer equivalence across complete histories

For an observer not authorized to learn a protected obligation's existence/details, compare two complete histories:
- W0: no protected obligation;
- W1: identical except for one protected tenant/operation obligation.

Across the entire query history and every observable sink available to that observer, outputs must be indistinguishable. Surfaces include API status/body/headers/shape/error/Retry-After/timing; cache hit/miss and refresh cadence; dashboard and drill-down; logs, metrics, traces and exemplars; alert labels/annotations/notification recipients and delivery timing; admin/debug/support views; export/backup/crash/spool paths and downstream recipients.

A “suppressed”, “withheld”, null, missing-series, empty-vs-non-empty, stale-cache or timing difference is itself an observable output. Do not expose a suppression marker if it distinguishes W1 from W0. If the query family could isolate a singleton, return the same policy-defined unavailable/UNKNOWN response for both worlds to that audience. Apply suppression to the whole derivable family and all sinks, not only one dashboard or API body.

If the actual observability sink/recipient roster, query/filter capabilities, repeated-query history, cache behavior, audience authorization or owner policy is incomplete, non-isolation is not established: withhold the affected projection and retain UNKNOWN. A global fallback is not presumed safe.

### 5.5 Alerts, backpressure and no-release rule

Alerts/escalations are permitted only through an existing OWNER_POLICY and already-authorized recipients. B81 selects no numeric threshold, cohort floor, retention horizon, escalation time, alert cadence, privacy budget or suppression rule. The fact and timing of an alert must itself pass O38 paired-world equivalence; otherwise no alert is emitted to that audience.

Backpressure may limit future admissions only. Per-scope 429/409/error-shape changes, rejection counts, retry cadence, queue-depth deltas or admission slowdown can themselves disclose an existing hold and remain subject to O38. Do not leak protected state through the admission path.

Age, metric, alert, high-watermark, lease expiry, missing ACK or resource pressure is never a terminal transition. None can turn UNKNOWN into NO_EFFECT, release a claim, complete cleanup, refund/compensate, return physical capacity or reclassify credit. Existing obligations remain durable; when evidence is unavailable or metrics are suppressed, the safety hold remains. A failed or privacy-suppressed metric must not weaken R1/R2 or cleanup safety.

### 5.6 O32/O38 schedule refinements only

Within existing O38 paired-world/differencing schedules, add:
- exact protected operation absent vs present, with repeated overlapping scope/window filters;
- low-cohort/rare dimension and unique-amount isolation;
- oldest-age/top-1/quantile revealing a singleton;
- alert emission timing/recipient/label as an existence channel;
- backpressure/retry/429/409/queue-depth differences;
- API-safe projection joined with an isolating trace, dashboard, support bundle, export, backup or downstream recipient;
- suppression marker / zero vs withheld / cache refresh timing distinguishing W0 and W1.

Within existing O32 retention/cleanup schedules, preserve:
- metrics expiry does not remove a cleanup obligation;
- retry/poll/restart does not reset authoritative phase age;
- missing/incomparable age origin remains UNKNOWN;
- age-based alerting/backpressure never releases or compensates the obligation.

No new O32/O38 case IDs, schema, test-oracle families or numeric thresholds are created. All are PLANNED/NOT RUN.

## 6. Prior-art wording and maturity corrections

Comparators only; no dependency or implementation choice is selected.

### 6.1 IETF Idempotency-Key draft-09

The cited document is draft-ietf-httpapi-idempotency-key-header-09, an active Internet-Draft dated 21 November 2026 with intended Standards Track status and expiry on 25 May 2027; it is not an RFC. Section 2.2 says the idempotency key MUST be unique and MUST NOT be reused with another request having a different payload; the resource MAY define its uniqueness semantics. Section 2.5.2 says resources SHOULD document their idempotency behavior, including any expiry policy, and the resource is responsible for key lifecycle.

This is comparator guidance for stable key + binding + resource-owned lifecycle/expiry; it does not define Amai's distinct reservation/action and external-effect idempotency scopes, prove an Amai sink or set an Amai retention horizon.

Reference: https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/09/

### 6.2 etcd documentation maturity

The etcd v3.8 “why” explanation is explicitly documentation version v3.8-DRAFT; it must be labelled as draft if cited. Prefer stable etcd v3.7 documentation for stable API/versioning/lease/revision descriptions. The comparator lesson remains: lease TTL is physical time and does not alone prevent an old holder from acting; the protected resource must validate its own current version/fence at the mutation boundary. etcd's own revision validation protects operations in its own keyspace; it does not automatically fence an unrelated external sink.

References:
- Stable v3.7 API guarantees: https://etcd.io/docs/v3.7/learning/api_guarantees/
- Stable v3.7 API/transaction and lease semantics: https://etcd.io/docs/v3.7/learning/api/
- Stable versioning page: https://etcd.io/docs/v3.7/op-guide/versioning/
- Supplemental v3.8-DRAFT “why” explanation, if retained: https://etcd.io/docs/v3.8/learning/why/

No etcd service, distributed-lock library, PostgreSQL primitive, broker or other third-party runtime is selected by this comparison.

## 7. Updated acceptance matrix

| # | B81 acceptance predicate | Design classification at this cut |
|---:|---|---|
| 1 | Source version V remains current through the irreversible effect, not merely through a precheck/CAS at t0 | Requirement explicit in #318/R1/B79 intent; sufficient proof shape depends on actual topology and existing authority. Atomic co-location, existing durable pin or full close/fence/drain/reconcile are conditional alternatives, not selected mechanisms. Actual path remains OWNER_UNKNOWN. |
| 2 | For split source/sink authorities, V+1 cannot become effective while an old route can still commit under F | H3/H2 counterexample accepted; exact source-advance gate, sink roster, pin semantics, fence install/readback and bypass/replica coverage remain OWNER_UNKNOWN. Otherwise UNKNOWN/HELD/NOT QUALIFIED. |
| 3 | Stable EffectOperationId/K, exact request binding, same-route terminality and current sink fence remain independent R1/R2 requirements | Existing design requirement explicit; actual sink implementation, same-K resolver, receipt/journal and currentness proof remain UNKNOWN. |
| 4 | Gross grant conservation includes COMMITTED, OUTSTANDING, UNSPENT, IN_FLIGHT/UNKNOWN and TERMINALLY_RETURNED/RELEASED as disjoint slices | Analytical invariant explicit here; mappings to existing provider/R/owner records and actual terminal-return availability remain OWNER_UNKNOWN. No new public state/schema implied. |
| 5 | Returned/released value does not silently re-enter UNSPENT or imply global R reusable admission credit | B79 non-substitution carries forward; exact existing authority mapping and any permitted regrant policy remain UNKNOWN. |
| 6 | Operational UNKNOWN metrics preserve exact obligations but expose only existing authorized, demonstrably non-isolating projections | B79/H1 O38 requirements explicit; actual operator audiences, sink/recipient roster, query history, age clock source and OWNER_POLICY remain UNKNOWN. Default broad exposure is held. |
| 7 | Age/alert/backpressure cannot establish terminality or release a held effect/resource/cleanup obligation | B76/B79/R1 explicit; operational values/thresholds/escalation policies remain OWNER_POLICY/UNKNOWN. |
| 8 | O38 equivalence covers repeated queries, differencing, caches, timing, alerts, backpressure and all joined sinks | Requirement explicit; actual roster/history/output family and execution evidence remain UNKNOWN. |
| 9 | IETF/etcd maturity is represented accurately and comparators are not selected dependencies | Source wording corrected; no dependency selected. |

An “explicit” design predicate is not implementation evidence. No classification implies that an authority, sink, source pin, metric audience, policy, test or proof exists in the runtime. Missing mandatory evidence stays UNKNOWN.

## 8. Explicit UNKNOWN / unresolved owner evidence

The following remain UNKNOWN / OWNER_UNKNOWN until exact existing contracts, source and authority evidence prove them:
- actual source-version owner, source scope/incarnation and V transition semantics;
- whether any current source CAS or conditional transition is serialized with the actual irreversible sink effect;
- whether an existing durable source pin/claim exists, its exact authority, owner, scope, restart durability, expiration/release, sink enforcement and relation to EffectOperationId/K;
- whether all sink/route/replica/consumer/bypass paths enforce a current F and source V at effect linearization;
- whether the existing close/fence/drain/reconcile authority can prevent V+1 from becoming effective until all old effects are terminal;
- exact OperationKey↔R1 OperationId and command→EffectOperationId cardinality/minting authority;
- reservation/action idempotency identity versus sink K mapping in ProviderCapacityPermitV1/resolver;
- AuthorityClaimV1/ProviderCapacityPermitV1 to exact sink receipt and R8 AllocationId/incarnation/R_ticket/component mapping;
- exact current source/owner sequence issuers and conditional transition implementation;
- gross-grant terminal return/release availability, issuer, evidence and mapping to existing R global reusable/no-reuse disposition;
- whether any return/release can be partially reversed or regranted; no policy assumed;
- all real operator audiences, scope authorization, metrics/alert/notification/export/support/backup sinks and recipient roster;
- authoritative timestamps, age origins, clock source/comparability and retry semantics for each phase/cleanup obligation;
- repeated-query/filter/cache history, low-cohort membership and non-isolation evidence;
- OWNER_POLICY for aggregation/coarsening, retention, numeric age/escalation thresholds, alert recipients/cadence and backpressure;
- any proof that operational metrics and alerts are observer-equivalent in W0/W1 across full histories.

No missing evidence is permission to infer a value, invent an authority or make an effect eligible. Conservative hold is the required disposition.

## 9. Non-goals, gates and acceptance boundary

B81:
- is design-only and not a production implementation or source audit;
- does not adopt a source pin, new token, distributed lock, new transaction coordinator, new API/schema/receipt or new observability role;
- does not claim that the current Graph Core runtime or any actual sink implements R1/R2;
- does not close Gate 3, Stage B, POC-1 or any TaskCtl custody blocker;
- does not modify #316–#318, R1, R4, B73–B80 or protected/quarantined artifacts;
- does not claim executed O32/O38 tests, solver/model checking, formal proof, benchmark or runtime evidence.

At this cut:
- Graph Core + Memory/WMA remains P0;
- Gate 3 remains NO-GO / NOT PASSED;
- Stage B implementation remains NOT STARTED / NOT ACCEPTED / NOT QUALIFIED;
- POC-1 remains PRE-EXECUTION HOLD / NO TEST RUN;
- Stage C remains excluded;
- Crosswalk R2/D2 201–386 remains PARTIAL / BLOCKED / NOT READ;
- H1 #6293, H2 #41 and H3 #332 retain their existing blocked TaskCtl statuses and epochs;
- H3 #332 remains STRICT NO RESUME.

B81 is only an additive candidate. It can be considered for design acceptance after exact canonical publication/readback and independent H1 security/privacy, H2 resource/SRE and H3 formal/oracle reviews of the same final bytes. Any further edit creates another immutable successor and invalidates reviews of the previous hash. Even after design review, implementation requires separate applicable gates and controlled execution evidence. No design review alone closes Gate 3 or Stage B.

# Amai Graph Core + Memory/WMA — Integrated Successor R5 (Draft)

**Artifact:** AMAI-GRAPH-MEMORY-WMA-R5-INTEGRATED-SUCCESSOR-DRAFT  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Architect:** H0 — sole chief architect Amai  
**Created:** 2026-11-25  
**Status:** IMMUTABLE DRAFT FOR INDEPENDENT REVIEW — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN  
**Implementation / test / proof / model-check / build / benchmark / runtime authority:** NOT GRANTED  
**Gate 3:** NOT PASSED  
**Stage B:** NO-GO / NOT STARTED  
**Target:** NOT QUALIFIED  
**Stage C:** EXCLUDED

---

## 1. Purpose and successor rule

This artifact integrates the exact-hash H1 security/privacy, H2 resource/SRE and H3 formal-correctness R5 amendment proposals, the H1 cross-review of H2 R5, and the two companion Graph Core/WMA pre-audits into one reviewable successor overlay.

R5 is an additive overlay on the frozen R4 base reference in §2. It does not rewrite, replace, or retrospectively modify R4, any H1/H2/H3 review, any pre-audit, or any TaskCtl handoff. The full source proposals and cross-review are preserved as byte-for-byte appendices after the normative core. Their original severities and statuses remain independent ledgers; no combined severity total is computed because findings overlap across reviews.

The R4 base body is not copied into this file. The frozen base is referenced by exact identity and hash only. R5 clauses below apply only to named subjects and do not silently alter unrelated R4 behavior. Where this overlay is silent, the pinned R4 base remains the reference. Where R5 adds a stricter safety guard, the stricter guard governs that named path. No unresolved conflict may be resolved by permissive inference.

This is a design/evidence overlay, not proof of implementation conformance. A normative clause, owner receipt, document review, or clean report fingerprint does not by itself prove deployment, runtime behavior, owner approval, or a passed gate.

## 2. Exact source register and custody

### 2.1 Frozen R4 base pointer

- Path: /home/art/amai-workbench/architecture-renewal/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_DRAFT_20261123.md
- SHA-256: b8819a95103d4c9c2c18bf988339080f074c2fc240b9c0bd8bbf147e30251976
- 804 physical lines; 80,684 bytes; regular file; mode 0600; device 66306; inode 113119117; nlink 1.
- Custody in this synthesis: exact path/metadata/hash verified under an official READ lease; body not copied or rewritten.

### 2.2 Sole R5 proposal inputs

| Role / artifact | Exact path | SHA-256 | Lines | Bytes | Role-local disposition |
|---|---|---|---:|---:|---|
| H1 security/privacy proposal | architecture-renewal/h1/85_R5_SECURITY_PRIVACY_AMENDMENT_PROPOSAL_H1_20261124.md | 4a604455783b2a628115424512bbb57cdb3cfd7c520dc848bc4222c412baf750 | 870 | 69,575 | P0=0/P1=6/P2=4/P3=0; all OPEN; MODIFY/WITHHOLD |
| H2 resource/SRE proposal | architecture-renewal/h2/85_R5_RESOURCE_SRE_AMENDMENT_PROPOSAL_H2_20261124.md | c2b2cf17f2078437ab53cf26639f53cbd221c5477c3ddb1777a2d5536fef29a0 | 915 | 99,175 | P0=0/P1=4/P2=5/P3=1; all OPEN; MODIFY/WITHHOLD |
| H3 formal proposal | architecture-renewal/h3/85_R5_FORMAL_AMENDMENT_PROPOSAL_H3_20261124.md | e8de906088610fe0d957a0e44c1378998c824444133cfe4a870e295ec5d6f9d6 | 1,035 | 77,521 | P0=0/P1=6/P2=5/P3=0; F01–F11 OPEN; MODIFY/WITHHOLD |

### 2.3 Exact cross-review and companion pre-audits

| Artifact | Exact path | SHA-256 | Lines | Bytes | Preserved result |
|---|---|---|---:|---:|---|
| H1 security cross-review of H2 R5 | architecture-renewal/h1/86_R5_H2_RESOURCE_SRE_SECURITY_PRIVACY_CROSS_REVIEW_H1_20261124.md | 790412a929b3d6887b2a8dc9a529c943722e0b2f534db2c92a72e2e1ba3d122a | 382 | 34,797 | H1-local P0=0/P1=2/P2=2/P3=0; documentary clarifications; no runtime defect reproduced |
| H1 DOD R2 + WMA R8 pre-audit | architecture-renewal/h1/GRAPH_CORE_DOD_R2_WMA_R8_SECURITY_PRIVACY_PREAUDIT_20261123.md | db9e81452c0d9c8907648e26907ea7c6da7ffb82e4ee01662688963951389ebf | 282 | 34,447 | HIST-EG-P0 carried OPEN, not freshly reproduced; 13 inherited P1 and 10 inherited P2 OPEN; three documentary P2 clarifications |
| H2 X1/X2 R8 + Report R3 pre-audit, corrected anchors | architecture-renewal/h2/GRAPH_CORE_X1_X2_R8_REPORT_R3_RESOURCE_SRE_PREADIT_20261123.md | 7af7f8b59e81f20ecba749270f0800557e8dbd07cefa4be1416614bd071803b1 | 271 | 32,754 | P0=0/P1=2/P2=3/P3=0; exact source anchors corrected; A1–A12 DESIGN ONLY / NOT RUN |

### 2.4 Owner decision / evidence docket

- Path: /home/art/amai-workbench/notes/GRAPH_CORE_MEMORY_WMA_R4_OWNER_DECISION_EVIDENCE_GATE_20261123.md
- SHA-256 at R5 synthesis PRE: 7b16ab583ff4ba839fb422783c81bbfabf3744674c09fb2141b03ae6022c0336
- 182 physical lines; 33,266 bytes; regular/0600; inode 112460429; device 66306.
- OD-R4-01 through OD-R4-16 remain open pending actual owner appointment, authority identity, scope, and evidence. The docket is a mutable owner-controlled register and is referenced, not copied into the normative body.

All proposal/review inputs were read or independently pinned under official exact-path leases. Their PRE/POST hashes and metadata matched; leases were released and exact-path ZERO_LOCK was confirmed. The H2 R5 proposal and H2 companion pre-audit are preserved at their stated exact hashes. The H2 pre-audit provenance caveat remains: it is a pre-existing same-H2-role/account artifact; originating chat/session UNKNOWN; the current H2 connection changed only its five Anchors lines.

### 2.5 Scope exclusions

No Crosswalk R2 D2 physical lines 201–386, and no derivatives of that blocked range, were read or used. No Chat2Agent source/runtime, external library, source code, schema, DDL, SQL, database, test, fixture, proof runner, model checker, build, benchmark, runtime, host, VM, network, restore, deployment, service, or indexing artifact was used in this synthesis. No numeric owner limit, resource unit, clock, physical boundary, SLO, scheduler weight, fairness bound, or privacy budget is invented here.

## 3. Integrated authority, evidence, and status rules

### 3.1 Canonical authority and project identity

1. PostgreSQL remains canonical for persisted MemoryItem, MemoryCard, relation, task, evidence and provenance state. Qdrant remains candidate-generation only. SoA, CSR, delta overlays, adjacency caches, graph generations and WMA are derived or transient.
2. ExecCtl remains the sole task/control/lease/restore authority. A graph edge, model score, vector hit, projection, resource permit or fairness position cannot create task ownership, lease state, evidence authority, tenant membership or data permission.
3. Project-role identity, account principal, conversation session, object identity and receipt identity are different domains. Use the canonical authenticated subject/account principal at the trust boundary. Session identifiers are execution telemetry only, never authority, task owner, file owner, or ACK principal.
4. Every role-scoped permit, receipt, capability, fence, intent, ticket, allocation and protected-use record must bind to one non-portable canonical security context as defined in §4.1. A bare operation ID, attempt ID, hash, authority incarnation, or resource grant is insufficient to establish tenant isolation.

### 3.2 Evidence maturity and no inferred success

The following evidence classes are distinct: CONTRACT, OWNER EVIDENCE, INDEPENDENT VERIFICATION, EXECUTION EVIDENCE, and UNKNOWN. A contract cannot prove implementation. Owner evidence cannot prove its own completeness merely by assertion. An independent verifier must reconstruct the predicate from authoritative evidence. DESIGN_ONLY, IMPLEMENTED, EXECUTED and VERIFIED remain separate states.

Timeout, absent response, process exit, dequeue, transport ACK, broker ACK, pointer replacement, lease expiry, heartbeat loss, cancellation request or an author summary is not a generic proof of completion, no-send, release, drain, authorization, deletion or serving safety.

### 3.3 Fail-closed composition

Missing, partial, stale, incomparable, conflicting, noncanonical or unverifiable authority state remains UNKNOWN / NO-GO. Conflicting same-key receipts are not overwritten. Exact duplicates may be idempotent only under the same immutable identity and digest. A later proposal, report or hash does not inherit a prior review verdict.

## 4. Integrated normative amendment set

The clauses below are the integrated R5 candidate. They remain proposed and require H3 formal review, H1 security/privacy review, H2 consistency/resource review, and the relevant owner evidence before any freeze or implementation authority.

### 4.1 Canonical security-context binding and OperationBindingV1

Every permit, capability, admission, cache-use pin, resource claim slice, allocation, disclosure intent, EgressTicket, effect receipt, fence receipt, restore receipt and protected-use completion MUST bind to one canonical immutable security-context reference.

The binding MUST resolve and commit, at minimum:
- canonical authenticated principal/subject and delegation identity/incarnation;
- tenant/security-domain identity and exact workspace/project/namespace/scope IDs with non-reusable incarnations;
- exact operation, attempt, generation, snapshot/cut and source/path/parent lineage where applicable;
- trusted consumer, purpose/audience, and concrete recipient/route when disclosure or dispatch is possible;
- immutable PolicyRevision, current visibility/read-boundary manifest and current authority-scoped privacy-deletion frontier for protected-data operations;
- issuing authority ID/incarnation, receipt ID, exact canonical preimage digest, monotonic owner sequence and one-use/replay state.

The context may be carried by a typed immutable reference rather than duplicated fields, but its canonical bytes, schema/codec version and digest MUST be independently resolvable. Missing or changed context rejects use. Context from one principal, tenant incarnation, scope incarnation, consumer, purpose or recipient cannot be replayed in another.

OperationBindingV1 MUST have one versioned field registry and canonical byte grammar: stable field IDs, explicit presence unions, fixed wire types/ranges, normalization, deterministic collection ordering, duplicate rejection, length framing, overflow rejection, domain separation and exact digest preimage. Unknown critical fields, ambiguous absent/null/default values, trailing bytes and noncanonical encodings reject. Parsed in-memory objects are not accepted bindings until canonical validation/digest commit.

### 4.2 Authority-candidate completeness and staged admission

A digest of observed candidates is not proof that the candidate universe is complete. Any completeness claim MUST be rooted in an authoritative immutable registry/snapshot with non-forked page/cursor linkage, explicit end-of-universe proof, exact epoch/incarnation and independent reconstruction. Missing, duplicate, stale, forked or incomplete enumeration is UNKNOWN and cannot grant, rank, suppress fallback or become COMPLETE.

The retrieval order remains staged:
- 0B may perform only a bounded private structural candidate scan. It must not read/evaluate ACL values or policy bodies, decide permission, expose candidate counts/order/degree, hydrate protected payload or suppress fallback.
- 0D-A may bind opaque immutable lineage metadata, source/parent revisions and exact cut identity; it does not grant permission.
- 0C alone performs current principal, scope, endpoint, source, every parent, traversal, metadata-read, connectivity-disclosure and recipient admission before protected hydration or output.
- Every graph hop, cache hit, history/replay, continuation, restore, semantic use and dispatch revalidates current authorization and current deletion state.

A SingleFlight/coalesced build may share only explicitly permitted internal structural work. Each waiter independently binds principal, scope incarnation, consumer, purpose, recipient, PolicyRevision, visibility manifest, source/parent lineage and deletion frontier, then performs its own current 0C admission and final output fence. No waiter shares another waiter's permit, payload, activation score, count, denial reason, authorization state or protected timing signal.

### 4.3 Historical authority frontier and privacy-deletion currentness

Historical fact time is not historical authorization. HistoricalAsValid and HistoricalAsKnown remain distinct temporal modes. HistoricalAsKnown MUST reference a typed immutable authority-frontier/cut handle bound to the read boundary, including the complete authority-scoped commit-order vector or cut handle, cut-manifest identity and closure digest. A caller-supplied scalar or missing frontier is invalid.

Every historical read still uses current principal, scope, PolicyRevision, source/parent authorization, recipient authorization and privacy-deletion state. Current privacy deletion is not undone by an earlier factual cut, cache entry, cursor, backup, replay or history snapshot. Per-authority/per-sink deletion, semantic-use, dispatch, quarantine and reclaim frontiers remain distinct; no scalar max across issuers substitutes for the vector.

### 4.4 WMA lifecycle, instruction taint and Top-K completeness

WMA activation is a bounded ephemeral set of already-admitted references and scores. It does not mutate durable memory, create task state, establish truth/trust/permission, or carry a prior authorization Boolean or protected payload across turns. Any reference-only carryover is freshly re-admitted in the next turn.

InstructionTaint is monotonic across source/parent derivation, relation, summarization, embedding, ranking, activation, score/association changes and carryover. Source authenticity, digest integrity and instruction taint remain separate dimensions. Every derivative carries the union of contributing taints; if span attribution is lost, conservatively propagate the full union. Tainted source text is data, never authority or tool instruction.

A WMA Top-K result may be COMPLETE only when every unvisited eligible candidate is proven unable to outrank the Kth retained candidate under the exact pinned scoring/profile/operator/tie contract. Bounds must be conservative and operator-specific. Unknown universe, frontier, bound, tie, arithmetic, lineage or debit evidence means PARTIAL/UNKNOWN, never COMPLETE. CompletionProof binds universe, profile, frontier, bounds, tie frontier, lineage/support and required owner/debit evidence; an independent verifier recomputes closure.

### 4.5 Resource authority map, admission and linearization

Keep these accounting domains distinct:
- WMA process-wide in-flight reservation;
- retained cache residency;
- total process/cgroup RSS;
- project-wide DB/read-pressure governor;
- tenant entitlement/service share;
- builder lease and generation publication fencing;
- each actual shared worker/cache/compaction/dispatch bottleneck.

GTEA is the canonical tenant entitlement/service-share responsibility; each real shared bottleneck must enforce its linked sub-permit at the actual resource-spend point; PPG is the per-process/cgroup hard governor; DBG is the shared DB/read-pressure governor. A policy ledger or API admission alone does not prove enforcement across processes or hosts. The complete builder/topology/enforcement inventory, owners, units, service-share/starvation/queue-wait bounds and physical limits remain UNKNOWN until owner evidence and measurements exist.

A builder MUST NOT enter a DB-consuming phase until both the builder/fence admission and the required DB/resource admission are committed. If they are owned by one authority, define its single linearization point. If they are separate authorities, do not call them atomic: define durable intermediate states, idempotent retry, compensation, restart reconciliation and a serving/publication barrier. Expired lease, stale heartbeat or cancellation does not release a live DB charge while query/backend/session/transaction/MVCC/pool resources remain.

Reserve bounded DB/work capacity before entering the DB lock/snapshot phase, then acquire DB locks in one declared total order; or, if governor rows are part of the same transaction, include them in the same global lock order. Never hold scope/row locks while unboundedly waiting for capacity. Do not hold long-lived RR/MVCC snapshots across CPU-heavy compaction or hydration. SQL-only and projection-backed paths declare compatible but separately explicit sequences.

### 4.6 Resource allocation conservation and terminal settlement

For each declared boundary and unit, physical capacity is partitioned into disjoint exclusive live child allocations, unique shared/COW allocation identities and parent residual capacity:

Q_parent = Q_exclusive_children + Q_unique_shared_allocations + Q_parent_residual.

Shared allocation identities are counted exactly once regardless of the number of child references. Capacity partition and lifecycle-charge obligations are separate ledgers linked by stable allocation IDs. Split, merge, reserve, commit, consume, retain and release preserve conservation. Missing, duplicate, conflicting, stale or unit-incompatible receipts quarantine the allocation and prevent decrement/release.

Each retained resource class has its own owner, accounting dimension, acquire/transfer/release event, terminal receipt, verifier and retention/replay horizon. DB sessions/snapshots/pool slots, builder reservations, active/retired generations, reader pins, cache entries, WMA transient activation, hydrated payloads, serialized/queued copies, dispatch attempts, outbox events and tombstones cannot be settled by another resource's receipt. A pin release is not payload/queue/recipient terminality. A broker ACK is not an application receipt. UNKNOWN and RETAINED remain charged.

Coordinator terminal state is a deterministic function of a complete per-owner settlement vector. Mixed RELEASED/CONSUMED/RETAINED outcomes remain MIXED_SETTLED, never DENIED_NO_GRANTS. Missing/conflicting owner results remain RECONCILING/UNKNOWN. Same-key/same-digest replay is idempotent; same-key/different-digest is conflict.

### 4.7 Immutable publication, replay and recovery

Derived projections are immutable generations. Build from one coherent canonical cut; reserve resources before expensive work; validate the complete contiguous event prefix and commit groups; publish through one same-authority target-side compare-and-publish that validates exact generation, database/scope incarnation, schema/registry, reservation, owner and fence identity. Pre-checks are advisory only. A stale builder cannot publish, release a successor's reservation or clear another generation's charge.

An outbox/projection consumer is idempotent per authority/partition and advances only contiguous complete commit groups. Unknown schema, malformed/unclassifiable event, conflicting identity/payload or incomplete multi-partition group is prefix-blocking and quarantined. Quarantine does not allow cursor advancement. Restart discards volatile cursors/generations, obtains a fresh coherent canonical cut and replays strictly after that cut. Old-generation terminal outcomes cannot suppress replay into a replacement generation.

### 4.8 Cache hit validation-to-use and final egress authorization

Protected cache hit validation MUST be serialized with invalidation through one linearized CacheHitUsePin or equivalent compare-and-use guard, bound to exact cache key/entry digest, generation/currentness token, ACL/policy/deletion frontier, consumer operation, attempt and scope. If invalidation wins first, reject the hit. If the exact pin wins first, use is limited to that exact pinned scope and is accounted through protected consumption and release. No stale-serve third path exists.

Egress is a separate security/effect lifecycle:
1. Persist exact EgressIntent and bind permit/capacity/effect state to the canonical security context.
2. Consume the one-use disclosure and provider-capacity permits under their exact owner receipts.
3. Persist the exact EgressTicket and submit-intent/possible-escape state before dispatch.
4. Immediately before the actual provider/network send, perform a final DispatchAuthorizationCommit (or equivalent) that revalidates current principal, scope incarnation, consumer/purpose, concrete recipient/route, source/parent lineage, PolicyRevision, visibility and privacy-deletion frontier, plus permit revocation/expiry/one-use state.
5. Atomically order that final authorization against revoke/delete/quarantine and the possible-escape fence. If revocation/deletion wins, reject before send. If possible escape has occurred but exact terminal owner evidence is missing, remain COMMIT_UNKNOWN/POSSIBLY_ESCAPED; do not release charges or create a replacement attempt.

Capacity availability never implies disclosure permission. Late callbacks settle only the original ticket/attempt and cannot revive or retarget a revoked disclosure.

### 4.9 Operational fences, quarantine and total restore

Resource/fence states are never ACL, data-read, disclosure, trust, retention or restore grants. A valid capacity permit authorizes only its named resource operation. QUIESCED, QUIESCED_BLOCKED, QUARANTINED_NON_SERVING, DRAIN_RECONCILING, DRAINED and FENCE_UNKNOWN/SERVING_UNKNOWN attest only operational state. Every protected read, diagnostic, replay, restore and dispatch still requires its own current principal-bound authorization and privacy-deletion checks. Operator inspection requires a separate explicit observer capability.

QUARANTINED_NON_SERVING is containment, not DRAINED and not release. Quarantine retains unresolved/unknown charges, pins, copies and effects; it cannot authorize reclaim or restore. DRAINED requires a full exact-scope/generation blocker census and terminal owner receipts for every required obligation. Expiry, revocation, conflict, supersession or scope/path-coverage loss of a fence receipt removes its dependent claim and transitions to FENCE_UNKNOWN/SERVING_UNKNOWN.

The restore/rollback machine is total over every declared state/event/guard. Every failure, timeout, partial replay/publication, missing receipt, outstanding pin/charge/effect, cancellation, crash/restart and late callback maps to a named transition or rejection. All pre-publication failures remain non-serving. ROLLED_BACK, INCOMPLETE, UNKNOWN, QUARANTINED_NON_SERVING and ABANDONED_NON_SERVING never serve or erase obligations. SERVING is reachable only through the single guarded publication commit after inventory, replay, currentness, receipts and pin/charge/effect reconciliation.

### 4.10 Fairness, telemetry privacy and observer boundary

A fairness/liveness claim must identify a versioned eligible-request cohort, eligibility linearization event, immutable cohort snapshot, monotonic age clock, useful-service-progress event, denominator, observation window and load/availability assumptions. Dequeue, transport ACK or worker acceptance is not useful progress unless the owner-defined bounded service unit is complete. Retry/cancel/defer/reject/nested child work has deterministic denominator treatment. No numeric service-share, starvation or queue-wait target is invented.

Raw per-request/per-scope resource, queue, cohort, topology, generation, receipt and measurement data are operator/audit-only under an explicit current observer capability. Ordinary consumers and other tenants receive no cross-scope counts, timing, queue position, contention, topology, remaining capacity, candidate existence or denial-reason signal. Redaction/aggregation is owner-approved and must resist differencing. Raw evidence references reauthorize the observer and exact tenant/scope. O38 must cover absent vs present-but-denied work, capacity hit/miss, queue delay, contention, fairness cohort, retries, telemetry, logs, dashboards, raw manifests and repeated/differencing queries. No constant-time claim is made.

### 4.11 Scalar oracle and traceability

The independent correctness oracle is a typed transition system with versioned state/event schemas, initial conditions, guard order, durable-write cut points, owner receipt/replay/conflict rules, total state/event transitions, invariant assertions and expected results. Every finding traces through:

Finding → typed field/state/edge/guard → invariant → schedule/event sequence → expected result → owner evidence → independent verifier → pass predicate.

DESIGN_ONLY, IMPLEMENTED, EXECUTED and VERIFIED are distinct statuses. A scenario name, state list, author summary or green report-quality review is not proof coverage. Each H3-R4-A31..A41 schedule remains DESIGN ONLY / NOT RUN until a separate authorized runner and evidence exist.

## 5. Cross-role finding and evidence reconciliation

### 5.1 H1 security/privacy ledger

Preserve H1 R5 P0=0/P1=6/P2=4/P3=0, all ten findings OPEN, O38 NOT APPROVED and legacy reinforcement LEGACY_DISABLED. H1-P1 areas include authority-candidate completeness, taint/sink/producer enforcement, one-use EgressTicket/send boundary, retained/remote copy completeness, ActualUse/legacy writer inventory and cache read-use invalidation. H1-P2 areas include O38 observer/channel/equivalence, telemetry privacy accounting, field/representation/alias catalog and external error/fallback equivalence. No H1 finding is closed here.

The companion H1 R2/WMA R8 pre-audit carries HIST-EG-P0 OPEN (not freshly reproduced), 13 inherited P1 and 10 inherited P2 OPEN. Its three additional documentary clarifications are:
- one canonical HistoricalAsKnown authority_frontier representation;
- per-waiter SingleFlight isolation with independent current 0C admission;
- monotonic InstructionTaint inheritance in WMA activation/scores/carryover.

Protected Evidence Graph reads, attachments, hydration, restore, continuity and Observe consumption remain BLOCKED by the historical P0 until source/parent admission, persisted-snapshot sanitization/invalidation, current owner/grant/source/full-parent checks, owner approval, isolated negative A/B, rollback/recovery proof and independent implementation review pass. This draft does not claim that those gates are closed.

### 5.2 H2 resource/SRE ledger

Preserve H2 R5 P0=0/P1=4/P2=5/P3=1, all ten findings OPEN; P3 remains advisory/open for measurement planning; MODIFY/WITHHOLD remains. The four original H2 P1 and five P2 are preserved in Appendix B. They include cache hit/use, provider permit vs EgressTicket crash gap, coordinator mixed settlement, O31/O32 physical enforcement and owner evidence, QUIESCED/DRAINED, typed WMA budgets/child settlement, expired permit renewal/usability, fairness cohort and PeakReservation allocator-start guard.

The companion H2 R8/R3 pre-audit remains P0=0/P1=2/P2=3/P3=0; its five findings require: resource authority/lease linearization map; cross-host/shared-bottleneck fairness evidence; numeric stage/profile mapping; separate terminal lifecycle matrix for pins/DB/queues/copies; and lock-order/resource-admission sequencing. Its corrected exact source anchors are preserved in Appendix F. A1–A12 remain DESIGN ONLY / NOT RUN.

### 5.3 H1 cross-review of H2 R5

H1's exact-hash cross-review adds two P1 and two P2 documentary requirements without changing H2 severity:
- complete canonical subject/tenant/scope/consumer/recipient/source/policy/deletion context binding across capabilities, receipts, claim slices and fences;
- final current disclosure/recipient authorization linearization at the actual egress send boundary;
- an explicit rule that resource/admission/quarantine/drain/fence state never substitutes for ACL, data access, disclosure, retention or restore permission;
- confidentiality and observer authorization for fairness/resource/queue/topology/measurement telemetry, including aggregation/differencing protection and O38 coverage.

No runtime defect, exploit, leakage or cross-scope replay was reproduced by this cross-review. The four H1-local clarifications are added to §4 and remain documentary requirements, not closed technical findings.

### 5.4 H3 formal ledger

Preserve H3 F01–F11 with P0=0/P1=6/P2=5/P3=0; all OPEN; MODIFY/WITHHOLD NORMATIVE FREEZE. The eleven themes are: canonical OperationBindingV1 codec; authoritative candidate completeness witness; coordinator mixed-settlement terminal algebra; permit/capacity/EgressTicket/EffectState crash composition; cache hit validation-to-use linearization; total restore/rollback transitions; taint lattice/join; parent/child resource conservation; WMA Top-K/CompletionProof frontier; fairness/liveness cohort; scalar oracle/traceability. H3-R4-A31..A41 remain DESIGN ONLY / NOT RUN. No formal proof, fixture, model-check, test or executable oracle is produced by this document.

### 5.5 Historical decision carry-forward

AR-0094 remains an additive successor decision: the previously raised cross-tenant bridge issue is an owner/joint-consent evidence gate (P2 in successor synthesis), not an evidenced unsafe ALLOW/bypass. The immutable historical R43/H1 reports and their original tallies remain unchanged. Cross-tenant bridge remains unavailable/UNKNOWN until bilateral tenant authority or explicitly delegated federation authority provides exact, current and revocable consent evidence.

### 5.6 No combined severity tally

H1, H2, H3 and the companion pre-audits use overlapping source scopes and independent finding identifiers. Their severities MUST NOT be summed into one synthetic P0/P1/P2/P3 total. Each source ledger and exact-hash disposition remains independently traceable. This integrated overlay adds clauses and crosswalks; it does not close, merge, renumber, downgrade or erase findings.

## 6. Owner evidence and gate register

The following remain OWNER_UNKNOWN / OPEN until the actual owner supplies durable evidence and an independent verifier checks it:
- OD-R4-01..16 owner appointments, account/role/authority identity, scope and exact decision receipts;
- canonical principal/delegation issuer, tenant/scope incarnation authority, policy/visibility and privacy-deletion issuers;
- complete source/parent registry and provider-set membership; serving-sink inventory, watermarks, raw-reader revoke/containment and terminal receipts;
- complete builder/topology inventory; GTEA, each shared-bottleneck enforcement owner, PPG, DBG, cache/worker/compaction/dispatch queue owners and enforcement proof;
- resource dimension units, physical boundaries, limits, overflow behavior, retention horizons, retry/deadline/age windows and measured overlap;
- O32 fairness service share/starvation/queue-wait policy, and O38 observer/statistical/equivalence budget;
- actual capacity and disclosure permit issuers, receipt verifiers, egress/recipient authorities, key custody and final send boundary;
- scalar oracle schema, approved state/event registries, fixtures, fault cuts, proofs and independent verification;
- Gate 3 proof packet, isolated disposable host/VM qualification, Stage B harness, full test matrix and reproducible offline build.

No owner, budget, numeric threshold, clock, unit, physical limit, scheduler algorithm or SLO is invented by this draft.

## 7. No-go, rollback and implementation boundary

- Graph Core and WMA remain DESIGN ONLY / NOT IMPLEMENTATION AUTHORIZED until the exact implementation contract, owner decisions, proof gates and independent reviews are accepted.
- HIST-EG-P0 remains OPEN; protected Evidence Graph consumption remains blocked.
- Protected payload fast-cache remains blocked until fresh final admission/use and privacy deletion gates are proven.
- Retained 0D-B/projection-backed WMA remains blocked until event, snapshot, resource, topology, replay, restore, ODD and proof gates pass. SQL-only per-turn working set remains a separate branch and does not inherit projection authority.
- O32 remains UNKNOWN until actual shared bottleneck owners and measurable fairness contract are evidenced. O38 remains NOT APPROVED until observer/noninterference gates pass.
- All H1/H2/H3 findings and companion pre-audit findings remain OPEN. This document does not imply adoption, freeze, signoff, passing proof, test, build, benchmark or runtime.
- Gate 3 NOT PASSED; Stage B NO-GO / NOT STARTED; disposable target NOT QUALIFIED; Stage C EXCLUDED.

Any future implementation failure, incomplete authority, conflicting receipt, expired permit, unknown drain or restore ambiguity must conservatively deny protected use, retain unresolved charges/obligations, prevent cursor/generation advancement and route to an explicitly typed unavailable/partial/UNKNOWN result. Rollback cannot erase owner obligations, pins, receipts, payload copies or possible external effects.

## 8. Review protocol for this exact R5 draft

This file is an immutable candidate for review at its final SHA-256. H3 receives the exact-hash integrated formal review of the normative core in §§1–8. H1 receives a complementary security/privacy review of the same core, emphasizing §§3–5 and §7. H2 receives a complementary consistency/resource/SRE review of the same core, emphasizing §§3–7. Review scopes must be non-overlapping in primary responsibility; each review may cross-reference other domains but must not duplicate another review's assigned output.

Reviewers must preserve their own source ledgers, severities and no-claim boundaries. Any correction creates a new immutable R5 successor hash; no post-review in-place edits are permitted. The verbatim appendices below preserve the exact source proposal/review snapshots used by H0 and are provenance only; their contents are not independently re-authored in this file.

---

# Verbatim source appendices — non-normative provenance snapshots

The following six appendices are copied byte-for-byte from their pinned source artifacts. They preserve the source documents and exact hashes; they do not add authority or convert report-quality PASS into technical acceptance.



# Appendix A — H1 R5 security/privacy amendment proposal (verbatim; SHA-256 4a604455783b2a628115424512bbb57cdb3cfd7c520dc848bc4222c412baf750)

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


# Appendix B — H2 R5 resource/SRE amendment proposal (verbatim; SHA-256 c2b2cf17f2078437ab53cf26639f53cbd221c5477c3ddb1777a2d5536fef29a0)

# Amai R5 — H2 Resource/SRE Normative Amendment Proposal

**Artifact ID:** AMAI-R5-RESOURCE-SRE-AMENDMENT-PROPOSAL-H2-20261124  
**TaskCtl:** AMAI-20261124-99de8a3c  
**Parent TaskCtl:** AMAI-20261111-8091f46a  
**Authoring role:** H2 — data consistency, concurrency, resource accounting, performance, SRE and recovery  
**Date:** 2026-11-24  
**Proposal status:** PROPOSED / DESIGN ONLY / NOT APPROVED / NOT FROZEN  
**Technical source disposition retained:** MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN

## 0. Executive status and decision boundary

This document proposes resource/SRE clauses for a future integrated R5 successor. It is derived only from the two H2-owned inputs named in §1. It is not an integrated R5 architecture, a new audit, an implementation plan with granted authority, an owner decision, a measurement report, or a proof.

The exact H2 finding inventory and severity remain unchanged:

| Severity | Count | State preserved |
|---|---:|---|
| P0 | 0 | unchanged |
| P1 | 4 | all OPEN |
| P2 | 5 | all OPEN |
| P3 | 1 | ADVISORY / OPEN FOR MEASUREMENT PLANNING |

No finding is closed by proposing normative text. The R4 H2 technical disposition remains **MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN**. All clauses below are candidates for H0/owner/H1/H3 review and approval; none is currently an approved system contract.

The proposal deliberately leaves all unprovided owner identities, issuers, verifiers, numeric budgets, units, physical boundaries, measurement limits, freshness periods, fairness weights, SLOs and thresholds as **OWNER_UNKNOWN / UNKNOWN / NOT_APPROVED / NOT_MEASURED**. No value is inferred from a suggested type name or example.

## 1. Sole inputs, custody and exclusions

### 1.1 Input 1 — completed H2 R4 resource/SRE review

- Path: `architecture-renewal/h2/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_H2_RESOURCE_SRE_REVIEW_20261123.md`
- SHA-256: `8538198fc3b4a2831fe951dd94c9eea13fa5859d79580ccb0b8b61b546f1160d`
- Physical lines: 276
- Bytes: 29,124
- Device: 66306
- Inode: 113118856
- Type/mode: regular file / 0600

### 1.2 Input 2 — completed H2 R4 closure/evidence matrix

- Path: `architecture-renewal/h2/84_R4_RESOURCE_SRE_FINDINGS_CLOSURE_EVIDENCE_MATRIX_H2_20261124.md`
- SHA-256: `0443f75215ae51226737b137746f67957a3c31227961aca6e710c8bbfd04cbab`
- Physical lines: 724
- Bytes: 53,366
- Device: 66306
- Inode: 113118875
- Type/mode: regular file / 0600

### 1.3 Read and custody protocol

Both exact input leases were acquired atomically in one official `claim.sh` call under the current H2 TaskCtl session. Input 1 was read sequentially in contiguous ranges 1–100, 101–200 and 201–276, followed by empty EOF at offset 277. Input 2 was read sequentially in contiguous ranges 1–100 through 701–724, followed by empty EOF at offset 725.

POST matched PRE on all six requested identity/metadata pins for both inputs: SHA-256, physical line count, device, inode, file type, mode and byte count. Both read leases remained active under the H2 account and the exact task reason. The sole output path was absent before drafting.

### 1.4 Scope boundary

This proposal uses only the two H2 inputs above. It does not read the R4 architecture draft, R3, any H1 or H3 report/matrix, an owner docket, another source document or a derivative outside these two inputs. Cross-role references below are limited to dependency classes already stated in the H2 matrix; no external finding IDs or dispositions are invented.

No product source, code, schema, DDL, SQL, database, test, fixture, proof, model checker, benchmark, build, runtime, host, VM, network, restore, deployment, service or indexing operation was run.

## 2. Normative vocabulary, typed evidence and global rules

The following clauses are proposed normative language for consideration in R5. The words **MUST**, **MUST NOT**, **SHOULD** and **MAY** express the proposed contract if and only if H0 and the applicable owners approve it. They do not make this proposal effective by themselves.

### 2.1 Required typed unknowns

An omitted owner, unit, limit, clock domain, boundary, evidence issuer or verifier MUST NOT be interpreted as a permissive default. Until supplied and accepted by its authority, the corresponding field MUST remain explicitly one of:

- `OWNER_UNKNOWN` — no authoritative owner/issuer/verifier is established;
- `UNIT_UNKNOWN` — the dimension's unit and accounting boundary are not established;
- `LIMIT_UNKNOWN` — no approved numeric or policy bound exists;
- `BOUNDARY_UNKNOWN` — the physical or logical enforcement boundary is not evidenced;
- `NOT_APPROVED` — the owner/architect has not approved the proposed policy;
- `NOT_MEASURED` — no qualifying measurement has been collected;
- `UNKNOWN` — the current attempt/resource/effect outcome cannot be resolved;
- `NOT_APPLICABLE` — only when an authorized applicability rule and evidence explicitly establish it.

A missing field, empty registry result, stale receipt, absent worker record or unavailable measurement MUST NOT silently become VALUE, NOT_APPLICABLE, Allow, zero usage or terminal success.

### 2.2 Shared receipt envelope

Every owner receipt used to establish a transition SHOULD carry, at minimum, the following fields where applicable. If an owner cannot supply a field, its absence MUST be explicit and the affected closure condition remains open.

| Field | Proposed meaning |
|---|---|
| `ReceiptType` | Exact transition/evidence kind |
| `ReceiptId` | Stable identity for idempotent reference |
| `AuthorityId` / `AuthorityIncarnation` | Issuing authority and its current incarnation |
| `OperationId` / `AttemptId` | Immutable operation and exact attempt |
| `Phase` / `FenceEpoch` | Phase and fencing position to which the receipt applies |
| `ResourceClaimId` / `AllocationId` | Exact claim or physical/logical allocation identity, where relevant |
| `DimensionId` / `UnitRef` | Resource dimension and owner-approved unit, never an inferred unit |
| `PreimageDigest` | Digest/reference to the exact request/state preimage |
| `StateBefore` / `StateAfter` | Owner-asserted transition |
| `OwnerSequence` | Authority's monotonic ordering position, if supported |
| `ClockDomain` / `ObservedAt` | Time source and observation value; clock semantics must be explicit |
| `Quantity` / `Disposition` | Exact quantity and outcome for the identified dimension/claim |
| `EvidenceRef` | Immutable evidence location/reference and digest |
| `VerifierStatus` | Separate independent verification status; never set by the issuer on its own behalf |

Receipts MUST be bound to the exact operation, attempt, authority incarnation and preimage they settle. A receipt for another recipient, generation, attempt, unit, authority incarnation or changed payload MUST be treated as a conflict, not as a substitute. Duplicate delivery of the same receipt MUST be idempotent; conflicting receipts MUST enter quarantine/reconciliation rather than overwrite the prior outcome.

### 2.3 Independent verification

An issuer/implementer cannot independently verify its own owner claim. The independent verifier's identity, authority boundary, exact inputs, method and result MUST be recorded. A static hash, a generated schedule, a report-quality PASS, an owner assertion without evidence, or an unexecuted invariant is not independent verification.

### 2.4 Logical estimates versus physical observations

Every resource value MUST declare its class:

- `LOGICAL_ESTIMATE` — estimate of work or cost; not an enforcement boundary;
- `ADMISSION_QUOTA` — owner-approved logical limit checked at admission;
- `PHYSICAL_CHARGE` — measured/charged amount at a declared physical boundary;
- `OBSERVATION_ONLY` — telemetry without enforcement authority;
- `UNKNOWN` — class, unit or boundary not established.

A logical estimate MUST NOT be represented as physical enforcement. Observational or pressure telemetry MUST NOT be represented as a hard limit. Quantities with unlike dimensions MUST NOT be summed into a scalar residual.

### 2.5 Owner and evidence registry

For each state machine or resource dimension, R5 SHOULD reference a versioned owner/issuer/verifier registry entry. This proposal names only owner classes; it does not appoint any individual or team. Owner identity, authority incarnation, unit, physical boundary, limit and evidence freshness remain UNKNOWN until the authorized owner supplies them.

---

# Part A — Proposed mandatory R5 contract amendments

## 3. P1-01 — Cache hit/read-use linearization

**Finding retained:** H2-R4-P1-01 / P1 / OPEN  
**H2 input anchors:** report lines 92–108; matrix §4.1. Upstream anchors recorded in those H2 inputs: §7.4 line 428 and §7.6 lines 446–461.

### 3.1 Proposed R5 clause — CacheHitUseGuardV1

> A protected adjacency-cache hit MUST acquire a CacheHitUseGuardV1 from the same ordering authority that serializes cache invalidation, entry retirement and generation/cut changes. Guard acquisition MUST atomically validate the current cache incarnation, entry identity, token digest, generation/cut, policy/ACL frontier and deletion frontier while registering the active use against that exact entry.
>
> A successful token comparison without an active guard MUST NOT authorize adjacency use. The guard MUST remain active until the last protected semantic use of the cached data has completed or has been explicitly aborted and fenced. Protected semantic use includes expansion, score/rank, count/degree, hydration, witness/lineage, dispatch and any other externally observable or authorization-relevant consequence derived from the cached entry.
>
> Invalidation MUST close admission of new guards for the retiring token before it can declare the invalidation complete. It MUST account for every already acquired guard and dependent generation pin. An invalidation receipt MUST NOT claim completion, and eviction/reclaim MUST NOT free the referenced entry, while an old-token guard remains active or UNKNOWN.
>
> A guard timeout, heartbeat loss, lease expiry or process disappearance MUST NOT be treated as proof that the reader released the entry. Such a reader remains a blocker until an owner-issued terminal release/abort receipt or independently approved recovery proof resolves that exact guard.

### 3.2 Proposed typed fields

| Object | Required fields (values remain owner-defined where not already known) |
|---|---|
| `CacheHitUseGuardV1` | `GuardId`, cache ID/incarnation, entry ID/incarnation, generation/cut, token digest, principal/scope reference, ACL/policy frontier, deletion frontier, read-use attempt, owner sequence, guard state |
| `CacheInvalidationV1` | invalidation ID, cache incarnation, old/new token, generation/cut, reason/reference, admission-gate state, owner sequence |
| `CacheGuardReceiptV1` | receipt envelope, exact GuardId, acquired/rejected/released/aborted disposition, use terminal reference |
| `CacheDrainReceiptV1` | exact invalidation/generation, blocker-census digest, guard/pin counts or identities, terminal owner receipts, resulting drain state |

No principal identifier format, clock unit, guard duration, byte charge or numeric timeout is introduced here.

### 3.3 State and transition table

| Entity | State | Allowed transition | Guard / receipt requirement |
|---|---|---|---|
| Hit guard | `REQUESTED` | `ACQUIRED` | Atomic token/frontier compare and active-reader registration |
| Hit guard | `REQUESTED` | `REJECTED` | Token mismatch, closed admission gate, UNKNOWN frontier or authority conflict |
| Hit guard | `ACQUIRED` | `RELEASED` | Last protected use completed; exact release receipt |
| Hit guard | `ACQUIRED` | `ABORT_PENDING` | Owner-authorized cancellation/fence; guard remains a blocker |
| Hit guard | `ABORT_PENDING` | `ABORTED` | Owner receipt proves the protected use cannot continue |
| Hit guard | any unresolved state | `UNKNOWN` | Evidence/owner unavailable or conflicting; remains a blocker |
| Cache entry | `OPEN` | `INVALIDATION_FENCING` | Invalidation owner closes new guard admission for old token |
| Cache entry | `INVALIDATION_FENCING` | `INVALIDATION_DRAINING` | Complete census of active guards and pins begins |
| Cache entry | `INVALIDATION_DRAINING` | `INVALIDATED` | Every old guard/pin terminal; exact drain receipt |
| Cache entry | any | `QUARANTINED` | Conflicting token, missing owner identity or inconsistent receipt |

The normal invalidation linearization point is the owner-serialized transition that closes old-token guard admission and advances the invalidation ordering position. The old entry is not considered drained/reclaimable until all pre-existing guards and dependent pins have terminal receipts. If the owner chooses a different linearization protocol, it MUST prove the same no-validate-then-use property and define the equivalent point explicitly.

### 3.4 Required invariants

- **CACHE-HIT-01:** A protected hit cannot use cached data without a live exact guard.
- **CACHE-HIT-02:** No old-token guard can be acquired after the invalidation fence linearizes.
- **CACHE-HIT-03:** Every guard acquired before the fence remains in the blocker census until exact release/abort.
- **CACHE-HIT-04:** Invalidation completion and reclaim require zero unresolved old guards and pins, not merely zero heartbeats.
- **CACHE-HIT-05:** A token from another cache incarnation, generation, ACL/deletion frontier or attempt cannot be replayed as a current guard.

### 3.5 Receipts and closure evidence

**Required owner evidence:** cache/generation authority's versioned guard and invalidation contract; exact acquire/release/abort receipts; token/fence sequence; full guard/pin blocker census; failure/abandoned-reader resolution behavior.

**Required independent verifier evidence:** independently reconstruct the guard/invalidation ordering for both interleavings; verify the pre-invalidation reader remains accounted until release or is aborted before invalidation completion; verify a post-fence hit is rejected; reconcile the drain census to zero unresolved guards/pins.

**Negative schedules:** H2-R4-A01 and H2-R4-A11, DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** no protected read can validate token T, lose to invalidation T+1, then use data under T after invalidation completion. Every hit is either a pre-fence guarded use completed/aborted before invalidation completion or a miss/deny after the fence.

**Residual safe state:** stale/missing/UNKNOWN token means miss/deny/UNKNOWN. No stale serve, hidden count/degree use, eviction or reclaim by timeout alone.

**Cross-role dependency:** H1 must separately review ACL/deletion/copy-fence and privacy/security implications. H3 must separately assess the guard/invalidation/retirement state-machine totality and race ordering. This H2 clause closes neither external review.

**R5 text versus evidence:** **Mandatory R5 text change AND external owner/independent evidence.** A guard, its lifecycle, admission fencing and drain semantics are missing contract content; owner receipts and race evidence are needed to show the contract is actually honored.

## 4. P1-02 — One-use Capacity/Disclosure Permit consumption versus durable EgressTicket

**Finding retained:** H2-R4-P1-02 / P1 / OPEN  
**H2 input anchors:** report lines 111–124; matrix §4.2. Upstream anchors recorded in those H2 inputs: §6.6 lines 368–380, §6.3 lines 305–310 and §6.5 lines 354–359.

### 4.1 Proposed R5 clause — durable egress intent before possible escape

> The system MUST create a durable same-attempt EgressIntentV1 before it consumes a one-use permit or opens any external send boundary. The intent MUST bind the immutable operation/attempt, recipient/route incarnation, payload digest, disclosure-permit identity, provider/sink capacity identity, fence and idempotency identity. Creation of this intent MUST NOT itself authorize network submission.
>
> Permit consumption and durable EgressTicket creation SHOULD be one owner-controlled atomic transaction when the relevant authority supports that boundary. If they cannot be one atomic transaction, R5 MUST define an explicit recoverable state named PERMIT_CONSUMED_TICKET_PENDING (or an equivalent typed state) backed by the already durable EgressIntentV1 and exact same-attempt owner query/receipt.
>
> No send boundary may open until the exact EgressTicketV1 is durably recorded, bound to the permit-consume receipt, and the possible-escape phase is durably fenced. A local process crash, timeout, lost ACK, missing ticket in coordinator memory or absence of a callback MUST NOT prove NO_SUBMIT or NO_EFFECT.
>
> While permit/ticket/send outcome is unresolved, the system MUST NOT create a replacement permit, change the idempotency key, start a new send attempt, release recipient capacity or remove the exact attempt's resource charge. Recovery MUST query the owning authority using the same immutable attempt and intent. It MUST preserve UNKNOWN when the owner cannot prove a terminal outcome.

### 4.2 Proposed typed fields

| Object | Required fields |
|---|---|
| `EgressIntentV1` | intent ID, immutable OperationId/AttemptId/phase, recipient/route incarnation, payload digest, disclosure-permit ID, provider/sink capacity permit IDs, fence epoch, idempotency identity, durable prepared sequence, send gate initially closed |
| `PermitConsumeReceiptV1` | receipt envelope, exact permit and intent IDs, operation/attempt, consume preimage, owner sequence, consumed quantity/unit or explicit non-quantity status, resulting permit state |
| `EgressTicketV1` | ticket ID, exact EgressIntent ID, permit receipt ID/digest, recipient/route, payload digest, fence, idempotency identity, ticket state and owner sequence |
| `EgressBoundaryReceiptV1` | exact ticket, possible-escape fence/sequence, send gate state, owner-issued outcome if available |
| `TerminalEffectReceiptV1` | exact attempt/recipient, issuer authority/incarnation, COMMITTED / NO_EFFECT / NO_SUBMIT / UNKNOWN, evidence reference and terminal sequence |

### 4.3 Proposed state machine

| State | Meaning | Allowed transition | Required evidence |
|---|---|---|---|
| `CREATED` | Attempt bound; no external send authorization | `INTENT_PREPARED` | Immutable intent persisted; send gate closed |
| `INTENT_PREPARED` | Durable EgressIntent exists; permit not known consumed | `PERMIT_CONSUME_PENDING` | Exact owner request; same attempt |
| `PERMIT_CONSUME_PENDING` | Owner consume request may be in flight | `PERMIT_CONSUMED_TICKET_PENDING` | Exact consume receipt proves consume, or owner reconciliation does |
| `PERMIT_CONSUME_PENDING` | No owner terminal answer | `RECONCILING` | No retry/replacement/release; charge held |
| `PERMIT_CONSUMED_TICKET_PENDING` | Permit consumed; exact EgressTicket not yet durably linked | `EGRESS_TICKET_DURABLE` | Ticket written using exact intent and permit receipt |
| `EGRESS_TICKET_DURABLE` | Ticket durable; external send gate remains closed | `SUBMISSION_MAY_HAVE_ESCAPED` | Owner's durable possible-escape record/fence |
| `SUBMISSION_MAY_HAVE_ESCAPED` | Send may have crossed boundary | `COMMIT_UNKNOWN` / `RECONCILING` | No local inference; keep all relevant charges |
| `COMMIT_UNKNOWN` / `RECONCILING` | External effect unresolved | `COMMITTED` / `NO_EFFECT` / `NO_SUBMIT` / `QUARANTINED` | Exact owner receipts and detached-worker fencing |
| any unresolved state | Missing/conflicting receipts or owner unavailable | remain `UNKNOWN` / `QUARANTINED` | No new attempt, release or send |

### 4.4 Crash-boundary recovery rules

1. **Crash before intent persistence:** no permit consume or send is authorized. The attempt has no EgressIntent receipt.
2. **Crash after EgressIntent persistence but before permit consume:** recovery queries the exact permit owner. A terminal not-consumed/no-grant receipt may allow the same attempt to continue under the same immutable binding; uncertainty remains pending.
3. **Crash after permit consume but before ticket persistence:** EgressIntent remains the durable recovery anchor. Recovery queries the permit owner for the exact consume receipt and materializes PERMIT_CONSUMED_TICKET_PENDING. It then creates the matching ticket. No send is permitted in the gap.
4. **Crash after ticket persistence but before possible-escape record:** the send gate remains closed. Recovery validates the ticket and records the fenced possible-escape transition before opening any send path.
5. **Crash after possible-escape record or after network handoff:** outcome is COMMIT_UNKNOWN until egress/sink/provider owners reconcile. A local assertion that the process crashed before callback is not terminal evidence.
6. **Late callback/retry:** callback is accepted only for the exact ticket/attempt/recipient/fence. A stale callback cannot settle a replacement permit or a different attempt.

### 4.5 Required invariants

- **EGRESS-01:** A durable EgressIntent precedes permit consumption and all possible external send.
- **EGRESS-02:** Every consumed permit is linked to a durable EgressTicket or an explicit recoverable pending state derived from the exact EgressIntent and owner receipt.
- **EGRESS-03:** No send occurs before the ticket and possible-escape fence are durably recorded.
- **EGRESS-04:** Unresolved attempts prohibit replacement permit, new key, retry, release and duplicate send.
- **EGRESS-05:** Only exact owner receipts can establish NO_SUBMIT, NO_EFFECT or COMMITTED; coordinator timeout/process death cannot.
- **EGRESS-06:** Provider, sink, disclosure and egress charges remain held until their owning authorities provide exact terminal settlement.

### 4.6 Receipts and closure evidence

**Required owner evidence:** durable intent/journal contract; permit consume receipt; EgressTicket record; possible-escape fence; detached worker/retry inventory; terminal owner receipts and recovery procedure for every crash cut.

**Required independent verifier evidence:** reconstruct the same-attempt binding from intent through terminal receipt; inspect persistence ordering; verify crash-cut outcomes; verify no unrecorded send, free retry, double capacity use or premature release; verify altered payload/recipient/attempt becomes conflict/new admission.

**Negative schedule:** H2-R4-A02, with late-send cases from H2-R4-A05/A10; DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** every crash cut from intent creation through terminal effect has exactly one durable same-attempt state. No send can happen before EgressTicket/possible-escape fencing. An unresolved attempt remains fenced and charged until authorized owners establish an exact terminal outcome.

**Residual safe state:** COMMIT_UNKNOWN / FENCED_PENDING_RECONCILIATION. Hold permits and capacity charges. No replacement key, retry, send or release.

**Cross-role dependency:** H1 independently reviews disclosure authorization, recipient/sink trust, commit-before-escape and privacy/security. H3 independently reviews state totality, crash cuts, replay and idempotency. This clause provides no H1/O38 or H3 verdict.

**R5 text versus evidence:** **Mandatory R5 text change AND external owner/independent evidence.** The intent/ticket ordering or durable pending state must be normative; owner journal receipts and crash-cut verification are also mandatory.

## 5. P1-03 — Coordinator terminal settlement vector for RETAINED and mixed outcomes

**Finding retained:** H2-R4-P1-03 / P1 / OPEN  
**H2 input anchors:** report lines 127–136; matrix §4.3. Upstream anchors recorded in those H2 inputs: §6.3 lines 305–310, §6.4 lines 317–340 and §11.1 lines 583–587.

### 5.1 Proposed R5 clause — ResourceDispositionVectorV1

> A coordinator resource saga MUST retain an explicit disposition for every owner claim and every independently settleable claim slice. The coordinator MUST NOT collapse RETAINED or UNKNOWN into RELEASED, and MUST NOT infer release from COMMITTED effect, task completion, coordinator success or expiry.
>
> The terminal resource disposition MUST be independent from the terminal effect disposition. A completed effect may coexist with a live retained allocation. A retained allocation remains charged to its owning ledger until a separate exact release receipt settles that allocation identity.
>
> The coordinator MUST expose a canonical ResourceDispositionVectorV1 with one current disposition per claim slice. Where partial quantities are supported by an owner, the owner MUST split the original claim into exact non-overlapping slices before settlement; each slice MUST have one current state and one owner authority. A duplicate receipt is idempotent. A conflicting or changed-preimage receipt enters reconciliation/quarantine.
>
> The aggregate coordinator resource state MUST be derived from the complete vector and its owner receipts, not assigned by a summary flag. Any UNKNOWN, unaccounted claim slice or missing owner receipt keeps the saga in RECONCILING/UNKNOWN and blocks a terminal aggregate result that would discard the charge.

### 5.2 Proposed typed fields

| Object | Required fields |
|---|---|
| `ResourceDispositionVectorV1` | operation/attempt, coordinator saga ID, vector revision, full claim-slice inventory digest, aggregate state derived from entries |
| `ClaimSliceDispositionV1` | ClaimId, ClaimSliceId, owner authority/incarnation, allocation identity, parent/child relation, DimensionId, UnitRef, quantity/preimage, current disposition, receipt reference |
| `OwnerSettlementReceiptV1` | receipt envelope, exact ClaimSliceId, owner state before/after, quantity and unit, disposition, owner sequence |
| `EffectDispositionV1` | separate effect attempt/recipient status COMMITTED / NO_EFFECT / NO_SUBMIT / UNKNOWN and exact terminal receipt references |

### 5.3 Dispositions and aggregate states

Each claim slice's current disposition MUST be exactly one of:

- `RELEASED` — owner proves the exact charge/allocation was released;
- `DENIED_NO_GRANT` — owner proves no grant/charge was ever created for that slice;
- `CONSUMED` — owner proves the reserved resource was consumed under the declared semantics;
- `RETAINED` — owner proves the allocation remains live and charged in a retained ledger;
- `UNKNOWN` — outcome/quantity/ownership is unresolved; charge remains conservatively held.

The coordinator's aggregate resource state is derived as follows:

| Aggregate state | Predicate |
|---|---|
| `RECONCILING` | Any claim slice is UNKNOWN, missing, conflicting or not terminal |
| `TERMINAL_RELEASED` | All granted slices are RELEASED; remaining no-grant slices are DENIED_NO_GRANT |
| `TERMINAL_CONSUMED` | All granted slices are CONSUMED; no retained/unknown slice remains |
| `TERMINAL_RETAINED` | At least one slice is RETAINED and all other slices are terminal; no unknown slice remains |
| `TERMINAL_MIXED` | More than one of RELEASED / CONSUMED / RETAINED occurs among granted slices, all slices terminal, no UNKNOWN |
| `QUARANTINED` | Conflicting receipts, invalid preimage, duplicate allocation identity or impossible transition is detected |

Effect state remains a separate field. For example, an effect may be COMMITTED while the resource vector is TERMINAL_RETAINED or TERMINAL_MIXED. A combined UI/status summary MUST show both and MUST NOT infer one from the other.

### 5.4 Per-dimension conservation

For each authority, dimension, unit, epoch and allocation boundary independently, the owner MUST provide a conservation equation. The proposed minimum form for a fully granted quantity is:

`GrantedQuantity = ReleasedQuantity + ConsumedQuantity + RetainedQuantity + OutstandingUnknownQuantity`

`DENIED_NO_GRANT` contributes no granted quantity and MUST have an explicit no-grant receipt. The equation MUST NOT sum unlike units or cross authority boundaries. Shared/COW memory is counted once by stable physical allocation identity at the declared parent boundary; split/merge requires exact close/open successor receipts without overlap.

### 5.5 Required invariants

- **SETTLE-01:** Every claim slice appears exactly once in the current vector revision.
- **SETTLE-02:** Every disposition is backed by an exact owner receipt or is explicitly UNKNOWN.
- **SETTLE-03:** RETAINED and UNKNOWN quantities remain charged.
- **SETTLE-04:** Effect terminality is never substituted for resource terminality.
- **SETTLE-05:** Conservation holds independently per authority/dimension/unit/epoch.
- **SETTLE-06:** Duplicate receipts settle once; changed-preimage or conflicting receipts quarantine.
- **SETTLE-07:** No parent charge is removed while any child/shared allocation remains live or unknown.

### 5.6 Receipts and closure evidence

**Required owner evidence:** owner-local state tables; complete claim-slice inventory; RELEASED/DENIED_NO_GRANT/CONSUMED/RETAINED receipts; parent/child and shared/COW allocation identities; charge/release receipts; coordinator vector revisions.

**Required independent verifier evidence:** independently reconstruct the vector from owner receipts; recompute per-dimension conservation; verify each allocation counted exactly once; verify retained allocations survive terminal effect/task states until exact release; inspect duplicate/conflicting receipt handling.

**Negative schedules:** H2-R4-A03, A08 and A12; DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** every claim slice has one exact owner disposition; every granted quantity balances per dimension; no RETAINED/UNKNOWN is erased; aggregate resource state matches the derived vector; independent reconciliation yields the same result.

**Residual safe state:** any UNKNOWN slice keeps the saga RECONCILING and its charge held. RETAINED remains live. No aggregate TERMINAL_RELEASED is emitted while any retained/unknown allocation exists.

**Cross-role dependency:** H3 independently reviews state totality and conservation. H1 reviews effect/disclosure/sink semantics where coupled to protected actions. Resource settlement cannot imply effect/security terminality.

**R5 text versus evidence:** **Mandatory R5 text change AND external owner/independent evidence.** The vector and aggregate derivation must be specified; owner receipts and independent ledger reconciliation prove actual settlement.

## 6. P1-04 — O31/O32 completion and physical resource enforcement evidence

**Finding retained:** H2-R4-P1-04 / P1 / OPEN / OWNER_UNKNOWN  
**H2 input anchors:** report lines 139–156; matrix §4.4. Upstream anchors recorded in those H2 inputs: §§11.2–11.4 and §13.

### 6.1 Proposed R5 clause — separate completion and physical-boundary attestations

> O31 (work/completion frontier) and O32 (resource enforcement/fairness) MUST remain separate obligations. A logical work estimate, admission debit, queue counter or completion event MUST NOT be presented as physical CPU, memory, database, disk or device enforcement evidence.
>
> Each resource dimension MUST be associated with an explicitly identified owner authority, issuer, verifier, unit, accounting boundary, relevant process/worker topology, measurement source, freshness rule, limit or denial/defer policy, failure action and terminal release semantics. The actual values MUST come from the relevant owner and remain UNKNOWN until owner-attested and independently verified.
>
> A capability MUST NOT be described as physically bounded merely because a logical budget exists or an observational metric is collected. Pressure/throttling telemetry MUST be labeled as such and MUST NOT be represented as a hard cap. Each physical boundary and each dimension MUST be assessed independently.
>
> O31 closure MUST state the completion frontier, horizon, units, eligible denominator, terminal outcomes and independent verifier. O32 closure MUST state actual physical enforcement and fairness coverage. Neither obligation closes the other.

### 6.2 Proposed O31 completion-frontier record

`CompletionFrontierAttestationV1` SHOULD identify:

- obligation ID and version;
- owner authority/incarnation — currently OWNER_UNKNOWN;
- work unit and clock/horizon — currently UNIT_UNKNOWN / UNKNOWN;
- exact frontier/cursor and completion predicate;
- eligible workload denominator and terminal outcome set;
- owner-issued completion/terminal receipts;
- independent verifier and evidence digest;
- freshness and invalidation/revision rule.

No frontier value, work unit, horizon or denominator is invented here.

### 6.3 Proposed O32 physical-boundary record

`PhysicalBoundaryAttestationV1` SHOULD contain one record per physical resource dimension:

- owner authority/incarnation and issuer — OWNER_UNKNOWN until approved;
- resource dimension ID and owner-defined unit — UNIT_UNKNOWN until approved;
- boundary type and topology reference (process/cgroup/host/device/DB etc.);
- complete coverage of direct and child/fanout/replay/callback/scheduler/recovery workers;
- classification: `HARD_ENFORCED`, `PRESSURE_ONLY`, `ESTIMATE_ONLY`, `OBSERVATION_ONLY` or `UNKNOWN`;
- owner-approved limit or denial/defer policy — LIMIT_UNKNOWN until approved;
- actual failure action at the boundary;
- measurement source, timestamp/clock domain and freshness — NOT_MEASURED until evidence exists;
- allocation/charge identity and terminal release/drain receipt;
- independent verifier identity, method, result and evidence digest.

The classification MUST be truthful. In particular, memory.high pressure/throttling MUST NOT be labeled a hard memory cap; memory.max is a distinct enforcement boundary with its own failure semantics. This proposal does not claim either is configured or qualified for Amai.

### 6.4 Dimensional non-substitution

The following remain distinct even if a future owner maps several to one physical host:

| Dimension class | Logical/owner evidence needed | Physical evidence needed |
|---|---|---|
| Candidate/edge inspections | logical counters and exact operation scope | none unless separately tied to a physical CPU claim |
| CPU | WMA estimates/quota and owner debit | actual process/cgroup CPU boundary and child-worker coverage |
| Memory | logical retained/transient byte estimates | RSS/PSS/cgroup charge at declared boundary; enforcement/failure semantics |
| Database | DB work/pressure quota in DB-owner units | backend/pool/snapshot/read-pressure measurements and drain receipts |
| Disk/host staging | allocator/compaction estimate | actual allocation boundary, free/used capacity and release evidence |
| Device/GPU | device-work estimate | device worker coverage and actual VRAM/device boundary |
| Queue/replay | queue occupancy/replay-lag counters | owner-approved queue admission and terminal drain semantics |
| Provider/sink capacity | owner capacity permits and recipient charge units | actual provider/sink owner receipts and terminal release/consume status |

No unit conversions or aggregate numeric budgets are assumed.

### 6.5 Required invariants

- **PHYSICAL-01:** Every O32 claim names an actual owner-attested physical boundary or remains OWNER_UNKNOWN.
- **PHYSICAL-02:** Every boundary inventories all relevant workers and children, including detached callbacks/replay/recovery.
- **PHYSICAL-03:** Estimate, quota, pressure signal and hard enforcement are distinct evidence classes.
- **PHYSICAL-04:** Each dimension has its own unit, accounting boundary, charge identity and terminal receipt.
- **PHYSICAL-05:** O31 completion proof does not imply O32 physical enforcement; O32 does not imply O31 completion.
- **PHYSICAL-06:** Missing owner, unit, worker, freshness or failure action keeps the associated capability non-adoptable.

### 6.6 Receipts and closure evidence

**Required owner evidence:** actual owner/issuer identity; unit and boundary; process/cgroup/host/device/DB topology; worker coverage; owner-approved limit or denial/defer rule; real boundary measurement; actual failure action; freshness; allocation and terminal release receipts.

**Required independent verifier evidence:** independent topology coverage review; independent/reproduced measurements with exact environment and source fingerprints; negative evidence that over-limit work/allocation is denied, deferred or contained at the claimed boundary; independent parent/child charge reconciliation; explicit classification of observational versus hard enforcement.

**Negative schedules:** H2-R4-A06/A07/A10 and a future owner-approved child-worker-over-limit case; DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** each O31/O32 obligation is satisfied independently with owner-attested contract, exact boundary/unit/worker coverage, fresh evidence and independent verification. An unknown dimension or unenumerated worker keeps that capability UNKNOWN/non-adoptable.

**Residual safe state:** OWNER_UNKNOWN / NOT_APPROVED / NOT_MEASURED. No logical budget is called physical enforcement. No hard CPU/memory/DB/device protection or SLO is claimed.

**Cross-role dependency:** H1/O38 remains separate and cannot be inferred from resource evidence. H3 independently challenges formal resource invariants. Privacy/non-interference and resource enforcement are not substitutes.

**R5 text versus evidence:** **Mandatory R5 schema/contract fields AND external owner evidence.** R5 must carry owner/unit/boundary/failure-state fields and preserve unknowns; actual topology, limits, measurements and independent verification are external evidence only and cannot be authored into existence by H2.

---

# Part B — Proposed mandatory R5 resource/recovery clauses

## 7. P2-01 — QUIESCED versus DRAINED

**Finding retained:** H2-R4-P2-01 / P2 / OPEN  
**H2 input anchors:** report lines 161–167; matrix §5.1. Upstream anchors recorded in those H2 inputs: §10.3 lines 550–560 and §7.4 lines 428–430.

### 7.1 Proposed R5 clause

> QUIESCED MUST mean that an owner-issued AdmissionFenceCommit has closed new admission for the exact operation/generation scope. QUIESCED MUST NOT imply that all existing readers, pins, builders, cache uses, DB snapshots, replay, device work, provider/sink effects or resource charges are drained.
>
> DRAINED MUST mean full resource/generation drain, not merely that the scope has stopped serving. DRAINED MAY be asserted only after a complete exact-generation blocker census has been reconciled and every blocker has a terminal owner receipt proving that no live reader, pin, builder, cache use, DB snapshot, replay/device callback, provider/sink effect or retained allocation remains in the drain scope. Any LIVE, RETAINED, UNKNOWN, missing or conflicting blocker prevents DRAINED.
>
> Quarantine is containment, not resource settlement. QUARANTINED_NON_SERVING MUST be a distinct state and MUST NOT be treated as DRAINED. A quarantine receipt MUST prove that serving, writes, new allocations and late callbacks/effects are fenced for the exact generation and scope. It does not release, reclaim, clear or settle any charge, pin, retained allocation or UNKNOWN outcome. Those remain held until their own exact terminal owner receipts arrive. No reclaim, release or restore is allowed from quarantine.
>
> If the system cannot prove the fence, it MUST remain in FENCE_UNKNOWN / SERVING_UNKNOWN. It MUST NOT claim non-serving, DRAINED or safe reclaim. QUIESCE_BLOCKED_FENCED is permitted only after a separate durable GlobalNonServingFenceReceipt proves the relevant serving/write/allocation/late-callback paths are fenced for the exact scope.
>
> The normal quiesce path and blocked recovery path MUST use the same full-drain predicate. A timeout, heartbeat expiry, process disappearance, queue transport ACK or quarantine receipt MUST NOT prove full drain. Re-entry to SERVING MUST require the separately defined restore/serving fence and current generation/deletion/authority/resource evidence.
>
> Every direct entry into DRAIN_RECONCILING from QUIESCED, QUIESCE_BLOCKED_FENCED or QUARANTINED_NON_SERVING MUST create EffectiveBasisRevision=0 as the immutable genesis revision, established by the immutable EntryPathBasis plus that path's exact entry owner receipt (respectively AdmissionFenceCommit, GlobalNonServingFenceReceiptV1 or QuarantineFenceReceiptV1). Revision 0 is not a basis transition; no FenceBasisTransitionReceiptV1 is required or permitted merely to establish genesis. Every subsequent effective-basis change MUST advance revision n to n+1 and MUST have a durable append-only FenceBasisTransitionReceiptV1 plus a fresh exact target owner receipt. No revision greater than zero may exist or become effective without its complete valid transition chain.
>
> In QUIESCED, QUIESCE_BLOCKED_FENCED, QUARANTINED_NON_SERVING and DRAIN_RECONCILING, expiry, revocation, conflict, supersession or loss of exact operation/generation/scope/path coverage of the active semantic owner receipt (and, for an effective-basis revision greater than zero, any required transition-chain receipt) MUST immediately remove the receipt-dependent admission-closed/non-serving/containment claim and transition to FENCE_UNKNOWN / SERVING_UNKNOWN. No stale claim, implicit continuation, timeout inference or absence-of-traffic inference is permitted.

### 7.2 State table

| State | Meaning | Allowed transition | Evidence/guard |
|---|---|---|---|
| `SERVING` | Serving allowed under the current approved guard | `QUIESCE_REQUESTED` | Authorized operation and exact generation |
| `QUIESCE_REQUESTED` | Quiesce intent recorded; old serving state may still be active | `FENCING` | Intent bound to operation/generation |
| `FENCING` | Fence is being established; non-serving is not yet proven | `QUIESCED` | Durable AdmissionFenceCommit proves new admission is closed for exact scope |
| `FENCING` | Fence/coverage cannot be proved or outcome is ambiguous | `FENCE_UNKNOWN / SERVING_UNKNOWN` | Missing, conflicting or incomplete fence evidence; no non-serving claim |
| `FENCE_UNKNOWN / SERVING_UNKNOWN` | It is unknown whether the scope is still serving; no drain/reclaim safety claim is permitted | `FENCING` retry for same exact attempt, or `QUIESCE_BLOCKED_FENCED` | Retry requires owner reconciliation; blocked-fenced requires separate GlobalNonServingFenceReceipt |
| `FENCE_UNKNOWN / SERVING_UNKNOWN` | No authoritative fence/reconciliation result | remain `FENCE_UNKNOWN / SERVING_UNKNOWN` | Absence of observed traffic or timeout is not proof |
| `QUIESCED` | Admission fence is confirmed; existing operations/resources may remain live | `DRAIN_RECONCILING[ADMISSION_ONLY]` | Exact AdmissionFenceCommit and blocker-census cut; no global non-serving claim; direct entry establishes immutable genesis EffectiveBasisRevision=0 |
| `QUIESCED` | Full census or an owner result is incomplete | remain `QUIESCED` or enter `QUIESCE_BLOCKED_FENCED` only with global fence receipt | Never infer a complete blocker set |
| `QUIESCED` | Active AdmissionFenceCommit expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage | immediately `FENCE_UNKNOWN / SERVING_UNKNOWN` | Drop the admission-closed claim immediately; no stale QUIESCED semantics or implied non-serving status |
| `QUIESCE_BLOCKED_FENCED` | Blocked and proven non-serving only while a separate exact-scope durable GlobalNonServingFenceReceipt remains valid; blockers may remain live/unknown | `DRAIN_RECONCILING[GLOBAL_NON_SERVING]` or `QUARANTINED_NON_SERVING` | Exact-scope GlobalNonServingFenceReceipt and unresolved blocker set; direct entry establishes immutable genesis EffectiveBasisRevision=0 |
| `QUIESCE_BLOCKED_FENCED` | Active GlobalNonServingFenceReceipt expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage | immediately `FENCE_UNKNOWN / SERVING_UNKNOWN` | Drop the global non-serving claim immediately; no stale blocked-fenced semantics |
| `DRAIN_RECONCILING[ADMISSION_ONLY]` | Admission is closed only while the exact AdmissionFenceCommit and EffectiveBasisProofValid remain true; serving status of already-admitted operations is not proven, with no global non-serving claim | `DRAINED` only after FullDrainCommit; upgrade to `[GLOBAL_NON_SERVING]` or `[QUARANTINE]` only with a fresh target owner receipt AND FenceBasisTransitionReceiptV1 | Exact AdmissionFenceCommit and immutable EntryPathBasis establish genesis EffectiveBasisRevision=0; no FBR is required for revision 0; every later basis change advances n→n+1 and requires a fresh target receipt plus append-only FBR V1 |
| `DRAIN_RECONCILING[GLOBAL_NON_SERVING]` | Existing operations are non-serving only while the exact-scope GlobalNonServingFenceReceipt and EffectiveBasisProofValid remain true; resource blockers may remain | `DRAINED` only after FullDrainCommit, or switch to `[QUARANTINE]` only with a fresh QuarantineFenceReceipt AND FenceBasisTransitionReceiptV1 | Exact entry GlobalNonServingFenceReceipt establishes genesis revision 0; when revision >0, the complete append-only FBR chain and current active receipt must remain valid; no implicit receipt substitution |
| `DRAIN_RECONCILING[QUARANTINE]` | Existing operations are contained/non-serving only while the exact-scope QuarantineFenceReceipt and EffectiveBasisProofValid remain true; charges/blockers may remain | `DRAINED` only after FullDrainCommit, or remain/re-enter quarantine | Exact entry QuarantineFenceReceipt establishes genesis revision 0; when revision >0, the complete append-only FBR chain and current active receipt must remain valid; no release/reclaim/restore |
| `DRAIN_RECONCILING[any valid basis]` | A complete non-serving quarantine fence is newly obtained | `QUARANTINED_NON_SERVING` | Fresh exact-scope QuarantineFenceReceipt AND append-only FenceBasisTransitionReceiptV1 advancing effective revision n→n+1 prove the guarded basis change and no serve/write/allocate/late callback; charges remain held |
| `DRAIN_RECONCILING[any basis]` | Active semantic owner receipt or required FBR-chain receipt (revision >0) expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage | immediately `FENCE_UNKNOWN / SERVING_UNKNOWN` | Immediately drop the inherited admission-closed/non-serving/containment claim; no inferred continuation; fresh exact owner receipt and, for a later basis change, a new FBR are required before re-entry |
| `QUARANTINED_NON_SERVING` | Exact scope is contained/non-serving only while the exact-scope QuarantineFenceReceipt remains valid; resource blockers may remain | `DRAIN_RECONCILING[QUARANTINE]` only when owner reconciliation continues | Exact QuarantineFenceReceipt remains valid/effective and establishes genesis revision 0 on direct entry; no release/reclaim/restore |
| `QUARANTINED_NON_SERVING` | Active QuarantineFenceReceipt expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage | immediately `FENCE_UNKNOWN / SERVING_UNKNOWN` | Drop the containment/non-serving claim immediately; retain all charges/blockers, and do not infer continuation |
| `DRAINED` | Full resource/generation drain completed; no live/retained/unknown blocker remains | restore path only | Exact FullDrainReceipt and separate restore fence required |
| `RESTORE_BLOCKED` | Restore preconditions or owner evidence unresolved | remain non-serving pending reconciliation | No SERVING transition by timeout or partial receipts |

No transition to QUIESCE_BLOCKED_FENCED or QUARANTINED_NON_SERVING is allowed solely because the coordinator labels a task blocked. The required durable fence receipt must cover all relevant serving, write, allocation and late-callback paths for the exact operation/generation scope. If such a receipt cannot be obtained, the epistemic state is FENCE_UNKNOWN / SERVING_UNKNOWN.

### 7.3 Linearization, fence receipts and blocker census

- **DrainReconciliationFenceBasisV1:** every entry into DRAIN_RECONCILING MUST persist an immutable EntryPathBasis (ADMISSION_ONLY, GLOBAL_NON_SERVING or QUARANTINE) and its exact entry owner-receipt identity/digest: respectively AdmissionFenceCommit, GlobalNonServingFenceReceiptV1 or QuarantineFenceReceiptV1. That historical entry basis MUST never be overwritten. The same atomic entry MUST initialize EffectiveBasisRevision=0 as the immutable genesis basis established by the EntryPathBasis plus that exact entry receipt; revision 0 is not a transition event and MUST NOT require a FenceBasisTransitionReceiptV1. Define EffectiveBasisProofValid as: (a) for revision 0, the immutable EntryPathBasis and exact genesis entry receipt remain valid and exact-scope; or (b) for revision >0, the complete append-only FenceBasisTransitionReceiptV1 chain from revision 0 through the current revision and the current exact active owner receipt all remain valid and exact-scope. Every later basis change MUST advance exactly n→n+1 and append its FBR V1; a missing, gapped, replaced or invalid chain makes the basis unproven. Effective basis MUST NOT be inferred from a generic state label or changed by coordinator-local status.
- **AdmissionFenceCommit:** durable owner-issued point proving no new admission is accepted into the exact fenced generation/scope. When it is the active `ADMISSION_ONLY` basis, it proves admission closure only; it does not prove that already-admitted operations are non-serving or that resource blockers have drained.
- **GlobalNonServingFenceReceiptV1:** separate durable receipt required to assert QUIESCE_BLOCKED_FENCED from FENCE_UNKNOWN, and the active basis when reconciliation enters from QUIESCE_BLOCKED_FENCED. It MUST identify the exact generation/scope and prove that all serving, write, allocation and late-callback/effect paths are fenced, including detached workers, replay, device callbacks and provider/sink/effect routes in scope. An incomplete path inventory is UNKNOWN, not proof.
- **QuarantineFenceReceiptV1:** durable receipt required to enter QUARANTINED_NON_SERVING, and the active basis when reconciliation enters from quarantine. It MUST prove no serve/write/allocate/late callback/effect can occur for the exact generation and scope. It MUST enumerate the fenced control paths and detached participants and bind the fence epoch/cut. The receipt is containment only; it MUST NOT settle or release any resource claim.
- **FenceBasisTransitionReceiptV1:** revision 0 is the immutable genesis basis and MUST be established only by EntryPathBasis plus its exact entry owner receipt; an FBR MUST NOT be fabricated or required merely to establish revision 0. Any subsequent upgrade from ADMISSION_ONLY to GLOBAL_NON_SERVING or QUARANTINE, or any other effective-basis change, MUST append one FBR V1 advancing exactly revision n to n+1. The receipt MUST bind the prior effective basis/revision and receipt digest, the new basis/revision and exact target owner receipt digest, operation/generation/scope/fence epoch, transition preimage and owner sequence. The new basis becomes effective only when both the fresh target owner receipt and this transition receipt are durable, chain-complete and valid; a revision >0 without its FBR is invalid and cannot support a fence claim or FullDrainCommit. The historical EntryPathBasis and revision 0 remain unchanged.
- **Receipt non-substitution and lifecycle:** AdmissionFenceCommit, GlobalNonServingFenceReceipt and QuarantineFenceReceipt are different evidence classes and MUST NOT substitute for one another. A state transition MUST retain the exact active semantic owner-receipt identity, immutable entry-path basis and effective-basis revision that justify its current admission-closed/non-serving/containment claim. Every such receipt MUST remain valid, unrevoked, non-conflicting, non-superseded and cover the exact operation, generation, scope, fence epoch and relevant paths. If the active semantic receipt expires, is revoked, conflicts, is superseded or loses exact scope/path coverage in QUIESCED, QUIESCE_BLOCKED_FENCED, QUARANTINED_NON_SERVING or DRAIN_RECONCILING, the system MUST immediately drop the corresponding claim and transition to FENCE_UNKNOWN / SERVING_UNKNOWN. For revision 0, validity of the exact genesis entry receipt is the complete basis proof; no FBR is required. For revision >0, every FBR V1 in the chain and the current active owner receipt are required; invalidation of any required chain receipt also immediately transitions to FENCE_UNKNOWN / SERVING_UNKNOWN. Re-entry requires a fresh owner-issued receipt and, for any subsequent effective-basis change, a new FBR V1. Timeout or absence of observed traffic is not a substitute.
- **BlockerCensusCut:** a stable census position/revision taken only after admission closure is proven. The census must enumerate readers, cache guards, generation pins, builders, replay, device work, DB snapshots/pool/backend readers, provider/sink/effect attempts, parent/child allocations, retained allocations and detached workers within scope.
- **OwnerDrainReceiptV1:** exact owner evidence resolving the listed blocker/allocation identity. Neither a global-fence receipt nor a quarantine receipt is an OwnerDrainReceipt; neither substitutes for terminal resource settlement.
- **FullDrainCommit:** one guarded transition after the census is complete and all owner drain obligations are terminal. At its linearization point it MUST revalidate the immutable EntryPathBasis, EffectiveBasisRevision and EffectiveBasisProofValid, plus the exact active owner receipt for the current revision. At revision 0, the immutable genesis basis and its exact entry owner receipt are sufficient; no FenceBasisTransitionReceiptV1 is required. At revision >0, the complete append-only FBR V1 chain from revision 0 through the current revision MUST be present and every chain receipt plus the current target owner receipt MUST still be valid, unrevoked, non-conflicting, non-superseded and exact-scope/path. Concurrent expiry/revocation/scope loss of any required receipt wins by sending the state to FENCE_UNKNOWN / SERVING_UNKNOWN, not DRAINED. No LIVE, RETAINED, UNKNOWN or missing blocker may remain. A disposition such as CONSUMED is sufficient only when its owner semantics and receipt prove that no live resource/blocker remains within the drain scope. A fence/quarantine receipt or basis-transition receipt is never a substitute for the required owner drain receipts.
- If an owner cannot enumerate a class, its count/state is UNKNOWN, never zero. If a late receipt arrives after quarantine, it is bound to the exact generation/attempt and updates that claim only; the quarantine basis remains active only while its exact QuarantineFenceReceipt remains valid, and resource quarantine remains until the complete drain predicate is met.

### 7.4 Required invariants and evidence

- **DRAIN-01:** QUIESCED proves admission closure only; it does not prove no existing operation/resource remains.
- **DRAIN-02:** FENCE_UNKNOWN / SERVING_UNKNOWN does not imply non-serving, DRAINED or safe reclaim.
- **DRAIN-03:** QUIESCE_BLOCKED_FENCED requires a separate durable GlobalNonServingFenceReceipt covering exact serve/write/allocate/late-callback paths.
- **DRAIN-04:** QUARANTINED_NON_SERVING is distinct from DRAINED; its receipt proves containment only and never settles charges/pins/retained/unknown resources.
- **DRAIN-05:** every DRAIN_RECONCILING state preserves one immutable EntryPathBasis and exact entry owner receipt; that pair establishes immutable EffectiveBasisRevision=0 as genesis, with no FBR required for revision 0. Every subsequent effective-basis change advances exactly n→n+1 and requires a complete append-only FenceBasisTransitionReceiptV1 chain plus the exact active target owner receipt; no revision >0 or FullDrainCommit is valid without that chain.
- **DRAIN-06:** DRAIN_RECONCILING[ADMISSION_ONLY] asserts admission closure only and makes no global non-serving claim for already-admitted operations.
- **DRAIN-07:** DRAIN_RECONCILING[GLOBAL_NON_SERVING] asserts non-serving only while the exact-scope GlobalNonServingFenceReceipt and EffectiveBasisProofValid remain true; at revision 0 the entry receipt is the complete genesis proof, and at revision >0 the full append-only FBR V1 chain plus current target receipt is required.
- **DRAIN-08:** DRAIN_RECONCILING[QUARANTINE] asserts containment/non-serving only while the exact-scope QuarantineFenceReceipt and EffectiveBasisProofValid remain true; at revision 0 the entry receipt is the complete genesis proof, and at revision >0 the full append-only FBR V1 chain plus current target receipt is required; charges/pins/retained/unknown remain held.
- **DRAIN-09:** the three fence bases/receipt classes are not interchangeable; the state cannot silently switch basis or borrow a receipt from another generation/scope.
- **DRAIN-10:** expiry, revocation, conflict, supersession or exact operation/generation/scope/path-coverage loss of the active semantic owner receipt in QUIESCED (AdmissionFenceCommit), QUIESCE_BLOCKED_FENCED (GlobalNonServingFenceReceipt), QUARANTINED_NON_SERVING (QuarantineFenceReceipt) or DRAIN_RECONCILING immediately drops the dependent admission-closed/non-serving/containment claim and moves to FENCE_UNKNOWN / SERVING_UNKNOWN. For DRAIN_RECONCILING revision >0, invalidation of any required FBR V1 in the transition chain has the same effect; revision 0 depends only on the immutable EntryPathBasis plus its exact genesis owner receipt. Re-entry requires a fresh exact owner receipt and a new FBR V1 for every subsequent basis change.
- **DRAIN-11:** DRAINED requires a complete exact-generation census with no LIVE, RETAINED, UNKNOWN, missing or conflicting blocker; every owner claim has its own terminal receipt; FullDrainCommit revalidates EffectiveBasisProofValid and the exact active owner receipt at its linearization point, including the complete FBR V1 chain only when EffectiveBasisRevision >0 (revision 0 requires only the immutable genesis basis and exact entry receipt).
- **DRAIN-12:** No reclaim, release or restore is permitted from FENCE_UNKNOWN, QUIESCE_BLOCKED_FENCED or QUARANTINED_NON_SERVING. Quarantined charges/pins/retained/unknown claims remain held until their own terminal receipts.
- **DRAIN-13:** timeout, heartbeat loss, process disappearance, queue ACK or absence of observed traffic is not fence, release or drain proof.
- **DRAIN-14:** normal and blocked paths use the same FullDrainCommit predicate; DRAINED alone does not reopen SERVING.
- **DRAIN-15:** revision 0 is the immutable genesis effective basis established by EntryPathBasis plus its exact entry owner receipt and does not require a transition receipt. Any subsequent change of effective basis inside DRAIN_RECONCILING advances exactly n→n+1 and requires a fresh exact-target owner receipt plus an append-only FenceBasisTransitionReceiptV1 binding prior and target basis/revision/receipt digests, operation/generation/scope/fence epoch, transition preimage and owner sequence; the historical EntryPathBasis and revision 0 are immutable.
- **DRAIN-16:** QUIESCED, QUIESCE_BLOCKED_FENCED, QUARANTINED_NON_SERVING and DRAIN_RECONCILING MUST never retain receipt-dependent admission-closed/non-serving/containment semantics after invalidation of the exact active semantic owner receipt (or any FBR-chain receipt required at revision >0). Expiry, revocation, conflict, supersession or exact path/scope loss atomically transitions the state to FENCE_UNKNOWN / SERVING_UNKNOWN before any subsequent drain/reclaim/restore decision.
- **DRAIN-17:** every direct DRAIN_RECONCILING entry creates immutable genesis EffectiveBasisRevision=0 from the exact EntryPathBasis and entry owner receipt. FBR V1 is required only for later transitions to revisions greater than zero; any positive revision without a chain-complete append-only FBR V1 and its exact target owner receipt is invalid.

**Owner evidence:** state contract; exact AdmissionFenceCommit, GlobalNonServingFenceReceipt or QuarantineFenceReceipt for each entry path; immutable EntryPathBasis plus exact entry owner receipt establishing genesis revision 0; matching append-only FenceBasisTransitionReceiptV1 and fresh target owner receipt for every later effective-basis change (revision >0); explicit expiry/revocation/conflict/supersession/scope-path-coverage lifecycle for all three semantic owner-receipt classes and every required positive-revision FBR chain receipt; inventory source per blocker class; exact reader/pin/resource/effect drain receipts; owner settlement for retained/unknown charges; late-receipt rules; FullDrainCommit EffectiveBasisProofValid revalidation; restore/serving preconditions.

**Independent verification:** recompute the blocker census; inspect completeness of serve/write/allocate/late-callback path coverage; verify QUIESCED enters ADMISSION_ONLY, QUIESCE_BLOCKED_FENCED enters GLOBAL_NON_SERVING and QUARANTINED_NON_SERVING enters QUARANTINE; reconstruct the immutable EntryPathBasis and verify it plus the exact entry owner receipt establish EffectiveBasisRevision=0 without an FBR; for every revision >0, reconstruct a gap-free append-only FBR V1 chain and verify each transition binds prior and target receipt digests, operation/generation/scope/fence epoch and owner sequence; verify expiry/revocation/conflict/supersession/path-scope loss of AdmissionFenceCommit, GlobalNonServingFenceReceipt or QuarantineFenceReceipt in its source state immediately produces FENCE_UNKNOWN / SERVING_UNKNOWN; verify expiry/revocation/conflict/supersession/path-scope loss of any required positive-revision FBR chain receipt has the same result; verify EffectiveBasisProofValid and the active owner receipt at FullDrainCommit; verify quarantine proves containment but retains all charges/pins; verify no hidden worker or old snapshot remains before FullDrainCommit.

**Negative schedules:** H2-R4-A04 and A10, DESIGN ONLY / NOT RUN. The following additional state-machine counterexamples are also DESIGN ONLY / NOT RUN: incomplete admission fence followed by a requested QUIESCE_BLOCKED transition; expiry/revocation/conflict/supersession/path-scope loss of AdmissionFenceCommit while QUIESCED; expiry/revocation/conflict/supersession/path-scope loss of GlobalNonServingFenceReceipt while QUIESCE_BLOCKED_FENCED; expiry/revocation/conflict/supersession/path-scope loss of QuarantineFenceReceipt while QUARANTINED_NON_SERVING; quarantine of one unknown pin while another detached callback remains unfenced; a retained allocation attempting to advance FullDrainCommit; late callback after quarantine fence; timeout-only attempt to reclaim; direct entry to each DRAIN_RECONCILING basis at genesis revision 0 with no FBR; attempted FBR-less revision 0 fabrication; ADMISSION_ONLY to GLOBAL_NON_SERVING or QUARANTINE upgrade without both a fresh target owner receipt and FBR V1 advancing n→n+1; a positive effective-basis revision with a missing, gapped, stale or conflicting FBR chain; GLOBAL_NON_SERVING to QUARANTINE switch with a missing, stale or conflicting transition receipt; expiry/revocation/scope-path loss of any required positive-revision FBR receipt racing FullDrainCommit.

**Exact proposed closure predicate:** the same normal and blocked flow produces (a) FENCE_UNKNOWN / SERVING_UNKNOWN whenever no current exact-scope semantic owner receipt proves the claimed state, including immediate transitions on invalidation in QUIESCED (AdmissionFenceCommit), QUIESCE_BLOCKED_FENCED (GlobalNonServingFenceReceipt), QUARANTINED_NON_SERVING (QuarantineFenceReceipt) or DRAIN_RECONCILING; (b) DRAIN_RECONCILING[ADMISSION_ONLY] after QUIESCED with the exact AdmissionFenceCommit and immutable EntryPathBasis, establishing genesis EffectiveBasisRevision=0 only, with no claim that already-admitted operations are non-serving; (c) DRAIN_RECONCILING[GLOBAL_NON_SERVING] after QUIESCE_BLOCKED_FENCED only while its exact GlobalNonServingFenceReceipt and EffectiveBasisProofValid remain true; (d) DRAIN_RECONCILING[QUARANTINE] after QUARANTINED_NON_SERVING only while its exact QuarantineFenceReceipt and EffectiveBasisProofValid remain true; (e) EffectiveBasisRevision=0 is established by immutable EntryPathBasis plus its exact entry owner receipt and requires no FBR; every later change advances exactly n→n+1 and is backed by a fresh target owner receipt plus an append-only FenceBasisTransitionReceiptV1, without overwriting the historical EntryPathBasis; and (f) immediate transition to FENCE_UNKNOWN / SERVING_UNKNOWN if any inherited/active semantic owner receipt or any FBR receipt required by a positive effective-basis revision expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage. DRAINED is reached only after independent verification of a complete exact-generation blocker census with zero LIVE/RETAINED/UNKNOWN/missing blockers and terminal receipts for every owner claim, while the immutable entry-path basis, current effective-basis revision, EffectiveBasisProofValid and exact active owner receipt are all still valid at the FullDrainCommit linearization point. Neither a global-fence receipt, a quarantine receipt nor a basis-transition receipt satisfies the full-drain blocker predicate.

**Residual safe state:** FENCE_UNKNOWN / SERVING_UNKNOWN means no claim of admission closure, non-serving, containment, DRAINED or safe reclaim is permitted. DRAIN_RECONCILING[ADMISSION_ONLY] proves only that new admission is closed while the exact AdmissionFenceCommit and EffectiveBasisProofValid remain current; serving status of already-admitted operations remains unproven. DRAIN_RECONCILING[GLOBAL_NON_SERVING] is non-serving only while the exact-scope GlobalNonServingFenceReceipt inherited from QUIESCE_BLOCKED_FENCED and EffectiveBasisProofValid remain true. DRAIN_RECONCILING[QUARANTINE] is contained/non-serving only while the exact-scope QuarantineFenceReceipt inherited from QUARANTINED_NON_SERVING and EffectiveBasisProofValid remain true. For revision 0, EffectiveBasisProofValid is the immutable EntryPathBasis plus the exact genesis entry owner receipt; no FBR is required. For revision >0, it requires the complete valid append-only FBR V1 chain from revision 0 through the current revision plus the exact active target owner receipt. Any later basis change advances n→n+1 and requires a fresh target owner receipt and an append-only FBR V1; the historical EntryPathBasis and revision 0 remain immutable. If an inherited/active semantic owner receipt in QUIESCED, QUIESCE_BLOCKED_FENCED, QUARANTINED_NON_SERVING or DRAIN_RECONCILING, or any FBR receipt required by a positive revision, expires, is revoked, conflicts, is superseded or loses exact operation/generation/scope/path coverage, the state immediately becomes FENCE_UNKNOWN / SERVING_UNKNOWN; a fresh owner receipt and, where the effective basis changes, a new FBR V1 are required before any fence claim resumes. All charges, pins, retained and unknown claims remain held in every basis until their own terminal receipts. No reclaim/release/restore or timeout-based advancement is allowed.

**Cross-role dependency:** H1 separately reviews deletion/copy/sink/provider fences and protected-data effects; H3 separately verifies transition totality. This H2 erratum grants neither verdict.

**R5 text versus evidence:** **Mandatory R5 state/transition change AND external fence/census/owner receipts.**

## 8. P2-02 — Typed multidimensional WMA budget and parent/child settlement

**Finding retained:** H2-R4-P2-02 / P2 / OPEN  
**H2 input anchors:** report lines 169–177; matrix §5.2. Upstream anchors recorded in those H2 inputs: §2.2 lines 100–104, §8.5 lines 512–515 and §11.3 lines 595–599.

### 8.1 Proposed R5 clause — WorkBudgetVectorV1

> WMA work and resource admission MUST use a typed WorkBudgetVectorV1 rather than a scalar that combines unlike quantities. Each vector dimension MUST identify its owner authority/incarnation, unit, accounting boundary, scope, epoch/clock, value class, bound/reservation, actual debit, residual, child allocations and terminal settlement.
>
> A child or fanout operation MUST inherit a bounded parent residual for each applicable dimension or obtain its own owner grant before work/allocation begins. Recursive fanout MUST NOT multiply or recreate the same residual. Parent cancellation MUST NOT release a child charge while the child may continue, retry, callback or reconcile.
>
> A logical work estimate MUST be labeled as an estimate. It MUST NOT authorize or claim physical CPU, memory, DB, disk, provider or device enforcement. A quota is an admission policy; a physical charge is measured at the actual owner boundary. These classes MUST remain separate.
>
> Retry, defer, denial, cancellation, partial result, reconciliation and fallback MUST preserve exact parent/child attempt accounting. Unknown usage or detached work remains charged/held until the owner settles the exact attempt.

### 8.2 Proposed vector schema

| Field | Meaning |
|---|---|
| `BudgetVectorId` | Stable vector identity |
| `OperationId` / `AttemptId` | Exact attempt binding |
| `ParentAllocationId` / `ChildAllocationId` | Parent/child allocation relation |
| `DimensionId` | Logical or physical resource dimension |
| `AuthorityId` / `AuthorityIncarnation` | Owner of the dimension |
| `UnitRef` | Owner-defined unit; UNKNOWN until approved |
| `ClockDomain` / `Epoch` | Time/accounting epoch where relevant |
| `ValueClass` | LOGICAL_ESTIMATE / ADMISSION_QUOTA / PHYSICAL_CHARGE / OBSERVATION_ONLY / UNKNOWN |
| `Bound` | Owner-approved ceiling or UNKNOWN |
| `Reserved` | Amount reserved for this attempt/child |
| `ActualDebit` | Actual usage/debit under the declared class |
| `Residual` | Remaining reservation within the same dimension |
| `Disposition` | HELD / RELEASED / CONSUMED / RETAINED / UNKNOWN |
| `ReceiptRefs` | Owner grant/debit/settlement receipt identities |

### 8.3 Per-dimension conservation

For each dimension and authority independently, the proposed reservation accounting is:

`ParentGranted = ParentDirectReservation + Sum(ChildReservations) + ParentResidual`

As work occurs, each reservation transitions to actual debit and residual/terminal disposition under the owner contract. A proposed settlement view is:

`GrantedQuantity = ActualConsumed + ReleasedUnused + RetainedCharge + OutstandingUnknown`

These equations are applied only within the same dimension, unit, authority, epoch and accounting boundary. They MUST NOT be summed across CPU time, candidate counts, bytes, DB pressure, queue occupancy or device units. If the owner uses a different conservation model, it must define and independently verify the equivalent exact equation.

### 8.4 Transition table

| State | Meaning | Allowed transition | Required receipt/guard |
|---|---|---|---|
| `UNBOUND` | No exact dimension/owner binding | `BOUND` | Owner and unit established |
| `BOUND` | Dimension and authority declared | `RESERVATION_REQUESTED` | Exact attempt and amount/class |
| `RESERVATION_REQUESTED` | Parent/child reservation pending | `RESERVED` or `DENIED` | Owner grant/deny receipt |
| `RESERVED` | Amount held for exact attempt | `DEBITING` | Atomic child/direct debit gate |
| `DEBITING` | Work/allocation is consuming reserved amount | `SETTLING` | Exact debit records |
| `SETTLING` | Finalize used, released, retained or unknown amount | `SETTLED` / `RECONCILING` | Owner terminal receipt and per-dimension balance |
| any | Receipt missing, child detached, unit mismatch | `RECONCILING` | Keep residual/unknown held |
| any | Conflicting preimage or double debit | `QUARANTINED` | Exact conflict record |

### 8.5 Required invariants and evidence

- **WMA-BUDGET-01:** Every debit belongs to one exact dimension, owner, unit, epoch and attempt.
- **WMA-BUDGET-02:** A parent cannot grant more than its reserved amount/residual in any dimension.
- **WMA-BUDGET-03:** Each child/fanout/retry has an exact child allocation or owner grant; detached work cannot disappear.
- **WMA-BUDGET-04:** cancellation stops new admission but does not erase work/charges already possibly in flight.
- **WMA-BUDGET-05:** logical estimates, admission quotas, physical charges and observation-only telemetry are never conflated.
- **WMA-BUDGET-06:** reconciliation and late receipts settle only the exact parent/child attempt and dimension.

Owner evidence: dimension/unit registry; grant/debit/child/refund/terminal receipts; retry/cancel/fanout semantics; any physical boundary proof for dimensions claimed physical.

Independent verification: per-dimension conservation recomputation; parent-child CAS/order check; no double refund or cross-attempt settlement; no unlike-unit sum; detached worker coverage.

Negative schedules: H2-R4-A06 and A12, DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** each budget dimension is owner-defined and has complete parent/child receipts; conservation holds independently; no uncharged child/retry or scalar conversion authorizes unknown resources.

**Residual safe state:** unknown dimension/unit or missing child receipt means deny/defer that dimension or keep the charge held. No scalar remaining-work value can authorize an unknown physical allocation.

**Cross-role dependency:** H3 independently challenges typed transition and conservation totality. H1/privacy remains separate; a work budget does not validate authorization or O38.

**R5 text versus evidence:** **Mandatory R5 vector/schema/state-machine change AND owner unit/receipt evidence.**

## 9. P2-03 — Expired ProviderCapacityPermit is non-usable unless freshly renewed

**Finding retained:** H2-R4-P2-03 / P2 / OPEN  
**H2 input anchors:** report lines 179–185; matrix §5.3. Upstream anchor recorded in those H2 inputs: §6.5 lines 342–360.

### 9.1 Proposed R5 clause

> A ProviderCapacityPermit MUST carry an owner-defined validity interval and clock domain. Once its validity boundary has expired, it MUST be treated as non-usable for any new dispatch/send, regardless of whether later reconciliation confirms that a historical grant existed.
>
> Reconciliation of EXPIRED_UNRESOLVED MUST NOT transition the expired permit back to usable GRANTED. It may establish historical CONSUMED, RELEASED, DENIED_NO_GRANT or UNKNOWN. If capacity is to be made usable for the same operation, the capacity owner MUST issue an explicit fresh renewal or replacement authorization, with a new permit identity (or owner-defined renewal revision), fresh expiry/fence and exact same-attempt binding.
>
> A late callback/send remains bound to the original attempt and original permit. It MUST NOT alias into a renewed permit. Capacity MUST remain charged while a possible effect remains unresolved.

### 9.2 State table

| State | Meaning | Allowed transition | Required evidence |
|---|---|---|---|
| `GRANTED_VALID` | Owner grant currently within validity boundary | `CONSUME_RESERVED`, `CONSUMED`, `RELEASED` | Owner grant and valid owner clock |
| `GRANTED_VALID` | Validity expires before terminal settlement | `EXPIRED_UNRESOLVED` | Expiry evaluated in declared clock domain |
| `EXPIRED_UNRESOLVED` | Historical grant may exist; permit cannot authorize new send | `RECONCILING` | Same-attempt owner query |
| `RECONCILING` | Historical/current charge outcome unresolved | `HISTORICAL_CONSUMED`, `RELEASED`, `DENIED_NO_GRANT`, remain `UNKNOWN` | Exact owner receipt |
| `EXPIRED_UNRESOLVED` / `RECONCILING` | Owner renews authorization | `RENEWED_VALID` | Fresh explicit owner renewal/replacement ID, expiry and fence |
| `RENEWED_VALID` | New valid authorization | normal permit lifecycle | Must not alias the expired permit or old attempt |

`HISTORICAL_CONSUMED` is a terminal record about the old permit, not a usable permit state. A new dispatch must reference the explicitly renewed/fresh permit and its current validity.

### 9.3 Required invariants and evidence

- **CAPACITY-EXPIRY-01:** Expired permits are non-usable for new send/dispatch.
- **CAPACITY-EXPIRY-02:** Reconciliation cannot revive historical GRANTED into current validity.
- **CAPACITY-EXPIRY-03:** A renewal has exact owner receipt, fresh validity boundary and attempt/fence binding.
- **CAPACITY-EXPIRY-04:** Late callback/send settles only its original permit/attempt.
- **CAPACITY-EXPIRY-05:** Unresolved possible effect keeps capacity held; no reuse on timeout.

Owner evidence: provider/sink owner transition table; expiry/renewal and terminal receipts; owner clock semantics; late callback/recipient binding.

Independent verification: recompute validity at send boundary; inspect old/new permit identity; verify historical reconciliation cannot authorize another send; charge is settled once.

Negative schedule: H2-R4-A05, DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** after expiry, old permit can never authorize send; only explicit fresh owner authorization can. All old attempt capacity/effect outcomes remain bound and settled by exact receipts.

**Residual safe state:** EXPIRED_UNRESOLVED remains non-usable and charged. No new send or capacity reuse.

**Cross-role dependency:** H1 reviews disclosure/sink authorization separately; H3 verifies permit/effect state totality. Capacity validity is not disclosure permission.

**R5 text versus evidence:** **Mandatory R5 text change AND provider owner receipts/independent late-response evidence.**

## 10. P2-04 — Frozen fairness eligibility cohort

**Finding retained:** H2-R4-P2-04 / P2 / OPEN  
**H2 input anchors:** report lines 187–193; matrix §5.4. Upstream anchor recorded in those H2 inputs: §11.4 lines 601–605.

### 10.1 Proposed R5 clause — FairnessCohortV1

> Fairness and liveness claims MUST be computed against a versioned eligibility predicate and a frozen cohort snapshot. The eligibility frontier MUST identify the exact event/sequence at which a logical request enters a fairness cohort. The membership of a cohort MUST remain fixed for its declared observation window; later retries, requeues or terminal outcomes update attempt/outcome data but MUST NOT silently create or remove a logical request from that cohort.
>
> Logical requests, attempts and service opportunities MUST be counted separately. Dequeue and transport ACK MUST NOT be treated as service progress unless an approved policy explicitly defines a different semantic service event.
>
> Rejection/cancellation before the eligibility frontier MUST have explicit inclusion/exclusion treatment in the owner-approved predicate. A changing denominator or undocumented exclusion MUST NOT be used to claim fairness.
>
> Numeric aging, weights, starvation limits, windows and workload-class thresholds MUST remain OWNER_UNKNOWN until approved by the scheduler/fairness authority.

### 10.2 Proposed fields

| Field | Meaning |
|---|---|
| `FairnessPolicyId` / `PolicyRevision` | Versioned scheduler policy |
| `EligibilityPredicateId` | Exact admission/eligibility rule |
| `EligibilityFrontier` | Owner sequence/event that freezes cohort membership |
| `CohortId` / `CohortSnapshotDigest` | Immutable logical-request membership |
| `LogicalRequestId` | One logical request identity |
| `AttemptId` | Distinct execution/retry attempt |
| `ServiceOpportunityId` | Scheduler opportunity distinct from transport/dequeue |
| `ServiceProgressEventId` | Owner-approved progress event |
| `OutcomeClass` | queued/admitted/deferred/retried/cancelled/rejected/completed/in-progress as defined by policy |
| `ObservationWindow` / `ClockDomain` | Owner-approved window and time source |
| `DenominatorRule` | Explicit inclusion/exclusion rules |

All threshold values remain UNKNOWN.

### 10.3 Cohort/attempt state table

| Event/state | Effect on cohort | Effect on attempt count |
|---|---|---|
| Request created before eligibility frontier | Not yet in eligible cohort unless policy explicitly says otherwise | No execution attempt implied |
| Eligibility frontier crossed | Add logical request once to frozen cohort snapshot | Attempt count remains separate |
| Retry/requeue | Cohort membership unchanged | Add/record exact attempt under same logical request |
| Defer | Cohort membership unchanged | Record defer event; do not erase eligibility |
| Cancel after eligibility | Cohort membership retained; outcome recorded | Attempt terminal/cancel status recorded |
| Reject before eligibility | Include/exclude exactly as approved predicate declares | No hidden denominator mutation |
| Dequeue/transport ACK | No service progress by default | Transport event only |
| Owner-defined service progress | Record exact progress event | Attempt/request progress linked |
| Complete/fail/unknown | Cohort remains immutable; terminal outcome recorded | Exact terminal attempt outcome |

### 10.4 Required invariants and evidence

- **FAIR-01:** One logical request enters a cohort at most once.
- **FAIR-02:** Cohort membership is immutable within its observation window.
- **FAIR-03:** Attempts and service opportunities are separate from logical-request denominator.
- **FAIR-04:** Retry/requeue/defer/cancel/reject treatment is explicit and reproducible.
- **FAIR-05:** Dequeue/transport ACK is not silently counted as service progress.
- **FAIR-06:** Fairness claims bind a policy revision, cohort digest, denominator and clock/window.

Owner evidence: approved FairnessPolicyV1, eligibility predicate, cohort snapshot, event stream and service-progress definition; no thresholds invented.

Independent verification: recompute denominator and starvation/liveness result from the immutable cohort/event records; check requeue/retry and pre-eligibility rejection/cancellation cases.

Negative schedule: H2-R4-A09, DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** same cohort snapshot and event stream produce the same denominator, attempts, progress and starvation outcome under the named policy revision and assumptions.

**Residual safe state:** fairness remains OWNER_UNKNOWN; no starvation-free or numeric fairness guarantee.

**Cross-role dependency:** H3 separately reviews liveness/fairness proof requirements. H1/O38 separately reviews whether telemetry/cohort outputs create observable privacy leakage.

**R5 text versus evidence:** **Mandatory R5 text change AND owner-approved cohort/event evidence.**

## 11. P2-05 — PeakReservation allocator-start guard

**Finding retained:** H2-R4-P2-05 / P2 / OPEN  
**H2 input anchors:** report lines 195–201; matrix §5.5. Upstream anchors recorded in those H2 inputs: §7.3 lines 413–428 and §11.2 lines 589–593.

### 11.1 Proposed R5 clause — PeakReservationV1

> Every compaction, generation build, cache expansion, hydration, WMA staging, host/device staging or other allocation contributing to a declared peak envelope MUST acquire an exact PeakReservationV1 before its first physical allocation. Each allocator entry point MUST atomically consume against the same owner-controlled reservation authority and dimension-specific residual.
>
> A child builder, callback, replay worker or device task MUST have an exact child reservation before it allocates. Parent cancellation MUST stop new child grants but MUST NOT release charges for a child that may still allocate, execute, callback or reconcile.
>
> Simultaneous builders MUST serialize or atomically partition the same applicable peak envelope so they cannot spend the same residual. Reservation insufficiency MUST deny/defer before allocation; allocate-then-account is prohibited.
>
> A reservation MUST bind the exact old/new generations, dirty block set, build/scratch/overlay needs, cache skin, WMA frontier/lineage, hydration/output, host/device staging and concurrent-builder identity, to the extent applicable. Every allocation MUST have one allocation identity and owner-issued release/settlement receipt.

### 11.2 Proposed fields

| Field | Meaning |
|---|---|
| `PeakReservationId` | Stable reservation identity |
| `OperationId` / `AttemptId` | Exact operation and builder attempt |
| `OldGeneration` / `NewGeneration` | Exact generation relation |
| `DirtySetDigest` | Exact dirty-block/change set |
| `BuilderId` / `ParentBuilderId` | Builder identity and parent/child relation |
| `DimensionId` / `UnitRef` | Resource dimension and owner-defined unit |
| `PeakBound` / `Reserved` / `Consumed` / `Residual` | Per-dimension reservation state; values UNKNOWN until approved |
| `AllocationId` | Exact physical/logical allocation identity |
| `ConcurrentBuilderSlot` | Owner-defined concurrency identity/limit |
| `ReservationFence` | Atomic admission/consume ordering position |
| `ReceiptRefs` | Grant, consume, allocation and release receipts |

### 11.3 State table

| State | Meaning | Allowed transition | Required evidence |
|---|---|---|---|
| `PLANNED` | Exact build/allocation plan exists | `RESERVATION_REQUESTED` | Generation/dirty-set/preimage bound |
| `RESERVATION_REQUESTED` | Owner evaluates peak envelope | `RESERVED` / `DENIED` | Owner grant or deny receipt |
| `RESERVED` | Per-dimension envelope held | `ALLOCATION_GATE_OPEN` | Atomic reservation revision/fence |
| `ALLOCATION_GATE_OPEN` | Allocation may consume only reserved residual | `CONSUMING` | CAS/owner-serialized consume before allocation |
| `CONSUMING` | Exact allocation identities created under reservation | `SETTLING` | Allocation receipts |
| `SETTLING` | Reconcile actual, retained, released and unknown charges | `SETTLED` / `RECONCILING` | Owner receipts and conservation |
| any | Reservation absent/insufficient | `DENIED` / `DEFERRED` | Must occur before allocation |
| any | Late child or callback arrives | Child reservation required | Parent residual/owner grant before allocation |
| any | Conflict or missing allocation receipt | `RECONCILING` / `QUARANTINED` | No timeout-based release |

### 11.4 Required invariants and evidence

- **PEAK-01:** No allocator entry point allocates without a prior exact reservation.
- **PEAK-02:** Reservation consume is atomic with respect to all concurrent builders for the shared envelope.
- **PEAK-03:** Each child/callback/replay/device allocation requires a child reservation before allocation.
- **PEAK-04:** Parent cancellation does not erase live child/late-callback charges.
- **PEAK-05:** Every allocation maps to one identity and one terminal release/retained receipt.
- **PEAK-06:** Peak overlap is evaluated independently per physical dimension and owner boundary.

Owner evidence: PeakReservation state contract; complete allocator/callback call-surface coverage; per-dimension reservation/allocation/release receipts; concurrency/child semantics; actual peak-overlap observations at physical boundaries where claimed.

Independent verification: compare all allocator paths to reservation-gate coverage; recompute reserved/consumed/residual balances; verify concurrent builders cannot double spend; inspect late callback and parent-cancel ordering; independently verify physical peak observations.

Negative schedules: H2-R4-A07, A08, A11 and A12, DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** every allocation path consumes a prior exact reservation; concurrent/child allocations cannot exceed owner-approved residual; every allocation is accounted exactly once; actual peak measurements are independently verified at the named physical boundary.

**Residual safe state:** insufficient or unknown reservation means deny/defer before allocation. No unreserved allocation, timeout-based release or unsupported peak-memory claim.

**Cross-role dependency:** H3 reviews reservation/admission/conservation ordering and generation pin/retirement. H1 separately reviews cache/deletion/privacy implications.

**R5 text versus evidence:** **Mandatory R5 text change AND owner/independent evidence.**

---

# Part C — Advisory measurement appendix

## 12. P3-01 — Versioned cohort measurement manifest

**Finding retained:** H2-R4-P3-01 / P3 / ADVISORY  
**H2 input anchors:** report lines 205–209; matrix §6.1. Upstream anchors recorded in those H2 inputs: §2.2 lines 96–104, §§11.3–11.4 lines 595–605 and §13 lines 743–750.

### 12.1 Proposed measurement appendix clause

> Before any performance/SLO claim is made, the measurement authority SHOULD publish a versioned cohort manifest binding workload inputs, request mix, concurrency distribution, hardware/topology, source/build/configuration fingerprints, cache/compaction/generation state, clock sources, measurement tools, run IDs and terminal outcome denominators.
>
> The cohort MUST include the declared treatment of completed, failed, denied, deferred, retried, cancelled and UNKNOWN work. Cold/warm cache and relevant compaction/pin states SHOULD be reported separately. Measurements MUST identify the clocks used for ingress-to-terminal and scheduled-to-terminal intervals, the sample sizes, uncertainty/confidence method and excluded records.
>
> Performance results MUST NOT imply a numeric SLO, capacity limit, fairness threshold or physical enforcement boundary unless the relevant owner has separately approved the metric, unit, cohort, limit and verifier. Observational results are not hard enforcement evidence.

### 12.2 Proposed manifest fields

| Field | Meaning |
|---|---|
| `ManifestId` / `ManifestRevision` | Stable versioned manifest |
| `WorkloadInputDigest` | Exact workload/input set |
| `RequestMix` / `ConcurrencyProfile` | Owner-declared cohort characteristics |
| `HardwareTopologyDigest` | Actual measured environment |
| `SourceBuildConfigDigest` | Exact build/toolchain/config provenance |
| `CacheCompactionState` | Cold/warm/dirty/pinned/compaction cohort state |
| `GenerationCut` | Exact source/generation scope |
| `ClockDomains` | Start/end and monotonic clock sources |
| `TerminalDenominators` | All declared terminal outcomes, including unknown/deferred/denied |
| `SampleCount` / `UncertaintyMethod` | Owner-approved sample/uncertainty description |
| `RunIds` / `RawEvidenceRefs` | Reproducible run and raw measurement references |
| `IndependentAnalysis` | Verifier/method/result |

No sample size, percentile target, confidence level, workload rate, CPU/RSS bound or fairness threshold is supplied by this proposal.

### 12.3 Evidence-only closure

This appendix normally does not require a new production state machine. It requires a versioned evidence protocol and independently reproducible analysis. R5 text changes are required only if an owner-approved measurement policy also changes an admission, resource, fairness or recovery contract.

**Negative schedule:** cohort definition changes mid-run or denied/deferred/unknown outcomes are omitted; DESIGN ONLY / NOT RUN.

**Exact proposed closure predicate:** every performance claim is reproducible from a complete versioned cohort manifest with transparent terminal denominators, exact environment fingerprints and independent analysis. This does not close P1/P2 or authorize an SLO.

**Residual safe state:** no quantitative performance/SLO claim; P3 remains advisory.

**Cross-role dependency:** H1/O38 remains separate for observable or sensitive telemetry; H3 has no automatic formal closure from a measurement report.

**R5 text versus evidence:** **Evidence protocol/appendix change normally sufficient.** No production state-machine change by itself.

## 13. Consolidated transition/receipt/invariant register

| Finding | Proposed primary object/state | Linearization or decision point | Required receipt | Minimum invariant | R5 text change? |
|---|---|---|---|---|---|
| P1-01 | CacheHitUseGuardV1; INVALIDATION_FENCING → DRAINING → INVALIDATED | Atomic guard acquisition and owner invalidation fence | Guard acquire/release/abort; invalidation and drain receipts | No validate-then-use after invalidation completion | YES |
| P1-02 | EgressIntentV1; PERMIT_CONSUMED_TICKET_PENDING; EgressTicketV1 | Durable intent; owner consume; ticket durable; possible-escape fence before send | Permit consume, ticket, egress boundary, terminal effect receipts | Every crash cut has same-attempt durable state; unresolved means no send/retry/release | YES |
| P1-03 | ResourceDispositionVectorV1; TERMINAL_* / RECONCILING | Owner claim-slice settlement and derived aggregate | Per-slice disposition and charge/release receipts | Conservation per owner/dimension; RETAINED/UNKNOWN never erased | YES |
| P1-04 | CompletionFrontierAttestationV1 / PhysicalBoundaryAttestationV1 | Owner-defined O31 frontier and O32 physical enforcement point | Owner topology, unit, enforcement, measurement and terminal receipts | Logical estimates cannot be physical enforcement | YES + owner evidence |
| P2-01 | QUIESCED / DRAIN_RECONCILING / DRAINED | AdmissionFenceCommit; complete blocker census / DRAINED commit | Fence, blocker inventory, owner drain receipts | QUIESCED ≠ DRAINED; no unknown blockers at DRAINED | YES |
| P2-02 | WorkBudgetVectorV1 | Atomic per-dimension reservation/debit | Parent/child grant, debit and settlement receipts | Conservation per dimension; no unlike-unit scalar | YES |
| P2-03 | EXPIRED_UNRESOLVED / RENEWED_VALID | Owner expiry and fresh renewal fence | Expiry, consume, renewal and terminal receipts | Expired permit never revived by historical reconciliation | YES |
| P2-04 | FairnessCohortV1 | Eligibility frontier/cohort snapshot | Policy revision, cohort and event receipts | Frozen denominator; logical requests ≠ attempts | YES |
| P2-05 | PeakReservationV1 | Atomic consume-before-allocate gate | Reservation, allocation, child and release receipts | No allocation without prior exact reservation | YES |
| P3-01 | MeasurementCohortManifestV1 | Frozen manifest before measurement window | Manifest, raw runs and independent analysis | No claim without reproducible denominator/environment | Usually evidence appendix |

## 14. Evidence acceptance matrix — mandatory contract versus external evidence

| Finding | Mandatory R5 contract amendment | External owner evidence only / after amendment | Independent verifier |
|---|---|---|---|
| P1-01 | Guard type, current-token/ACL/deletion binding, use lifetime, invalidation fence, drain semantics | Actual cache authority identity, guard receipts, invalidation event order, pin/reader census | Reconstruct linearization and zero-blocker drain |
| P1-02 | Egress intent, same-attempt pending state or atomicity boundary, ticket-before-send, no-release rules | Permit/egress/provider/sink journals, crash recovery receipts, worker fencing | Reconstruct every crash cut and no-free-retry property |
| P1-03 | Claim-slice vector, dispositions, aggregate derivation, separate effect/resource status | Owner-local charge/retained/release receipts, exact ledger data | Recompute vector and per-dimension conservation |
| P1-04 | O31/O32 typed evidence records, boundary/units/status classes and non-substitution | Actual owners, topologies, hard limits, measurements, failure actions and freshness | Independent measurement and worker/topology coverage |
| P2-01 | Separate QUIESCED/DRAINED states, common normal/blocked drain predicate | Actual blocker inventories, owner drain receipts, restore prerequisites | Recompute complete blocker census |
| P2-02 | Typed vector schema, value classes, parent/child states and conservation rules | Owner-defined units/budgets and grant/debit/settlement records | Per-dimension conservation and attempt binding |
| P2-03 | Expired vs historical/renewed permit states and send guard | Provider expiry, renewal and terminal receipts | Verify no use after expiry and exact renewal |
| P2-04 | Eligibility predicate/frontier, immutable cohort, request/attempt/progress split | Owner-approved fairness policy, frozen cohorts and scheduler event data | Recompute denominator/liveness claims |
| P2-05 | Peak reservation schema, atomic allocation-start gate, child/concurrent builder rules | Owner allocator inventory, actual allocation receipts and physical peak observations | Gate coverage and peak/conservation reconciliation |
| P3-01 | Usually no state-machine change; specify evidence schema if adopted | Complete cohort manifest, raw runs, samples, uncertainty and repeated analysis | Independent reproducibility |

An external evidence-only row cannot compensate for missing contract semantics. A contract amendment cannot substitute for actual owner evidence. Both are required where the table says both.

## 15. Cross-role dependencies and ordering

This proposal is H2-only.

- **H1 dependency:** Cache authorization, ACL/deletion/copy-fence semantics, disclosure permit, sink/recipient trust, possible-escape security and O38 remain H1/project-owner scope. H2 state/resource language does not grant privacy/security approval.
- **H3 dependency:** Totality and consistency of state machines, crash-cut completeness, replay, generation/pin ordering, coordinator/resource conservation and fairness/liveness proofs require independent H3 review where assigned. H2 proposal text is not a formal proof.
- **Owner dependency:** The relevant actual owner must identify itself, its authority incarnation, its unit, boundary, evidence and receipt semantics. H2 cannot appoint owners or infer their limits.
- **H0 dependency:** H0 decides whether proposed clauses belong in an integrated R5 successor, whether owner evidence is sufficient and whether technical disposition changes. Report-quality acceptance is separate.

No H1/H3 finding ID or status is assigned here because those inputs are outside this task's allowed scope.

## 16. Required non-claims and no-go defaults

The following are explicit:

1. This is an R5 amendment proposal only, not an integrated R5 successor.
2. All clauses remain PROPOSED / DESIGN ONLY / NOT APPROVED / NOT FROZEN.
3. P0=0 / P1=4 / P2=5 / P3=1 are preserved; all P1/P2 findings remain OPEN and P3 remains advisory.
4. The source technical disposition remains MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN.
5. No owner, issuer, verifier, physical boundary, unit, numeric budget, CPU/RSS/P95 limit, throughput target, fairness weight, SLO or freshness period is invented.
6. OWNER_UNKNOWN, UNIT_UNKNOWN, LIMIT_UNKNOWN, BOUNDARY_UNKNOWN, NOT_APPROVED and NOT_MEASURED remain explicit until owner evidence exists.
7. Logical estimates do not prove physical enforcement. Pressure/observational telemetry does not prove hard caps. Unlike resource units are not summed.
8. All adversarial schedules and closure predicates are DESIGN ONLY / NOT RUN.
9. No H1 security/privacy/O38 verdict, H3 formal verdict, owner approval, implementation authorization or Gate 3 pass is issued.
10. Gate 3 remains NOT PASSED; Stage B remains NOT STARTED / NO-GO; disposable target remains NOT QUALIFIED; Stage C remains EXCLUDED.
11. No source/code/schema/DDL/SQL/DB/tests/proofs/model-check/build/benchmark/runtime/host/VM/network/restore/deploy/service/indexing work was performed.
12. No existing R4 report or R4 closure matrix was modified.

**Final proposal disposition:** submit for H0, owner, H1 and H3 review as candidate R5 resource/SRE clauses. No technical finding is closed and no implementation or adoption authority is granted.


# Appendix C — H3 R5 formal amendment proposal (verbatim; SHA-256 e8de906088610fe0d957a0e44c1378998c824444133cfe4a870e295ec5d6f9d6)

# H3 R5 Formal Correctness Amendment Proposal — Graph Core + Memory/WMA

**Artifact ID:** AMAI-H3-R5-FORMAL-AMENDMENT-PROPOSAL-20261124  
**TaskCtl:** AMAI-20261124-6fbee06a  
**Parent:** AMAI-20261111-8091f46a  
**Role:** H3 — formal correctness, state-machine contracts, scalar oracle and test architecture  
**Date:** 2026-11-24  
**Class:** design-only normative amendment proposal; based exclusively on the two exact H3 R4 artifacts below  
**Recommendation:** MODIFY / WITHHOLD NORMATIVE FREEZE  
**Findings:** P0=0 / P1=6 / P2=5 / P3=0; F01–F11 all OPEN  
**Schedules:** H3-R4-A31 through H3-R4-A41 — DESIGN ONLY / NOT RUN  
**Implementation / test / fixture / proof / model-check / benchmark / runtime:** NOT RUN  
**Gate 3:** NOT PASSED  
**Stage B:** NOT STARTED / NO-GO  
**Target:** NOT QUALIFIED  
**Stage C:** EXCLUDED

---

## 1. Purpose, custody and evidence boundary

This proposal translates exactly the eleven findings in the completed H3 R4 formal review and accepted H3 closure/evidence matrix into proposed normative R5 contract language and evidence requirements. It is not a new R4 audit, cross-role review, implementation authorization, proof, test result or acceptance. H0 retains sole authority for the project's final technical disposition.

### 1.1 Sole input 1 — H3 R4 formal review

- Path: `architecture-renewal/h3/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_H3_FORMAL_REVIEW_20261123.md`
- SHA-256: `cd69aa078ea27270cd7f56a37b54b028dbb26ec84f4a1a78dcdf7c1b46f9a16d`
- 397 physical lines; 41,730 bytes; regular/0600; inode 113118877; device 66306; nlink 2.

### 1.2 Sole input 2 — H3 accepted closure/evidence matrix

- Path: `architecture-renewal/h3/84_R4_FORMAL_FINDINGS_CLOSURE_EVIDENCE_MATRIX_H3_20261124.md`
- SHA-256: `1ce5da8a2786b19a8b62f00ae5bd945b80887d3f39b10bf1b7ad401871c807c0`
- 1,347 physical lines; 68,594 bytes; regular/0600; inode 111020166; device 66306; nlink 1.

Both inputs were acquired through one official atomic READ-lease operation. Each was read sequentially from line 1 to its last line. The report returned empty EOF at offset 398; the matrix returned empty EOF at offset 1,348. Six-field PRE/POST vectors matched exactly (SHA, lines, bytes, type, mode, inode/device/link metadata). Both READ leases were released and independent exact-path lock census returned no lock for either input before this output was created. The output path was verified absent before creation.

### 1.3 Exclusions

No integrated R4 draft; no H1/H2 report, matrix or R5 proposal; no H0 synthesis; no R3; no source/code/schema/DDL/SQL/database/test/fixture/proof/benchmark/build/runtime/service/network/host/VM/restore/deployment/indexing artifact was read or used.

Crosswalk R2 D2 physical lines 201–386 and all derivatives remain excluded. No other project file is authorized as an input or output by this task.

### 1.4 Evidence vocabulary

| Class | Meaning | Does not establish |
|---|---|---|
| CONTRACT | Normative field/state/guard/transition/identity/receipt definition | Implementation conformance |
| OWNER EVIDENCE | Durable record from the authority that owns the asserted state/effect | Independent completeness or correctness |
| INDEPENDENT VERIFICATION | Separate reconstruction and recomputation of owner evidence/predicate | H0 acceptance by itself |
| EXECUTION EVIDENCE | Result from a later explicitly authorized, pinned, isolated run | Not produced here |
| UNKNOWN | Not supplied by the sole inputs or not independently evidenced | Must never be treated as PASS or zero |

An absent contract rule cannot be repaired by a signature or evidence record. Conversely, a contract proposal is not an executed test. Owners, issuers, units, limits, thresholds, clocks, numeric budgets and physical boundaries remain UNKNOWN unless the two sole inputs explicitly specify them. This proposal does not invent those facts.

### 1.5 Finding ledger preserved

| ID | Severity | Subject | State |
|---|---:|---|---|
| F01 | P1 | OperationBindingV1 canonical codec | OPEN |
| F02 | P1 | Authority-candidate completeness witness | OPEN |
| F03 | P1 | Coordinator mixed-settlement terminal algebra | OPEN |
| F04 | P1 | Permit/capacity/EgressTicket/EffectState crash composition | OPEN |
| F05 | P1 | Cache validation-to-use linearization | OPEN |
| F06 | P1 | Total restore and rollback transitions | OPEN |
| F07 | P2 | Taint lattice and join algebra | OPEN |
| F08 | P2 | Parent/child resource conservation | OPEN |
| F09 | P2 | WMA Top-K / CompletionProof frontier | OPEN |
| F10 | P2 | Fairness/liveness cohort | OPEN |
| F11 | P2 | Scalar oracle and traceability | OPEN |

No finding is added, removed, merged, split, renumbered, downgraded or closed. No cross-role severity tally is calculated.

## 2. Common normative R5 requirements

These proposed rules apply to all findings.

1. **Exact identity/version binding.** Every binding, snapshot, receipt, pin, allocation, restore attempt, proof and oracle event identifies the exact operation/object, attempt, generation, owner, recipient and schema version relevant to it. Reuse across a different identity is rejected unless explicitly specified.
2. **Canonical digest.** A digest requires a canonical byte preimage, domain separation, codec/schema version and explicit inclusion/exclusion rules. A bare hash is insufficient.
3. **No inferred success.** Timeout, missing response, process exit, socket close, dequeue, transport ACK or coordinator summary does not substitute for an owner receipt or protected-use commit.
4. **Replay/conflict.** Same-key/same-digest duplicate receipt is idempotent. Same-key/different-digest receipt is a conflict; it cannot overwrite accepted state.
5. **Total transitions.** Each declared state/event pair is a guarded legal transition, explicit rejection, or conservative UNKNOWN/RECONCILING transition. An omitted edge is not implementation discretion; it fails closed.
6. **Authoritative owner.** Each fact has one declared source-of-truth owner. Coordinator aggregation does not invent owner state from cache, elapsed time, partial enumeration or assertion.
7. **Independent reconstruction.** A verifier reconstructs candidate sets, owner vectors, frontiers and ledgers from authoritative evidence rather than trusting the author's summary.
8. **Exact revision.** Evidence/disposition applies only to the exact successor hash under review; it does not transfer to a later hash.
9. **Conservative status.** Partial, unknown, stale, conflicting or noncanonical evidence cannot promote to a more permissive state. Unknown remains UNKNOWN / NO-GO.

## 3. F01 — P1 — OperationBindingV1 canonical codec

**H3 anchors:** review §3 F01, §4 F01, §5 item 1, H3-R4-I01, A31.  
**R4 anchors recorded in the review:** §§4.1–4.2, lines 152–187; R4-01–R4-03.

### 3.1 Gap retained

R4 names immutable operation binding, typed presence states, fixed field IDs, canonical collections and domain-separated digest. It does not instantiate enough of the field registry and byte grammar for independent implementations to produce and accept exactly one encoding.

### 3.2 Proposed normative contract

> OperationBindingV1 MUST have one canonical typed representation. Every field MUST be validated against an immutable versioned field registry. Missing required fields, duplicate field IDs, invalid tags, overflow, unknown critical fields, noncanonical ordering, ambiguous absent/null/default values and trailing bytes MUST be rejected.
>
> The registry MUST assign every identity-bearing member a stable field ID/name, wire type, requiredness/presence rule, criticality, value domain, canonical encoding, comparator and version applicability. Field IDs MUST NOT be inferred from struct layout or input order.
>
> Optional values MUST use explicit VALUE / NOT_APPLICABLE / UNKNOWN discriminants. Each variant MUST define payload shape and reason-code registry. Absent, null, empty, zero and default remain distinct unless the registry explicitly defines equivalence.
>
> Variable-length fields MUST have one framing/length encoding. Integers MUST define signedness, width, range and overflow rejection. Text identifiers MUST define byte encoding and normalization. Every collection MUST define deterministic ordering and duplicate treatment.
>
> The digest MUST bind the schema/codec version and the full canonical identity-bearing field sequence under a domain-separated preimage. Nested digests and fields MUST have explicit include/exclude rules. Every grant, permit, effect, ticket and receipt MUST bind to the exact canonical digest and version.

### 3.3 Typed field descriptors

| Type | Required members | Contract role |
|---|---|---|
| OperationBindingSchemaV1 | schema_version, codec_version, field_registry_id/digest, digest_domain | Pins grammar |
| OperationBindingFieldDescriptorV1 | assigned_field_id, stable_name, wire_type, requiredness, criticality, presence_union, value_domain, sort_rule, normalization_rule, version_range | Describes each field |
| OperationBindingFieldValueV1 | assigned_field_id, presence_tag, value_payload or reason_code, schema_version | One typed value |
| OperationBindingCanonicalBytesV1 | schema_version, registry_digest, ordered_entries, canonical_bytes_digest | Canonical representation |
| OperationBindingValidationResultV1 | binding_digest, validation_version, decision, rejection_reason | Accept/reject result |

Actual field IDs, enum members, widths/ranges, text normalization, comparators and digest preimage membership are UNKNOWN until assigned in the authoritative schema registry. Their absence blocks normative freeze.

### 3.4 State/transition and linearization

| State | Event/guard | Next state | Effect |
|---|---|---|---|
| UNPARSED | bytes received | PARSING | Resolve declared version only |
| PARSING | registry/version valid | VALIDATING | Parse without defaults/coercion |
| PARSING | registry/version unknown | REJECTED_UNKNOWN_VERSION | No digest accepted |
| VALIDATING | every descriptor satisfied | CANONICALIZING | Canonical order/framing |
| VALIDATING | duplicate/missing/overflow/invalid tag | REJECTED_INVALID | No downstream use |
| CANONICALIZING | bytes unique and canonical | DIGESTING | Compute domain digest |
| DIGESTING | preimage complete | ACCEPT_CANONICAL | Publish immutable binding |
| DIGESTING | preimage ambiguity | REJECTED_NONCANONICAL | Fail closed |
| ACCEPT_CANONICAL | exact digest/version attached to attempt | BOUND_TO_ATTEMPT | Bind once |
| BOUND_TO_ATTEMPT | changed identity/digest | REJECTED_BINDING_MISMATCH | No replay as old attempt |

**Linearization point:** successful validation + canonical byte/digest commit. A parsed in-memory structure is not yet an authoritative binding.

### 3.5 Invariants and schedule

**H3-R4-I01:** one logical binding has exactly one canonical byte encoding and digest; ambiguous/noncanonical encodings are rejected.

Subproperties: determinism; all identity fields included; schema version domain-separated; no host-specific coercion; changed binding cannot replay the prior attempt.

**H3-R4-A31 (DESIGN ONLY / NOT RUN):** reorder logically equivalent maps/arrays; mutate field IDs, tags, string encoding, lengths, absent/null/empty, duplicates, overflow and trailing bytes. Valid equivalent values must produce identical bytes/digest; malformed forms must be rejected.

### 3.6 Scalar oracle, evidence and closure

Oracle outputs: ACCEPT_CANONICAL, REJECT_INVALID, REJECT_NONCANONICAL, REJECT_UNKNOWN_CRITICAL_VERSION, REJECT_BINDING_MISMATCH. It checks canonical round-trip, determinism, identity completeness and negative encodings.

Owner evidence: approved field registry, enum/reason codes, width/ranges, normalization/comparator, digest preimage and immutable vectors. Independent verifier: independently reconstruct registry/preimage, recompute positive vectors and reject every malformed vector.

- **Mandatory contract:** registry, byte grammar, union tags, ranges, comparator, digest and rejection semantics.
- **Evidence-only:** approved registry artifact, vectors, independent recomputation.
- **Closure predicate:** all required descriptors specified; every positive/negative vector independently agrees; H0 accepts exact successor/evidence.
- **NO-GO:** missing registry information → REJECT/UNKNOWN, never permissive fallback.

## 4. F02 — P1 — Authority-candidate completeness witness

**H3 anchors:** review §3 F02, §4 F02, §5 item 2, H3-R4-I02, A32.  
**R4 anchors recorded in the review:** §§4.3–4.4, lines 189–211.

### 4.1 Gap retained

A digest of candidates already observed does not prove that the candidate universe is complete. An upstream omission can disappear from both the list and its UNKNOWN classification.

### 4.2 Proposed normative contract

> Authority candidate completeness MUST be established against an authoritative immutable enumeration root. A coordinator MUST NOT infer completeness from a local array, successful endpoint response, mutable list, cache or digest of candidates it happened to receive.
>
> A completeness witness MUST bind the operation attempt to one registry identity/incarnation and one monotonic snapshot epoch/revision. It MUST include a snapshot-consistent page/cursor chain, authenticated page linkage, explicit end-of-universe proof, complete candidate-universe commitment, per-candidate APPLICABLE / NOT_APPLICABLE / UNKNOWN classification, applicability-rule version, explicit exclusion reasons and exact witness digest.
>
> The final page MUST prove that no further page exists under that same snapshot. Missing, duplicate or forked pages, inconsistent epochs, absent terminal proof, stale roots or candidate-set mutation invalidate the witness.
>
> The witness MUST be independently verifiable from the authoritative root and enumeration evidence. A receipt from the same component that constructed the list is not proof that the source universe was exhausted.
>
> A registry change that can affect the candidate universe invalidates the prior witness unless a separately specified monotonic delta proof closes the change. No grant, commit or serving decision may rely on incomplete, stale, conflicting or unverifiable completeness evidence.

### 4.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| AuthorityRegistryRootV1 | registry_identity, incarnation, root_version, epoch, root_digest | Immutable enumeration root |
| AuthorityRegistrySnapshotV1 | root_ref, snapshot_id, epoch, snapshot_digest, attempt_ref | Snapshot binding |
| AuthorityCandidatePageV1 | snapshot_ref, page_id/cursor, predecessor_ref, successor_cursor, page_digest, entries | One page |
| AuthorityCandidateEntryV1 | candidate_identity, applicability, rule_version, exclusion_reason, binding_digest | Classification |
| AuthorityEnumerationCompletionV1 | snapshot_ref, final_page_ref, end_of_universe_proof, page_chain_digest, complete_candidate_digest, count_if_defined | Enumeration closure |
| AuthorityCandidateCompletenessWitnessV1 | root_ref, snapshot_ref, completion_ref, candidate_digest, issuer_ref, verifier_ref, witness_digest, attempt_ref | Composite proof |
| AuthorityWitnessValidationV1 | witness_ref, checked_epoch, decision, invalidation_reason | Verifier result |

Actual registry authority, epoch semantics, candidate identity domain, page/cursor protocol, terminal proof mechanism, issuer and verifier remain UNKNOWN until assigned by the relevant authority. This proposal invents none.

### 4.4 State/transition table

| State | Event/guard | Next state | Required effect |
|---|---|---|---|
| NO_SNAPSHOT | authoritative root available | SNAPSHOT_PINNED | Bind root/epoch/attempt |
| SNAPSHOT_PINNED | first page matches snapshot | ENUMERATING | Start page chain |
| ENUMERATING | valid next page linked | ENUMERATING | Append candidates |
| ENUMERATING | valid terminal proof | ENUMERATION_CLOSED | Freeze page chain |
| ENUMERATING | missing/forked/duplicate page | INCOMPLETE | No grant |
| ENUMERATION_CLOSED | every candidate classified | CLASSIFIED | Freeze exclusions/rules |
| CLASSIFIED | independent reconstruction succeeds | WITNESS_VALID | Allow exact-epoch use |
| CLASSIFIED | root/chain cannot be reconstructed | WITNESS_UNKNOWN | Fail closed |
| WITNESS_VALID | relevant registry epoch changes | STALE | Invalidate dependent decisions |
| WITNESS_VALID | exact attempt consumes witness | WITNESS_CONSUMED | Bind use to digest |
| INCOMPLETE / STALE / UNKNOWN | grant or commit requested | REJECTED | No grant/commit |

**Linearization point:** authoritative root, full cursor/page chain, end proof and candidate classifications are pinned to one immutable snapshot and independently validated. The coordinator's local list is not this point.

### 4.5 Invariant, schedule and oracle

**H3-R4-I02:** authority candidate completeness is independently verifiable against a monotonic authoritative enumeration root and end-of-universe proof.

Subproperties: root/epoch binding; nonforked complete page chain; terminal proof; explicit classification for every candidate; anti-rollback; independent reconstruction.

**H3-R4-A32 (DESIGN ONLY / NOT RUN):** omit a middle page while keeping a local digest well-formed; duplicate/fork a cursor; remove the terminal proof; omit a candidate; replay an older epoch; mutate the universe between validation and grant. Expected result: reject incomplete/stale witness, no grant.

Oracle outputs: COMPLETE_VALID, INCOMPLETE, FORKED, STALE, UNKNOWN or INVALID. Assert every authoritative candidate is present once, terminal proof closes the universe, and relevant epoch drift invalidates the witness.

### 4.6 Evidence and closure

**Owner evidence:** authoritative root/incarnation, snapshot/epoch, all pages/cursors, terminal proof, complete candidate set/classifications, applicability-rule version and authenticated receipts.

**Independent verification:** reconstruct chain and set from root; recompute digest/count where defined; verify exclusions and currentness at downstream use. Replaying the coordinator's candidate array is insufficient.

- **Mandatory contract:** root/snapshot, page chain, end proof, classifications, anti-rollback, invalidation and verifier procedure.
- **Evidence-only:** actual registry/page receipts and independent reconstruction.
- **Closure:** independent proof of full universe and currentness for exact attempt, then H0 decision.
- **NO-GO:** incomplete/stale/unknown witness → UNKNOWN / NO GRANT.

---

## 5. F03 — P1 — Coordinator mixed-settlement terminal algebra

**H3 anchors:** review §3 F03, §4 F03, §5 item 3, H3-R4-I03, A33.  
**R4 anchors recorded in the review:** §§6.2–6.4, lines 289–341; R4-04–R4-06.

### 5.1 Gap retained

Owner-local outcomes include GRANTED, CONSUMED, RETAINED, RELEASED, DENIED_NO_GRANT, UNKNOWN and QUARANTINED. The coordinator does not define its terminal representation for every complete mixed vector.

### 5.2 Proposed normative contract

> The coordinator MUST preserve the full per-owner settlement vector and derive terminal status deterministically from that vector. It MUST NOT collapse a mixed CONSUMED / RETAINED / RELEASED result into a scalar that loses owner, claim, allocation, unit or quantity.
>
> Each owner receipt MUST bind the exact attempt, authority, claim/reservation, allocation, unit/quantity, state and immutable receipt digest. A vector is complete only when every required owner has one authenticated, nonconflicting result.
>
> R5 MUST distinguish at least: all released; denied with proven absence of grants; consumed; retained; mixed-but-fully-settled; unresolved/unknown; and conflicting/quarantined. Mixed consumed/retained/released outcomes are a valid mixed-settled result, never DENIED_NO_GRANTS.
>
> Same-key/same-digest replay is idempotent. Same-key/different-digest receipt is a conflict and cannot overwrite prior state. Late receipts reconcile against the same attempt. RECONCILING exits only when the complete owner vector is consistent and independently checkable. Compensation cannot erase an obligation or turn a possible grant into DENIED_NO_GRANTS without owner proof.

### 5.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| OwnerSettlementKeyV1 | attempt_ref, authority_identity, claim_identity, allocation_identity | Exact owner key |
| OwnerSettlementReceiptV1 | key_ref, owner_state, quantity, unit_ref, receipt_version, digest | Immutable outcome |
| CoordinatorSettlementVectorEntryV1 | key_ref, accepted_receipt_ref, digest, settlement_state | One entry |
| CoordinatorSettlementVectorV1 | attempt_ref, required_owner_set_ref, entries, completeness_ref, vector_digest | Complete/partial vector |
| CoordinatorTerminalClassV1 | terminal_class, vector_digest, unresolved_keys, conflict_refs | Aggregate |
| SettlementReconciliationRecordV1 | attempt_ref, prior_vector_digest, late_receipt_ref, decision, new_vector_digest | Late/replay handling |

Actual owner identities, units and quantities remain UNKNOWN unless supplied by the authority.

### 5.4 State/transition table

| Coordinator state | Event/guard | Next state | Required effect |
|---|---|---|---|
| PARTIAL_GRANTED | exact owner grant | PARTIAL_GRANTED / RECONCILING | Append owner result |
| DENIED_WITH_POSSIBLE_GRANTS | possible grant exists | COMPENSATING | Cannot declare no grants |
| COMPENSATING | owner release/consume/retain receipt | RECONCILING | Update that owner only |
| RECONCILING | same-digest replay | RECONCILING or unchanged terminal | Idempotent |
| RECONCILING | same key, changed digest | CONFLICT / QUARANTINED | Freeze aggregate |
| RECONCILING | required owner missing/unknown | RECONCILING | No terminal |
| RECONCILING | complete all-release vector | TERMINAL_RELEASED | Preserve vector |
| RECONCILING | complete proven no-grant vector | DENIED_NO_GRANTS | Preserve proof |
| RECONCILING | complete consumed vector | TERMINAL_CONSUMED | Preserve quantities |
| RECONCILING | complete retained vector | TERMINAL_RETAINED | Preserve quantities |
| RECONCILING | complete mixed vector | TERMINAL_MIXED_SETTLED | Preserve every owner entry |
| UNKNOWN / CONFLICT | new attempt requested | REJECTED | No new attempt |

**Linearization point:** complete required owner set plus one nonconflicting terminal receipt per owner, committed as immutable vector and aggregate class.

### 5.5 Invariant, schedule and oracle

**H3-R4-I03:** every coordinator terminal result is a deterministic function of the complete owner settlement vector; mixed outcomes are never collapsed.

Subproperties: one result per owner/claim/attempt; complete owner set; mixed preservation; conflict safety; duplicate idempotence; no unsafe terminal.

**H3-R4-A33 (DESIGN ONLY / NOT RUN):** permute RELEASED + CONSUMED + RETAINED results; delayed grant after denial; duplicate and changed receipts; compensation before delayed receipt. Expected: immutable correct vector or RECONCILING/UNKNOWN; never double release/consume or false DENIED_NO_GRANTS.

Oracle: deterministic aggregate function, complete-set predicate, per-owner quantity accounting, replay/conflict handling and explicit terminal class.

### 5.6 Evidence and closure

**Owner evidence:** per-owner state/receipt, exact attempt/key/allocation, quantity/unit, consume/release/retain/deny proof and late compensation result.

**Independent verification:** reconstruct required owner set, validate each receipt, recompute vector and aggregate class, replay duplicates/conflicts.

- **Mandatory contract:** vector key, complete-owner predicate, aggregate mapping, mixed semantics and late/replay/conflict guards.
- **Evidence-only:** actual owner receipts and independent reconstruction.
- **Closure:** every complete vector has one deterministic terminal class; partial/conflicting vectors remain nonterminal; H0 accepts.
- **NO-GO:** partial/unknown vector → RECONCILING / no new attempt / no unsafe release.

---

## 6. F04 — P1 — Permit/capacity/EgressTicket/EffectState crash composition

**H3 anchors:** review §3 F04, §4 F04, §5 item 4, H3-R4-I04, A34.  
**R4 anchors recorded in the review:** §§6.5–6.7, lines 342–408; R4-A08; R4-03, R4-07–R4-09.

### 6.1 Gap retained

Separate records are named, but the full product-state/recovery table at each durable-write/crash boundary is absent, especially after one-use permit consumption and before durable ticket.

### 6.2 Proposed normative contract

> A recipient effect MUST be authorized by one same-attempt composite guard across disclosure permit, provider capacity, EffectState, durable submit intent and EgressTicket. Exact attempt, recipient, payload digest and idempotency key MUST agree across all records.
>
> Durable EgressTicket and required submit-intent/possible-escape record MUST commit before dispatch. Where records are owned by separate authorities, R5 MUST enumerate each intermediate product state and the authoritative recovery query/receipt.
>
> Timeout, missing ACK, process death or socket reset after a possible external-effect boundary is POSSIBLY_ESCAPED/UNKNOWN until exact same-attempt owner evidence resolves it. Absence of a local ticket is not proof of NO_SUBMIT if dispatch could have crossed an unrecorded boundary.
>
> Permit/capacity MUST NOT be released and a new attempt/key MUST NOT be issued while a possible escape, consumed permit, unknown owner state or conflict remains.
>
> FENCED_PENDING_RECONCILIATION MUST be a first-class state with explicit ingress/exit guards and must retain all unresolved charges, permits, effects and receipt obligations.

### 6.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| RecipientEffectAttemptV1 | operation_binding_digest, attempt_identity, recipient, payload_digest, idempotency_key | Composite attempt |
| DisclosurePermitStateV1 | permit_identity, attempt_ref, one_use_state, owner_receipt_ref | Disclosure authority |
| CapacityPermitStateV1 | permit_identity, allocation_identity, quantity, unit_ref, state, owner_receipt_ref | Capacity |
| EffectStateV1 | attempt_ref, recipient, effect_state, possible_escape_state, transition_receipt | Per-recipient effect |
| EgressSubmitIntentV1 | attempt_ref, payload_digest, recipient, durable_intent_state, digest | Submit intent |
| EgressTicketV1 | attempt_ref, recipient, payload_digest, idempotency_key, ticket_digest, durable_commit_receipt | Durable ticket |
| SinkEffectReceiptV1 | attempt_ref, sink_identity, outcome, effect_digest, owner_receipt_digest | Sink result |
| CompositeEgressCommitV1 | attempt_ref, permit_ref, capacity_ref, effect_ref, intent_ref, ticket_ref, guard_digest | Same-attempt guard |
| EgressReconciliationRecordV1 | attempt_ref, observed_cut, possible_escape_class, owner_queries, resolution_receipts | Recovery |

Owner/issuer, provider units, expiry, clock source, physical capacity boundary and limits remain UNKNOWN unless supplied.

### 6.4 Composite-state/crash table

| Phase | Permit | Capacity | Egress/effect | Crash result and guard |
|---|---|---|---|---|
| C0 no reservation | no consume | no reservation | no intent/ticket | Same attempt may start |
| C1 reserved | reserved | GRANTED | not submitted | Continue same attempt |
| C2 consume requested | request pending | request pending or GRANTED | no ticket | Reconcile; no dispatch |
| C3 one owner consumed | CONSUMED/UNKNOWN | GRANTED/requested/UNKNOWN | no ticket | FENCED_PENDING_RECONCILIATION |
| C4 both owners committed | CONSUMED | CONSUMED | no durable intent/ticket | Persist intent/ticket; no dispatch |
| C5 intent durable | CONSUMED | CONSUMED | intent durable, ticket absent | Reconcile ticket; dispatch closed |
| C6 ticket durable | CONSUMED | CONSUMED | intent + ticket durable | Dispatch only after composite guard |
| C7 possible escape | retained/consumed | retained/consumed | dispatch may have escaped; sink unresolved | Fence; no new attempt/release |
| C8 sink terminal | exact owner result | exact owner result | matching sink receipt | Close exact attempt if all guards pass |
| C9 conflict/unknown | conflicting/unknown | conflicting/unknown | ambiguous receipt | QUARANTINED / no release |

R5 must state actual commit order, atomicity and authoritative recovery query for each cut; this proposal does not assume transactions span independent owners.

**Linearization point:** same-attempt composite guard validates and commits disclosure permit, provider-capacity state, EffectState, submit intent and durable EgressTicket before dispatch.

### 6.5 Invariant, schedule and oracle

**H3-R4-I04:** egress cannot open until the exact composite guard passes; every crash boundary has same-attempt reconciliation.

**H3-R4-A34 (DESIGN ONLY / NOT RUN):** crash after every separate reservation/consume/intent/ticket durable write, then restart with delayed/duplicate/conflicting receipts. Expected: same-attempt reconciliation; no dispatch before ticket/intent; no release or new key while possible escape unresolved.

Oracle models product state, exact identity tuple, possible escape, durable cuts, owner receipts and dispatch guard. It asserts every cut maps to a safe state and unknown escape never becomes NO_SUBMIT by timeout.

### 6.6 Evidence and closure

**Owner evidence:** permit state, capacity charge, EffectState, intent, ticket, dispatch boundary and sink/NO_SUBMIT receipts all bound to same attempt.

**Independent verification:** reconstruct durable order across owners; verify identities; establish ticket/intent precede dispatch; check every cut and reject timeout-as-NO_SUBMIT.

- **Mandatory contract:** composite schema, durable order, cut table, escape semantics, same-attempt recovery and no-release/no-new-attempt guards.
- **Evidence-only:** owner receipts, transaction/durability evidence, chronology and independent reconstruction.
- **Closure:** total cross-machine crash table and independently verified no-send/no-release guard.
- **NO-GO:** unresolved cut → FENCED_PENDING_RECONCILIATION / POSSIBLY_ESCAPED / NO RELEASE / NO NEW ATTEMPT.

## 7. F05 — P1 — Cache hit validation-to-use linearization

**H3 anchors:** review §3 F05, §4 F05, §5 item 5, H3-R4-I05, A35.  
**R4 anchors recorded in the review:** §7.6, lines 446–462; R4-13, R4-17 and R4-A16.

### 7.1 Gap retained

A hit may validate a currentness token and then use the cached value after deletion, ACL or generation invalidation wins. Fill/publication serialization does not automatically serialize the validation-to-use interval.

### 7.2 Proposed normative contract

> Every protected cache hit MUST acquire one linearized currentness-use right that remains valid through protected consumption. An initial token equality check is not sufficient authorization for later expansion, score, count, hydration or observable output.
>
> The proposed R5 form is an immutable owner-issued `CacheHitUsePinV1` bound to exact cache key, entry digest, generation/currentness token, ACL/policy/deletion frontier, consumer operation, attempt and protected-use scope. The pin linearizes the hit before invalidation and remains visible to drain/reclamation accounting until released.
>
> The cache authority MUST order pin acquisition and invalidation. If invalidation linearizes first, pin acquisition fails. If pin acquisition linearizes first, the hit may complete only within the exact pinned scope. Invalidation/drain MUST wait for or fence that pin before reclaiming or claiming no protected consumer remains.
>
> Expiry, revocation, scope loss or generation change before protected consumption rejects the use. A compare-and-use commit is an acceptable alternative only if it provides the same atomic ordering at final use and defines its own linearization/evidence.

### 7.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| CacheHitUseKeyV1 | cache_key_digest, entry_digest, attempt_ref, consumer_scope_digest | Exact use |
| CacheHitCurrentnessTokenV1 | generation_token, ACL_frontier, policy_frontier, deletion_high_water, source_version_refs | Currentness |
| CacheHitUsePinV1 | use_key_ref, token_ref, owner_ref, pin_state, scope_digest, acquisition_receipt, validity_condition | Pinned right |
| CacheInvalidationRecordV1 | invalidation_identity, affected_scope, next_token, linearization_receipt | Invalidation |
| CacheHitUseCompletionV1 | pin_ref, protected_use_digest, completion_receipt, release_receipt | Completion |
| CacheHitUseDecisionV1 | use_key_ref, decision, reason, observed_token, invalidation_order | Oracle result |

Actual token component registry, issuer, owner, clock, expiry rule and physical pin boundary remain UNKNOWN where not specified by the source inputs.

### 7.4 State/transition table and linearization

| State/event | Guard | Next state/effect |
|---|---|---|
| LOOKUP → VALIDATING | entry/key match | Read exact token/scope |
| VALIDATING → PIN_REQUESTED | all currentness/admission checks pass | Request exact pin |
| VALIDATING → HIT_REJECTED | mismatch/unknown/stale | No protected use |
| PIN_REQUESTED + invalidation first | invalidation linearized first | HIT_REJECTED |
| PIN_REQUESTED + pin first | exact token still current | PINNED_FOR_USE |
| PINNED_FOR_USE → IN_USE | scope/attempt exact, pin valid | Protected use begins |
| IN_USE → USE_COMPLETED | pin valid through use | Record completion |
| USE_COMPLETED → PIN_RELEASED | matching release receipt | Remove outstanding pin |
| Invalidation after pin | pin already won | DRAINING_OR_WAITING; account for pin |
| Any pin + expiry/revocation/scope loss before use | validity no longer holds | reject/fence |
| Any state + conflicting receipt | identity/digest mismatch | QUARANTINED |

**Linearization point:** serialized acquisition of `CacheHitUsePinV1` against the currentness token. The pin covers the full protected-use interval.

### 7.5 Invariant, schedule and oracle

**H3-R4-I05:** cache-hit token validation remains valid through protected consumption by a linearized pin or equivalent compare-and-use guard.

Subproperties: exact binding; invalidation ordering; earlier pin accounted through use; post-loss use rejected; every live pin contributes to drain/reclaim.

**H3-R4-A35 (DESIGN ONLY / NOT RUN):** pause after token validation but before use; linearize deletion/ACL/generation invalidation; resume. Expected: reject, unless an exact pre-invalidation pin remains valid through use.

Oracle models hit/use/invalidation order, pin lifecycle and drain count. It must show only two legal outcomes: invalidation wins → reject; pin wins → complete under exact scope. There is no stale-serve third path.

**Owner evidence:** currentness token/frontiers, pin receipt, invalidation receipt, protected-use completion, release receipt and drain accounting.  
**Independent verification:** reconstruct event order and token; prove the pin remained valid through actual protected use; reproduce invalidation-first rejection.

- **Mandatory contract:** pin/compare-and-use protocol, scope, ordering, expiry, drain accounting.
- **Evidence-only:** real pin/invalidation/use/release records and independent race reconstruction.
- **Closure:** exact linearization plus both race outcomes independently verified.
- **NO-GO:** no valid pin/guard → HIT_REJECTED / NO PROTECTED USE.

---

## 8. F06 — P1 — Total restore and rollback transitions

**H3 anchors:** review §3 F06, §4 F06, §5 item 6, H3-R4-I06, A36.  
**R4 anchors recorded in the review:** §§10.3–10.4, lines 552–578; R4-19–R4-20 and A25–A26.

### 8.1 Gap retained

R4 lists restore/non-serving states without a complete state/event/guard table, failure ingress, partial publication behavior or explicit composition with quiesce reconciliation.

### 8.2 Proposed normative contract

> The restore/rollback machine MUST be total over every declared state and event. Each state MUST have serving/non-serving classification, permitted ingress/egress, guards, owner receipts and UNKNOWN behavior.
>
> The state enum alone does not create legal transitions. Every validation failure, timeout, stale frontier, missing receipt, partial replay/publication, outstanding pin/charge/effect, cancellation, crash/restart and late receipt MUST map to an explicit guarded transition or rejection.
>
> Every failure before the sole serving publication point MUST remain non-serving. ROLLED_BACK, INCOMPLETE, UNKNOWN, QUARANTINED_NON_SERVING and ABANDONED_NON_SERVING MUST never serve and MUST NOT erase pins, charges, receipts, copies or effects. Retry remains the same attempt unless an owner-authorized terminal proof permits a new attempt.
>
> SERVING is reachable only through one guarded publication commit after inventory, replay, currentness, owner receipts, generation identity and pin/charge/effect accounting are complete for that exact attempt.
>
> Restore DRAIN_RECONCILING MUST either be a typed instance of quiesce reconciliation or a separately defined machine with explicit composition and shared receipt/ownership rules.

### 8.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| RestoreAttemptV1 | restore_identity, attempt_identity, source_generation, target_generation, snapshot_ref, contract_version | Attempt |
| RestoreStateV1 | attempt_ref, state, serving_classification, state_version | Current phase |
| RestoreTransitionEventV1 | attempt_ref, event_type, event_identity, source_frontier, receipt_refs | Trigger |
| RestoreTransitionGuardV1 | required_receipts, inventory, replay, generation, pin_charge_effect, currentness predicates | Guard |
| RestorePhaseReceiptV1 | attempt_ref, phase, owner_ref, result, durable_digest | Phase evidence |
| RestorePublicationCommitV1 | attempt_ref, target_generation, guard_digest, receipt_bundle, commit_receipt | Sole serving commit |
| RestoreRollbackReceiptV1 | attempt_ref, rollback_state, retained_obligations, owner_receipts | Rollback |
| RestoreReconciliationLinkV1 | restore_attempt_ref, quiesce_attempt_ref, composition_version, shared_receipts | Machine composition |

Unknown phase owners, generations, physical publication boundary, high-water source and numeric limits remain UNKNOWN.

### 8.4 Required state/transition table

| State | Classification | Permitted outcome |
|---|---|---|
| PREPARING | NON_SERVING | Pin inputs; move to FENCING or RESTORE_BLOCKED/UNKNOWN |
| FENCING | NON_SERVING | Only verified fence → INVENTORY_VALIDATING; incomplete fence → FENCE_UNKNOWN/RESTORE_BLOCKED |
| INVENTORY_VALIDATING | NON_SERVING | Complete inventory → REPLAYING; missing/unknown → INCOMPLETE/UNKNOWN/QUARANTINED |
| REPLAYING | NON_SERVING | Complete replay frontier → VALIDATING; crash/partial → DRAIN_RECONCILING/RESTORE_BLOCKED |
| VALIDATING | NON_SERVING | All guards true → PUBLISHING; mismatch → RESTORE_BLOCKED/UNKNOWN |
| PUBLISHING | NON_SERVING until commit | Single publication commit → RESTORED_FENCED; ambiguous partial commit → UNKNOWN/QUARANTINED |
| RESTORED_FENCED | NON_SERVING | Post-publication proofs pass → SERVING; unknown → RESTORE_BLOCKED |
| SERVING | SERVING | Only defined serving lifecycle transitions |
| RESTORE_BLOCKED | NON_SERVING | Same-attempt retry, DRAIN_RECONCILING, rollback, incomplete, unknown, quarantine or abandon with guards |
| DRAIN_RECONCILING | NON_SERVING | All obligations/census reconciled → guarded next phase; otherwise remain/quarantine |
| ROLLBACK_REQUESTED | NON_SERVING | Owner-backed completion → ROLLED_BACK; partial/unknown → UNKNOWN/quarantine |
| ROLLED_BACK | NON_SERVING | No serving edge; obligations remain auditable |
| INCOMPLETE | NON_SERVING | Explicit same-attempt repair or owner-authorized terminal decision |
| UNKNOWN | NON_SERVING | Exact owner reconciliation or quarantine/abandon |
| QUARANTINED_NON_SERVING | NON_SERVING | Hold all obligations; no serving/release without separate owner proof |
| ABANDONED_NON_SERVING | NON_SERVING | No serving edge; retain audit/obligation records |

For every state/event pair, R5 must define source, destination, event, guard, owner receipt, generation/frontier/pin/charge vector, durability and late-receipt behavior. Unspecified edge = rejection.

**Linearization point:** the single guarded target-side publication commit; RESTORED_FENCED is not SERVING.

### 8.5 Invariant, schedule and oracle

**H3-R4-I06:** every restore state/failure has explicit serving or non-serving guard; rollback/abandon never erases obligations.

Subproperties: totality; phase-failure non-serving result; one serving gate; obligation conservation; same-attempt recovery; late receipts cannot skip reconciliation.

**H3-R4-A36 (DESIGN ONLY / NOT RUN):** inject failure/delayed receipts at every phase PREPARING through PUBLISHING; test partial publication, copy result, outstanding pin/charge, cancellation, crash/restart and rollback conflict. Expected: named non-serving outcome unless the sole publication guard succeeds.

Oracle requires full transition table, fault cuts, receipt matching, serving classification, pin/charge/effect conservation, quiesce composition and mutation coverage.

**Owner evidence:** snapshot, generation, inventory, replay/copy frontier, high-water/currentness, pins/charges/effects, fence, publication, rollback/quarantine receipts.  
**Independent verification:** reconstruct inventory/replay/currentness, enumerate failures, prove no obligation drops and sole serving guard.

- **Mandatory contract:** total state/event/guard table, failure and late-receipt rules, serving classification and machine composition.
- **Evidence-only:** actual snapshot/inventory/replay/owner/publication/rollback records and independent validation.
- **Closure:** all phase failures non-serving; only guarded publication serves.
- **NO-GO:** partial/unknown restore → NON_SERVING.

---

## 9. F07 — P2 — Taint lattice and join algebra

**H3 anchors:** review §3 F07, §4 F07, §5 item 7, H3-R4-I07, A37.  
**R4 anchors recorded in the review:** §5.1, lines 230–245; R4-10.

### 9.1 Proposed normative contract

> Each taint axis MUST declare a versioned finite domain and explicit partial order. The join of two values MUST be the unique least upper bound when one exists. If no unique least upper bound exists, return the declared conflict result; do not select a less restrictive value by implementation preference.
>
> The multi-input join MUST define determinism and whether it is associative, commutative and idempotent. Unknown values/version, missing provenance and incompatible tenant/scope/transform inputs MUST yield the explicitly defined fail-closed result. No unknown/conflict may be silently coerced into an ordinary permissive label.
>
> The product of all declared axes MUST have deterministic composition and canonical serialization.

Actual enum values and ordering are not supplied by the H3 inputs and must not be invented.

### 9.2 Typed schema proposal

| Type | Required fields |
|---|---|
| TaintAxisRegistryV1 | axis_id, schema_version, supported_values, order_relation, registry_digest |
| TaintJoinEntryV1 | axis_id, left_value, right_value, result_or_conflict |
| TaintLabelV1 | registry_version, axis_values, provenance_refs, tenant_scope_ref, transform_version |
| TaintJoinResultV1 | input_digests, result_or_unknown_or_conflict, result_digest |
| TaintJoinVerificationV1 | join_version, input_set_digest, recomputed_result, verifier_ref |

### 9.3 Algebra and transition

For each axis domain (D_i) with declared partial order (preceq_i), define (a sqcup_i b) as its unique least upper bound. If none exists, return JOIN_CONFLICT. Unknown schema/provenance returns JOIN_UNKNOWN unless the contract explicitly defines a stricter result. Compose the four-axis product componentwise only if registry, tenant, scope and transform compatibility hold.

| State/event | Guard | Result |
|---|---|---|
| UNVALIDATED + supported value/provenance | registry version valid | VALIDATED |
| UNVALIDATED + unknown/missing | cannot interpret axis | JOIN_UNKNOWN |
| VALIDATED + compatible pair | unique LUB on every axis | JOINED |
| VALIDATED + no unique LUB | incomparable/conflicting | JOIN_CONFLICT |
| VALIDATED + tenant/scope/transform mismatch | compatibility rule rejects | JOIN_CONFLICT/JOIN_UNKNOWN |
| JOINED + more values | same join version | deterministic fold |
| unknown version appears | unsupported | JOIN_UNKNOWN |
| conflict/unknown serialized permissively | prohibited | REJECTED |

**Linearization point:** all inputs validated under one registry version and deterministic product join committed.

### 9.4 Invariant, schedule and closure

**H3-R4-I07:** taint join is deterministic/closed; UNKNOWN/CONFLICT cannot produce a less restrictive output.

**H3-R4-A37 (DESIGN ONLY / NOT RUN):** pairwise/multi-axis combinations in varied orders, unknown versions, missing provenance, tenant/scope conflict and transform mismatch. Expected: identical deterministic result or identical fail-closed result.

Oracle: finite versioned domains, partial-order/LUB checks, product fold, permutation invariance and canonical vectors.

**Owner evidence:** approved domains/order/join/compatibility rules.  
**Independent verification:** independently rebuild pairwise joins, LUB uniqueness and permutation results; prove unknown/conflict never weakens.

- **Mandatory contract:** domain, order, join, unknown/conflict, product and serialization rules.
- **Evidence-only:** approved registries and complete independent vectors.
- **Closure:** every supported pair/version independently recomputable.
- **NO-GO:** unknown/incompatible → JOIN_UNKNOWN/JOIN_CONFLICT; no permissive serialization.

## 10. F08 — P2 — Parent/child resource conservation

**H3 anchors:** review §3 F08, §4 F08, §5 item 8, H3-R4-I08, A38.  
**R4 anchors recorded in the review:** §§11.1–11.2, lines 579–600; R4-15–R4-18.

### 10.1 Gap retained

The exclusive-child-plus-residual equation does not separately model unique shared/COW allocations or all transitional charge states. Capacity partition and charge obligations must be separate ledgers.

### 10.2 Proposed normative contract

> At each declared accounting boundary, parent capacity MUST be partitioned into disjoint allocation identities: exclusive live child allocations, unique shared/COW allocation identities and parent residual capacity. Each allocation identity MUST appear exactly once in the partition. Multiple child references to one shared allocation do not multiply its quantity.
>
> The proposed capacity identity is:
>
> `Q_parent = Q_exclusive_children + Q_unique_shared_allocations + Q_parent_residual`
>
> This is a capacity partition for one declared unit/boundary, not the lifecycle-charge equation.
>
> Outstanding charge obligations MUST be tracked in a separate lifecycle ledger. Each allocation identity has exactly one current lifecycle state (using the approved vocabulary, including RESERVED, COMMITTED, CONSUMED, RETAINED, RELEASE_PENDING and RELEASED). Capacity partition and lifecycle records MUST reconcile by stable allocation identity. Split, merge, reserve, commit, consume, retain and release MUST preserve conservation.
>
> A shared allocation is releasable only after the final authorized reference/owner receipt proves closure. Missing, duplicate, conflicting or unit-incompatible evidence quarantines the allocation; it does not permit decrement or release.

### 10.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| AllocationIdentityV1 | allocation_id, physical_boundary_ref, resource_kind, unit_ref | Stable allocation |
| AllocationOwnershipV1 | allocation_id, parent_ref, child_refs, allocation_class | Exclusive/shared/residual |
| ParentCapacityPartitionV1 | parent_ref, ledger_epoch, exclusive_set, shared_set, residual_quantity, unit_ref, digest | Capacity partition |
| ChargeLifecycleRecordV1 | allocation_id, lifecycle_state, quantity, unit_ref, owner_receipt_ref, state_version | Obligation ledger |
| SharedAllocationReferenceV1 | allocation_id, child_ref, reference_identity, reference_state | Child reference |
| AllocationTransitionReceiptV1 | allocation_id, transition, prior_state, next_state, quantity_delta, owner_receipt_digest | State transition |
| ParentChildConservationCheckV1 | parent_ref, partition_ref, lifecycle_ref, independently_computed_quantity, result | Reconciliation |

Actual resource kinds, boundaries, units, owner, quantities and limits remain UNKNOWN.

### 10.4 State/transition table

| Event | Preconditions | Capacity partition | Lifecycle ledger | Guard |
|---|---|---|---|---|
| RESERVE | new allocation identity | allocate from residual as defined | RESERVED | exact unit/boundary; unique ID |
| COMMIT | owner reservation receipt | no duplicate movement | COMMITTED | exact allocation/receipt |
| CONSUME | owner consume receipt | retain capacity accounting | CONSUMED | consume is not implicit release |
| RETAIN | owner retain receipt | keep allocated | RETAINED | explicit owner evidence |
| RELEASE_REQUEST | release candidate | no decrement yet | RELEASE_PENDING | final reference proof needed |
| RELEASE_COMMIT | final owner/reference receipt | return quantity exactly once | RELEASED | no live references |
| SPLIT | parent partition pinned | create children; preserve sum | partition lifecycle explicitly | disjoint IDs |
| MERGE | children reconciled | merge without duplicate identity | reconcile obligations | all child evidence |
| ADD_SHARED_REFERENCE | shared ID exists | do not add physical quantity | add reference only | count shared ID once |
| REMOVE_SHARED_REFERENCE | close receipt valid | retain while other refs exist | remove one reference | release only on final close |
| CONFLICT/UNKNOWN | mismatch or missing evidence | freeze | QUARANTINED/UNKNOWN | no decrement/release |

**Linearization point:** authoritative owner receipt commits the allocation identity's state/version/quantity. A partition is reconciled only for one consistent ledger epoch.

### 10.5 Invariant, schedule and oracle

**H3-R4-I08:** each physical allocation identity is counted exactly once across exclusive, shared, residual and transitional charge states.

Subproperties: disjoint partition; shared uniqueness; one lifecycle state per identity/epoch; split/merge conservation; no premature release; unit/boundary compatibility.

**H3-R4-A38 (DESIGN ONLY / NOT RUN):** split one parent into exclusive/shared COW children; close out of order; replay a close; deliver delayed final-release receipt. Expected: parent equation holds after every event, shared allocation counted once and retained until final authorized close.

Oracle: typed allocation graph, unit/boundary, disjoint partition, lifecycle ledger, split/merge/refcount, conservation after every transition, negative/overflow/unit mismatch and receipt replay/conflict.

**Owner evidence:** stable allocation IDs, parent/child relationship, per-boundary quantity/unit, lifecycle receipts and final shared-close receipt.  
**Independent verification:** rebuild disjoint allocation set, recompute quantity equality, count shared IDs once, prove final-reference guard.

- **Mandatory contract:** partition identity, lifecycle ledger, shared-reference semantics, transition equations, units and release guards.
- **Evidence-only:** owner allocation/quantity receipts and independent reconciliation.
- **Closure:** every identity accounted exactly once in both ledgers across all transitions.
- **NO-GO:** imbalance or UNKNOWN → QUARANTINE / NO RELEASE.

---

## 11. F09 — P2 — WMA Top-K frontier and CompletionProof

**H3 anchors:** review §3 F09, §4 F09, §5 item 9, H3-R4-I09, A39.  
**R4 anchors recorded in the review:** §§8.4–8.5, lines 498–528; R4-21, A23–A24.

### 11.1 Gap retained

R4 requires a closed competitive frontier and CompletionProof but does not specify operator/profile upper bounds, arithmetic/tie rules or a verifier that can independently recompute completion.

### 11.2 Proposed normative contract

> A WMA Top-K result MUST be COMPLETE only when every unvisited eligible candidate is proven unable to outrank the Kth retained candidate under the exact versioned scoring and tie-breaking contract.
>
> Every approved traversal/operator/profile MUST define a conservative admissible upper-bound function for each unvisited frontier. A bound MUST be valid for all candidates represented by that frontier under the same operator/schema/profile version. Missing, stale, unverified or incompatible bound is UNKNOWN and cannot close the frontier.
>
> Ranking MUST define deterministic arithmetic, overflow and total tie-breaking. Deduplication MUST preserve independent source-lineage identities and required support/debit obligations. Best-path strength is not a substitute for source-lineage completeness.
>
> CompletionProofV1 MUST bind the eligible candidate universe, scoring/operator/profile version, frontier state, unvisited-bound evidence, selected Top-K result, tie frontier, lineage/support records and required debit/owner evidence. An independent verifier MUST recompute frontier closure.
>
> For zero results, COMPLETE requires proof that the full eligible universe was considered or conservatively bounded below the completion condition. Empty response or early stop is not proof.
>
> UNKNOWN bound, incomplete universe, unresolved tie, arithmetic overflow, incomplete lineage or missing debit evidence MUST leave the result PARTIAL/UNKNOWN, never COMPLETE.

### 11.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| WmaCandidateIdentityV1 | candidate_id, source_lineage_refs, eligibility_ref | Candidate |
| WmaScoringProfileV1 | profile_id/version, operator_versions, score_domain, tie_rule_ref, arithmetic_rule_ref | Ranking contract |
| WmaFrontierNodeV1 | frontier_id, operator_version, unvisited_set_ref, upper_bound, bound_proof_ref | Unvisited frontier |
| WmaTopKResultV1 | profile_ref, candidate_set_ref, selected_candidates, kth_score, tie_frontier_ref, lineage_refs | Result |
| WmaCompletionProofV1 | result_ref, universe_ref, frontier_refs, bound_proofs, lineage_support_refs, debit_receipts, digest | Completion witness |
| WmaCompletionVerificationV1 | proof_ref, recomputed_frontier_status, verifier_ref, decision | Independent result |

Score units, profile values, operator list, thresholds, rounding and arithmetic domain remain UNKNOWN unless approved. No numeric value is assigned here.

### 11.4 State/transition table

| State | Condition | Result |
|---|---|---|
| DISCOVERING | eligible universe/frontier still expanding | PARTIAL |
| SCORING | score valid for pinned profile | continue |
| FRONTIER_OPEN | any bound may reach/exceed Kth candidate | PARTIAL |
| FRONTIER_UNKNOWN | required bound/profile/universe unknown or stale | UNKNOWN/PARTIAL |
| LINEAGE_INCOMPLETE | lineage/debit obligations unresolved | PARTIAL |
| FRONTIER_CLOSED | every unvisited bound is below Kth under total order, or tie rule proves it cannot outrank | proceed to proof |
| COMPLETION_PROOF_BUILT | all proof components pinned | verification required |
| COMPLETE | independent verifier confirms all predicates | COMPLETE |
| REJECTED | digest/profile/bound/lineage mismatch | reject |

A bound equal to Kth score remains open unless the total tie order proves no candidate in that frontier can outrank the retained boundary.

**Linearization point:** CompletionProof bound to one immutable universe/profile/frontier and independently verified.

### 11.5 Invariant, schedule and oracle

**H3-R4-I09:** COMPLETE Top-K requires a conservative operator-specific upper-bound proof closing the entire competitive frontier and lineage/debit obligations.

Subproperties: conservative versioned bounds; deterministic ties/arithmetic; unvisited candidates cannot outrank; dedup preserves lineage; UNKNOWN never COMPLETE; zero-result proof covers entire eligible universe.

**H3-R4-A39 (DESIGN ONLY / NOT RUN):** leave an unvisited branch whose bound equals/exceeds Kth score; include tie, overflow, dedup and incomplete lineage. Expected: PARTIAL/UNKNOWN until frontier and lineage obligations close.

Oracle: candidate universe, operator/profile bound, tie comparator, overflow behavior, frontier closure, zero-result rule and CompletionProof verifier.

**Owner evidence:** approved profile/operators, candidate universe, frontier, bound derivation, tie rules, lineage/debit receipts.  
**Independent verification:** reconstruct universe/frontier; recompute bounds/ranking/ties; verify lineage/debits and proof digest.

- **Mandatory contract:** universe, conservative bound, tie/overflow, lineage/dedup, CompletionProof and COMPLETE rule.
- **Evidence-only:** actual frontier/bounds/lineage/owner receipts and independent recomputation.
- **Closure:** full predicate independently reproducible.
- **NO-GO:** unknown/competitive frontier → PARTIAL/UNKNOWN / NEVER COMPLETE.

---

## 12. F10 — P2 — Fairness/liveness cohort and useful progress

**H3 anchors:** review §3 F10, §4 F10, §5 item 10, H3-R4-I10, A40.  
**R4 anchors recorded in the review:** §11.4 lines 601–608; §13 lines 735–747; R4-23.

### 12.1 Gap retained

R4 names eligibility, aging, starvation, priority inversion, nested fanout, retry/cancellation accounting and useful progress, but does not define a reproducible eligible cohort, age clock, denominator or progress event. Dequeue and transport ACK are not useful progress.

### 12.2 Proposed normative contract

> Any fairness/liveness claim MUST name the eligible-request cohort, cohort snapshot/version, age-start event and clock, useful-service-progress event, denominator, observation window and load/availability assumptions. Independent observers over the same pinned event ledger MUST derive the same cohort and result.
>
> A request enters the cohort only at the declared eligibility linearization event. Ineligible or prerequisite-blocked work cannot be silently included/excluded after observing the outcome.
>
> Dequeue, enqueue, transport ACK or worker acceptance MUST NOT count as useful progress unless the contract proves that the event includes the declared bounded service unit. Progress MUST bind to request/operation identity and an owner-backed completed work unit.
>
> Age clock MUST identify its monotonic source and exact start/pause/resume/termination events. Retry, cancellation, deferral, rejection and nested child/fanout work MUST have deterministic cohort and denominator treatment.
>
> Starvation and priority-inversion predicates MUST use the same versioned cohort and progress ledger. Liveness remains conditional on explicit load and availability assumptions. Unapproved numeric SLOs/thresholds remain UNKNOWN.

### 12.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| FairnessCohortDefinitionV1 | cohort_version, eligibility_event/predicate, included/excluded classes, parent_child_rule | Membership |
| FairnessCohortSnapshotV1 | definition_ref, snapshot_frontier, request_ids, digest | Immutable cohort |
| FairnessAgeRecordV1 | request_id, age_start_event, clock_source, age_state, pause_resume_events | Wait clock |
| UsefulServiceProgressV1 | request_id, operation_ref, event_type, bounded_work_identity, owner_receipt_ref | Useful progress |
| FairnessAccountingRecordV1 | request_id, retry/cancel/defer/reject status, denominator_effect, cohort_ref | Accounting |
| FairnessEvaluationV1 | cohort_ref, window, starvation_predicate_version, result, assumptions_ref | Evaluation |

Actual owner, clock, units, windows, weights, limits and targets remain UNKNOWN pending owner decision.

### 12.4 Event/state table

| Event | Cohort/age effect | Progress effect |
|---|---|---|
| REQUEST_SUBMITTED | no cohort membership unless eligible | none |
| ELIGIBILITY_COMMITTED | add to versioned cohort; start age per rule | none |
| DEQUEUE/DISPATCH | retain membership | not useful progress |
| TRANSPORT_ACK/WORKER_ACCEPTED | retain per policy | not useful progress by itself |
| USEFUL_BOUNDED_WORK_COMMITTED | update progress | count only under pinned rule |
| RETRY | apply declared retry rule | no progress unless work completed |
| DEFER/PAUSE | apply exact age/cohort rule | none |
| CANCEL/REJECT | apply denominator/terminal policy | not progress |
| COMPLETE | terminalize per rule | terminal result |
| STARVATION_CHECK | evaluate same cohort/window | use only committed progress |

**Linearization:** eligibility at the authoritative cohort admission event; useful progress at the owner-backed commit of the defined bounded work unit.

### 12.5 Invariant, schedule and oracle

**H3-R4-I10:** fairness claims are computed from a versioned eligible cohort and owner-defined service-progress/starvation predicates.

Subproperties: reproducible membership; unambiguous age clock; ACK/dequeue not progress; deterministic retry/cancel/defer accounting; explicit liveness assumptions.

**H3-R4-A40 (DESIGN ONLY / NOT RUN):** sustain high-priority arrivals while a lower-priority request remains continuously eligible; vary retries, cancels, deferrals, queueing and child fanout. Expected: starvation detected by versioned denominator; ACK/dequeue cannot count as useful work.

Oracle: cohort membership, age-event model, useful-progress events, accounting and starvation predicates.

**Owner evidence:** approved policy, eligibility/progress schema, clock source, observation window/targets if any, request event ledger.  
**Independent verification:** rebuild cohort/age/progress, recalculate denominator, prove ACK/dequeue-only trace does not pass.

- **Mandatory contract:** cohort, eligibility, clock, progress event, accounting, starvation and assumptions.
- **Evidence-only:** actual event ledger and independent metric calculation.
- **Closure:** independent reproduction under owner-approved assumptions.
- **NO-GO:** no liveness/fairness claim until measurable contract exists.

## 13. F11 — P2 — Scalar oracle and finding-to-evidence traceability

**H3 anchors:** review §3 F11, §4 F11, §5 item 11, H3-R4-I11, A41.  
**R4 anchors recorded in the review:** §§12.1–12.5, lines 609–740; §14 item 19.

### 13.1 Gap retained

R4 supplies a state-vector/invariant/schedule outline but not a complete typed state/event model, deterministic transition/guard semantics, durable fault cut points, receipt rules or assertion-bearing finding traceability.

### 13.2 Proposed normative contract

> The formal correctness oracle MUST be an independently specified transition system over a typed state schema and command/event alphabet. It MUST define initial state, preconditions, transition function, guard evaluation order, durable-write boundaries, fault/replay model, owner receipt acceptance, terminal predicates and expected result for every schedule.
>
> Every finding MUST have a traceability path:
>
> `Finding → typed field/state edge/guard → invariant → schedule and event sequence → expected result → owner evidence → independent verifier → pass predicate`.
>
> A schedule MUST assert the exact invariant it claims to cover. A schedule name, scenario paragraph or state list without an assertion is not coverage. Every edge used by a closure predicate is represented in the oracle or explicitly assigned an external mandatory evidence source.
>
> Faults MUST be injectable before/after each declared durable-write cut. Deterministic events have one defined transition. Nondeterministic events MUST enumerate allowed branches and demonstrate safety across all branches.
>
> DESIGN_ONLY, IMPLEMENTED, EXECUTED and VERIFIED are separate states. Design-only schedules MUST NOT be counted as test coverage or proof evidence.

### 13.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| ScalarOracleSchemaV1 | oracle_version, state_schema_version, event_schema_version, transition_registry_digest | Pins model |
| ScalarInitialStateV1 | typed_state_fields, owner_refs, generation_refs, receipt_frontier, preconditions | Initial state |
| ScalarCommandEventV1 | event_id, event_type, typed_payload, attempt_ref, causal_order | Event alphabet |
| ScalarTransitionRuleV1 | source_state, event_type, guard_id/order, target_state, state_effects, receipt_effects | Transition |
| ScalarFaultCutV1 | durable_boundary_id, before/after, crash_effect, recovery_events | Crash point |
| ScalarInvariantAssertionV1 | invariant_id, state_predicate, transition_predicate, failure_result | Assertion |
| FindingTraceabilityEdgeV1 | finding_id, field/edge_ref, invariant_id, schedule_id, expected_result, owner_evidence_ref, verifier_predicate_ref | Mapping |
| ScalarScheduleV1 | schedule_id, fixture_version/digest, initial_state_ref, ordered_events, fault_cuts, expected_trace/result | Scenario |
| ScalarOracleResultV1 | schedule_ref, oracle_version, state_trace, assertion_results, run_status, exit_status | Run result |
| EvidenceStatusV1 | DESIGN_ONLY / IMPLEMENTED / EXECUTED / VERIFIED | Evidence maturity |

No executable oracle or fixtures are created by this task. Actual registry IDs, event semantics, fault model and fixture seeds remain contract decisions; none are invented here.

### 13.4 State/transition table

| Phase | Required definition | Result |
|---|---|---|
| MODEL_PINNED | exact schema/event/transition registry | Oracle may initialize |
| INITIALIZED | typed state and preconditions valid | Initial state fixed |
| EVENT_RECEIVED | event identity/payload valid | Evaluate guards |
| GUARDS_EVALUATED | fixed declared order | one legal transition, rejection or enumerated branch |
| TRANSITION_COMMITTED | state effects deterministic | Record new state/causal edge |
| DURABLE_CUT | crash before/after named boundary | Declared recovery state |
| RESTARTED | replay/recovery events applied | No unrecorded mutation |
| RECEIPT_ACCEPTED | exact owner receipt identity/digest valid | Matching state only |
| ASSERTED | invariant predicates evaluated | PASS/FAIL/UNKNOWN per assertion |
| VERIFIED | independent reconstruction completed | VERIFIED evidence status only after independent result |

**Linearization point:** a model transition commits after its guards are evaluated in the declared order. Durable-write before/after cut points are explicit events; no unsequenced event is a valid transition.

### 13.5 Invariant, schedule and oracle

**H3-R4-I11:** every finding has exact invariant, schedule, command sequence, expected state and independent pass predicate in the traceability map.

Subproperties: mapping completeness; assertion-bearing schedules; total transition/guard coverage; every durable cut defined; DESIGN_ONLY distinct from execution; independent reproduction.

**H3-R4-A41 (DESIGN ONLY / NOT RUN):** remove/weaken one transition guard or remove an owner receipt while leaving invariant labels/schedule names. Expected: mapping identifies the exact finding/invariant/schedule/assertion edge and the oracle predicts the violated state/result.

### 13.6 Oracle requirements

- typed state and event schema;
- initial-state/precondition format;
- deterministic transition/guard order;
- explicit nondeterministic branch set where applicable;
- exact durable crash cuts;
- receipt acceptance/replay/conflict rules;
- expected intermediate/terminal states;
- assertion for every invariant;
- F01–F11 traceability;
- fixture version/hash/seed specification for later authorized runs;
- separate evidence maturity states.

**Owner evidence:** approved state/event/guard registry, owner receipt definitions, durable boundary list, contract/fixture versions and terminal predicates.

**Independent verification:** independently reconstruct model, audit every finding-to-assertion edge, mutate a guard/receipt and prove that coverage identifies the missing edge. Design-only schedules must never appear as executed coverage.

- **Mandatory contract:** typed model, initial state, transition/guard/fault semantics, receipt rules, assertions, traceability and evidence status semantics.
- **Evidence-only:** fixture hashes, executed commands/toolchain/exit status, actual result trace and independent verifier output.
- **Closure:** complete mapping and independent reproduction; later execution only under separate authorization.
- **NO-GO:** missing edge/receipt/guard → OPEN / NO EXECUTABLE-ORACLE CLAIM.

---

## 14. Integrated F01–F11 closure registry

| Finding | Severity | Required contract delta | Invariant | Preserved schedule | Current state |
|---|---:|---|---|---|---|
| F01 | P1 | Canonical codec registry, bytes, tags, sort and digest | H3-R4-I01 | A31 | OPEN |
| F02 | P1 | Authoritative root, complete enumeration and witness | H3-R4-I02 | A32 | OPEN |
| F03 | P1 | Complete owner vector and mixed terminal mapping | H3-R4-I03 | A33 | OPEN |
| F04 | P1 | Composite egress and crash-cut machine | H3-R4-I04 | A34 | OPEN |
| F05 | P1 | Pinned hit/compare-and-use linearization | H3-R4-I05 | A35 | OPEN |
| F06 | P1 | Total restore/rollback transitions and sole serving gate | H3-R4-I06 | A36 | OPEN |
| F07 | P2 | Per-axis partial order/join/product algebra | H3-R4-I07 | A37 | OPEN |
| F08 | P2 | Disjoint capacity partition and lifecycle ledger | H3-R4-I08 | A38 | OPEN |
| F09 | P2 | Conservative Top-K bounds/frontier/CompletionProof | H3-R4-I09 | A39 | OPEN |
| F10 | P2 | Versioned eligibility/progress/fairness cohort | H3-R4-I10 | A40 | OPEN |
| F11 | P2 | Typed scalar model and assertion-bearing traceability | H3-R4-I11 | A41 | OPEN |

### 14.1 Cross-finding dependencies that must not be collapsed

- F01/F02: canonical attempt identity does not prove candidate-universe completeness.
- F01/F03/F04: same-attempt binding does not prove settlement-vector completeness or durable egress ordering.
- F04/F08: possible escape and owner retention must reconcile with allocation conservation.
- F05/F06: cache hit pin and restore generation/pin lifetimes require explicit separate ownership/use predicates.
- F06/F08: rollback cannot erase outstanding charge or pin obligations.
- F07/F09: ranking cannot bypass taint/provenance restrictions.
- F09/F11: a schedule name is not proof of upper-bound correctness.
- F10/F11: a fairness label is not evidence of useful service progress.
- F03/F11 and F04/F11: every aggregate/cut must map to an assertion-bearing schedule and expected result.

No H1/H2 conclusions are used or incorporated here.

## 15. Mandatory contract changes vs evidence-only requirements

| Finding | Mandatory contract | Evidence-only |
|---|---|---|
| F01 | Field registry, wire grammar, tags, ranges, sort, digest and rejection | Approved registry, vectors and independent byte recomputation |
| F02 | Immutable root/epoch, page chain/end proof, classifications and invalidation | Registry pages/receipts and independent universe reconstruction |
| F03 | Owner vector, complete-set predicate, aggregate/mixed terminal, replay/conflict/late rules | Owner receipts, attempt ledger and independent vector |
| F04 | Composite permit/capacity/effect/intent/ticket states, cut table and guards | Owner records, ticket/dispatch chronology and sink receipts |
| F05 | Pin/compare-and-use, invalidation order, protected-use lifetime/drain | Tokens, pin/invalidation/use/release records and independent race |
| F06 | Total state/event/guard table, serving classification, publication fence and composition | Inventory/replay/owner/publication/rollback receipts |
| F07 | Axis domains/orders/joins and conflict/unknown algebra | Approved registries and independent join vectors |
| F08 | Partition, lifecycle ledger, shared refs, transitions and units | Allocation/quantity receipts and independent reconciliation |
| F09 | Candidate universe, bounds, tie/overflow, lineage and completion predicate | Profile/frontier/lineage receipts and independent recomputation |
| F10 | Eligibility, age, useful progress, denominator and starvation rules | Request event ledger, approved targets and independent metric |
| F11 | Typed model/events, guard/fault semantics, assertions and traceability | Fixture hashes, actual execution records and independent verifier |

Evidence cannot repair an absent normative rule. A normative rule does not prove implementation conformance. Both columns are required before closure.

## 16. Global scalar-oracle requirements

This is a required future contract outline, not a runnable implementation or authorization to create fixtures now.

The oracle MUST define:
- typed state schema and initial preconditions;
- command/event alphabet and causal order;
- deterministic transition/guard order or enumerated nondeterministic branches;
- durable-write before/after crash cuts;
- owner receipt validation, replay and conflict behavior;
- exact invariants and assertion predicates;
- one traceability edge for each finding/schedule/expected result;
- distinct DESIGN_ONLY / IMPLEMENTED / EXECUTED / VERIFIED status.

Every F01–F11 mapping must bind: finding → field/edge/guard → invariant → schedule/event sequence → expected result → owner evidence → independent verifier → pass predicate. A missing guard or receipt must break a traceability edge and cause failure/UNKNOWN, not remain apparently covered by a label.

No event list in this proposal asserts that a production API exists or authorizes its execution.

## 17. Preserved schedule inventory

All eleven schedule IDs are retained exactly and remain DESIGN ONLY / NOT RUN.

| Schedule | Finding | Core adversarial order | Expected result |
|---|---|---|---|
| H3-R4-A31 | F01 | reorder equivalent encodings; mutate IDs/tags/lengths/duplicates/overflow | identical valid bytes; reject malformed |
| H3-R4-A32 | F02 | truncate/fork pages or stale registry snapshot | reject completeness |
| H3-R4-A33 | F03 | mix owner terminal results, late/duplicate/conflicting receipt | immutable vector or RECONCILING |
| H3-R4-A34 | F04 | crash after each permit/capacity/intent/ticket write | same-attempt reconcile; no unsafe send/release |
| H3-R4-A35 | F05 | validate cache hit; invalidate before use; resume | reject or prove prior exact pin |
| H3-R4-A36 | F06 | fail/late receipt in each restore phase | non-serving failure; one serving fence |
| H3-R4-A37 | F07 | joins in varied order with unknown/conflict | deterministic fail-closed result |
| H3-R4-A38 | F08 | split/merge shared/exclusive allocation; out-of-order close | exact conservation; no premature release |
| H3-R4-A39 | F09 | unvisited bound equals/exceeds Kth score | no COMPLETE before frontier closed |
| H3-R4-A40 | F10 | sustained high-priority traffic and eligible lower-priority request | starvation predicate detects no progress |
| H3-R4-A41 | F11 | remove guard/receipt while labels remain | exact traceability edge reports missing assertion |

No additional schedule is created by this task.

## 18. Closure protocol and NO-GO conditions

A later exact-revision closure packet must include:
1. immutable successor hash/version and clause anchors;
2. normative contract delta for the finding;
3. typed invariant/guard/transition predicates;
4. reachability and late/duplicate/conflict behavior;
5. counterexample schedule and expected result;
6. scalar oracle version and assertions;
7. owner evidence;
8. independent verifier evidence;
9. exact traceability;
10. residual unknowns and conservative fallback.

Findings remain OPEN / MODIFY / WITHHOLD if:
- any state has missing transitions/guards;
- any field, comparator, unit, threshold or owner identity is implicit;
- completeness is self-asserted by the component whose input set is under review;
- receipt is missing, stale, conflicting or unbound to attempt;
- crash boundary has no recovery state;
- cache validation is not protected through use;
- restore can serve with unresolved inventory/replay/charge/effect;
- unknown/conflicting taint becomes permissive;
- allocation is counted twice or omitted;
- WMA COMPLETE has an unknown/competitive frontier;
- liveness is claimed without cohort/progress predicate;
- oracle omits an edge/schedule assertion;
- verifier relies solely on author summary;
- evidence belongs to a different source hash.

---

## 19. Final disposition and non-claims

- This proposal is derived solely from the two exact H3 input artifacts in §1.
- It covers exactly F01–F11; no finding is added or removed.
- P0=0 / P1=6 / P2=5 / P3=0 are preserved; all findings remain OPEN.
- Recommendation remains MODIFY / WITHHOLD NORMATIVE FREEZE.
- H3-R4-A31 through H3-R4-A41 remain DESIGN ONLY / NOT RUN.
- No integrated R4 draft, H1/H2 report/matrix/R5 proposal, H0 synthesis or Crosswalk R2 D2 material was read.
- No code, schema, DDL/SQL, database, test, fixture, model-check, proof, build, benchmark, runtime, host/VM, network, restore, deployment, service or indexing action was performed.
- No owner/security signoff, technical closure, architecture adoption, normative freeze, implementation authority or Gate 3 pass is claimed.
- Gate 3 remains NOT PASSED; Stage B remains NOT STARTED / NO-GO; target remains NOT QUALIFIED; Stage C remains EXCLUDED.
- Owners, issuers, units, limits, clocks, numeric budgets and physical boundaries not supplied by the sole inputs remain UNKNOWN.
- H0 retains sole authority for final technical disposition.

**H3 recommendation:** use these F01–F11 clauses as the formal-correctness proposal input to H0's later R5 synthesis. Do not close any finding on the basis of this proposal alone.






# Appendix D — H1 security/privacy cross-review of H2 R5 (verbatim; SHA-256 790412a929b3d6887b2a8dc9a529c943722e0b2f534db2c92a72e2e1ba3d122a)

# H1 Security / Privacy Cross-Review
## H2 R5 Resource/SRE Amendment Proposal

**TaskCtl:** AMAI-20261124-b25efa70  
**Parent:** AMAI-20261111-8091f46a  
**Role:** H1 — security, privacy, tenant isolation, trust boundaries and red-team  
**Review type:** one-input exact-hash cross-role documentation review  
**Disposition:** **ACCEPT WITH REQUIRED SECURITY/PRIVACY CONTRACT CLARIFICATIONS — DOCUMENTARY ONLY**  
**Technical acceptance / adoption / freeze / implementation authority:** NOT GRANTED

---

## 1. Executive decision

H2's R5 proposal materially improves the resource and recovery contract. It makes several important distinctions explicit:

- resource/effect outcomes are separate;
- a capacity or resource grant is not assumed to have been consumed merely because an operation started;
- unresolved, retained or unknown charges remain held;
- a provider permit that has expired cannot authorize a new send merely because its historical grant is later reconciled;
- a durable egress intent and ticket are required around the permit-consumption/send boundary;
- quarantine is containment, not resource settlement or DRAINED;
- fence receipt expiry, revocation, conflict, supersession or scope-coverage loss must remove the dependent fence claim;
- logical estimates, admission quotas, physical charges and observation-only telemetry are different evidence classes;
- owner identities, units, physical boundaries, limits and measurements stay UNKNOWN until actual owner evidence exists.

These are sound resource-safety controls. The proposal also correctly leaves H1, H3, O38 and owner decisions as separate review/evidence obligations.

**H1 result:** the proposal is suitable as a resource/SRE amendment candidate after four bounded security/privacy contract clarifications. Two are P1 because permits, receipts and egress state need a complete non-portable security identity and a final current disclosure fence. Two are P2 because the proposal must explicitly prevent operational resource states from becoming ACL/authorization signals and must define confidentiality controls for telemetry/cohort/measurement outputs.

This is a review of the exact H2 proposal only. It does not establish an implemented defect, a current unauthorized disclosure, a cross-tenant exploit, an owner decision, or runtime non-conformance. No source-level or runtime reproduction was performed.

### 1.1 H1 severity tally for this cross-review

| Severity | H1 cross-review result | Meaning |
|---|---:|---|
| P0 | 0 | No P0 is established by this document-only review. |
| P1 | 2 | Missing normative security bindings at capability/effect boundaries. |
| P2 | 2 | Missing explicit resource/ACL separation and telemetry non-disclosure contract. |
| P3 | 0 | No separate advisory-only finding raised. |

These are **H1-local findings**. They do not change, replace or merge into H2's original severity inventory.

### 1.2 H2 source disposition is preserved exactly

The H2 proposal preserves its R4 technical source disposition and finding counts:

| Severity | H2 count | H2 state |
|---|---:|---|
| P0 | 0 | — |
| P1 | 4 | all OPEN |
| P2 | 5 | all OPEN |
| P3 | 1 | ADVISORY / OPEN FOR MEASUREMENT PLANNING |

H2 remains **MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN**. The H0 quality review of the H2 file was **REPORT-QUALITY PASS / DONE only**. It is not technical acceptance, owner approval, implementation authority or closure of any H2 finding. This H1 cross-review does not close any of the ten H2 findings.

---

## 2. Exact scope and evidence integrity

### 2.1 Sole input

Only the following file was read:

| Field | Verified value |
|---|---|
| Path | architecture-renewal/h2/85_R5_RESOURCE_SRE_AMENDMENT_PROPOSAL_H2_20261124.md |
| SHA-256 | c2b2cf17f2078437ab53cf26639f53cbd221c5477c3ddb1777a2d5536fef29a0 |
| Physical lines | 915 |
| Bytes | 99,175 |
| Type | regular file |
| Mode | 0600 |
| Device | 66306 |
| Inode | 113118878 |

The corresponding Amai checkout and workbench paths are recorded by the task as hard links to this same inode and hash. No second path was read.

### 2.2 Read and custody protocol

- The sole input READ lease was acquired through the official claim.sh tool before reading.
- PRE matched the immutable H0/TaskCtl pin: SHA-256, physical line count, byte count, file type, mode, inode and device.
- The file was read sequentially in bounded contiguous ranges from line 1 through line 915.
- An explicit read at offset 916 returned an empty operationResult, confirming EOF.
- POST matched PRE for all identity/metadata pins.
- The sole output path was verified absent before drafting:
  architecture-renewal/h1/86_R5_H2_RESOURCE_SRE_SECURITY_PRIVACY_CROSS_REVIEW_H1_20261124.md
- No other H2 document, H1/H3 document, integrated R4 draft, H0 synthesis, source, code, schema, test, database or runtime artifact was read.

### 2.3 Dependency and review limitations

The exact task dependency AMAI-20261124-99de8a3c is DONE. H0's disposition on the H2 proposal is report-quality only. The dependency does not grant technical approval or close any of H2's findings.

This is a design-document cross-review of the exact H2 proposal hash above. It does not inspect or prove:

- actual CapacityPermit, ProviderCapacityPermit, EgressTicket or effect state in a deployed service;
- canonical account subject, delegation, tenant/scope incarnation or current policy/deletion state at a real egress boundary;
- live provider, sink, cache, database, scheduler, worker or allocator topology;
- actual fence issuer identity, authority key custody, receipt freshness or verifier independence;
- current telemetry access controls, tenant aggregation, log redaction or observer-channel behavior;
- resource budgets, physical enforcement, fairness, SLOs, physical units or measured limits.

No external research was used. Earlier H2 R4 findings and their severity are carried only as the H2 proposal reports them; this review does not repeat those source audits.

---

## 3. Positive H2 security/resource controls

### 3.1 Receipt integrity and authority provenance

The shared receipt envelope requires a typed receipt kind and ID, issuing authority and incarnation, operation and attempt, phase/fence epoch, resource claim/allocation, dimension/unit, preimage digest, before/after state, owner sequence, explicit clock domain, disposition, immutable evidence reference and separate verifier status. Receipts must bind the exact operation, attempt, authority incarnation and preimage. Duplicate receipt delivery is idempotent; conflicting receipts enter quarantine/reconciliation rather than overwriting a prior outcome.

This is a good integrity foundation. In particular, issuer identity is distinct from independent verifier identity, and an issuer cannot verify its own claim.

**Anchors:** §2.2 lines 81–102; §2.3 lines 103–109.

### 3.2 Cache hit/use linearization

CacheHitUseGuardV1 is required before protected adjacency-cache use. The proposed guard checks cache/entry incarnation, generation/cut, token digest, policy/ACL frontier and deletion frontier while registering the active use. Invalidation closes admission of new old-token guards before completion; already-acquired guards and generation pins remain blockers until exact release/abort receipts. A timeout, lost heartbeat or process disappearance is not release proof.

This is a strong defense against validate-then-use and premature invalidation/reclamation. The remaining identity issue is recorded in H1-P1-01.

**Anchors:** §3 lines 128–193, especially §3.1 lines 133–145, §3.2 line 147 and §3.3 lines 153–169.

### 3.3 Durable egress intent and crash-gap handling

H2 requires a durable EgressIntentV1 before permit consumption or any possible external send. It requires an explicit recoverable PERMIT_CONSUMED_TICKET_PENDING state when consumption and ticket creation cannot be atomic. An exact EgressTicket must be durable, linked to the permit-consume receipt, and covered by a possible-escape fence before the send boundary opens.

The proposal also correctly treats a crash, timeout, lost ACK, missing callback or missing coordinator-memory ticket as insufficient to prove NO_SUBMIT or NO_EFFECT. During unresolved recovery it forbids replacement permits, new idempotency keys, retries, send and capacity release. Late callbacks must match the exact ticket, attempt, recipient and fence.

These are important safeguards against duplicate effects, stale callbacks and free retries. The remaining issue is the completeness and final revalidation of the security authorization context, not the proposed crash-state structure.

**Anchors:** §4 lines 195–267, especially §4.1 lines 201–209, §4.2 lines 211–220 and §4.4 lines 225–241.

### 3.4 Resource settlement is separate from effect settlement

ResourceDispositionVectorV1 has one current disposition per claim slice. The proposed states preserve RELEASED, DENIED_NO_GRANT, CONSUMED, RETAINED and UNKNOWN. The aggregate state is derived from the complete vector; an effect may be COMMITTED while resource state remains TERMINAL_RETAINED or TERMINAL_MIXED.

The per-dimension conservation rule avoids combining unlike units or authorities. Retained and unknown amounts remain charged. A conflicting or changed-preimage receipt quarantines rather than overwrites the prior state.

This is a sound fail-closed accounting model. The missing security refinement is to make the exact tenant/principal/scope context of each claim slice non-portable, as described in H1-P1-01.

**Anchors:** §5 lines 268–348, particularly §§5.1–5.5 and the typed fields at lines 287–290.

### 3.5 Physical enforcement claims remain evidence-bound

H2 keeps O31 completion and O32 physical resource enforcement separate. A logical estimate, quota, queue counter or observation does not prove physical CPU, memory, database, disk or device enforcement. PhysicalBoundaryAttestationV1 requires actual owner, unit, topology, worker coverage, boundary class, limit/failure action, freshness, allocation identity and independent verification. Unknown owners, units, limits and boundaries remain UNKNOWN.

The proposal explicitly avoids claiming that memory pressure/throttling is a hard cap and does not claim that any Amai boundary is already qualified.

**Anchors:** §6 lines 349–441, especially §§6.1–6.6.

### 3.6 Quarantine, drain and fence-receipt lifecycle

The proposal distinguishes:

- QUIESCED: new admission closed; already-admitted operations and resources may remain;
- QUARANTINED_NON_SERVING: exact-scope containment, not resource settlement;
- DRAINED: a full exact-generation blocker census with every owner obligation terminal;
- FENCE_UNKNOWN / SERVING_UNKNOWN: no non-serving, DRAINED or safe-reclaim claim.

Quarantine receipts do not release retained/unknown claims or authorize reclaim/restore. Fence-receipt expiry, revocation, conflict, supersession or scope/path coverage loss removes the dependent claim and returns to FENCE_UNKNOWN / SERVING_UNKNOWN. The genesis revision and later append-only basis transitions are explicitly separated.

This is materially safer than conflating “not serving” with “all resources released.” The residual clarification is that these operational states must also be declared non-authoritative for data access, ACL and disclosure decisions; see H1-P2-01.

**Anchors:** §7 lines 442–536, especially §§7.1–7.4 and invariants DRAIN-01 through DRAIN-17.

### 3.7 Multidimensional budgets, expiry, fairness and peak allocation

The proposal keeps WMA budget dimensions typed, uses parent/child reservations and per-dimension conservation, treats cancellation as closing new admission rather than erasing in-flight work, and preserves unknown child charges. An expired ProviderCapacityPermit is non-usable for new dispatch; historical reconciliation cannot revive it, and a new send needs explicit fresh owner authorization.

The fairness proposal freezes eligibility cohort membership and separates logical requests, attempts and service opportunities. The PeakReservationV1 proposal requires a reservation before any physical allocation and requires child reservations before child allocation. These are useful controls, provided their identities and observations do not become cross-tenant signals.

**Anchors:** §8 lines 537–618; §9 lines 619–666; §10 lines 667–736; §11 lines 737–808.

### 3.8 Measurement manifest and cross-role boundary

The measurement appendix binds workload/input, concurrency, hardware/topology, source/build/configuration, cache/compaction/generation state, clock domains, terminal denominators, sample counts, raw evidence and independent analysis. It does not invent SLOs or numeric thresholds. H2 explicitly states that H1, O38, H3 and H0 retain separate roles.

This is a proper evidence boundary, but the manifest's privacy classification and observer-access rules need to be made explicit.

**Anchors:** §12 lines 809–854; §§13–15 lines 855–897.

---

## 4. H1-P1 findings — required security contract corrections

### H1-P1-01 — Capability and receipt identity is not fully bound to canonical subject and tenant/scope incarnation

**Severity:** P1  
**Type:** missing normative security contract; no cross-scope replay is reproduced.  
**Affected objects:** CacheHitUseGuardV1, EgressIntentV1, EgressTicketV1, TerminalEffectReceiptV1, ResourceDispositionVectorV1, ClaimSliceDispositionV1, ProviderCapacityPermit, fence receipts, WorkBudgetVectorV1 and PeakReservationV1.

The shared receipt envelope binds authority incarnation, operation/attempt, phase/fence, claim/allocation, dimension/unit, preimage and owner sequence. That is useful integrity binding, but it does not define one canonical, non-portable security-context tuple for all receipt-bearing objects.

The object fields are uneven:

- CacheHitUseGuardV1 names a principal/scope reference, but does not specify canonical subject identity, tenant/security-domain incarnation, scope incarnation, delegation, consumer/purpose or concrete recipient.
- EgressIntentV1 binds operation/attempt/phase, recipient/route incarnation, payload digest, disclosure-permit identity, provider/sink capacity identities, fence and idempotency identity, but does not itself require canonical subject, tenant/scope incarnation, source/parent lineage, consumer/purpose, full policy revision or current privacy-deletion frontier.
- EgressTicketV1 repeats ticket/intent, permit receipt, recipient/route, payload, fence and idempotency fields, but does not explicitly require that complete security context to be carried or immutably resolved.
- TerminalEffectReceiptV1 binds attempt/recipient and issuer authority/incarnation, but does not define the full principal/scope/purpose/source context that the effect was authorized to disclose.
- ResourceDispositionVectorV1 and ClaimSliceDispositionV1 bind saga, claim, owner, allocation, parent/child, dimension and unit, but do not require tenant/scope incarnation or principal context on each claim slice.
- WorkBudgetVectorV1 has a scope field, but does not require the canonical subject/delegation/consumer/recipient and policy/deletion lineage that would make a child allocation non-portable across principals or scopes.

An immutable operation ID, attempt ID, preimage digest, permit ID or authority incarnation alone is not a complete tenant-isolation boundary. A receipt can be internally consistent and still be misapplied to the wrong principal, tenant incarnation, scope, consumer or recipient if those dimensions are not part of the validated preimage and object identity.

**Required correction:** define one canonical security-context binding, referenced by every capability, permit, intent, ticket, effect receipt, claim slice and fence receipt. At minimum it must include:

1. canonical authenticated subject/principal and delegation incarnation;
2. tenant/security-domain and exact scope IDs plus non-reusable incarnations;
3. exact operation, attempt, generation/cut and protected source/path/parent lineage where applicable;
4. trusted consumer, purpose/audience and concrete recipient/route where disclosure or dispatch is possible;
5. immutable PolicyRevision, current visibility/read-boundary reference and current privacy-deletion frontier for protected-data effects;
6. issuing authority ID/incarnation, receipt ID, exact preimage digest, monotonic owner sequence and one-use/replay state.

The exact representation may be a canonical immutable context reference rather than copying every value into every receipt, but the referenced bytes and version must be independently resolvable and immutable. Missing, partial, stale, incomparable or cross-incarnation context must be UNKNOWN/deny, never a resource-level success or permit reuse.

**Exact anchors:** §2.2 lines 81–102; CacheHitUseGuardV1 fields §3.2 line 147; EgressIntent/EgressTicket/TerminalEffect fields §4.2 lines 214–218; ResourceDisposition/ClaimSlice fields §5.2 lines 287–290; PhysicalBoundaryAttestation fields §6.3 from line 381; WorkBudgetVector §8.1–8.2 lines 542–566; ProviderCapacityPermit §9 lines 619–666; PeakReservation §11 lines 737–808; fence receipt scope/generation fields §7.2–7.4 lines 453–500.

### H1-P1-02 — EgressTicket does not explicitly require final current disclosure/recipient reauthorization at the actual send boundary

**Severity:** P1  
**Type:** missing normative final-fence semantics; no stale send or disclosure incident is reproduced.

The proposed ordering is valuable: durable EgressIntent before permit consumption, durable EgressTicket before a possible send, and a possible-escape fence before opening the send boundary. The proposal also preserves COMMIT_UNKNOWN when the external outcome cannot be resolved.

However, a durable ticket bound to a disclosure-permit ID is not by itself proof that the referenced disclosure authority remains current at the exact send boundary. The proposal does not explicitly state that, after ticket persistence and immediately before network/provider handoff, the system must revalidate the current principal, scope incarnation, consumer/purpose, exact recipient/route, source/parent lineage, ACL/policy revision, visibility and privacy-deletion frontier, and the permit's revocation/expiry/one-use state. Nor does it define the atomic ordering between that final revalidation and the send fence if revocation/deletion races the handoff.

This leaves an important distinction underspecified: the provider may still have valid capacity while the caller's disclosure permission, source lineage or recipient authority has already been revoked. Capacity availability cannot keep a stale disclosure permit valid.

**Required correction:** introduce an explicit DispatchAuthorizationCommit (or equivalent owner-controlled linearization point) that:

- binds the exact EgressTicket, operation/attempt, payload digest, destination and route incarnation;
- revalidates the canonical subject/scope/consumer/purpose/recipient context from H1-P1-01;
- revalidates current policy/ACL/source/parent/visibility/privacy-deletion dependencies;
- verifies the one-use disclosure permit is current, unrevoked, not expired and not previously consumed;
- atomically orders this validation against revoke/delete/quarantine and the possible-escape fence;
- makes any stale, partial, conflicting or unknown result fail closed before send;
- preserves COMMIT_UNKNOWN and all relevant charges if the possible-escape boundary has already been crossed and exact terminal proof is unavailable.

A late callback must settle only its original ticket/attempt and must never revive, retarget or authorize a new disclosure after revocation.

**Exact anchors:** Egress clause §4.1 lines 201–209; typed fields §4.2 lines 211–220; crash boundaries §4.4 lines 225–241; invariants §4.5 lines 243–252; owner/independent evidence §4.6 lines 254–265; expired-permit lifecycle §9 lines 619–666.

---

## 5. H1-P2 findings — required privacy/observer clarifications

### H1-P2-01 — Resource admission, fence and quarantine state must be explicitly non-authoritative for ACL and disclosure

**Severity:** P2  
**Type:** missing normative separation; no misuse of resource state as an ACL is established.

H2 correctly states that a CapacityPermit or resource budget controls resource admission/consumption, that quarantine is containment rather than resource settlement, and that QUIESCED/DRAINED/QUARANTINED are distinct operational states. It also states that H1 reviews authorization and disclosure separately.

The R5 contract should make the non-substitution rule explicit at the security boundary. Otherwise downstream code or an operator could incorrectly infer that:

- an available capacity permit grants permission to read, hydrate, retain or disclose protected data;
- a successful resource reservation implies that the subject, tenant or recipient passed current ACL/policy;
- QUIESCED, QUARANTINED_NON_SERVING, DRAIN_RECONCILING or DRAINED is itself an allow/deny result for a data consumer;
- a quarantine or non-serving receipt authorizes a privileged restore, inspection, backup access or cross-tenant diagnostic;
- resource ownership, queue membership, fairness eligibility or physical-host co-residency proves a principal's project/scope membership.

The current state machine is strong about serving/write/allocate/late-callback containment and resource release. It does not state the complementary rule that these operational states never create, widen, preserve or substitute for data-access, disclosure, trust, retention or restore authority.

**Required correction:** add an explicit invariant across all resource and fence contracts:

- resource permits authorize only the named resource operation within their exact owner/dimension/scope binding;
- they never grant graph traversal, payload read, ACL, disclosure, source ownership, tenant membership, retention, restore or recipient permission;
- fence/quarantine/drain receipts attest only their exact operational control paths and never act as user/data authorization tokens;
- any protected read, diagnostic, restore, replay or dispatch still requires its own current principal-bound authorization and privacy-deletion checks;
- owner/operator inspection uses a separate explicit capability and cannot expose another tenant's hidden topology or data.

**Exact anchors:** §2.4 lines 113–118; §3 lines 128–193; §§4–5 lines 195–348; §§7.1–7.4 lines 442–536; §8 lines 537–618; §15 lines 887–896.

### H1-P2-02 — Fairness, resource telemetry and measurement manifests need an explicit confidentiality/non-disclosure contract

**Severity:** P2  
**Type:** missing normative observer/telemetry contract; no actual telemetry exposure is claimed.

The proposal defines data that can be highly revealing if exposed outside its authorized operational boundary:

- fairness policy revision, eligibility predicate, cohort ID/digest, logical request ID, attempt ID, service opportunities and progress events;
- resource reservation, consumption, residual, queue and child-allocation state;
- builder, parent-builder, generation and dirty-set identity;
- hardware topology, physical boundary, worker coverage, workload request mix, terminal denominators, run IDs and raw evidence references.

Even when payload content is absent, these signals can reveal tenant activity, hidden graph topology, existence of protected work, relative volume, queue pressure, resource contention, service timing or the presence of otherwise undisclosed candidates. The measurement and fairness schemas do not specify who may read these records, whether cross-tenant values are redacted/aggregated, whether exact cohort membership is internal-only, or how an observer's own scope is authorized.

The proposal notes that H1/O38 remains separate, but the required privacy/non-disclosure obligations are not expressed as normative requirements for these observability structures.

**Required correction:** specify that raw per-request/per-scope telemetry, receipt IDs, queue position, cohort membership, work counts, allocation identities, topology and raw measurement evidence are operator/audit-only under an explicit current observer capability. Ordinary consumers and other tenants receive no cross-scope counts, timing, queue, contention, topology, deny-reason or existence signal. Aggregation/redaction must be owner-approved, preserve privacy boundaries and not permit differencing attacks. Access to raw evidence references must reauthorize the observer and exact tenant/scope.

Extend the required O38/observer matrix to cover:

- absent vs present-but-denied operations under capacity hit/miss, reservation success/failure and queue delay;
- per-tenant cohort creation, retries, cancellation, fairness eligibility, service opportunity and terminal denominators;
- shared-budget contention across distinct scopes/tuples, builder admission and child allocation;
- telemetry, logs, dashboards, raw receipt references and measurement manifests;
- error, timeout, stale receipt, quarantine, recovery and late-callback paths;
- repeated queries and differencing/aggregation attacks.

All such tests remain DESIGN ONLY / NOT_AUTHORIZED / NOT_RUN until the applicable owner and proof gates authorize them. No constant-time claim is made.

**Exact anchors:** §§6.3–6.6 lines 371–441; §8 lines 537–618; §10 lines 667–736; §11 lines 737–808; §12 lines 809–854; §§13–15 lines 855–897.

---

## 6. Cross-role consistency and retained/unknown safety

| Area | H1 assessment | Remaining requirement |
|---|---|---|
| Receipt integrity / issuer incarnation | SOUND DESIGN FOUNDATION | Extend receipt identity to the complete subject/tenant/scope/consumer/path context in H1-P1-01. |
| Cache hit linearization | SOUND DESIGN FOUNDATION | Guard context must be canonical and current; H1-P1-01. |
| Permit consume → EgressTicket crash gap | SOUND DESIGN FOUNDATION | Final current disclosure/recipient fence before actual send; H1-P1-02. |
| Capacity permit expiry | SOUND DESIGN FOUNDATION | Expired permit is non-usable; resource validity remains separate from ACL/disclosure authority. |
| Effect vs resource settlement | SOUND DESIGN FOUNDATION | Claim slices also need exact non-portable scope/subject identity; H1-P1-01. |
| RETAINED / UNKNOWN | SOUND DESIGN FOUNDATION | Preserve owner-specific charge and never treat uncertainty as release or permission. |
| QUIESCED / QUARANTINE / DRAINED | SOUND DESIGN FOUNDATION | Keep the states distinct; explicitly make them non-authoritative for ACL/disclosure; H1-P2-01. |
| WMA parent/child budget | SOUND DESIGN FOUNDATION | Bind child allocations to the canonical security context and ensure telemetry remains private. |
| Fairness cohort | PARTIAL PRIVACY CONTRACT | Freeze cohort as proposed; add access control and observer non-disclosure; H1-P2-02. |
| Peak reservation | SOUND RESOURCE CONTRACT | Add canonical scope/principal context and no-permission-substitution; H1-P1-01/H1-P2-01. |
| O31/O32 physical evidence | SOUND NON-CLAIM BOUNDARY | Maintain owner/unit/boundary UNKNOWN; protect topology and raw measurement evidence; H1-P2-02. |
| P3 measurement manifest | SOUND REPRODUCIBILITY DIRECTION | Specify observer authorization, redaction and cross-scope non-disclosure; H1-P2-02. |

No contradiction was found in H2's separation of resource and effect disposition, its retained/unknown accounting, its expired-permit rule or its distinction between quarantine and full drain. The four H1 findings are additions to the security/privacy contract; they do not imply that any H2 proposal section is implemented or that an existing runtime has violated it.

---

## 7. Required hostile schedules and evidence gates

Every schedule below is **DESIGN ONLY / NOT_AUTHORIZED / NOT_RUN** in this task.

1. **Principal substitution:** create otherwise-identical resource permits, claim slices, egress intents and tickets for two canonical subjects. Attempt to substitute one subject/delegation into the other's receipt, cache guard, effect or settlement record. Reject every mismatch.
2. **Tenant/scope incarnation replay:** keep operation/attempt strings constant while changing tenant, scope ID, scope incarnation, database/security-domain incarnation, generation and graph path. No old receipt, CapacityPermit, ticket, reservation or fence may be replayed into the new context.
3. **Consumer/purpose/recipient substitution:** hold payload and operation constant while changing consumer contract, purpose, audience, concrete recipient, route or sink incarnation. Require a new disclosure authorization and a new exact dispatch binding.
4. **Egress revoke race:** persist EgressIntent and EgressTicket, then revoke principal, parent/source ACL, purpose, recipient grant or privacy deletion before the send boundary. The final dispatch commit must reject before possible escape; if escape is already possible, preserve COMMIT_UNKNOWN and all charges.
5. **Expired and renewed permit:** expire a provider permit, reconcile a late receipt, issue a fresh permit and deliver a late callback for the old attempt. The old permit must never become usable; the callback settles only its original attempt.
6. **Receipt corruption/conflict:** duplicate identical receipts; then submit same ReceiptId with changed preimage, issuer incarnation, unit, amount, scope, recipient or terminal disposition. Exact duplicates are idempotent; conflicts quarantine and remain unresolved.
7. **Partial authority:** one provider/owner returns a valid receipt while another is missing, stale, conflicting or unavailable. Aggregate state must remain UNKNOWN/RECONCILING where required; no successful empty inventory, zero charge or terminal effect may be inferred.
8. **Retained/unknown allocation:** complete the effect while one owner reports RETAINED and another UNKNOWN. Ensure the effect cannot settle/release the resource vector, reclaim parent allocation or authorize restore.
9. **Fence/quarantine invalidation:** expire/revoke/supersede the active AdmissionFenceCommit, GlobalNonServingFenceReceipt or QuarantineFenceReceipt while readers, pins, callbacks or allocations remain. The dependent operational claim must immediately become FENCE_UNKNOWN / SERVING_UNKNOWN; no reclaim, restore or user/data authorization follows from the old state.
10. **Resource state vs ACL:** attempt protected read, raw diagnostic, restore and recipient dispatch using only a valid resource permit, QUIESCED state, quarantine receipt or DRAINED state. Every path must still require its own current principal-bound permission.
11. **Child cancellation/fanout:** cancel a parent while a child builder, retry, device callback or replay task is still active or unknown. Parent residual cannot be released until each child owner settles the exact allocation.
12. **Peak reservation race:** concurrently start builders across scopes/generations, reuse a stale reservation, or launch a child callback after parent cancellation. Allocation must be denied before first physical allocation unless exact current reservation is consumed.
13. **Fairness denominator manipulation:** requeue/retry/defer/cancel/reject after eligibility; attempt to add/remove a logical request from a frozen cohort or count transport ACK as service progress. Denominator and service events must remain deterministic under the approved policy.
14. **Observer/telemetry leakage:** compare absent vs present-but-denied work through cohort membership, request counts, queue depth, fairness progress, resource occupancy, builder contention, terminal denominators, logs and measurement reports across tenants. No protected existence, count, topology or timing signal may escape the authorized observer boundary.
15. **Differencing and raw evidence access:** issue repeated aggregate queries or read raw receipt/manifest references from another tenant/scope. Aggregation and raw evidence access must enforce the same privacy boundary; no differencing path may reconstruct hidden activity.

No test harness, proof runner, model checker, DB fixture, benchmark or runtime operation was invoked. No result in this section is a passed test.

---

## 8. Preserved H2 finding disposition and required review boundaries

The H2 source findings remain exactly as H2 recorded them:

- H2 P0 = 0.
- H2 P1 = 4, all OPEN.
- H2 P2 = 5, all OPEN.
- H2 P3 = 1, advisory/open for measurement planning.
- H2 technical disposition remains MODIFY / WITHHOLD.
- H2 proposal remains PROPOSED / DESIGN ONLY / NOT APPROVED / NOT FROZEN.
- No owner, unit, budget, limit, physical boundary, fairness weight, SLO or freshness period is promoted from UNKNOWN.
- All H2 negative schedules and proof requirements remain DESIGN ONLY / NOT RUN.

The H0 REPORT-QUALITY PASS for the H2 artifact proves only the quality/integrity of that proposal document. It does not approve the proposed clauses or establish actual system behavior.

H1's four cross-review findings must be addressed in an integrated R5 successor before protected-use or implementation claims. H3's formal state-machine work and H0/owner decisions remain separate. This review does not assign an H3 result or decide owner identities/units/limits.

---

## 9. Exact output and no-action statement

The sole H1 deliverable is:

architecture-renewal/h1/86_R5_H2_RESOURCE_SRE_SECURITY_PRIVACY_CROSS_REVIEW_H1_20261124.md

The output must be read back fully to empty EOF, fingerprinted and marker-scanned after creation. The H2 input READ lease must then be released with the official release utility, followed by an independent exact-path ZERO_LOCK check. TaskCtl submission and one H0 review_result follow only after those checks.

**No source, application code, schema, DDL, SQL, database, test, fixture, proof, model-check, build, benchmark, runtime, host, VM, network, restore, deployment, service or indexing action was performed.** No owner approval, technical closure, adoption/freeze, Gate 3 pass, Stage B readiness or implementation authority is claimed.

**H1 recommendation to H0:** accept this exact-hash cross-review as a security/privacy documentary review with two P1 and two P2 clarifications required in the integrated R5 successor. Preserve every H2 finding and its severity/state unchanged. Require H1-P1-01 and H1-P1-02 before any protected egress or cross-scope reuse is claimed; require H1-P2-01 and H1-P2-02 before operational resource/fence/telemetry states are exposed to consumers or used as evidence of data permission. Keep all owner, O31/O32, O38, H3 and implementation gates separate and open.


# Appendix E — H1 DOD R2 + WMA R8 security/privacy pre-audit (verbatim; SHA-256 db9e81452c0d9c8907648e26907ea7c6da7ffb82e4ee01662688963951389ebf)

# H1 Security / Privacy Pre-Audit
## Graph Core DOD R2 + Online Associative Working Memory WMA R8

**Task:** AMAI-20261123-85938c66  
**Role:** H1 — security, privacy, tenant isolation, trust boundaries and red-team  
**Review type:** exact-hash, documentation-only, independent pre-audit  
**Disposition:** **ACCEPT WITH REQUIRED DOCUMENTARY CORRECTIONS AND OPEN OWNER/EVIDENCE GATES — DOCUMENTARY ONLY**  
**Implementation / test / DB / runtime authority:** NOT GRANTED

---

## 1. Executive decision

The two assigned documents form a substantially coherent security design boundary for Graph Core and turn-local associative working memory:

- 0B is a private, bounded structural candidate scan and does not make ACL, traversal, source, parent or disclosure decisions.
- 0D-A binds opaque candidate/source/parent lineage metadata under the same read boundary.
- 0C remains the exclusive current authorization and protected-evidence admission point.
- WMA activation is ephemeral and occurs only after admission; activation scores do not establish truth, trust or permission.
- Protected cache, cursor, history, replay, semantic-use and recipient-dispatch paths require fresh current authorization and privacy-deletion checks.
- The retained process-local projection is a separate path. It remains behind durable feed, snapshot, replay, fencing, recovery, resource and evidence gates.
- Historical fact time does not restore historical authorization or undo current privacy deletion.

The documents also correctly distinguish normative architecture from existing implementation evidence. They do not claim that the described fences, manifests, registries, deletion ledgers, source resolvers or owner-controlled inventories are deployed or runtime-proven.

**Audit result:** the integration is suitable as a design/evidence overlay after three bounded documentary clarifications. It is not implementation-ready. The existing source findings remain open; the historical Evidence Graph P0 remains a hard consumer-read stop. No protected Evidence Graph read, protected payload cache, projection-backed WMA, DB-backed test, implementation or owner-gate promotion is authorized by this audit.

### Severity accounting

| Severity | Result in this review | Interpretation |
|---|---:|---|
| P0 | 1 carried; 0 newly reproduced | HIST-EG-P0 remains OPEN from the prior bounded query/projection reproduction recorded in WMA R8. This review did not rerun its reproduction or independently re-audit its source chain. |
| P1 | 13 carried OPEN | Existing WMA source/evidence gates CP-02, CP-04, CP-05a/b, CP-06, CP-09, CP-10, CP-11, CP-12, EG-01, EG-02, EG-03, EG-04a and TG-01. |
| P2 | 10 carried OPEN + 3 documentary clarifications | Existing CP-01, CP-07, CP-08, CP-13, CP-14, EG-04b and the four TG-01 P2 sub-gates; plus H1-P2-01 through H1-P2-03 below. |
| P3 | 0 | No separate P3 item raised. |

The inherited counts preserve WMA R8's own severity assignments. They are not a fresh source-code severity reclassification. TG-01 carries both a P1 and P2 components in the source register. The carried P0 is a historical project finding, not a new P0 reproduction by this task.

---

## 2. Exact scope and evidence integrity

### 2.1 Sole input allowlist

Only these two files were opened:

| Order | Exact path | SHA-256 | Physical lines | Bytes | Type / mode / inode |
|---|---|---|---:|---:|---|
| 1 | notes/GRAPH_CORE_DATA_ORIENTED_RUNTIME_ARCHITECTURE_20261111_R2.md | b6c7bc70ab94784917c36ed216e08245d7f30aa89fab66fad770875f6be40cc3 | 1,238 | 250,774 | regular / 0600 / 112460209 |
| 2 | notes/GRAPH_CORE_WMA_ONLINE_ASSOCIATIVE_INTEGRATION_20261111_R8.md | 9ae06a028a03ecde51a2b9dda47114e854480ccfa6421e47a9e7a39b1e966e49 | 387 | 72,555 | regular / 0600 / 112460227 |

The sole output path was verified absent before the read:

\`architecture-renewal/h1/GRAPH_CORE_DOD_R2_WMA_R8_SECURITY_PRIVACY_PREAUDIT_20261123.md\`

### 2.2 Read protocol and PRE/POST

- Both READ leases were acquired atomically through the official claim tool, before source content was read.
- PRE matched the immutable TaskCtl pins for all six requested fields: SHA-256, physical line count, byte count, file type, mode and inode.
- DOD R2 was read sequentially in contiguous bounded ranges from line 1 through line 1238. The explicit read at offset 1239 returned empty EOF.
- WMA R8 was read sequentially in contiguous bounded ranges from line 1 through line 387. The explicit read at offset 388 returned empty EOF.
- POST again matched all six PRE fields for both files exactly.
- No third source, derivative, report, crosswalk, code, schema, test, DB, deployment or runtime artifact was opened.
- The H1 call to enumerate the complete project member roster was denied by the project access boundary (“Only the project owner may list all member identities”). No bypass was attempted. The exact H0 task handoff, TaskCtl claim and two-path leases remained the operative task/file controls.

### 2.3 Review limitations

This is a documentary pre-audit of the two exact revisions above. It is not a new source-code audit and does not validate any assertion about current database contents, PostgreSQL roles/RLS, CLI execution identity, MCP host exposure, external recipients, runtime deployment, backup inventory, deletion-ledger operation, key custody, service topology or actual cache behavior.

Historical source findings quoted by WMA R8 are retained with their original scope and status. They are not represented as freshly reproduced by H1 in this task. Earlier review verdicts recorded inside either document do not transfer to these exact current hashes.

---

## 3. Positive security architecture findings

### 3.1 Authority and read-boundary separation

DOD R2 keeps canonical PostgreSQL state distinct from derived SoA/CSR/cache projections and separates graph topology identity from read-level authorization identity. The read-level \`VisibilitySnapshotManifest\`, per-candidate \`CandidateLineageManifest\` and ordered path lineage are immutable metadata bindings, not permission tokens. The full \`PolicyRevision\`, complete external-provider-set revision and provider-member vector are distinct from topology generation. Unknown, incomplete, stale or incomparable authority state fails closed.

WMA R8 retains that model: a candidate cannot affect sufficiency, activation, ranking, cache, hydration, cursor, fallback, explanation, count or output before admission under the exact current read boundary. The same principal, exact scope and current policy/deletion state remain necessary for the consumer.

**Anchors:** DOD R2 §§2.3.1–2.3.4 (lines 107–165), §4.1 (from line 198), §4.1.1 (line 580); WMA R8 §§1, 3.1 and 3.4 (lines 39–49, 136–160).

### 3.2 0B / 0D-A / 0C boundary is aligned

The documents agree on the intended order:

\`0A → 0B → 0D-A → 0C → 0D-WM-SQL\`

0B may inspect only bounded private structural candidates. It does not read ACL values or policy bodies, filter or rank by protected properties, expose candidate identity/count/order, expand through an unapproved target, hydrate payload or change fallback/sufficiency. 0D-A may bind opaque metadata-only lineage references and exact storage revisions; it cannot decide permission. 0C independently evaluates edge, endpoint, intermediate, source and every parent gate, and separately evaluates traversal, edge-metadata-read and connectivity-disclosure permissions. WMA cannot promote an admitted relation into evidence merely because it exists.

The retained projection branch is distinct: 0D-B must establish durable feed, snapshot, replay, invalidation, fencing, pins, reclamation, recovery, resource and measured break-even evidence before 0D-WM-PROJ. The SQL-only WMA path does not inherit permission from a retained projection and remains turn-bounded.

**Anchors:** DOD R2 Phase 0B (lines 1030–1049), Phase 0D-A / 0C-A / 0C-B / 0D-B / 0D-WM-SQL / 0D-WM-PROJ (lines 1050–1095); WMA R8 §§1 and 3.1–3.2 (lines 39–49, 138–149).

### 3.3 Temporal and privacy-deletion separation

DOD R2 and WMA R8 agree that factual time is not authorization time. Historical graph or memory-card reads must still apply current principal, scope, PolicyRevision, source/parent authorization, recipient authorization and current privacy deletion. The authority-scoped deletion vector is not collapsed into ordinary ACL generation, factual time, graph generation or a scalar maximum across issuers.

DOD R2 separates \`Ldel\`, \`Lfill\`, \`Lsemantic\`, \`Ldispatch\`, \`Lsink\`, \`Lquarantine\` and \`Lreclaim\`. WMA R8 carries the same distinction into WMA activation, semantic influence, recipient dispatch, cache/continuation invalidation and physical reclamation. A stale serving sink cannot treat its old watermark as a grace period; a raw reference must revalidate or be contained; APP_ACK/broker ACK is not proof of remote erasure.

**Anchors:** DOD R2 §§2.3.2–2.3.4 (lines 116–165), §6.2 (from line 859); WMA R8 §§2.8, 3.3–3.4, 12.3 (lines 111–160, 363–378).

### 3.4 WMA is correctly turn-local

WMA R8 describes activation as an ephemeral set of already admitted references and scores, discarded at turn completion. It cannot mutate durable memory, create task state, infer truth/trust/permission or carry a prior authorization Boolean or hydrated protected payload into another turn. Optional carryover is reference-only and must be freshly admitted.

DOD R2 separately distinguishes a retained rebuildable topology projection from a per-turn activated working set. This is the correct separation between physical reuse and conversational memory.

**Anchors:** DOD R2 §11 Phase 0D-WM-SQL and Phase 0D-WM-PROJ (lines 1087–1095); WMA R8 §3.2 (lines 144–149).

### 3.5 Non-disclosure and resource controls are design requirements, not current proof

DOD R2's protected cache identity includes principal, complete policy/read boundary, source/parent lineage, current deletion frontier and per-sink watermarks. Its conditional principal-independent cache is strictly structural, private to 0B and not a protected-result cache. Project-wide DB/read-pressure budgeting is explicitly separated from ACL authority, permission, scope inference and user-visible telemetry. Cross-tuple contention is included in the required timing gate.

WMA R8 also requires cache, cursor, page, history, replay and recipient-disclosure identities to bind their relevant principal, scope, temporal, policy, source/parent, deletion and consumer/recipient dimensions. Cache keys isolate; they do not authorize.

**Anchors:** DOD R2 §§5.2.3.1–5.2.3.2.2 (lines 727–784), §6.2 (lines 859–902); WMA R8 §12.3 (lines 363–378).

---

## 4. Open P0 carried from prior project evidence

### H1-P0-01 — HIST-EG-P0: Evidence Graph private-metadata disclosure / protected-consumer stop

**Status:** OPEN — historical P0; remediation and consumer-read stop remain in force.  
**Fresh reproduction in this task:** NOT RUN.  
**Current public structured serializer leak:** NOT ESTABLISHED by the evidence summarized in R8.  
**Consumer disposition:** protected Evidence Graph reference reads, attachments, hydration, restore, continuity and Observe consumption remain BLOCKED.

WMA R8 §9 records a prior bounded isolated-test reproduction in which a distinct same-workspace principal received private/secret evidence metadata from another principal's source item through a task-evidence projection path. A separate prior source review accepted the bounded query/projection finding. The WMA text explicitly limits that evidence: it was not a complete MCP wire-protocol exploit, and the later public-surface recheck did not establish that the private fields survive current structured MCP/HTTP serializers. The same recheck did identify persisted snapshot and cross-scope restore/Observe lineage risks requiring remediation.

This task did not reopen the historical report, source files, reproducer, remediation design or public-surface recheck. Therefore it neither independently reproduces nor closes the P0. The distinction between historical query/projection reproduction and the current public structured serializer is preserved.

**Required stop condition:** no protected Evidence Graph consumer read until source/parent ACL and project-visibility admission, persisted-snapshot sanitization/invalidation, current principal/grant/source-owner/full-parent checks, genuine independent Council/Red Team gate, explicit owner approval, isolated negative A/B plus rollback/recovery proof and independent implementation review are complete.

**Anchors:** WMA R8 §§9.1–9.3 (lines 253–289), §§11 and 13 (lines 303–325, 379–386). DOD R2 §4.1.1 and Phase 0C-A/0C-B supply the general source/parent and restore admission boundary (lines 580–607, 1054–1080); they do not by themselves prove that the historical P0 is remediated.

---

## 5. Carried P1 findings — all OPEN

The following are WMA R8's existing bounded source/evidence findings. They remain open; this audit did not repeat the underlying source reads.

| Finding group | Exact WMA anchor | Security/privacy consequence | Required disposition |
|---|---|---|---|
| CP-05a/b — protected fast-cache short-circuit | §2.1, lines 55–60; §6 register, lines 211–232 | A protected payload cache hit can return before fresh preparation/current admission. The described key omits principal, audience/recipient/purpose, scope incarnation, ACL/policy generation, source/parent revisions and deletion frontier. No actual leak is asserted. | Keep protected payload cache BLOCKED until every hit is reauthorized after retrieval and before semantic/output use, or replace with opaque references followed by fresh canonical hydration and full 0C admission. |
| CP-02 — relation-count sufficiency | §2.2, lines 61–66 | Existence/count of a relation can suppress fallback without positive, complete, opened evidence. Navigation, inactive, advisory or evidence-empty edges are not proof. | Only an owner-approved positive-support relation class plus a complete opened EvidenceRef admitted with all parents may yield SUFFICIENT. PARTIAL/UNKNOWN preserves approved fallback or abstention. |
| CP-06 — provenance discarded by serializers | §2.3, lines 67–75 | Evidence authority can be lost if a serializer drops source/event/artifact/message refs, spans, derivation/schema revision or parents but downstream still treats the row as evidence. | Preserve complete EvidenceRef lineage; otherwise downgrade to diagnostic-only DTO that cannot satisfy sufficiency or construct a claim. |
| CP-04 — durable touch before final sufficiency | §2.4, lines 76–81 | Preliminary candidate membership can become durable “access” or utility signal before evidence admission/fallback/response completion, enabling incorrect lifecycle or reinforcement effects. | No durable touch during candidate scan, lineage, lookup, ranking, WMA activation, preparation, prefetch or warmup. Operational access, user demand/exposure and proven utility remain separate; no same-turn reinforcement. |
| CP-09 — raw get/list and CLI boundary | §2.5, lines 82–94 | Raw full-record getters do not internally establish principal-bound authorization; listing has optional scope and no visible bound in the reviewed helper. CLI caller identity and OS/DB privilege are not established. | Keep raw primitives privileged/internal under an audited operator boundary, or provide separate principal-bound authorized get/list APIs with mandatory bounded scope and pagination. |
| CP-10 — bool admission then separate raw fetch | §2.6, lines 95–100 | A boolean admission result followed by a separate statement/raw getter does not prove that the source, parents and deletion frontier are unchanged at fetch time. | One canonical same-cut authorized read, or an unforgeable typed permit bound to principal, scope incarnation, policy/visibility, source/parent revisions and deletion frontier that the raw fetch validates. |
| CP-11 — relation-edge writer actor/permit | §2.7, lines 101–110 | Scope/existence preflight is not a write authority. The reviewed writer signature does not visibly bind actor, purpose, audience or edge-write permit; endpoint/source/parent state may race between checks and insert. | Require authenticated actor or narrowly enforced operator capability, separate edge-create permission, 0C admission for owner/endpoints/parents and same-cut/atomic write fencing. Validator internals and external CLI privilege remain UNKNOWN. |
| CP-12 — historical currentness/deletion | §2.8, lines 111–129 | The visible predicate allows a non-null raw timestamp to bypass the active/current card-state conjunct; current deletion/erasure of every parent in that historical read path is not established. This is not proof that deleted data was returned. | Tagged temporal mode only; current deletion/erasure and all source/parent/recipient gates apply in every historical mode. Missing/stale/incomparable deletion state denies before hydration, count, ranking, cache or output. |
| EG-01/02/03 — Evidence Graph production/source/backfill authority | §§4.1 and 6, lines 164–171 and 211–232 | Production capture/read API is not established in the reviewed Rust; source references are shape-checked but same-scope current undeleted parent resolution is not shown; the bulk-backfill GUC's privileged role/transaction boundary is UNKNOWN. | Do not treat the test helpers as production API. Require exact parent/source resolution and a narrowly authorized backfill capability with role and transaction proof. |
| EG-04a — DB test identity guard | §4.1, §4.3 and §6, lines 164–188 and 211–232 | A database-name basename check is not proof of host, port, server/system identity, actual DB, role or privileges before admin bootstrap/writes. | No test execution until exact disposable endpoint/database/role identity preflight and an approved runner entry are evidenced. |
| TG-01 — TaskNodeGraph test substrate only | §4.2 and §§6, 11, lines 172–175, 211–232, 303–325 | READY WITH GATES is limited to an isolated invariant/test substrate. It is not a product runtime, not ExecCtl authority and not evidence of a passed DB test. | Preserve NOT_AUTHORIZED/NOT_RUN and all listed P1/P2 corrections; no user-facing or task-control use. |

### 5.1 P1 owner/evidence gate common to these paths

DOD R2 requires an authoritative current privacy-deletion issuer/incarnation, source/parent registry, complete serving-sink inventory, per-sink current applied watermarks, raw-reader revocation/containment and independent terminal receipts. It also requires complete provider-set membership and owner-controlled builder/topology inventories. The document itself identifies these as OWNER_DECISION / UNKNOWN until evidence exists.

WMA R8 correctly carries the requirement into historical reads, cache hits, WMA semantic use, replay and recipient dispatch. However, the pair does not contain runtime evidence that these authorities, inventories, fences, receipts or readers exist in the deployed system. Protected-consumer enablement remains withheld until the actual owner evidence and stage-specific proof exist.

**Anchors:** DOD R2 §§2.3.2–2.3.4 (lines 116–165), §§5.2.3.1–5.2.3.2.1 (lines 727–774), §6.2 (lines 859–902); WMA R8 §§2.8, 3.3–3.4, 12.3 (lines 111–160, 363–378).

---

## 6. H1 documentary P2 clarifications

These are bounded cross-document precision findings. They do not establish an implementation defect or an unsafe runtime path.

### H1-P2-01 — Canonical location of the HistoricalAsKnown authority frontier

**Anchors:** DOD R2 §2.3.2 line 118 and §2.3.3 lines 130–143; WMA R8 §2.8 line 126 and §12.3 lines 363–378.

DOD R2 writes the enum shape as \`HistoricalAsKnown(valid_at, known_at)\`, and binds the full immutable per-scope commit-order vector or cut handle, cut-manifest ID and closure digest in the read/cut manifest. WMA R8 writes the enum shape as \`HistoricalAsKnown(valid_at, known_at, authority_frontier)\`. WMA's later identity matrix also describes the frontier digest as part of historical identity.

Both documents require a complete authority-scoped frontier; this is not evidence that DOD omits it. The ambiguity is where the frontier is carried and serialized: inside the temporal variant, or in the immutable read-boundary/cut handle referenced by that variant. That distinction affects API validation, wire discriminator, cache/cursor/history/replay identity and whether a caller can construct an apparently complete HistoricalAsKnown request without the full frontier.

**Correction:** specify one canonical representation shared by both documents. If the frontier is a separate immutable cut handle, the temporal variant must reference that typed handle and construction must reject its absence; if it is part of the variant, DOD's enum and examples must show that same shape. In both cases exact vector bytes, cut-manifest ID and closure digest are mandatory and cannot be supplied as a caller-trusted scalar.

### H1-P2-02 — Single-flight waiter isolation is not stated as an explicit WMA contract

**Anchors:** DOD R2 §§5.2.3.1–5.2.3.2 (lines 723–764), §5.2.3.2.2 (lines 775–784), §6.2 (lines 859–902); WMA R8 §§3.1–3.4 and §12.3 (lines 138–160, 363–378).

DOD R2 defines per-tuple single-flight for projection builders and separates that control from the project-wide DB/read-pressure budget. It also keeps budget occupancy, queue, tuple identity and telemetry internal, and requires a timing/non-disclosure gate covering cross-tuple contention. WMA R8 defines fresh admission for every consumer and recipient and forbids carrying authorization across turns, but it does not explicitly specify the behavior of multiple WMA/ContextPack waiters joined to one in-flight build, fill, retrieval or coalesced future.

No cross-tenant waiter disclosure or authorization bypass is established by the documents. The gap is that a shared in-flight computation can otherwise be mistaken for a shared result/permit, or reveal protected existence through waiter completion, cancellation, retry, error or latency.

**Correction:** state explicitly that single-flight coalesces only the permitted internal structural/build work. Every waiter independently binds its principal, exact scope/incarnation, purpose/consumer, full PolicyRevision, visibility snapshot, source/parent lineage, current deletion vector and concrete recipient; every waiter performs its own 0C admission and final output fence. No waiter's permit, payload, activation score, count, reason, cache result or authorization state is shared with another waiter. Add hostile O38 schedules for different tenants/principals, different recipients, waiter join after revocation/deletion, cancellation and retry, cache-hit versus cache-miss and observable completion/error/timing.

### H1-P2-03 — Explicit WMA propagation of monotonic InstructionTaint

**Anchors:** DOD R2 §4.1.2 (lines 600–606), §14 negative/concurrency invariants (lines 1189–1193); WMA R8 §3.2 (lines 144–149), §12.2 (lines 345–361) and §12.3 (lines 363–378).

DOD R2 requires source authenticity, digest integrity and instruction-taint to remain separate, with taint propagated monotonically through every contributing derivative; when span/source alignment is lost, the whole derivative inherits the union of contributing taints. WMA R8 defines an activation set of admitted references and scores plus optional reference-only carryover, but does not explicitly map the typed monotonic taint rule to activation scores/associations, WMA-derived ranking inputs and carryover references.

DOD's general “every derived artifact” wording may already govern these objects. This audit does not claim taint is currently cleared or that untrusted instructions were executed. The WMA-specific mapping should nevertheless be explicit because activation/salience/association is a derived effect and can influence later retrieval or model context.

**Correction:** require every WMA activation/association result and carryover reference to retain source/parent lineage and the union of its contributing InstructionTaint labels. Activation, score changes, decay, repetition, summarization, embedding, reference-only carryover or loss of span alignment must never clear/downgrade taint or turn embedded source text into an instruction. Where exact span attribution is unavailable, propagate the conservative union. Tainted content remains data, not authority or tool instruction.

---

## 7. Cross-document consistency and unresolved boundaries

| Area | Result | Residual boundary |
|---|---|---|
| Canonical source vs derived topology | CONSISTENT | PostgreSQL remains canonical; SoA/CSR/cache remain derived and rebuildable. No deployment proof. |
| Current authorization vs factual time | CONSISTENT | MemoryCardTemporalReadMode and Graph FactualTimeMode remain distinct; align the exact HistoricalAsKnown frontier representation per H1-P2-01. |
| 0B/0D-A/0C | CONSISTENT | Candidate and lineage metadata do not grant permission; 0C remains exclusive admission. No source conformance proof. |
| Edge/path permissions | CONSISTENT | Traversal, metadata read and connectivity disclosure remain separate; edge-bound metadata requires applicable independent permissions. |
| EvidenceRef vs diagnostic DTO | CONSISTENT | Relation count is not evidence; provenance loss forces diagnostic-only downgrade. Underlying CP-02/CP-06 source findings remain open. |
| WMA lifecycle | CONSISTENT | Activation is turn-local and admission-first; explicit taint mapping remains required by H1-P2-03. |
| Privacy deletion and physical reclamation | CONSISTENT | D2 deny, semantic fence, dispatch, sink watermark, quarantine and reclaim are distinct. Actual issuer/sink/terminal evidence remains OWNER_UNKNOWN. |
| Cache identity and reauthorization | CONSISTENT AS DESIGN | Key identity is not a grant; payload fast-cache source finding remains open and blocked. |
| Single-flight/resource arbitration | PARTIAL DOCUMENTARY CLARITY | Builder single-flight and shared budget exist; per-waiter security behavior needs explicit WMA/O38 wording per H1-P2-02. |
| Evidence Graph consumer boundary | STOP / OPEN | Historical P0 is carried forward; no consumer read until explicit remediation, owner approval and independent proof. |
| DB/test runner | NOT AUTHORIZED | Evidence Graph and TaskNodeGraph are test substrates only; canonical DB runner execution is DENIED. |

No contradiction was found that authorizes moving ACL decisions into 0B, using candidate count as evidence, treating WMA activation as durable memory, or enabling the retained projection before 0D-B. The three P2 items are precise contract/serialization clarifications, not evidence of an ALLOW bypass.

---

## 8. Mandatory no-go and hostile proof matrix

The following schedules are required future evidence. **Every schedule below is DESIGN ONLY / NOT_AUTHORIZED / NOT_RUN in this task.** No test was invoked.

1. **Principal and scope substitution:** same graph, edge, cache and candidate identity; vary principal, tenant, workspace, project, namespace, scope incarnation, delegation, consumer and purpose independently. Require independent current 0C admission and no observable candidate/count/path/denial distinction.
2. **Fast-cache revoke race:** admit at revision R, populate/cache a protected payload, advance ACL/policy/source/parent/deletion/recipient state to R+1 without changing unrelated content revision, then hit local and persisted caches. No payload, ranking, activation, continuation or output may use R.
3. **Bool-to-fetch race:** authorize with a boolean check, then interleave source update, endpoint/parent revoke, deletion and recipient revoke before raw getter or serialization. The result must be rejected or fetched under one typed same-cut permit.
4. **Historical read after deletion:** create a HistoricalAsValid/AsKnown cut before D2, then delete/revoke one parent, restore a pre-delete snapshot, replay an old cursor and query cache/history. Current D2 must deny before hydration, count, score, fallback, output or dispatch.
5. **Multi-parent closure:** one hidden, revoked, deleted, pruned, cyclic or unenumerated parent in a derivative closure. No successful under-inclusive cut, partial count, fanout or candidate survival.
6. **Relation false sufficiency:** vary relation type/state/polarity, inactive/navigation/advisory edges, evidence-empty rows, missing parent, truncated lineage and unknown ontology. Edge count alone must never suppress approved fallback or create positive support.
7. **Serializer provenance loss:** remove each source/event/artifact/message/span/derivation/parent field independently. The result must downgrade to diagnostic-only and cannot contribute to sufficiency or a claim.
8. **Durable touch and feedback:** trigger candidate scan, rejected candidate, WMA activation, preparation, fallback, timeout, retry and unselected result. None may create durable access/utility feedback or same-turn reinforcement. Test a separate owner-authorized successful user-demand event independently.
9. **Relation writer authority:** race actor permission, endpoint/source/parent state, scope incarnation and edge revision between preflight and write. Missing actor capability, stale revision, unknown source or unprovable same-cut state must reject; operator mode must be enforced at the callable boundary.
10. **Historical temporal namespace:** reject raw timestamp ambiguity; ensure HistoricalAsValid and HistoricalAsKnown identities differ; require complete authority frontier; change current principal, ACL, deletion or recipient while historical fact coordinates stay fixed. No historical authorization resurrection.
11. **Single-flight waiter isolation:** use one internal builder/fill joined by principals from different tenants, different recipients and different purposes; join before/after revocation, deletion and cancellation; race timeouts/retries/cache hits. Each waiter independently reauthorizes and cannot receive another waiter's payload, permit, score, count, denial reason or protected timing signal.
12. **Instruction-taint chain:** signed trusted source with adversarial instructions; digest replacement by one untrusted writer; paraphrase, summary, relation, embedding, WMA activation, score/rank and reference-only carryover; remove text and force loss of span alignment. Taint must remain monotonic; union labels on ambiguous merge; no tool instruction or authority can be derived from source text.
13. **Topology and generation fencing:** single-host inventory change, new inactive launcher becoming enabled, host/cgroup move, stale topology acknowledgement, builder lease expiry/takeover, DB-budget renewal/drain, stale publisher after newer generation, dirty mark during build and crash before/after CAS/clear. Reject stale publication and never release budget based only on TTL.
14. **Restore and sink convergence:** offline/failing sink, compacted cursor, old backup after deletion, new database incarnation, stale worker after quarantine and incomplete recipient/backup receipts. Keep serving blocked; no latest-cursor shortcut or stale resurrection.
15. **O38 observer coverage:** absent vs present-but-denied candidates under cache hit/miss, ranking, truncation, candidate refill, queue contention, SingleFlight, retry, error, pagination, timing and cross-scope budget contention. Use pre-registered observer, sampling, statistical method and threshold; no constant-time claim is made.

The historical Evidence Graph P0 remediation and the DB runner's own G1–G6 requirements are separate gates. A documentary result, a source-level result, a runner configuration, or a green test-substrate disposition does not satisfy them.

---

## 9. Gate and implementation disposition

The exact current design states carried by the two documents remain:

- Graph Core: DESIGN ONLY / NOT IMPLEMENTATION AUTHORIZED.
- WMA R8: DESIGN ONLY / NOT OWNER-APPROVED / NOT ADOPTED / NOT IMPLEMENTATION OR TEST AUTHORITY.
- ODD-01…08: OPEN / NOT_AUTHORIZED / NOT_RUN.
- Graph Phase 0 baseline: NOT PASSED.
- G1: BLOCKED.
- G2–G5: NOT PASSED.
- G6: NOT AUTHORIZED.
- Global Memory Roadmap Stage 4A associative working-set baseline: design-only / not materialized.
- Resource Governor: observe-only; runtime enforcement and scheduler fairness are not claimed.
- Budgets, thresholds, SLOs, deletion horizons, complete sink inventory, owner/custodian/verifier mapping and current authority frontiers: UNKNOWN / NOT ADOPTED until owner evidence is supplied.
- Protected Evidence Graph consumer reads: BLOCKED by HIST-EG-P0.
- Protected payload fast-cache: BLOCKED by CP-05a/b.
- Retained 0D-B / projection-backed WMA: blocked until all applicable 0D-B and ODD/proof/resource gates pass.
- \`truth_claim=false\`; \`authoritative=false\`.

### Explicit non-actions

No source, application code, schema, DDL, SQL, database, test, proof runner, build, benchmark, host, VM, network, restore, service, deployment, indexer or Qdrant operation was performed. No historical P0 reproducer was run. No owner approval was inferred. No implementation primitive, numeric limit, SLO, issuer, trust root, sink inventory or recipient receipt was invented.

---

## 10. Exact output protocol and next owner action

The sole deliverable is this document:

\`architecture-renewal/h1/GRAPH_CORE_DOD_R2_WMA_R8_SECURITY_PRIVACY_PREAUDIT_20261123.md\`

It must be independently read back in full, fingerprinted and marker-scanned after creation. Both source leases must then be released with the official release utility, followed by an independent exact-path ZERO_LOCK check. The TaskCtl task and one project-mailbox review_result must be submitted once.

**H1 recommendation to H0:** accept this exact-hash review as a security/privacy documentary pre-audit with three P2 corrections required for the next canonical revision. Preserve HIST-EG-P0 and every inherited CP/EG/TG P1/P2 as OPEN. Keep protected Evidence Graph reads, protected payload fast-cache and projection-backed WMA disabled until their owner evidence and independent ODD/proof gates pass. Do not treat this result as implementation approval, test pass, technical sign-off or closure of any source finding.


# Appendix F — H2 X1/X2 R8 + R3 resource/SRE pre-audit, corrected anchors (verbatim; SHA-256 7af7f8b59e81f20ecba749270f0800557e8dbd07cefa4be1416614bd071803b1)

# H2 resource / consistency / SRE pre-audit — Graph Core X1/X2 R8 + Final Architecture Report R3

Date: 2026-11-24
Role: H2 — data consistency, concurrency, resource accounting, performance, SRE and recovery
Task: AMAI-20261123-51511699
Parent: AMAI-20261111-8091f46a
Status: INDEPENDENT DESIGN-ONLY PRE-AUDIT / REPORT-QUALITY REVIEW / NOT IMPLEMENTATION OR TEST AUTHORITY

## 1. Executive disposition

**Disposition: ACCEPT WITH REQUIRED RESOURCE-AUTHORITY CLARIFICATIONS AND OWNER / EVIDENCE GATES.**

Severity: P0=0 / P1=2 / P2=3 / P3=0.

The two reviewed documents present a coherent high-level Graph Core model: canonical authorities remain separate from derived projections; resource dimensions are not blended; immutable generations and target-side publication fencing are explicit; event replay is partition/commit-group aware; process-local projection and SQL-only turn working-set modes have different dependencies; and unknown budgets/topology/owners are labelled as unknown rather than silently promoted to measured guarantees.

The report is not ready to support an implementation or cross-host projection enablement claim. Two conditions remain blocking:

1. The resource-accounting authority map and the asserted atomic relationship between builder lease and project-wide DB reservation need one explicit, owner-backed linearization contract. The documents correctly distinguish the process WMA pool, cache residency, total RSS and project-wide DB/read-pressure governor; they also correctly state that independent authorities do not become one atomic transaction by being described together. The remaining wording must make the authority boundary and failure/compensation behavior unambiguous.
2. Cross-process / cross-host builder admission and O32 service fairness cannot be claimed until the complete builder topology and actual shared bottleneck enforcement points are inventoried, named and measured. GTEA, PPG and DBG are responsibilities, not proof that a deployed authority enforces each queue, DB connection/lock/IO pool or other shared resource.

Three P2 corrections/owner evidence gates address the unselected numeric envelope, terminal resource settlement across pins/DB sessions/queued copies, and lock-order/resource-admission interaction.

This is a document-level H2 review of only the two exact inputs below. It is not a source audit, runtime assessment, security/privacy verdict, proof, benchmark, or implementation review. No H1 security/O38 verdict and no H3 formal-verification verdict is made or inferred.

## 2. Exact inputs and integrity evidence

### Input A — X1/X2 Typed Contract R8

Path: notes/GRAPH_CORE_X1_X2_TYPED_CONTRACT_ARCHITECT_DRAFT_20261111_R8.md

- SHA-256: d0e9bc38dfb42482e31c8db5232a2713b7fb05c535a3a7be5285cb68a9cd4baf
- Physical lines: 1,228
- Bytes: 171,784
- Type / mode: regular file / 0600
- Device / inode: 66306 / 112460210

Read sequence: contiguous, non-overlapping, ordered ranges 1–50 through 1201–1228; explicit read at offset 1229 returned empty EOF.

### Input B — Final Architecture Report R3

Path: notes/GRAPH_CORE_FINAL_ARCHITECTURE_REPORT_DRAFT_20261111_R3.md

- SHA-256: 8e56168232fe4356414d0f584c5be31e0c25df62e2b6366ce36dc35a47174e9a
- Physical lines: 545
- Bytes: 145,129
- Type / mode: regular file / 0600
- Device / inode: 66306 / 112460211

Read sequence: contiguous, non-overlapping, ordered ranges 1–50, 51–100, 101–150, then 25-line ranges 151–175 through 526–545; explicit read at offset 546 returned empty EOF.

For both inputs, the post-read fingerprint was byte-for-byte identical to the pre-read six-field vector: SHA-256, physical line count, byte count, regular-file type, mode and inode (device also unchanged). No source drift was observed. The sole assigned output path was absent at PRE.

## 3. Architecture and contract crosswalk — H2 lens

### 3.1 Five authority domains and projection boundary

R8 §2.1 and §14 distinguish five authority domains, including separate canonical memory-item and adjunct memory-card namespaces. R3 §§1–3 describe the same five contours. This distinction is retained: cross-domain references are navigation, not shared source truth, implicit joins, or permission.

PostgreSQL remains canonical for persisted memory, relation, task, evidence and provenance state. ExecCtl remains the only task/control/lease/restore authority. Qdrant is candidate-generation only; SoA, CSR, delta overlays, adjacency caches, graph generations and WMA are derived or transient. No task graph edge, model score, vector hit or projection state may create task ownership, lease state, canonical evidence or control authority.

The two documents agree that a failed projection update must not supersede canonical state; a derived view can be discarded and rebuilt. This is a sound base for Safe Evolution and rollback.

### 3.2 Resource dimensions and accounting separation

R8 §3.2–§3.6 and §17.5 distinguish candidate references, unique nodes/edges, repeated inspections, fanout, activation work, hydrated bytes, serialized bytes, retained cache, in-flight reservation, pinned generations, retired bytes, CPU, concurrency, DB pressure and queue/fanout backlog. R8 §3.4 gives four independent resource authorities:

- WMA process-wide in-flight memory reservation;
- retained cache residency;
- total process/cgroup RSS;
- project-wide DB/read-pressure Resource Governor.

R3 §§4.5, 6 and 9.2 add the multi-builder/project-wide DB governor, per-process hard governor, tenant entitlement/fairness authority and enforcement at actual shared bottlenecks.

The separation is correct and must remain strict. In particular:
- the proposed 8 MiB WMA in-flight pool is not a total RSS ceiling;
- retained cache bytes do not mean transient allocation or DB capacity;
- a per-tuple single-flight key does not partition a project-wide DB budget;
- a process/cgroup hard limit does not establish per-tenant fairness at a shared DB pool;
- one authority's numeric revision cannot be compared with another authority's revision by magnitude or timestamp.

### 3.3 Reservation, builder fencing and generation publication

R8 §§3.5–3.6 and 5.1–5.5 bind reservations and pins to immutable catalog/profile, owner, process incarnation, activation generation, fence token and exact generation identity. Reserve-before-expensive-work, compare-and-release, stale-worker rejection and actual drain (not cancellation request or TTL alone) are explicit.

R8 §5.3 requires one same-authority linearizable target-side compare-and-publish for the current generation. R8 §5.5 correctly warns that an external incarnation issuer, reservation authority and generation pointer do not become one atomic transaction merely because they are checked in sequence; if there is no common atomic authority, publication and serving need a recovery barrier.

R3 §4.5 and §6 make the corresponding SRE requirement explicit for a retained projection: builder lease and global DB reservation are described as atomically acquired/renewed, stale builders remain charged until DB resource drain is independently verifiable, and cross-host operation needs a durable shared linearizable fence. These are compatible only if the contract states exactly which authority linearizes each reservation/lease pair and how the publication authority validates the committed reservation/fence.

### 3.4 Retained projection, outbox, cursors and recovery

R8 §§5.3–5.6, §6 and §8.4 align with R3 §6 and §7:

- SQL-only per-turn WMA uses fresh bounded canonical reads and does not require 0D-B.
- Projection-backed WMA depends on the retained process-local projection and its durable event feed/cursor/recovery contract.
- Every retained/asynchronous projection needs per-authority transactional outbox intent, per-partition contiguous prefixes, complete multi-partition commit groups, idempotent replay and schema compatibility.
- A partial group, unknown schema, conflicting event identity/payload or unclassifiable event is prefix-blocking; it must not be skipped to advance a cursor.
- Cursor outcomes belong to a generation. After process restart, the volatile generation/cursor is discarded, a fresh coherent base cut is acquired and replay begins strictly after that cut. An old-generation outcome cannot suppress replay into a replacement generation.
- A disk-persisted topology snapshot is a separate future ADR, not an assumption in the initial process-local model.

These are strong, consistent controls. They do not establish that a deployed outbox, cursor owner, multi-host coordinator or restore path exists.

### 3.5 Pins, dispatch and reclamation

R8 §5.4 separates memory-pin terminality from queue/dispatch/recipient terminality. A pin release receipt is not evidence that a protected queue reference or recipient attempt is terminal. Old generation retirement needs both actual memory-reference drain and the applicable delivery/revocation barrier.

R8 §5.6 and R3 §3.2.1 / §4.4 distinguish outbox commit, DispatchStart, transport acceptance and recipient APP_ACK. This audit does not assess the security meaning of those states; the H2 resource implication is that any queued, hydrated, serialized or copied payload retained by the implementation must have its own byte/owner/lifetime accounting and must not be released from the ledger merely because an upstream pin or DB transaction ended.

### 3.6 WMA and bounded degradation

R8 §§3.7–3.9, §17.4–§17.5 and R3 §5 clearly separate SQL-only WMA from projection-backed WMA. They also require reserve-before-use, per-turn re-admission, work-before-dedup charging and truthful PARTIAL/INCOMPLETE/DEFERRED/UNKNOWN outcomes. This is internally consistent.

The proposed WMA limits remain proposals. The documents appropriately do not select a winner among alternate stage envelopes, nor assert a measured CPU/RSS/latency profile.

### 3.7 Deployment topology, fairness and readiness

R3 §6 and §9.2 explicitly retain the complete builder inventory, actual single-/multi-host topology, shared coordinator, GTEA/PPG/DBG ownership and O32 measurable fairness terms as UNKNOWN. R8 §17.6 / O32 and O38 similarly preserve the owner and evidence gaps. This is the correct safe state: multi-host projection-backed activation and a shared tenant-fairness guarantee remain disabled/unclaimed until these dependencies are proven.

## 4. Findings

### P1 — H2-R8R3-01: Resource admission and builder-lease atomicity need an explicit authority/linearization map

**Anchors:** R8 §3.4 (lines 224–237), §3.5 (lines 238–255), §5.3 (lines 494–514), §5.5 (lines 537–551); R3 §4.5 (lines 251–264), §6 (lines 311–334), §9.2 (lines 427–441).

**Observation.** R8 correctly separates the WMA in-flight pool, retained cache, process RSS and project-wide DB/read-pressure governor, and it separately identifies the generation publication authority. R3 §4.5 then states that the builder lease and global DB reservation are acquired/renewed atomically. R3 §6 adds topology-dependent shared fencing. The documents do not yet give one explicit ownership/linearization map showing whether the builder lease and DB reservation are state owned by the same linearizable governor, or whether a separate coordinator protocol is intended.

**Failure mode.** If the two records are in different authorities without an atomic owner or a specified prepare/commit/reconciliation protocol, concurrent builders can observe a lease without a corresponding capacity reservation, duplicate a reservation after retry, or allow stale ownership to release capacity while an old DB backend/session/MVCC snapshot still consumes it. A process-local check does not fence another host. The later generation-pointer CAS does not by itself prove that DB capacity was reserved or drained.

**Required correction.**
1. Add one normative authority map for each resource dimension: authority ID/owner, scope (dialogue/process/project/tenant/host), actual enforcement point, acquisition/renewal linearization point, immutable reservation/lease identity, terminal release predicate and independent verifier.
2. State explicitly whether builder lease + DBG reservation are one transaction/linearizable operation at one authority. If not, do not call them atomic: define the ordered protocol, durable intermediate states, idempotent retry/compensation, timeout behavior and recovery barrier. The contract must prevent a builder from entering a DB-consuming phase until both required admissions are committed and must keep the charge held until actual resource drain is proven.
3. Keep WMA PPG reservation, retained cache, RSS and DBG as distinct accounting domains. A composite operation may hold multiple typed reservations, but one dimension must not certify another.
4. Make the publication CAS validate the exact committed builder/DB reservation and incarnation/fence identity where that state is a prerequisite. If the publication authority cannot atomically validate it, keep projection serving/publication disabled during reconciliation rather than claim cross-authority atomicity.

**Acceptance evidence.** Owner-selected authority map; transaction/linearization diagram; failure matrix for acquire/renew/commit/compensation/restart; exact idempotency scope; proof that expired lease or heartbeat loss does not release a live DB charge; stale-builder compare-and-publish rejection; independently verified query/backend/session/transaction/MVCC/pool drain before release.

**Safe state.** P1. No multi-builder or projection-backed deployment claim until the owner/authority contract and its applicable isolated proof are accepted. This is a design/evidence gap, not a claim that the inspected runtime currently oversubscribes.

### P1 — H2-R8R3-02: O32 shared-bottleneck fairness and cross-host admission remain non-qualifiable without topology and enforcement-owner evidence

**Anchors:** R8 §3.4 (lines 224–237), §3.7 (lines 270–282), §17.5–§17.6 (lines 887–921); R3 §6 (lines 311–334), §8.2 (lines 368–384), §9.2 (lines 427–441).

**Observation.** R3 separates four responsibilities: global tenant entitlement/service-share (GTEA), enforcement at each actual shared bottleneck, per-process hard governor (PPG), and shared DB/read-pressure governor (DBG). It correctly says an aggregate DB semaphore protects capacity but does not prove per-tenant DB fairness. The same report states that the complete builder inventory and deployment topology are not established. R8 leaves the named O32 authority, share/starvation bounds and numeric values UNKNOWN.

**Failure mode.** API-level or process-local fairness can be bypassed by multiple builders/hosts, reentrant child work, shared cache/compaction queues, DB connection/lock/IO pools or outbound dispatch. A process cap alone cannot ensure that one noisy tenant does not starve another at a shared pool. A policy ledger that is not enforced when the resource is consumed is not a resource governor.

**Required correction / owner gate.**
1. Produce a complete owner-controlled inventory of every eligible builder, including inactive launch paths, host/process/cgroup, canonical source and revision, shared coordinator domain, and which processes can reach each DB/cache/worker/compaction/outbound bottleneck.
2. For every actually shared bottleneck, name the enforcement authority and prove it validates the linked tenant/parent-child sub-permit at the resource-spend boundary, records charged work and terminal release, and has a non-bypassable process/shared hard limit.
3. Name the owner of tenant identity/incarnation and GTEA; the PPG owner; the DBG owner; and the owner of each worker/cache/compaction/dispatch queue. Define a measurable service-share, starvation and queue-wait contract only after the real topology and baseline are known.
4. Keep protected per-tenant accounting in the privileged plane. Do not expose another tenant's topology, IDs, work, queue, cache, compaction or remaining capacity through tenant-facing status or telemetry.
5. Until the evidence exists, isolate pools whose enforcement point is not known; do not claim cross-host single-writer, tenant fairness, borrowing/lending or starvation bounds.

**Acceptance evidence.** Signed builder/topology inventory; authority-to-enforcement matrix per bottleneck; multi-process/multi-host oversubscription and stale-worker schedules; parent/child reentrant budget tests; per-tenant and process ledgers; owner-approved service-share/starvation/queue-wait bounds; independently verified terminal release and protected telemetry policy.

**Safe state.** P1 / O32 UNKNOWN. This finding does not prescribe a scheduler algorithm, weights or numeric SLO. No algorithm or limit is inferred from APF, DRR, Gearbox or DRF prior art.

### P2 — H2-R8R3-03: Numeric work and memory proposals need one approved stage/profile mapping before any boundedness claim

**Anchors:** R8 §3.2 (lines 171–198), §3.3 (lines 199–223), §3.7 (lines 270–282), §17.5 (lines 887–892); R3 §4.5 (lines 251–264), §5 (lines 265–310), §7 (lines 335–352).

**Observation.** R8 explicitly preserves several different candidate envelopes: shared candidate-ID set versus candidate references; 3-hop/256-node/512-edge envelope versus depth-2/fanout-8/64-node/256-edge envelope; per-dialogue 16 MiB hydrated payload versus process-wide 8 MiB in-flight pool; 256 KiB active content, 256 KiB retained cache, 384 KiB serialized envelope and cache aggregate as separate categories. It correctly states that their mapping and overlap are unknown and none is measured or approved.

**Failure mode.** Treating refs, unique IDs, inspected edges, admitted unique edges, hydrated bytes, retained bytes, serialized bytes and RSS as interchangeable can produce an apparently compliant but actually unbounded activation. Multiplying or adding independent caps without allocation/copy evidence can understate peak overlap; using a traversal output limit as the candidate-scan work limit can leave worst-case work unbounded.

**Required correction / owner gate.** Retain a single profile table that maps every proposed number to stage, unit, scope, owner, enforcement point, parent/child reservation, accounting domain and overflow result. Explicitly resolve:
- candidate refs vs unique candidate IDs vs candidate inspections vs unique admitted edges;
- 0B private candidate-scan budget vs 0C admitted-edge and output limits;
- the different traversal-depth/fanout proposals;
- 16 MiB hydrated payload vs 8 MiB process pool overlap/copy accounting;
- active content, retained cache, serialized envelope, queue copies, allocator/parser scratch and total RSS.
No value should be promoted from PROPOSED/NOT MEASURED until its owner and same-workload measurement are recorded.

**Acceptance evidence.** Exact dimension/unit dictionary; allocation/copy/retention traces for a representative end-to-end workload; measured peak overlap and RSS; bounded overflow behavior for each stage; signed owner choice of one compatible profile or explicitly separate profiles.

**Safe state.** P2. All numeric proposals remain PROPOSED / NOT MEASURED / NOT APPROVED; no budget pass or performance claim.

### P2 — H2-R8R3-04: Terminal resource settlement needs a single cross-surface lifecycle matrix for pins, DB sessions, queues and payload copies

**Anchors:** R8 §3.2 (lines 171–198), §§3.5–3.6 (lines 238–269), §§5.2–5.4 (lines 481–536), §5.6 (lines 552–576), §6 (lines 577–601); R3 §§3.1–3.2 (lines 148–166), §4.5 (lines 251–264), §5 (lines 265–310), §6 (lines 311–334).

**Observation.** The documents contain the correct separate terminal predicates: DB charge is retained until queries/backends/sessions/transactions/MVCC snapshots/pool slots are gone; generation memory is retained until real pins/strong references drain; queued dispatch references and in-flight delivery attempts have separate terminal outcomes; a cancellation, TTL, heartbeat loss, pointer replacement or broker ACK is not a generic release receipt. Payload materialized early for transport must be included in the resource ledger.

**Remaining gap.** These controls are distributed across separate sections and authorities. There is no single resource settlement matrix showing, for each retained copy/resource class, who owns the bytes, when ownership transfers, what exact terminal evidence releases the corresponding charge, and which replay/backup/queue horizon prevents reclamation. This matters particularly where a generation pin is released while a hydrated/serialized/queued copy remains, or a builder lease is revoked while a DB session is still active.

**Required correction.** Add a lifecycle crosswalk (not a merged state machine) for at least: active DB query/session/snapshot/pool slot; builder and reservation; active/retired generation; reader pin; cache entry/skin; WMA transient activation; hydrated payload; serialized/queued copy; dispatch attempt; outbox/event/tombstone. For each, name the independent owner, accounting dimension, acquire/transfer/release event, terminal receipt, verifier, maximum-age/retention owner and behavior when terminal evidence is missing. A resource can be released only from its own terminal predicate; one receipt must not settle a different resource class.

**Acceptance evidence.** Owner-approved lifecycle matrix; cancellation/crash/restart/late-ACK schedules; evidence that every copy/consumer is included in retained bytes until terminal; zero-charge only after matching owner receipt; replay horizons proven closed before tombstone/receipt GC.

**Safe state.** P2. No global resource drain, generation retirement or payload-erasure conclusion can be inferred from a single pin, DB or transport receipt.

### P2 — H2-R8R3-05: Cross-scope lock ordering and resource admission need an explicit interaction rule

**Anchors:** R3 §4.4.2 (lines 245–250), §4.5 (lines 251–264), §6 (lines 311–334); R8 §3.5 (lines 238–255), §§3.7–3.8 (lines 270–294), §§5.3–5.5 (lines 494–551).

**Observation.** R3 §4.4.2 gives a deterministic total lock order for the cross-scope memory-card publication path (registry/incarnation, sorted scope-order rows, slot/range, occurrence/endpoint, parent/commit-group, operation/journal/publication, outbox). It also requires bounded whole-transaction restart with preserved operation identity. R3 §4.5 says snapshot acquisition itself consumes DB capacity and must be budgeted; R8 §3.5 requires reservation before expensive allocation/traversal/hydration.

**Remaining gap.** The contract does not explicitly state whether Resource Governor permits and builder/DB reservations are acquired before the ordered DB lock/snapshot phase, are part of that total lock order, or are independent external authorities. Without a rule, one path can hold scope/row locks while waiting for capacity while another consumes capacity while waiting for those locks, creating avoidable deadlock, pool starvation or long-lived MVCC retention. No actual deadlock is claimed; the design ordering is underspecified.

**Required correction.** State one consistent sequence: reserve the required bounded DB/work capacity before entering the transaction/lock sequence, then acquire the declared DB locks in the single canonical order; or, if the governor is transactionally integrated, include its rows in that same global order. Do not hold a long-lived RR/MVCC snapshot through CPU-heavy compaction or hydration. Specify bounded whole-transaction retry, cancellation proof and reservation return only after transaction/snapshot/pool drain. Make the SQL-only path and retained-projection path follow compatible but separately declared sequences.

**Acceptance evidence.** Lock-order diagram including any governor state stored in the DB; two-path deadlock schedule; contention/queue/lock-hold/MVCC-xmin measurements; bounded retry/cancellation proof; proof that capacity is not released before backend/pool drain.

**Safe state.** P2. Concrete DB primitives, lock timeouts, pool sizes and retry/age thresholds remain UNKNOWN until owner approval and measurement.

## 5. Positive controls and invariants confirmed by the pair

The following are coherent design requirements across the two reviewed documents and should be preserved:

1. Five graph authority domains remain distinct; PostgreSQL stays canonical; Qdrant and in-memory structures remain candidate/derived only; ExecCtl stays sole task/control/lease authority.
2. 0B candidate discovery and 0C source/endpoint/parent admission remain separate. Work is charged before dedup; private candidate inspections do not count as admitted evidence or visible output.
3. WMA SQL-only and projection-backed branches have different prerequisites. 0D-B is required only for a retained cross-request projection/cache or asynchronous invalidation consumer; it is not a prerequisite for one-shot canonical SQL working sets.
4. Immutable published generations are never mutated in place. A builder's pre-check is advisory; one target-side CAS is the publication linearization point. Stale fences fail closed.
5. D is a typed per-authority/store/database/scope/partition cut vector, not a global scalar. Complete commit groups and contiguous per-partition prefixes govern replay.
6. Unknown/incompatible event schemas and conflicting event identity/payload are prefix-blocking; a durable quarantine record does not grant cursor advancement.
7. On restart, volatile generation/cursor state is discarded, a fresh canonical cut is acquired, and retained events are replayed after that cut; old-generation terminal outcomes do not suppress new-generation replay.
8. Memory pins, DB sessions/snapshots, queue copies and recipient attempts have separate owners and terminal receipts. Cancellation request, TTL, pointer replacement or heartbeat loss alone is never proof of drain.
9. Retired bytes, pin age, DB snapshot age, queue backlog, compaction overlap and DB/read-pressure are separate resource measures. A timeout must produce typed unavailable/partial state or retained charge, not a false success.
10. Performance evaluation must compare equal admitted workloads, cache states and end-to-end paths; kernel-only speedup cannot substitute for read admission, replay, fallback, compaction, recovery and resource overhead.

## 6. Required adversarial schedules — DESIGN ONLY / NOT RUN

These schedules are acceptance requirements proposed by this audit, not performed tests:

- **A1 — global DB over-admission:** several processes/hosts start builders for distinct graph/scope/generation tuples simultaneously; verify one project-wide DBG cap is enforced at DB resource acquisition, not multiplied per process or tuple.
- **A2 — lease / reservation split-brain:** builder lease commits but DB permit fails, and vice versa; crash between phases; retry with same idempotency identity; verify no usable half-admission, duplicate charge or premature release.
- **A3 — stale worker after expiry:** builder lease expires/heartbeat disappears while query/backend/MVCC snapshot remains active; replacement builder starts; verify old charge remains held and stale worker cannot publish/release against successor.
- **A4 — target CAS race:** builder A validates under fence f1 and pauses; builder B gets f2 and publishes; A's compare-and-publish must fail without mutating current manifest or clearing B's reservation.
- **A5 — cross-scope lock/resource inversion:** two transactions take disjoint scope-order rows, parent/commit-group and outbox locks while competing for global DB capacity; verify canonical order or pre-reservation prevents circular wait and keeps RR snapshot bounded.
- **A6 — pin vs queue-copy drain:** reader releases a generation pin while a hydrated/serialized/queued copy and dispatch attempt remain; verify generation bytes, payload bytes and queue/attempt charges are independently retained until each owner terminalizes its resource.
- **A7 — restart and cursor outcome:** an advance-eligible outcome is durable but cursor commit is missing; restart into a new generation; verify old-generation outcome cannot skip replay after fresh base cut.
- **A8 — incomplete commit group / incompatible schema:** one partition member is missing or event schema/payload is incompatible/conflicting; verify quarantine is durable, affected prefixes remain blocked, and no skip-to-latest is possible.
- **A9 — numeric overlap and allocator pressure:** simultaneous hydration, serialization, cache fill, compaction and old/new generation overlap; verify actual peak allocation/RSS and each typed cap, including parser/scratch/allocator overhead, with correct overflow response.
- **A10 — noisy tenant at shared bottleneck:** tenant A drives high-degree/high-churn work and reentrant children while tenant B performs steady admitted work; verify process hard limits and owner-approved service share/starvation/queue-wait contract at the actual DB/worker/cache/compaction bottleneck. Fairness remains UNKNOWN until that owner contract exists.
- **A11 — cancellation and release ABA:** activation/builder A is cancelled, successor B acquires capacity, then A sends late release/complete; verify process incarnation, activation generation, operation ID and fence prevent releasing B's capacity or publishing A's output.
- **A12 — bounded degraded behavior:** exhaust each independent cap (candidate inspections, unique/admitted edges, hydrated bytes, transient pool, cache, DB slots/IO, pinned/retired bytes, queue/fanout, deadline); verify the specified PARTIAL/INCOMPLETE/DEFERRED/ABSTAIN/UNKNOWN/unavailable result and no silent truncation.

All schedules remain DESIGN ONLY / NOT AUTHORIZED / NOT RUN. A benchmark cannot prove authorization or linearizability; smoke cannot prove recovery; no such evidence is claimed.

## 7. Owner decisions and measurable evidence still required

Before any implementation-ready or projection-enabled claim, owners must provide:

- a typed resource authority register for WMA process memory, cache residency, total RSS, project-wide DB/read-pressure, tenant entitlement, builder lease/fencing, generation publication and any shared worker/dispatch bottleneck;
- canonical owners and actual enforcement points for GTEA, PPG and DBG, including topology coverage across every eligible builder/host;
- an exact acquire/renew/release/compensate protocol and per-resource terminal receipt/verifier;
- a compatible, owner-approved numeric profile with units, scope, parent-child rule, measured allocation overlap and overflow contract;
- DB snapshot/RR age/rows/bytes, closure work, simultaneous cut, pool slots, replica lag, xmin/vacuum, retry and cancellation budgets;
- measured A/B/C end-to-end baseline with identical fixtures/admitted sets/cache states; p50/p95/p99/max, QPS, timeouts/errors, CPU, peak/retained RSS, allocation/copy bytes, DB pressure, queue/lag, retired bytes and correctness parity;
- owner-approved tenant service-share/starvation/queue-wait bounds and protected telemetry access/retention policy;
- exact recovery/rollback evidence for DB restore/incarnation rotation, stale builders, outbox replay, cursor recreation, generation rebuild and residual resource release.

All values absent from the assigned inputs remain UNKNOWN. No owner, scheduler, unit, budget, queue size, lease duration, retry count, retention horizon or SLO is invented by this report.

## 8. Scope, exclusions and truth boundary

Only the two exact inputs in §2 were read. No other file, derivative, source tree, schema, DDL, SQL, database, test, proof, model-check, build, benchmark, runtime, host, VM, network, restore, deploy, service or indexing surface was accessed or executed for this audit.

The following are not claimed:
- implementation or deployment correctness;
- a runtime defect, incident or measured performance regression;
- a completed ODD, O32 fairness or O38 noninterference gate;
- owner sign-off, architecture adoption/freeze or implementation authority;
- formal H1 security/privacy or O38 verdict;
- H3 formal verification;
- proof/test/benchmark results.

Global boundary remains unchanged: DESIGN ONLY; all applicable findings/open gates remain open; O01–O38 NOT_AUTHORIZED / NOT_RUN / DESIGN_ONLY; O32 UNKNOWN; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Speed NOT_MEASURED; Accuracy NOT_VERIFIED; Convenience NOT_VERIFIED; Truthfulness NOT_VERIFIED; truth_claim=false; authoritative=false; ExecCtl remains sole task/control/lease/restore authority. This pre-audit does not close any technical finding or authorize Stage B/implementation.

---
End of H2 report.


# End of integrated R5 draft and verbatim annexes.

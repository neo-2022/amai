# H1 Security / Privacy Pre-Audit
## Graph Core DOD R2 + Typed Contract R8 + Final Architecture Report R3

**Task:** AMAI-20261123-137ef1b0  
**Parent:** AMAI-20261111-8091f46a  
**Role:** H1 — security, privacy, tenant isolation, trust boundaries and red-team  
**Review status:** PRE-AUDIT / DESIGN REVIEW ONLY / NOT TECHNICAL ACCEPTANCE / NOT OWNER APPROVAL / NOT IMPLEMENTATION AUTHORITY  
**Assessment:** P0=0 / P1=4 / P2=5 / P3=0  
**Disposition:** MODIFY / WITHHOLD protected-path promotion pending the owner decisions and evidence listed below. All findings remain OPEN.

---

## 0. Scope, evidence basis and limits

This is an independent static security/privacy pre-audit of only the three exact-pinned documents listed in §0.1. The review considers their stated normative contracts, the boundaries those contracts claim, and the explicitly unresolved owner/evidence conditions. It does not establish that any described mechanism exists in the running system.

The severity assignments below classify unresolved conditions that prevent safe promotion of protected paths. They do **not** assert a production exploit, an observed data disclosure, or a demonstrated implementation defect. Where a document states a fail-closed requirement, this review recognizes that requirement as present. The finding is the missing authoritative owner, actual enforcement evidence, or independent proof needed to rely on it.

### 0.1 Exact input fingerprints

| Input | SHA-256 | Physical lines | Bytes | File metadata |
|---|---|---:|---:|---|
| notes/GRAPH_CORE_DATA_ORIENTED_RUNTIME_ARCHITECTURE_20261111_R2.md | b6c7bc70ab94784917c36ed216e08245d7f30aa89fab66fad770875f6be40cc3 | 1238 | 250774 | regular / 0600 / inode 112460209 / device 66306 |
| notes/GRAPH_CORE_X1_X2_TYPED_CONTRACT_ARCHITECT_DRAFT_20261111_R8.md | d0e9bc38dfb42482e31c8db5232a2713b7fb05c535a3a7be5285cb68a9cd4baf | 1228 | 171784 | regular / 0600 / inode 112460210 / device 66306 |
| notes/GRAPH_CORE_FINAL_ARCHITECTURE_REPORT_DRAFT_20261111_R3.md | 8e56168232fe4356414d0f584c5be31e0c25df62e2b6366ce36dc35a47174e9a | 545 | 145129 | regular / 0600 / inode 112460211 / device 66306 |

The sole allowed output is:

architecture-renewal/h1/GRAPH_CORE_DOD_R2_GRAPH_R8_REPORT_R3_SECURITY_PREADIT_20261123.md

### 0.2 Read and lease protocol

- The output path was confirmed absent before authoring.
- All three inputs were acquired together through one official multi-path claim operation. The independent lock census showed all three exact paths active under the current H1 role/session before the full read.
- Each input was read sequentially in the listed order, in contiguous bounded ranges, through its complete physical line count. Empty EOF was confirmed at offsets 1239, 1229 and 546 respectively.
- The first post-read six-field metadata comparison matched all PRE values. A subsequent lock census did not show the three entries, so no further work was performed under an assumed lease. TaskCtl and the exact PRE vectors were rechecked; all three official leases were then atomically reacquired, and an independent lock census confirmed all three ACTIVE under this H1 task/session.
- No input bytes, metadata or Git state were intentionally changed. Final POST verification and the official release/zero-lock census are required before task submission and are recorded after authoring verification.

The two claim cycles do not change the input identity. Any future change in any one of the six metadata fields or raw SHA-256 is DRIFT / NO VERDICT for this review.

### 0.3 Exclusions

No other input document, source file, schema, DDL, SQL, database, test, build, benchmark, runtime, host, VM, network, restore, deployment, service, indexing or implementation artifact was inspected or exercised. The prohibited Crosswalk R2 D2 range and all derivatives of that range were not read. No H0/H2/H3 report, matrix or verdict is used as evidence for this H1 assessment.

Sections below distinguish:
- **Normative contract:** a rule the reviewed documents require.
- **Owner/evidence unknown:** the documents explicitly do not identify or prove the authority, deployed topology, implementation primitive or receipt.
- **H1 finding:** an unresolved condition that must remain a gate until independently closed.

---

## 1. Executive security disposition

The documents establish a coherent fail-closed design vocabulary for privacy deletion, per-read authorization, source lineage, instruction taint, recipient-bound publication, cache isolation and WMA noninterference. The strongest provisions are the separation of privacy deletion from ACL and factual time; separate linearization points for cache fill, semantic use and recipient dispatch; independent tri-state traversal/metadata/connectivity decisions; per-waiter reauthorization; a complete per-vertex WMA frontier; and same-/cross-security-domain paired-world O38 testing.

The documents also explicitly state that the authorities and evidence needed to rely on those rules remain unknown. In particular, the deletion issuer and incarnation, source/parent registry, sink inventory and watermarks, cross-authority ordering, raw-reader revocation, graph/cache/worker drain, recipient and backup terminal receipts, actual recipient/route mapping, ACL-aware filtered iterator, O38 statistical leakage budget, O32 fairness authority and telemetry policy have not been established.

**H1 position:** the design is suitable as a normative candidate for further owner review, but it is not security-approved, adopted, frozen or implemented. Protected WMA, recipient fanout, cache reuse and deletion-sensitive serving must remain unavailable or fail closed wherever their current authority or complete evidence cannot be established. The document set itself makes this distinction; this audit does not turn a design clause into runtime proof.

### 1.1 Severity summary

| ID | Severity | Finding | Required disposition |
|---|---|---|---|
| H1-P1-01 | P1 | Privacy-deletion authority, complete serving-sink frontier and semantic-use fencing are not tied to verified live owners and enforcement receipts | No protected serving or derivative semantic use without a current, complete deletion fence and sink/reader proof |
| H1-P1-02 | P1 | WMA visible-subgraph completeness and hidden-topology noninterference are specified, but the actual filtered-adjacency terminal proof and O38 leakage budget are UNKNOWN | Do not expose semantic WMA/hub penalty on an unproven adjacency path |
| H1-P1-03 | P1 | Recipient-specific fanout closure, route/attempt identity and terminal delivery/revocation evidence lack a proven owner-controlled route and recipient inventory | Do not claim strong delivery settlement, revoke completion or safe fanout without full closure evidence |
| H1-P1-04 | P1 | Current principal/source/parent authorization across all protected cache, SingleFlight, waiter, consumer and serialization boundaries is not demonstrated by an authoritative consumer inventory and independent evidence | Keep affected protected consumers disabled or force fresh canonical reauthorization |
| H1-P2-01 | P2 | DataClassification/PrivacyLabel, purpose-bound transformation and declassification authority remain owner decisions | Unknown/missing labels or lineage must deny; no declassification by transformation |
| H1-P2-02 | P2 | Recipient erasure, transient-copy retention and complete backup/log/provider sink inventory are not established | Erasure remains PENDING/UNKNOWN; no global forgetting or purge claim |
| H1-P2-03 | P2 | Trust-root, tenant/security-domain issuer, key lifecycle and complete policy-provider authority closure remain UNKNOWN | No caller-controlled identity, digest or partial provider set may become authority |
| H1-P2-04 | P2 | O32 tenant fairness and shared-resource enforcement are not owner-approved or measurable | No shared fairness or starvation guarantee; isolate unknown shared bottlenecks |
| H1-P2-05 | P2 | O38 telemetry access, non-enumerating output policy, small-cohort suppression and finite retention lack an approved operational policy and evidence | Keep detailed telemetry privileged and restricted; do not expose hidden existence or occupancy |

No P0 condition is demonstrated by these documents. No P3 advisory item is used to dilute the blocking conditions above.

---

## 2. Findings

### H1-P1-01 — Privacy-deletion authority and every protected serving/use boundary are not yet evidenced

**Anchors:** DOD R2 §§2.3.1–2.3.4, especially §2.3.4 (physical lines 107–164); §§6.2 and 6.3 (physical lines 859–903); Typed Contract R8 §§17.6.2 and 18 (physical lines 953–1010); Report R3 §§4.4 and 5.2 (physical lines 212–310), §8.2 (physical lines 368–394).

**Normative contract present.** Privacy visibility-deletion is independent of factual supersession, ordinary ACL/access revocation, graph generation and physical reclamation. An authoritative D2 must make the affected source and every derivative immediately unservable, even while asynchronous sinks lag. The contract separates Ldel, Lfill, Lsemantic, Ldispatch, Lsink, Lquarantine and Lreclaim. Each protected effect must be checked at its own observability boundary. Existing raw-reference readers must revalidate the current deletion frontier on every protected use or be demonstrably contained/terminated. TTL, cancellation request, heartbeat loss, generation swap or pointer replacement alone is not a drain receipt.

**Unresolved condition.** The documents explicitly leave the exact deletion issuer/incarnation, source/parent registry, sink inventory and current watermark access, cross-authority ordering, raw-reader revocation, graph/cache/worker drain, DB/recipient/backup terminal receipts and O38 leakage budget as OWNER_DECISION / UNKNOWN. A typed vector and a comparison rule are specified, but the authority that can issue and monotonically advance that vector and prove coverage of every source, derivative and serving sink has not been established in this document set.

**Risk.** A stale reader, cache, side index, semantic score, cursor, replay path, dispatch worker or recipient copy could remain usable if one relevant authority or descendant is outside the compared frontier. The design expressly prohibits accepting such uncertainty as safe; the unresolved risk is whether the complete authority and sink closure can be established and enforced.

**Required closure evidence.**
1. A named owner-controlled registry of deletion authorities and non-reusable incarnations, with exact resource/scope/parent coverage and a typed non-regressing comparator.
2. An owner-attested inventory of every serving sink and raw-reference path, including caches, side indexes, WMA/semantic results, queues/outboxes, database readers, recipient stores, backup/export/log/embedding/trace stores where present.
3. Per-authority and per-sink contiguous watermark/terminal receipts proving the frontier relevant to each resource, with explicit handling of gaps, unknown scope, restore and incarnation change.
4. Independent evidence that Lfill, every Lsemantic effect, Ldispatch and each raw-reader use are fenced against the same current lineage/deletion vector; Lquarantine is immediate, while Lreclaim occurs only after actual reference drain.
5. Negative race evidence showing that D2 blocks a delayed fill, old cache hit, score/rank update, cursor, replay, hydration, serialization, retry and later fanout even when ordinary ACL, source revision and factual time did not change.

**Safe state until closure:** affected content is unservable; affected paths return generic unavailable/UNKNOWN or abstain. A stale sink, unlisted reader or missing receipt cannot be treated as current.

### H1-P1-02 — WMA semantic shape requires a complete visible induced subgraph and O38 proof that are not established

**Anchors:** DOD R2 §2.3.4 (physical lines 144–164), §4.1.2 (physical lines 600–604), §4.4/§6.2 (physical lines 859–901), Phase 0B/0C and WMA stage clauses (physical lines 1026–1094); Typed Contract R8 §§17.6–17.6.2 (physical lines 893–994), §19/O31/O38 (physical lines 1011–1057); Report R3 §§5.1–5.2 (physical lines 287–310), §§8.2 and 9.2 (physical lines 368–394 and 427–445).

**Normative contract present.** Physical adjacency shape and semantic WMA shape are separate. A semantic hub penalty may use only the exact, fully admitted induced subgraph of the current read. The existing read-level visibility identity is reused; the contract does not create a parallel ACL authority. Every scored vertex requires a complete terminal frontier for every formula-relevant direction and relation filter. Every candidate inspection is charged before dedup; only unique admitted relations contribute. A filtered iterator's terminal marker means the end of the complete filtered result for the exact envelope/generation/vertex/filter, not merely the end of one page. O31 PARTIAL/UNKNOWN prohibits partial, zero/cold, tenant-wide or mixed exact/unknown fallback. O38 explicitly compares results, evidence, ranking, status and completion changes when only hidden topology changes.

**Unresolved condition.** R8 and R3 expressly state that the actual ACL-aware filtered-neighbor iterator capable of proving terminal exhaustion under the exact read envelope is UNKNOWN. The owner-approved O38 statistical leakage budget, test power and latency threshold are also UNKNOWN. No O31/O38 test has been authorized or run. A raw scan may allow hidden-neighbor work to change COMPLETE to PARTIAL even if no hidden identifier is returned.

**Risk.** Hidden degree, tier, side-index, cache or worker effects could change activation score/order, candidate survival, top-k or even completion status for a principal whose authorized induced subgraph is unchanged. This is a topology/status side channel, not only a timing issue.

**Required closure evidence.**
1. A demonstrated full filtered-set terminal proof bound to the exact read envelope, generation, vertex, direction and relation filter, including endpoint/parent admission outcomes.
2. Deterministic per-vertex admitted-subgraph digest/frontier evidence, distinct from the 0B candidate-scan count and the 0C admitted-edge count.
3. Same-security-domain paired worlds holding principal, policy, query, seeds, budget and authorized induced subgraph constant while changing only hidden adjacency, degree, tier, cache/index presence and worker path.
4. Cross-security-domain paired worlds holding the caller's authorized view constant while varying another domain's topology, cache/index footprint, queue pressure and compaction work.
5. Compare every semantic activation step, hub penalty, score, tie-break, candidate survival, rank/top-k, explanation, truncation, COMPLETE/PARTIAL/UNKNOWN status, output/telemetry shape and latency distributions against a preregistered owner-approved leakage budget.

**Safe state until closure:** no semantic hub penalty, WMA ranking or protected graph exposure from an adjacency path that cannot prove complete authorized-neighbor enumeration. Use a proven filtered iterator, isolate the path, or do not expose it. No absolute constant-time claim is made.

### H1-P1-03 — Fanout, route binding and terminal recipient settlement are not supported by a proven owner inventory

**Anchors:** DOD R2 §§2.3.4 and 4.4 (physical lines 144–164 and 212–232); Typed Contract R8 §15 (physical lines 805–840), §§17.6.2 and 18 (physical lines 953–1010), §19/O15/O18/O36 (physical lines 1011–1055); Report R3 §§4.4 and 4.4.1 (physical lines 212–244), §5.2 (physical lines 299–310).

**Normative contract present.** FanoutPlan is immutable and binds the recipient-intent set, plan generation, read/visibility snapshot, source generation, purpose, consumer, classification, expected membership, registration order, outbox/partition close markers and attempt identity. Route/attempt/stream/connection identities are explicit. Transport acceptance, broker ACK and local queue drain do not prove recipient application receipt. APP_ACK settles only one exact attempt; it does not prove revocation effectiveness, forgetting or erasure. Delivery settlement, future-dispatch denial, recipient erasure and physical purge are separate claims. Recipient-specific dispatch rechecks current deletion, source/parent lineage, ACL/policy, purpose, actual recipient and audience membership at Ldispatch.

**Unresolved condition.** The concrete route registry/revoke inventory owner, recipient/audience membership authority, actual source-to-route-to-attempt mapping, signer/key lifecycle, sink/recipient inventory and independent terminal receipt authorities are not established. The documents describe the required mapping and receipts, not proof that all deployed paths/recipients have been enumerated or that every terminal event is authenticated and current.

**Risk.** An unenumerated route, worker, retry, chunk, recipient or stale permit could remain capable of starting a later attempt after an apparent close/revoke. Treating transport ACK or a single APP_ACK as global settlement would overstate what is known.

**Required closure evidence.**
1. Owner-controlled inventory of every dispatch route, worker, queue, partition, stream, retry, chunk and actual recipient class, with non-reusable incarnation and exact path binding.
2. Immutable plan-close evidence and a complete intent-to-route-to-attempt mapping; every attempt maps to exactly one admitted intent and every intent has an explicit terminal disposition.
3. Authenticated, non-replayable terminal receipt evidence bound to the concrete recipient, payload digest, plan/set digest, route, attempt, stream/connection incarnation, policy/deletion frontier and signer-key generation.
4. Negative races for membership expansion/substitution after plan close, route substitution, revoke-before-dispatch, revoke-after-start, delayed/duplicate/conflicting APP_ACK, expired signer, retry/chunk after D2 and partial partition/outbox closure.
5. Separate evidence for delivery-attempt settlement, revoke effectiveness, recipient erasure and backup/log/purge state. An unresolved recipient remains PENDING/UNKNOWN.

**Safe state until closure:** no strong global fanout settlement, recipient forgetting or revoke-complete claim. No new attempt after D2 or closed membership; any unaccounted route/intent/attempt holds the aggregate state open.

### H1-P1-04 — Per-consumer authorization and waiter isolation are specified but not proven across the actual protected surface

**Anchors:** DOD R2 §4.4 and §§6.2–6.3 (physical lines 212–232 and 859–903), Phase 0B/0C and consumer stages (physical lines 1026–1079); Typed Contract R8 §§15–17 (physical lines 805–892), §19/O12/O24/O28/O38 (physical lines 1011–1057); Report R3 §§3.2–3.2.1 (physical lines 135–211), §§4.4–4.4.1 (physical lines 212–244), §8.2 (physical lines 368–394).

**Normative contract present.** 0B is a private structural candidate stage and cannot inspect ACL values, decide permissions, hydrate protected content, disclose counts or rank protected candidates. 0C is the exclusive source/endpoint/parent authorization point. Traversal, edge-metadata reading and connectivity disclosure are independent tri-state operations; one ALLOW is not substituted for another. Protected cache/cursor/page/history/replay keys bind principal, tenant/security-domain and scope incarnations, complete policy/provider revisions, read visibility snapshot, lineage, consumer contract/parameter profile and concrete recipient where material. Every hit, waiter, page continuation, hydration, serialization and recipient use must reauthorize current state. A SingleFlight leader's authorization is not inherited by a waiter.

**Unresolved condition.** The documents do not establish a complete owner-approved inventory of all protected consumers and source kinds, the trusted principal/delegation and consumer registries, full external policy-provider discovery and fencing, or per-boundary proof that the prescribed check is performed by the actual reader. The Report also records that source ACL/consumer authorization and some restore/evidence reader boundaries were incomplete in the bounded checkout findings; this pre-audit does not reopen those source bodies or claim deployed impact.

**Risk.** A consumer, cache, waiter, history/replay path or serializer omitted from the inventory could reuse a stale decision or disclose content/relationship metadata across principal, tenant, purpose, consumer or recipient boundaries. A same-project namespace match does not substitute for source and parent ACL.

**Required closure evidence.**
1. A complete owner-signed surface matrix: source kind × consumer × principal/delegation × purpose × recipient × read/fill/hit/waiter/page/history/replay/hydration/serialization boundary.
2. Proof that each actual source/parent resolver independently validates the complete current PolicyRevision and source/parent revisions at the serving boundary, with DENY winning and UNKNOWN failing closed.
3. Cache and SingleFlight negative schedules: leader ALLOW followed by one waiter revoked, recipient/purpose changed, policy/provider set changed, parent deleted or tenant/scope incarnation rotated; each waiter reauthorizes independently and receives no cross-boundary payload or existence signal.
4. Absent-versus-present-but-denied tests across cache hit/miss, fallback, retry, pagination, history/replay, errors, metrics and serialization.
5. Evidence that code/evidence/restore consumers cannot inherit permissions from task links, shared project scope, caller-supplied identifiers or another consumer's result.

**Safe state until closure:** disable the affected protected consumer or use fresh canonical source/parent authorization for every request; cache miss/restart/deny on any stale, missing or incomparable dependency.

### H1-P2-01 — Classification and declassification require an owner-controlled policy separate from instruction taint

**Anchors:** DOD R2 §4.1.2 (physical lines 600–604) and §4.4 (physical lines 212–232); Typed Contract R8 §16 (physical lines 841–854), §17.6.2 (physical lines 953–994), §19/O35 (physical lines 1011–1055); Report R3 §4.4.1 (physical lines 233–244).

**Normative contract present.** DataClassification/PrivacyLabel and instruction trust-taint are separate dimensions. The label controls classification, purpose, recipient, region, retention and permitted transformation/egress. Instruction taint tracks untrusted embedded instructions and is monotonic through extraction, span/chunk operations, paraphrase, translation, facts, edges, summaries, embeddings, WMA, logs and later re-extraction. Digest integrity is not source authenticity, truth or permission. Lost or unverifiable source-span alignment requires the whole derived artifact to inherit the union of contributing taints. Missing classification, transform lineage or policy produces deny/UNKNOWN, not implicit declassification.

**Unresolved condition.** The classification taxonomy, label authority, declassifier/transform registry, owner of purpose/region/retention policy and operational evidence of label propagation remain OWNER_DECISION / UNKNOWN. The existence of O35 and typed fields does not select a real policy owner or prove every transform path is covered.

**Required closure evidence.** A canonical taxonomy and owner; immutable transform registry and declassification authority; exact label/taint/provenance lineage through every transformation; negative tests for lost-span alignment, translation, summary, embedding, redaction, compaction, side-index and provider egress; evidence that digest/signature cannot replace source-origin trust or permission.

**Safe state until closure:** most restrictive label/taint union or deny; no transform clears taint or declassifies by confidence, repetition, redaction or summarization.

### H1-P2-02 — Recipient erasure and transient-copy retention are not backed by a complete sink inventory

**Anchors:** DOD R2 §§2.3.2–2.3.4 (physical lines 116–164) and §6.2 (physical lines 859–901); Typed Contract R8 §§15, 17.6.2 and 18 (physical lines 805–840 and 953–1010), §19/O36/O37 (physical lines 1011–1055); Report R3 §§4.4 and 5.2 (physical lines 212–232 and 299–310).

**Normative contract present.** Immediate retrieval denial, terminal purge of serving sinks, backup/log expiry or cryptographic inaccessibility, recipient erasure and minimized non-retrievable audit metadata are separate states. O36 requires recipient-side copy/retention inventory plus signed erasure evidence or a named unresolved exception. O37 applies if independently persisted WMA/log/embedding/trace/cache-spill stores exist; unknown store or owner means UNKNOWN. APP_ACK is never erasure proof. Tombstones and minimum non-content anti-replay evidence remain until every relevant queue, outbox, broker, cursor, retry, backup and restore horizon is proven closed.

**Unresolved condition.** The actual recipient copy classes, persisted transient-context stores, backup/export/log/embedding/trace sinks, retention horizons and their accountable owners are not enumerated or evidenced here. O37's applicability itself depends on inventory. A successful delivery or a local cache invalidation cannot establish downstream deletion.

**Required closure evidence.** Complete store/recipient/sink inventory; owner-approved retention by copy class; terminal signed erasure receipts or explicit policy-approved exception ledger; backup/restore horizon evidence; post-expiry retrieval probes; tombstone GC only after every replay/restore horizon is closed.

**Safe state until closure:** erasure remains PENDING/UNKNOWN. Do not claim all-copy forgetting or physical purge from APP_ACK, TTL, queue drain or one sink watermark.

### H1-P2-03 — Authority and trust-root closure must be explicit and incarnation-safe

**Anchors:** DOD R2 §§2.3.1–2.3.4 and §§4.1.2/4.4 (physical lines 107–164, 600–604 and 212–232); Typed Contract R8 §§15.4, 16, 17.6.2 and 18 (physical lines 833–854, 953–1010), §20 (physical lines 1060–1076); Report R3 §§4.1/4.4 (physical lines 201–232), §9 (physical lines 395–426).

**Normative contract present.** Authority identity is typed and incarnation-bound; IDs cannot be reused across restore, scope recreation, tenant/security-domain change or provider membership change. PolicyRevision requires a complete provider-set snapshot and all participating provider revisions; partial discovery, unversioned provider or incoherent fence is UNKNOWN. Signer key generation and anti-replay identity bind recipient receipts. Source digest only verifies consistency against an independently trusted manifest; a source writer must not control both source bytes and trust root.

**Unresolved condition.** The canonical tenant/security-domain issuer and incarnation registry, trusted-principal/delegation issuer, policy-provider registry owner, deletion-authority issuer, signer-key issuer/rotation/revocation authority and recovery-time non-regressing epoch authority remain unassigned or unproven. No actual signing key, trust-store or deployed provider inventory was inspected in this design-only task.

**Required closure evidence.** Owner assignment for each issuer/registry; immutable incarnation and key-generation rules; independent key custody and rotation/revocation evidence; complete provider-set discovery and coherent revision fence; restore/PITR tests proving stale incarnations, receipts, permits and readers are rejected.

**Safe state until closure:** unknown issuer, key, incarnation or incomplete provider discovery means deny/UNKNOWN; never treat a digest, caller-supplied ID or stale receipt as authority.

### H1-P2-04 — O32 shared-resource fairness is not an approved or measurable security guarantee

**Anchors:** Typed Contract R8 §§17.6 and 19/O32 (physical lines 893–920 and 1046–1051), §20 (physical lines 1060–1076); Report R3 §9.2 (physical lines 427–445).

**Normative contract present.** Physical shape signals and resource policy must be security-domain scoped. Protected per-tenant accounting may exist only in a named privileged authority and may not expose another tenant's IDs, topology, queue, counters or remaining capacity. Fairness must be enforced at each actual shared bottleneck, not only at an API or process-local queue. O32 requires a named scheduler/limiter, per-tenant and process/shared-pool ledgers, parent/child reservation semantics and measurable service-share/starvation/queue-wait bounds.

**Unresolved condition.** The authoritative scheduler/limiter owner, per-process hard governor, shared DB/read-pressure governor, each bottleneck enforcement owner and measurable service-share/starvation contract remain UNKNOWN. No scheduler algorithm, weights, quantum, queue bound or numeric SLO is selected.

**Required closure evidence.** Inventory every actual shared bottleneck and its enforcement point; name the owner for tenant entitlement, per-process hard limits and shared DB limits; specify and measure reservation, child work, cancellation and release semantics; execute the R8 O32 noisy-neighbor schedule with a steady baseline tenant and report per-tenant/process outcomes without tenant-visible accounting leakage.

**Safe state until closure:** no shared fairness or starvation guarantee. Isolate bottlenecks where the enforcing authority cannot be named or cannot account across participating processes.

### H1-P2-05 — Non-enumerating telemetry needs a separately approved access, suppression and retention policy

**Anchors:** DOD R2 §§2.3.4 and 6.2 (physical lines 144–164 and 859–901); Typed Contract R8 §19/O38 (physical lines 1011–1057), §20 (physical lines 1060–1076); Report R3 §§8.2 and 9.2 (physical lines 368–394 and 427–445).

**Normative contract present.** Denials should be non-enumerating; caller-visible response/status/size/order/count/fallback behavior and telemetry labels/cardinality must not reveal hidden object or neighbor existence. Small cohorts and operator labels require suppression/minimization. Operator telemetry is a privileged access plane and is not interchangeable with tenant-facing APIs. Timing is assessed against an owner-approved statistical leakage budget; there is no absolute constant-time claim.

**Unresolved condition.** The telemetry access policy, privileged roles/purposes, exact field allowlist, small-cohort threshold, retention and audit owner, and O38 statistical leakage budget are UNKNOWN. No telemetry implementation or paired-world measurement was inspected or run.

**Required closure evidence.** Approved per-field telemetry allowlist; separate privileged access and audit trail; suppression/minimum cohort policy; finite retention and deletion behavior; paired-world comparison of response, metrics, traces, labels, cardinality, errors and latency under known/unknown/unauthorized objects and cross-tenant contention.

**Safe state until closure:** expose only generic terminal outcomes to tenants; keep detailed diagnostics in a restricted operator plane with minimum content and owner-approved retention.

---

## 3. Cross-document consistency observations

1. **Privacy deletion is not ordinary ACL or factual history.** DOD R2 §2.3.1–2.3.4, R8 §17.6.2/§18 and R3 §4.4/§5.2 consistently distinguish factual supersession, access revocation, privacy visibility-deletion and physical purge. This is a coherent and necessary separation.
2. **The semantic-use point is distinct from cache fill and recipient dispatch.** DOD R2 §2.3.4/§6.2 and R8 §17.6.2 consistently require Lsemantic for every observable semantic effect; a previous authorization or cache fill is not a later score/rank/use permit.
3. **0B and 0C remain separate.** 0B is private structural candidate work only; 0C owns current endpoint/source/parent admission. Candidate counts, partial scan completion and structural cache state must not become evidence sufficiency, caller-visible count or permission.
4. **Traversal, metadata read and connectivity disclosure are independent.** R8 and R3 require distinct tri-state outcomes. A traversal ALLOW is not permission to expose edge metadata, neighbor identity or path existence.
5. **Physical adjacency and WMA semantic shape are separate.** R8 §17.6.1 and R3 §5.1 prohibit raw tenant-wide degree/hub data from affecting another principal's semantic score/order. O31 completeness and O38 paired worlds address the remaining hidden-work/status channel.
6. **Recipient receipt states are not interchangeable.** R8 §15 distinguishes transport acceptance, attempt settlement, revoke effectiveness and erasure; DOD/R3 require the same distinction at dispatch and purge.
7. **DataClassification is separate from instruction taint.** R8 §16 and DOD/R3 source-authenticity clauses avoid using a digest or successful transform as permission or trust. Lost source-span alignment must conservatively union taint.
8. **Historical reads retain current authorization.** Graph Core factual time and memory-card temporal modes are distinct namespaces. An old factual/recorded-time cut does not roll back current ACL, deletion, source/parent or recipient permission.
9. **The owner/evidence boundary is consistent.** The three documents repeatedly mark actual authorities, sink inventories, current comparators, resource governors, filtered iterator capability and leakage/fairness limits UNKNOWN. This is not internally contradicted by their normative requirements; it is the reason those requirements remain gates.

No additional oracle ID, owner, data field, numeric threshold, route or authority identifier is proposed by this review.

---

## 4. Checkable security invariants

The following are acceptance predicates for future owner-authorized evidence. They are not test results and do not authorize implementation or testing.

| ID | Invariant |
|---|---|
| H1-INV-01 | A D2 privacy-deletion frontier blocks every later serving, semantic-use, cache-hit, page, replay, hydration, serialization and dispatch effect for the covered source and descendants, regardless of unchanged ACL or factual time. |
| H1-INV-02 | Every protected derived effect has a fence at its own observable linearization point; Lfill does not stand in for Lsemantic or Ldispatch. |
| H1-INV-03 | Every serving decision proves complete source/parent lineage, exact authority incarnations and comparable current deletion and sink frontiers; missing or incomparable evidence is UNKNOWN and fail-closed. |
| H1-INV-04 | A raw reference cannot be used after D2 unless it revalidates the current frontier at each protected use or its reader is independently proven contained/terminated. |
| H1-INV-05 | A protected WMA score uses only the fully admitted induced subgraph bound to the exact read visibility snapshot and pinned graph generation. |
| H1-INV-06 | Every scored vertex has a gap-free terminal frontier for every formula-relevant direction/relation filter; end-of-page is not end-of-complete-filtered-set. |
| H1-INV-07 | Candidate inspections are charged before dedup; 0B candidate work and 0C admitted unique edges never share an authorization or degree meaning. |
| H1-INV-08 | When any formula-relevant frontier is incomplete, the affected semantic shape is INCOMPLETE/UNKNOWN; no partial count, zero/cold substitute, tenant-wide fallback or mixed exact/unknown scoring batch changes caller-visible ranking. |
| H1-INV-09 | For fixed authorized induced subgraph, changing only hidden same-domain or cross-domain topology cannot change tenant-visible semantic scores, ordering, selection, evidence, completion status or response class beyond an owner-approved statistical leakage budget. |
| H1-INV-10 | Each cache hit, SingleFlight waiter, page, history/replay, hydration, serialization and recipient is independently reauthorized under current complete principal, scope, policy, lineage and recipient identity. |
| H1-INV-11 | Traversal, edge-metadata read and connectivity disclosure each have an independent tri-state decision; required UNKNOWN/DENY cannot be replaced by another operation's ALLOW. |
| H1-INV-12 | A delivery attempt is terminal only under the exact immutable intent/route/attempt binding and authenticated recipient receipt; APP_ACK does not prove revoke completion or erasure. |
| H1-INV-13 | DataClassification/PrivacyLabel and instruction-taint are distinct, propagated through every derivative; unknown label or unverified lineage denies, and lost span mapping causes conservative taint union. |
| H1-INV-14 | A current authorization/deletion check applies to historical factual and recorded-time reads; historical namespaces do not alias or restore current permission. |
| H1-INV-15 | Restore/PITR cannot make old authority incarnations, receipts, cache entries, cursors, permits, readers or deletion frontiers current again. A new non-reusable incarnation and reconciled barriers are required. |
| H1-INV-16 | Tenant-facing responses and telemetry do not disclose hidden object/neighbor existence, cross-tenant IDs/topology, queue/capacity state or protected accounting. Detailed telemetry remains within its named privileged plane and retention policy. |

---

## 5. Adversarial evidence schedule

All schedules below are **DESIGN ONLY / NOT AUTHORIZED / NOT RUN**. Their purpose is to specify observable negative evidence for a later owner-authorized proof package.

| Schedule | Fault injection / paired worlds | Required oracle outcome |
|---|---|---|
| H1-SCH-01 — D2 at every linearization point | Hold ACL/source revisions fixed. Advance deletion D1→D2 immediately before and after Lfill, every Lsemantic effect, Ldispatch, cache-fill completion, serialization and sink watermark catch-up. | No post-D2 affected use or new dispatch. A start ordered before D2 remains PENDING/UNKNOWN until exact terminal receipts; lagging sinks never serve. |
| H1-SCH-02 — old-reference and restore race | Keep a raw reader, pinned generation, cache entry, replay cursor and worker alive; restore/rewind or rotate DB/scope incarnation while old receipts and frontiers are presented. | Old references/receipts/permits fail before protected use. Serving remains closed until new incarnation, authoritative frontiers and recovery barrier are reconciled. |
| H1-SCH-03 — hidden adjacency paired worlds | Keep principal, policy, query, read envelope, seed set, budget and admitted induced subgraph identical; vary only hidden adjacency, degree, tier, side-index, cache and representation path around thresholds. | Identical scores, ties, order, selected nodes, top-k, explanations and completion/error class within a preregistered timing budget. Hidden COMPLETE↔PARTIAL changes are a failure. |
| H1-SCH-04 — filtered iterator terminal proof | Split authorized adjacency across pages/segments; introduce gaps, duplicates, stale pages, reordered results and hidden/rejected candidates. | Only an authenticated terminal end-of-complete-filtered-set token under the exact envelope/generation/filter permits a COMPLETE per-vertex frontier. Every inspection is charged before dedup. |
| H1-SCH-05 — SingleFlight waiter revocation | Leader computes under ALLOW; before result release revoke one waiter, change one recipient/purpose, rotate scope/policy/provider incarnation and keep another waiter allowed. | Each waiter reauthorizes independently. Revoked/changed waiters receive no payload, count, cache metadata or existence distinction; unaffected waiter remains independently evaluated. |
| H1-SCH-06 — fanout mutation and stale receipt | After immutable plan close, attempt membership expansion, route/stream/partition substitution, retry/chunk, duplicate/conflicting APP_ACK, expired signer and late receipt. | No new attempt under closed generation. Exact attempt/recipient mapping and current signer/frontier are required. Missing/ambiguous receipt keeps aggregate settlement PENDING/UNKNOWN. |
| H1-SCH-07 — copy/transform/declassification | Transform sensitive or tainted source through extraction, lost-span summary, translation, embedding, WMA, log, export, provider, backup and restore paths with purpose/recipient/region changes. | Most restrictive classification/taint union is preserved or use is denied. No unapproved copy remains retrievable after the applicable expiry/deletion boundary. |
| H1-SCH-08 — non-enumerating denial/telemetry | Probe absent, known and present-but-denied objects/recipients while varying hidden degree, queue pressure, cache hit, fallback, retry, worker and tenant contention. | Caller-visible response/status/size/order/count/fallback/errors and tenant-accessible telemetry do not disclose hidden existence or occupancy; privileged telemetry is allowlisted, suppressed, audited and retained only for the approved period. |
| H1-SCH-09 — temporal and causal closure | Query Current and historical modes around source correction, ACL revoke, parent deletion, scope recreation, missing/unauthorized causal parent and incomplete commit group. | Current auth/deletion remains authoritative. Incomplete or unauthorized closure is UNKNOWN/unavailable, never silently omitted or converted into a successful partial cut. |
| H1-SCH-10 — O32 noisy neighbor | Tenant A drives high-degree/high-churn work, repeated paths, fanout and compaction while tenant B runs a steady admitted baseline; independently pressure each shared bottleneck and nested child work. | A is bounded/deferred without monopolizing resources; B retains only the owner-approved measurable share. Tenant APIs reveal no other tenant IDs, topology, queue or ledger. Without a named enforcement owner/contract, verdict stays UNKNOWN. |

No schedule may be called PASS from a smoke test, tabletop, document review, unit-only result or a generic benchmark. O01–O38 and ODD-01–08 remain subject to their own authority and proof gates.

---

## 6. Required owner decisions and evidence package

The following authority classes require accountable owners. This report deliberately does not invent names, IDs or numeric values.

| Authority / evidence class | Owner decision or evidence required |
|---|---|
| Tenant/security-domain identity | Canonical issuer, non-reusable incarnation, exact scope mapping and restore/rotation semantics |
| Trusted principal/delegation | Authentication/delegation issuer, revocation epoch and consumer-bound principal resolution |
| Policy provider closure | Complete provider-set registry owner, member revision discovery and coherent/fenceable snapshot |
| Privacy deletion | Deletion issuer/incarnation, typed vector comparator, source/parent coverage and restore anti-rollback authority |
| Serving sinks and raw readers | Full sink/read-path inventory, current watermark source, raw-reader containment/revalidation and terminal drain receipts |
| WMA filtered adjacency | Actual reader/iterator owner and proof of terminal completion under the exact visibility envelope |
| Consumer/cache/SingleFlight | Complete consumer and surface owner matrix; per-waiter and per-boundary current authorization evidence |
| Fanout/recipient | Route registry, audience/membership owner, attempt mapping, signer-key authority and terminal receipt semantics |
| Classification/taint | Data taxonomy, declassifier/transform registry, label owner and lineage evidence |
| Erasure/retention | Recipient/store/backup/log/provider inventory, retention horizon, terminal purge/erasure receipt and exception authority |
| O32 resources | GTEA, per-bottleneck enforcement, per-process governor and shared DB governor owners plus measurable fairness contract |
| O38 observability | Telemetry role/purpose policy, field allowlist, suppression, finite retention, threat model and statistical leakage budget |

The minimum evidence packet must bind each result to exact immutable input/output identities, owner identity and authority incarnation, scope/resource coverage, operation/attempt, relevant read or generation snapshot, event/partition prefix, signer-key generation and an independent verifier. Where a particular evidence class does not apply, the responsible owner must state the basis and inventory evidence; absence of discovery is not proof of absence.

---

## 7. Global disposition and non-claims

1. This is a security/privacy pre-audit of design documents, not a technical acceptance or architecture sign-off.
2. All nine findings remain OPEN. The P1/P2 classifications are review gates; they are not evidence that an exploit or production incident occurred.
3. Every O01–O38 schedule and every adversarial schedule in this report remains NOT AUTHORIZED / NOT RUN / DESIGN ONLY.
4. No owner approval, adoption, freeze, security sign-off, implementation authority, test authority or deployment permission is granted.
5. The reviewed documents state that graph report readiness is NOT READY; ODD-01…08 remain OPEN / NOT AUTHORIZED / NOT RUN; G1 is BLOCKED; G2–G5 are NOT PASSED; G6 is NOT AUTHORIZED.
6. Stage B remains NO-GO; the target remains NOT QUALIFIED; Stage C remains excluded. No design review here changes these gates.
7. No numeric privacy, fairness, timing, retention or resource threshold is selected. No tenant, owner, authority, route, sink, store or key identifier is invented.
8. The safe default remains deny, abstain, quarantine, isolate or return generic unavailable/UNKNOWN whenever current authority, complete lineage, recipient binding, sink freshness, terminal frontier or independent evidence is missing.

**Final H1 position: MODIFY / WITHHOLD. DESIGN ONLY. NOT OWNER-APPROVED. NOT ADOPTED. NOT FROZEN. NOT IMPLEMENTED. ALL FINDINGS OPEN.**

# Graph Core R3 — additive Stage-A static pre-audit delta (2026-12-16)

**Parent workline:** TaskCtl AMAI-20261111-8091f46a — Graph Core architecture; H0/Orin.  
**Evidence class:** Stage-A source inspection + mailbox-only specialist critique.  
**Disposition:** DESIGN / PRE-AUDIT ONLY. NOT IMPLEMENTED. NOT TESTED. NOT BUILT. NOT BENCHMARKED. NOT INTEGRATED.  
**Gate state:** Gate 3 NO-GO; Stage B implementation NOT STARTED / NOT ACCEPTED / NOT QUALIFIED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED.

## 1. Exact candidate and custody

- Candidate: src/graph_core_mvp_r3.rs in managed isolated worktree /home/art/.devspace/worktrees/agent-memory-index-50f26b9b (workspace ws_5427dbf150).
- SHA-256: 8d9311447574d52401831cbdb38977af0cf9d25c96667fafff5c6b672fcee445.
- Size: 508,468 bytes / 12,840 lines; regular file, mode 0600, inode 16777258, nlink 1.
- Exact READ lease acquired and released under H0 session 5a9b7281-9f38-40cf-abfb-a39a4323886f; PRE=POST hash/stat; path-specific ZERO_LOCK.
- Candidate remains one untracked isolated source file, not linked to the canonical product tree. Canonical repo /home/art/agent-memory-index remains at HEAD 50ef0d7cb012921f4440a651682d08869f03c1b1 with 180 dirty paths; it was not changed.
- No source edit, harness edit, test, build, Miri, benchmark, DB, SQL, service, host, VM, runtime or deployment operation was performed for this delta.
- Prior local test/build/benchmark observations on this exact hash were explicitly reclassified by the 2026-12-15 BOARD decision as exploratory and non-admissible, not Gate/Stage qualification evidence. They are not carried forward as proof.

## 2. Finding F1 — zero-ledger configure marker race

**Classification:** P2 candidate availability/integrity defect in the isolated API contract. Product reachability UNKNOWN.  
**Affected code:** ResourceTicketRegistry::slot_count (line 646), minimum_bytes (657), ResourceSlots::try_new (499), AmaiResourceGovernor::configure (935), prepare_insert (around line 740).

### 2.1 Source facts

1. slot_count(0) returns 0; minimum_bytes(0) therefore returns 0.
2. ResourceSlots::try_new(0) immediately returns the empty representation and performs no allocator operation.
3. configure(&self, revision, limits) accepts limits.ledger_records == 0; no lower-bound validation rejects that state.
4. configure uses state.reserved as its in-progress precharge marker. For a zero-slot registry, minimum_charge is the all-zero ResourceVector; the mutex is then dropped before ResourceSlots::try_new(slot_count).
5. With this zero precharge, a competing configure call sees an apparently unconfigured state and can pass the same initial guard.
6. Publication re-locks the state. If another caller has already published limits, the losing call sets state.poisoned = true and returns ResourceReservationLost.
7. The existing deterministic unlocked-allocation test covers the nonzero case (four ledger records / 64 bytes); no zero-ledger race test was present in the inspected source.

### 2.2 Concrete same-instance interleaving

Let A and B be two Arc clones pointing to one unconfigured governor:

- A locks, passes the unconfigured check, computes zero slots/zero charge, writes zero precharge, and unlocks.
- A pauses before publication.
- B locks the same governor. The all-zero state still looks unconfigured, so B passes the same check and unlocks.
- B publishes an empty registry, limits and budget revision; B succeeds.
- A resumes and re-locks. It sees the already-published limits, marks the shared governor poisoned and returns ResourceReservationLost.

The losing configure attempt poisons the valid winner. This is an invalid state transition and an availability/DoS condition for the public same-Arc API if the module is integrated and callers can share that governor.

### 2.3 Reachability boundary

- unconfigured() and configure(&self, ...) are public in this candidate.
- The only in-file non-test callsite found is install_process_resource_governor, which creates a fresh governor for each call and then competes at OnceLock::set. Those wrapper contenders hold distinct Arcs; a losing wrapper contender cannot poison the winner's Arc.
- No external caller inventory exists. The candidate is not integrated into the product tree. Actual product reachability/exploitability is UNKNOWN; do not claim a production DoS.

### 2.4 Cross-role review and H0 disposition

- H1 security review message df34becf-4b8b-429e-b660-56f2b1e2d6b4: confirms the same-Arc API race and conditional availability/DoS impact if integrated; recommends retaining zero-ledger as valid configured deny-all and using lock-held zero-slot publication.
- H3 formal review message 61ed8653-a5d2-4327-9484-a36cf193432c: derives the happens-before schedule and same minimal correction. H3 also states the required proof obligation: slot_count > 0 => minimum_bytes > 0, because minimum_bytes = slot_count * size_of::<u64>(). Therefore the zero-slot/zero-charge path is the only current path that drops the lock without a visible positive precharge marker.
- H0 disposition delivered to H1 as a35bf810-1b9b-432a-bf87-0391b43aff40 and H3 as a4c96a92-1e59-45bb-b513-ac7a8037a7b2.

**Accepted Stage-A design direction (not implementation authorization):** preserve ledger_records=0 as configured deny-all capacity. For the zero-slot/zero-charge case, create the empty registry and publish registry + limits + budget revision under the already-held ResourceGovernorState mutex. Do not drop the lock; do not invent a fake precharge; do not invoke allocator, callbacks or I/O under this tiny branch. A competing call must observe the published configured state and return ResourceBudgetAlreadyConfigured (or another explicitly documented conflict result) without poisoning the valid winner. Keep the current nonzero precharge/unlocked-allocation path unchanged.

A general Configuring(token, revision) state is deferred unless another zero-precharge/unlocked-allocation path is found. If added later, it needs token-scoped publish/rollback, panic/unwind cleanup, readers' behavior while configuring, stale-owner rejection and failure-injection tests.

### 2.5 Required regression matrix — PLANNED / NOT RUN

1. Two threads using clones of the same Arc configure a zero-ledger governor. Exactly one publishes; the loser returns AlreadyConfigured; the winner remains unpoisoned.
2. Repeat with identical and conflicting requested limits; the loser must not overwrite limits, revision, registry or reservations.
3. Zero ledger remains deny-all: empty registry; all ticket admission attempts reject without changing counters or allocating.
4. A deterministic test-only hook parks the winner while it holds the mutex before publication; prove a competing caller cannot observe/claim an intermediate unconfigured state. The production zero path must invoke no allocator hook.
5. Existing four-record/64-byte nonzero precharge concurrency test remains unchanged and passes in the separately authorized execution stage.
6. Failure/unwind/poison controls prove no partial configured state or phantom precharge. Rust Mutex poisoning policy must be explicit; do not treat a competing valid configure as corruption.

## 3. Finding F2 — initial branch-DAG bytes are admitted above max_overlay_bytes

**Classification:** P2 candidate resource-accounting / admission-contract inconsistency. Not evidence of unbounded memory or physical RSS bypass. Product reachability UNKNOWN.  
**Affected code:** DeltaBudget (around line 2088), JournalBranch (1709), JournalBranch::root, DeltaOverlay::new (4466), new_with_identity (4490), GraphGeneration::from_scalar_graph (5133), replay (5161), and test delta_byte_budget_rejects_before_sequence_or_payload_is_published (10919).

### 3.1 Source facts

1. DeltaBudget.max_overlay_bytes documentation explicitly includes records, indexes, tombstones, sealed chunk headers and branch-DAG nodes.
2. JournalBranch::root() creates the initial one-node branch and holds its own ResourceGovernor lease.
3. DeltaOverlay::new() creates that root branch, then calls new_with_identity(..., branch_node_count=1, ...).
4. new_with_identity rejects only zero max_operations or zero max_overlay_bytes; it calculates estimated_bytes = branch_node_count * size_of::<JournalBranch>(), but does not check the estimate against max_overlay_bytes before reserving the DeltaOverlay and empty tail.
5. GraphGeneration::from_scalar_graph() returns the generation without an initial overlay-byte-cap check.
6. Replay checks estimated_bytes > max_overlay_bytes only after calling new_with_identity; append and fork paths check successor sizes.
7. The existing test at line 10919 creates DeltaBudget::new(4, 1), expects from_scalar_graph(...) to succeed, asserts that the root's estimated_delta_bytes() equals size_of::<JournalBranch>(), and only then expects the next append to fail. Since the mandatory root is larger than one byte on the target Rust build, that test encodes the under-enforcement rather than the documented maximum.

### 3.2 Consequence and limits

A valid positive cap can be smaller than the mandatory root. The constructor returns a usable generation whose initial estimated overlay bytes already exceed the advertised cap, while append refuses further growth. That is a bounded initial admission violation and inconsistent construction-vs-growth semantics.

The separate AmaiResourceGovernor charges the branch and overlay owners. The inspected facts do not show an unbounded allocation, physical RSS/cgroup bypass, information disclosure, cross-tenant access or truth corruption. Repeated over-cap roots could consume globally charged resources and accelerate governor exhaustion if callers can create enough instances, but the global governor remains a separate bound. Candidate integration/caller reachability remains UNKNOWN.

### 3.3 Cross-role review and H0 disposition

H1 security response 39a9d520-731d-4ff9-ad04-7f79f5a31ff4 confirms the documented maximum includes the mandatory root branch; it classifies the existing cap=1 success test as a test/spec contradiction, not an accepted baseline. H1 recommends rejecting positive but insufficient capacities with DeltaOverlayBytesExceeded, preserving InvalidDeltaBudget for structurally invalid values, and retaining separate governor accounting. H0 disposition delivered as 745c3fd6-1b42-47a7-a3f7-1c12abe5167d.

H3 formal review request 9e6568a7-ef88-4d0a-a01c-7e088217e543 is queued; no response received at the time of this note. H2 review has not been requested because H2 is processing an earlier mailbox item and its #41 assignment remains blocked. Do not claim a three-role review.

**Accepted Stage-A design direction (not implementation authorization):** retain the documented meaning of max_overlay_bytes. Preflight the complete checked initial estimate before branch creation and before avoidable overlay/tail resource reservations. Enforce the common invariant centrally in new_with_identity for every branch count, including replay/reconstruction paths. Reject a positive structurally valid but insufficient cap with DeltaOverlayBytesExceeded; do not redefine the cap to mean “incremental growth excluding mandatory root” absent an explicit owner contract change. Preserve checks for append/fork successors.

### 3.4 Required regression matrix — PLANNED / NOT RUN

1. Capacity one byte below the mandatory root estimate rejects before returning a generation or publishing a branch.
2. Exact minimum accepts; initial estimated_delta_bytes() equals the cap.
3. Capacity above minimum accepts with exactly the documented remaining growth headroom.
4. new_with_identity with a multi-node branch path checks the full branch_node_count * size_of::<JournalBranch>() using checked multiplication; overflow fails closed.
5. Replay checks all initial branch-DAG nodes before publishing a usable overlay, rather than relying only on a post-construction check.
6. Append/fork at exact cap succeeds; one byte over rejects without sequence, payload or source mutation.
7. A failed below-minimum constructor returns all previously acquired governor charges to the exact baseline; no phantom branch, DeltaOverlay or tail reservation remains.
8. Injected later constructor failure returns each already-acquired lease exactly once; repeated rejected attempts do not accumulate retained objects or charges.
9. Replace the contradictory cap=1 success assertion with rejection and exact-minimum positive coverage.

## 4. R3 candidate boundary — what this MVP does and does not provide

Static review of the exact candidate shows in-memory types for namespace-scoped keys, segmented CSR, immutable generations, a process-local delta journal / branch DAG, in-memory GraphStore publication and compaction/replay primitives.

The same source comments state that replay capability is process-local; durable export/import requires a separate canonical base digest and authenticated journal chain. The candidate is not wired into the main crate/module tree. No PostgreSQL durable source-cut, external journal, restore-across-process/host, deployment, online associative WMA or semantic memory-admission integration was established in this review.

Therefore:
- this candidate is an isolated Graph Core MVP, not the whole Graph Core + Memory/WMA product;
- its process-local Head/version CAS is not a durable multi-process authority;
- WMA, evidence/provenance admission, ACL/deletion/currentness, and durable restore remain separate integration work;
- no truth_claim or product authority promotion follows from local candidate design.

The controlling parent #8091 remains responsible for complete architecture coverage: DOD/SoA, segmented CSR, bounded ordered delta/tombstone overlay, coherent source cut and versioned dirty-set handoff, target-side publication CAS, local dirty-block compaction, exact pin ownership/deferred reclamation/backpressure, and online associative WMA with provenance, temporal truth, ACL and abstention. Do not narrow that parent to the isolated R3 file.

## 5. Stage boundary and evidence classification

AGOP protocol architecture-renewal/12_AGOP_REPRODUCIBLE_BENCHMARK_PROTOCOL_2026-11-13.md governs this candidate:
- Stage A = preparation / design / pre-audit only.
- Stage B = isolated scalar oracle + harness implementation; requires a separate explicit owner GO and matching pre-audit.
- Stage C = isolated benchmark; requires separate explicit authorization plus verified host/cgroup/resource policy.
- Stage D = integrated Amai qualification; requires separate owner-approved stage.

No separate Stage-B GO is recorded. Do not treat the broad instruction to continue project work as that explicit GO. No Stage-C authorization or verified isolated host/cgroup envelope is recorded. No Gate 3 or Stage B credit is awarded by this note.

Earlier 104/104, build, Clippy, rustfmt, focused Miri, LLVM and benchmark observations on this hash have been reclassified by the 2026-12-15 BOARD record as local exploratory observations only. They are not admissible Stage-B/Stage-C qualification evidence and are not an Amai SLO.

## 6. Related architecture and operational findings retained

### 6.1 Memory/WMA source audit

Prior exact-source audit remains unchanged:
- physical object_version touches currently influence ECR-v1, even when fields are telemetry-only;
- memory item update triggers EvidenceNode/provenance/task-edge fanout;
- repeated stale auditing includes moving current_revision in source_event identity, permitting repeated audit-event amplification for persistent stale edges (quadratic event generation under stable fanout is a source-derived upper-bound inference, not a measured live DB count);
- H1/H3 proposed stable stale-detection identity around edge + expected revision + stable stale reason/episode, with first-observed current revision in payload; reversible quarantine/missing/currentness episodes need an authoritative ACR/policy transition identity;
- a same-transaction physical receipt with XID + source/entity incarnation + new PRV is branch-local audit, not ECR-v2 serving authority; no DB-owned authority_incarnation/restore-branch identity was found in the inspected DDL; ECR-v2 remains shadow/non-serving;
- run_forgetting_job may commit updates before a later separate persist_audit_log call; transaction scope must be verified before classifying it definitively as an audit-loss window.

#299/#308 remain NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED. Graph Core R3 work must not be blocked by WMA G0 analysis, but no ECR-v2 cutover is implied.

### 6.2 JetStream consumer-generation advisory

H2's message-only resetless-consumer advisory is design-only and no Amai runtime state/configuration was inspected. Conditional matrix:
- Limits retention: make-before-break can be viable only with a pinned stream high-water boundary, retention-window and per-subject/filter gap coverage, consumer capacity, durable consumer creation, catch-up proof and sink-side idempotency.
- Interest retention: replacement must be registered before the publish interval it is expected to retain; a late consumer cannot recover messages for which there was no retained interest.
- WorkQueue retention: overlapping consumers on matching subjects are not a supported make-before-break strategy; retain quiescent break-before-make or introduce a separately designed shadow stream/subject and explicit dual-write/reconciliation.
- Runtime stream policy/version, actual first/last sequence, filter coverage, MaxConsumers headroom, provider retention parameters and atomic sink idempotency are UNKNOWN. No runtime claim or implementation decision is made here.

Primary references for follow-up: NATS JetStream retention policies, stream/consumer monitoring, consumer delivery policies and NATS Server release notes for the exact deployed version. Verify release date, server version, configured stream policy and filter topology before an operational decision.

## 7. Cross-role and operational state

- H0 parent #8091 remains IN_PROGRESS under H0; no ownership/task epoch changes.
- H1 #6293/#465 remains BLOCKED and untouched. H1's F1/F2 reviews above were mailbox-only; no file/task/checkpoint/lease access.
- H2 #41/#322/seven protected records remain BLOCKED/untouched. H2's NATS note is mailbox-only; H2 was processing1 at last status.
- H3 #332/#331/#328 remain BLOCKED / STRICT NO RESUME / quarantined. H3's F1 review is received; F2 formal response is pending. No protected files or metadata accessed.
- H0 READ leases for candidate and project docs are released; path-specific ZERO_LOCK was verified at the relevant closeout.
- Canonical main checkout remains untouched by this delta; existing 180 dirty paths are preserved.

## 8. Required decision before proceeding

The next source-changing action for this candidate is blocked until:
1. the owner gives separate explicit Stage-B GO;
2. this additive pre-audit and its required source/architecture crosswalk are accepted as the matching Stage-B pre-audit;
3. the isolated harness/execution envelope, oracle independence and data/resource/privacy constraints are updated to include F1 and F2;
4. post-implementation H1 security, H2 resource/SRE and H3 formal reviews are properly scoped and completed;
5. the full authorized Stage-B proof bundle and four-pillar non-regression assessment are completed on the exact final hash.

Stage C requires a separate authorization and attested isolated host/cgroup. Until then, keep the candidate read-only, unmodified and unintegrated.

## 9. Additive source reconciliation and H2 consistency review — 2026-12-16

This section supersedes any earlier provisional wording in §3.3 or §6 where it says H3's F2 response is still pending. It also narrows the exact byte-accounting invariant to the existing code/docs contract. Earlier source facts remain preserved; this section is the current architect disposition.

### 9.1 F2 — exact logical estimator and earliest preflight placement

H3 mailbox-only response received: b7a83b1d-5ded-4e9a-bbc8-f6d0b85a655e. H1 security response remains 39a9d520-731d-4ff9-ad04-7f79f5a31ff4.

H0's independent exact-source reconciliation:

1. DeltaBudget.max_overlay_bytes is explicitly a logical retained estimate for delta records, indexes, tombstones, sealed chunk headers and branch-DAG nodes. The same doc explicitly excludes Arc allocator headers, allocator rounding, spare capacity and fragmentation.
2. DeltaOverlay.estimated_bytes initially equals only branch_node_count * size_of::<JournalBranch>(). Append later adds the logical sizes of DeltaEntry + DeltaSourceIndex + key-index entry and possible DeltaChunk header. It does NOT include size_of::<DeltaOverlay>() or the empty-tail allocation.
3. The DeltaOverlay object and empty tail are charged separately through ResourceGovernor reservations. The resource governor is a distinct application-accounting layer. Do not mix its owner-structure charges into the max_overlay_bytes metric.
4. Existing GraphError already defines DeltaOverlayBytesExceeded { max_bytes } and InvalidDeltaBudget. H1 and H3 agree on retaining this existing capacity-error class; do not introduce a second differently named overlay-cap error. Its current payload omits required_bytes, which is acceptable for this stage. Adding required_bytes would change a public error variant and requires an explicit API/source-breaking decision plus updates to all match sites/consumers. Zero/malformed budget remains InvalidDeltaBudget; a positive but insufficient budget remains a capacity refusal.
5. The root is part of the documented branch-DAG byte budget and must fit before any usable generation is returned.

The minimum correction is therefore a pure checked preflight that computes the documented logical estimate (checked multiplication/addition, no allocator or governor side effects) and compares it inclusively to max_overlay_bytes. Invoke it at the earliest applicable boundaries:

- GraphGeneration::from_scalar_graph: preflight one root branch before building the SegmentedCsr base, because this API already knows branch_node_count=1 and can reject without base allocations/reservations.
- DeltaOverlay::new: preflight one branch before allocating JournalBranch::root, journal IDs/prefixes and ResourceGovernor charges.
- GraphGeneration::replay: after validating the branch-depth bounds but before replay scratch reservation and ordered branch/chunk/path materialization, preflight from the journal's validated branch.depth. H0 source inspection shows replay obtains an existing branch_path and uses its first existing branch as root_branch; it does not allocate a new branch root at that point. The current byte check is after new_with_identity and therefore after DeltaOverlay/empty-tail resource reservations. Move the preflight earlier.
- DeltaOverlay::new_with_identity: retain the same common checked guard before DeltaOverlay/tail reservations as defense for every caller and multi-node branch count. Caller-specific earlier checks remain necessary where the branch or replay scratch could otherwise already have been allocated.

The test at line 10919 currently treats cap=1 as a valid empty root and only rejects the first append. Replace that contract with: cap below the one-node logical branch estimate rejects construction; exact minimum succeeds; one byte above/below boundaries are deterministic. For replay, use its full existing branch depth/count and assert that rejected local-cap admission takes no replay scratch, root, DeltaOverlay or tail reservation. Keep local max_overlay accounting separate from ResourceGovernor limits and physical RSS/cgroup claims.

H3's formal schedule/invariant is accepted at Stage-A level: every successfully returned generation must satisfy estimated_delta_bytes() <= max_overlay_bytes, counting all logical branch-DAG nodes and logical delta payload under the documented estimator. H3's example error type and suggestion to include empty-tail/DeltaOverlay bytes are superseded by this source reconciliation. No implementation or test is authorized.

### 9.2 H2 consistency/performance advisory

H2 message d781d83e-24cc-4e0e-8ab0-f39d63d64970 is an advisory based only on H0-supplied design/measurement facts; H2 did not inspect the candidate or run tests/benchmarks. H0 accepts the following as P2 proof/measurement gaps, not confirmed production defects and not a P1:

**A. Global ResourceGovernor mutex contention — measurement signal, not yet a production bottleneck.**

H2 cites the supplied 8-writer/50%-logical-occupancy results:
- operation p50 rose from 1.332 us at 4 writers to 6.162 us at 8 writers;
- 8-writer mutex-wait-sum p50/p95/p99: 4.196 / 20.197 / 33.002 us;
- 8-writer mutex-hold-sum p50/p95/p99: 0.401 / 0.782 / 0.972 us;
- 8-writer uninstrumented operation p95/p99: 25.959 / 39.694 us; instrumented: 26.469 / 39.805 us;
- instrumentation raises 8-writer p50 by roughly 1.57 us (~25%) while p95/p99 move little; instrumented distributions must not be presented as native admission latency.

H0 source inspection confirms the governor is a single Mutex<ResourceGovernorState>, and the benchmark's documented five per-operation acquisitions are reserve, commit, split, child Drop and parent Drop. The data suggests queueing/serialization may dominate the measured contention, but do not extrapolate it into a product bottleneck. Before changing the design, run an authorized release-mode admission-only matrix with prebuilt inputs, writers 1/2/4/8/16/32, relevant reader:writer mixes, occupancy 50/75/90/95/near-capacity, logical-record occupancy and physical slot load reported separately, saturated rejects, instrumentation on/off, enough independent repeats, ops/s, per-op p50/p95/p99/max, lock wait/hold, CPU and allocation counts. Only if the same-workload measurements confirm a material bottleneck should lock-scope shortening or sharding be considered. Sharding must preserve atomic multi-dimensional admission, rollback and lock order; do not prematurely trade one mutex for quota races.

**B. retained_bytes is not physical memory.**

The candidate's ResourceVector comment explicitly defines retained_bytes as a requested/logically-accounted capacity measure, not allocator usable size, committed pages, RSS, swap or cgroup usage. DeltaBudget separately excludes allocator headers, capacity slack and fragmentation. Keep these distinctions explicit in APIs/metrics. H2's remaining proof obligations are to inventory every allocation/materialization site; distinguish retained logical estimate from temporary peak; prove reserve-before-allocation, RAII rollback on every error/unwind, ownership transfer without double charge, and exactly-once final-owner release. In particular:
- Vec::capacity() * size_of::<T>() only counts inline element storage; recursively owned heap values need their own charge where present.
- BTreeMap node/allocator overhead cannot be called exact from public capacity because there is no public capacity measure; retain an explicit estimate/bound.
- Arc clone must not multiply-charge one allocation identity; final owner drop releases once.
- candidate generations, CSR/SoA construction, sorting/index scratch, replay and old/new compaction generations create temporary peak pressure distinct from retained steady-state.

No fact supplied here proves ResourceVector is a physical hard cap or that an RSS bypass exists. H0 makes no such claim.

**C. ResourceSlots unsafe Send — proof gap, not established unsoundness.**

H0 source inspection confirms:
- private enum Empty | Allocated { NonNull<u64>, Layout };
- one explicit unsafe impl Send, no explicit Sync;
- exact Layout::array::<u64> allocation via alloc_zeroed, exact Layout stored with the unique owner, exact matching dealloc in Drop;
- immutable slice is formed from the owned pointer and extent; mutable slice requires &mut self;
- the registry is held inside Mutex<ResourceGovernorState>; the mutex serializes registry access;
- existing source unit tests cover empty zero-length slice/alignment, exact nonzero layout, zero initialization, mutation extent and layout overflow. No Miri execution is claimed.

The remaining review is to prove pointer provenance, alignment, initialized extent, disjoint mutable access, cross-thread move, no aliasing escape and exactly-once destruction. Required later controls: Miri for strict-provenance/aliasing on insert/remove/replace/move/final-drop; Loom or equivalent model checking for lock/state interleavings (Miri is not concurrency proof); sanitizer coverage where supported; fault injection around allocation, publication, rollback and drop. H1's mailbox-only security review request fdbb5bd8-1d5c-4f43-8b3a-ded5ac48fd00 is queued. Until it replies, there is no independent security disposition on this unsafe implementation.

**D. GraphStore publication critical section — static performance/reclamation risk found by H0.**

H0 source inspection of GraphStore::publish confirms the write guard is acquired before:
- candidate.delta.fork_copy(&candidate.base);
- candidate.delta.seal_tail(&candidate.base);
- the final *head = Arc::new(candidate) replacement.

The copy/seal path performs resource reservations and can allocate/build a chunk/tail while readers and other publishers are excluded. The replacement can drop the old Arc generation as part of the assignment while the write guard remains held; if the head was its last strong owner, a large generation's destruction/lease releases can extend the lock hold. This is a confirmed broad critical section, not yet a measured user-visible regression.

Preferred design direction for a later authorized implementation: prepare the immutable candidate copy/seal and its RAII charges outside the GraphStore write lock; acquire the write lock only to revalidate StoreId, expected version and exact publication parent, then atomically replace the head; move the retired Arc into a local and drop the guard before dropping that retired generation. Preserve the current CAS winner/loser semantics, and add concurrency tests proving stale candidates cannot publish, readers always pin a coherent old/new generation, failed preparation refunds reservations, and old pinned generations remain readable until the final pin drops. Measure lock hold/wait, publish p50/p95/p99/max, and reclamation separately. This design direction is not an implementation approval.

H2 mailbox-only design critique received as message 1edcbf7a-08c4-423e-be9e-9c6166436ec8; H0's acceptance/disposition note 095f8976-709a-4916-8f90-8fa599d385cc was queued. H2's conditions and H0 source reconciliation:

- Passing GraphGeneration by value is not by itself proof of immutability; preparation must be bound to the exact immutable base snapshot and private candidate state. H0 source inspection confirms the base is an Arc<SegmentedCsr> read-only snapshot, while fork_copy creates a private charged mutable tail and seal_tail finalizes that candidate only; neither operation mutates the live GraphStore head.
- Capture the publication token before preparation: StoreId, namespace identity, expected head version and exact parent HeadId. Complete fork_copy, seal_tail, prefix/index finalization, PublishedHead state transition and construction of the new Arc<GraphGeneration> before taking the write lock. Keep a separate captured parent token for the CAS check; clearing candidate.publication_parent during prebuild must not erase the token used to validate the head.
- Under the single head write lock, revalidate StoreId, namespace, expected current version and exact captured parent HeadId, and any prepared-state/version invariant. Then perform only a non-fallible pointer replacement. H0 recommends explicitly comparing namespace identity as defense-in-depth even though GraphStore::new claims one StoreCore per namespace.
- Exact candidate source uses opaque_identity!(StoreId) and opaque_identity!(HeadId), both Arc<()> tokens compared via Arc::ptr_eq. GraphStore::new atomically claims the namespace via store_claimed. These reference-counted tokens are held by the candidate/prepared token, so identity cannot be recycled while that candidate still carries it in this process-local implementation. This supports ABA resistance for the current live in-memory store; it is not a durable incarnation identity across process restart or a future persistence/reopen design.
- Prefer to prebuild Arc<GraphGeneration> before the lock, then use a short lexical lock scope to validate and call std::mem::replace(&mut *head, prepared_arc), returning the retired Arc from that scope. Drop the write guard before dropping the retired Arc. Never use '*head = Arc::new(candidate)' while locked: it allocates the Arc inside the critical section. Ensure error/unwind paths drop the guard before the prepared candidate/reservations; RAII releases provisional charges once. On failed CAS, discard the stale prepared generation outside the lock; do not silently rebase/retry it against a different parent.
- Two concurrent prepared writers may both prepare against one parent; exactly one may win the CAS. The loser must remain side-effect-free with respect to the head and release its provisional reservations outside the lock. A cheap preflight read may avoid wasted work but is not authoritative.
- Keep reader pin semantics: a reader clones the exact Arc under a short read lock and continues on that immutable generation after lock release. The retired generation stays alive while any pin retains it; final destruction may occur on the last owner's thread and must not run while holding the head lock.

Minimum later proof matrix: two writers from the same parent/one winner; publication of a new head while a reader pins the old head; stale candidate finishing preparation after another writer publishes; mismatch of StoreId/namespace/version/HeadId; injected failures at fork-copy/seal/Arc preparation with exact governor refunds; a drop probe proving stale candidate and retired generation destructors run only after the head lock is released; stress with many readers and competing writers. Loom/model checking suits the synchronization protocol; Miri addresses unsafe memory invariants, not concurrency. All are PLANNED / NOT RUN.

H0 accepts this as the preferred minimal design direction, conditional on preserving the exact pinned-base/parent token and the same locked CAS linearization point. It is not an implementation authorization or measured performance result.

**E. Compaction/replay scale still unmeasured.**

Current code has bounded delta chunk/branch limits and explicit ResourceGovernor reservations, and GraphGeneration::compact() builds its new scalar/CSR structures outside the GraphStore publish call. H2's proposed scale matrix remains necessary: chunk counts around 31/32/33; branch depth around 255/256/257 (or exact configured constants); graph scale 1e3/1e4/1e5/1e6 where feasible; high fanout, long-lived forks, append-only/replay and compaction at each threshold. Measure replay/compaction wall time, allocated/peak live bytes, publication lock wait/hold and final-owner reclamation. These are PLANNED/NOT RUN.

### 9.3 JetStream resetless-consumer advisory — primary-source revalidation

H2's message-only resetless proposal remains conditional and has no Amai runtime verdict:
- NATS official retention documentation states Limits keeps messages until MaxMsgs/MaxBytes/MaxAge and consumer ACKs do not change retention; Interest deletes only after every consumer whose filter covers the message has ACKed; WorkQueue deletes on the first ACK; the Limits constraints still apply to all three policies.
- The same official documentation says WorkQueue rejects overlapping consumers/filters; distinct filters are required. This supports the no-overlap rule independently of the deployed server's minor version.
- JetStream's official concepts documentation describes at-least-once delivery/redelivery. Therefore parallel generations can duplicate sink execution and each sink needs an atomic idempotency guard coupled to its effect.
- Official stream health exposes first_seq and last_seq; those are useful state markers, but a full gap proof still requires subject/filter coverage, retention parameter/eviction evidence and a pinned HWM.
- NATS Server v2.14.11-RC.2 release notes list more consistent rejection of WorkQueue overlapping-filter creates/updates; the final v2.14.11 release workflow completed on 2026-12-15. The exact deployed Amai runtime version remains UNKNOWN, so do not project release-note behavior onto the live stack.

Conditional recommendation remains:
- Limits: make-before-break may be viable only with retention-window/per-subject gap coverage, pinned HWM, spare MaxConsumers capacity, exact filters and atomic sink idempotency.
- Interest: replacement must be registered before the publish interval it is expected to retain; a late consumer cannot recover messages for which there was no retained interest.
- WorkQueue: do not run overlapping same-subject generations; retain quiescent break-before-make or design a separately authorized shadow stream/subject with explicit dual-write and reconciliation.
- Actual Amai stream policy/config/version, first/last sequence, filters, MaxConsumers headroom and sink transactions remain UNKNOWN. No runtime change or implementation decision is implied.

Primary sources:
- NATS retention: https://docs.nats.io/learn/jetstream/retention-policies
- NATS JetStream delivery model: https://docs.nats.io/concepts/jetstream
- NATS stream health / first_seq / last_seq: https://docs.nats.io/learn/monitoring/jetstream-health
- NATS Server v2.14.11-RC.2 release record: https://github.com/nats-io/nats-server/releases
- NATS Server release workflow showing v2.14.11 completed 2026-12-15: https://github.com/nats-io/nats-server/actions/workflows/release.yaml

### 9.4 H0 cross-role disposition and remaining reviews

- F2 H1 finding accepted as a Stage-A contract inconsistency; architect source reconciliation narrows exact estimator/error semantics as §9.1.
- F2 H3 formal review b7a83b1d-5ded-4e9a-bbc8-f6d0b85a655e plus source-reconciliation erratum 260a3999-1a54-4e75-8349-a6291eee96c0 received; H3 withdrew the earlier overlay/empty-tail estimator expansion and reaffirmed the existing DeltaOverlayBytesExceeded error class. Both were mailbox-only; H3 did not verify source or run tests.
- H2 consistency/performance advisory d781d83e-24cc-4e0e-8ab0-f39d63d64970 received; H0 disposition 335fe866-8a8c-4c34-a310-5157f65ab725 queued. H2 GraphStore::publish two-phase critique 1edcbf7a-08c4-423e-be9e-9c6166436ec8 received; H0 disposition 095f8976-709a-4916-8f90-8fa599d385cc queued. Both are mailbox-only advisory, not exact-file H2 review_result or sign-off.
- H1 unsafe-ResourceSlots review 7604f098-e23a-4a20-af86-57db8e51cb0b received: no concrete UB shown; classify PROOF GAP / ASSURANCE INCOMPLETE. H0's exact-source in-lock-drop refinement request 2775f793-66ab-44b1-b2aa-a75df8f4f7d0 is still pending H1 response. H1 #6293/#465 remain blocked and untouched.
- H1 #6293/#465, H2 #41/#322/seven protected records, H3 #332/#331/#328 remain blocked and untouched. No lease, task, checkpoint, assignment epoch or ownership was modified for any helper.
- Candidate SHA remains 8d9311447574d52401831cbdb38977af0cf9d25c96667fafff5c6b672fcee445; §§9.5–9.6 change only the Stage-A note.
- Gate 3 NO-GO; Stage B has no separate owner GO; Stage C has no authorization/attested isolation. No code change, tests, build, Miri, sanitizer, model-checking, benchmark, DB, runtime, deploy or Stage credit follows from these reviews.

### 9.5 ResourceSlots destruction and configure publication — exact-source refinement

H1's mailbox-only proof-gap review 7604f098-e23a-4a20-af86-57db8e51cb0b was followed by an exact-source question 2775f793-66ab-44b1-b2aa-a75df8f4f7d0 (H1 response pending at the time of this note). H3 supplied a separate mailbox-only configure/precharge formal review f3f919fd-7536-4bc4-a715-b7697d2cf6b2; H0 disposition 5cdbfbd8-4de4-4912-bed5-ef4ddb39dc58 was queued. H3 #332/#331/#328 and their quarantined inputs remain STRICT NO RESUME and untouched.

H0 independently re-read the exact candidate under a READ lease; source PRE=POST SHA-256 8d9311447574d52401831cbdb38977af0cf9d25c96667fafff5c6b672fcee445, 12,840 lines / 508,468 bytes. The exact lease was released and ZERO_LOCK verified.

**A. Drop-under-lock callsite census — confirmed source facts**

1. ResourceSlots::Drop performs exactly one dealloc(pointer, stored_layout) for its Allocated variant. ResourceSlots is private, not Clone, has unsafe impl Send, no explicit Sync.
2. Production ResourceTicketRegistry::remove and transition mutate the fixed u64 slots in-place. They do not remove, replace or destroy the ResourceSlots owner.
3. ResourceLease::drop and ResourceReservation::drop hold the governor mutex only while updating registry/accounting state. Their guard drops before the Drop body returns; the struct's Arc<AmaiResourceGovernor> field is then dropped after that body. A final governor/Mutex/ResourceSlots owner drop therefore occurs after that guard is gone.
4. Configure allocates ResourceSlots only after dropping its first mutex guard. Allocation failure, requested-bytes mismatch and the test-only post-allocation failure hook all destroy the local slots owner before the rollback helper reacquires the mutex.
5. **One exceptional consuming conversion is performed under the second configure lock:** after let mut state = self.state.lock(), current code performs state.used = used_next, state.reserved = reserved_after_commit, and then state.registry = ResourceTicketRegistry::from_slots(slots, limits.ledger_records)?. from_slots consumes slots; on Err due to wrong length or a nonzero slot, the consumed ResourceSlots argument is dropped while the caller still owns the governor mutex guard.
6. That invariant-error branch also occurs after the code has committed the precharge from reserved to used but before publishing registry/limits/revision. If from_slots unexpectedly returns Err, deallocation happens under the mutex, the allocation no longer exists, used retains the charge, reserved is cleared, registry remains Empty, and limits/revision are not published. The error returns without rollback. Subsequent configure rejects because used != 0; try_reserve remains unavailable because limits are None. This is a source-confirmed defensive-path stuck/unaccounted-charge outcome.
7. Reachability of this branch under valid current invariants appears very low / UNKNOWN: slot_count and Layout::array determine the exact shape; requested_bytes is checked against the exact minimum before re-lock; alloc_zeroed returns all-zero initialized slots; no alias or intervening mutation is exposed. There is no evidence this invariant failure has occurred at runtime. Still, error handling must be correct if the guard returns Err or the invariant is later changed.

**B. Classification**

This does not change the H1 safety conclusion: no concrete UB, pointer-provenance violation, aliasing defect or use-after-free is established by the inspected paths. Keep ResourceSlots unsafe Send at PROOF GAP / ASSURANCE INCOMPLETE, not an established memory-safety vulnerability.

The exceptional branch is a P2 defensive error-path / resource-accounting / lock-scope defect:
- allocator deallocation may execute while the governor mutex is held;
- the precharge is converted to committed used accounting before validation succeeds;
- failed conversion can strand a committed charge without a registry owner or configured limit.
Deallocation under lock is not by itself UB. Allocator reentrancy, deadlock or an actual callback cycle are not established; describe those only as hazards to rule out, not demonstrated failures.

**C. Minimal source-aligned correction — DESIGN ONLY**

For the nonzero-precharge path:
1. Keep the exact precharge visible in state.reserved while allocating slots outside the mutex.
2. Convert the unique ResourceSlots owner into a complete ResourceTicketRegistry before reacquiring the mutex. On from_slots Err, its consumed slots owner is destroyed outside the mutex; then invoke the existing exact-precharge rollback while the original precharge is still in reserved.
3. Reacquire the mutex only after a fully prepared registry exists. Revalidate the existing single-configure invariants and exact precharge; do not make a committed-accounting transition before validation succeeds.
4. On success, make the final state transition one non-fallible critical-section tail: move the prepared registry into state and atomically set used/reserved/limits/budget_revision. The old destination registry is known Empty under the current preconditions; preserve that invariant.
5. If final revalidation fails, leave the guard scope before dropping the prepared registry and any ResourceSlots-backed owner. Refund the precharge only after that owner is destroyed, and only if the exact precharge still belongs to this configure attempt. Preserve fail-closed behavior on genuine state corruption.
6. Keep the separately accepted slot_count=0 path allocation-free and lock-held: ledger_records=0 remains a valid deny-all configuration; do not invent a fake nonzero precharge. This zero path is not a reason to broaden the nonzero precharge state machine.

H3 recommends a unique, non-reusable reservation token R plus monotonic config revision/incarnation E, to distinguish a stale prepared owner from any newer reservation, with exactly-once token-specific refund and owner-drop-before-refund. H0 accepts these as the stronger general contract if cancellation, reconfiguration or multiple pending prepares are introduced. In the current isolated code, the nonzero state.reserved == minimum_charge marker and limits == None already serialize configure to one pending nonzero attempt; adding a new token/configuring state now is optional scope, not required to correct the immediately confirmed source path. Do not silently add it without mapping all reserve/refund/poison semantics. The zero-slot race remains a separately accepted lock-held correction from F1.

**D. Required deterministic regression oracle — PLANNED / NOT RUN**

- Capture exact baseline B for used, reserved, limits/revision and registry owner.
- Pause after precharge and confirm reserved = B.reserved + C, while used and published registry/limits remain at B.
- Inject ResourceTicketRegistry::from_slots validation failure after allocation; assert the ResourceSlots owner drops exactly once outside the governor mutex, only then precharge rollback occurs once, final state equals B and no ownerless used charge remains.
- Inject failure after preparation but before final publication; assert prepared registry drop outside lock, exact precharge rollback, no registry/limits/revision publication.
- Compete two same-Arc configure callers: one visible precharge wins, loser rejects without allocation or poisoning; winner either commits exactly once or rolls back to B.
- Preserve the zero-ledger deny-all atomic publication oracle and existing nonzero precharge/unlocked-allocation behavior.
- Instrument the dropping thread (thread-local critical-section marker/depth), not a process-global "any thread holds mutex" flag, to avoid false positives when another thread is legitimately in the critical section.

No test, source edit, Miri, sanitizer or runtime operation was performed.

### 9.6 GraphStore publication authority census — exact-source result

H0 read the exact R3 source and searched all GraphStore publication paths:
- GraphStoreCore.head is private RwLock<Arc<GraphGeneration>>.
- GraphStore::new() is the only initialization path; after that, the only head replacement found is GraphStore::publish() at the one assignment site *head = Arc::new(candidate).
- GraphStore is Clone by cloning the same Arc<GraphStoreCore>; callers do not receive direct mutable access to the head.
- Existing candidate creation paths (fork_candidate_generation, with_delta, compact) produce private immutable successors; they do not mutate/publish the store head.
- Existing tests cover reader pin preserving the old generation across one publication, cloned/stale candidate not publishing twice, and two concurrent writers yielding exactly one published successor. They do not yet prove the retired Arc destructor or a stale prepared candidate's RAII refund runs after the write guard is released, or exercise injected failure at fork_copy/seal_tail/Arc preparation.

H0 therefore accepts H2's two-phase preparation as a low-complexity improvement at the single authoritative writer. The implementation must keep candidate preparation private and based on its exact Arc-pinned immutable base. Capture StoreId + namespace + expected version + exact parent HeadId before preparation; prepare/fork/seal/finalize and build the new Arc outside the lock; under the single write lock revalidate all captured identity/current-head predicates and perform only mem::replace; drop the guard before retired Arc or stale candidate cleanup. Do not auto-rebase/retry a stale candidate. Preserve all existing one-winner CAS and reader-pin tests, and add drop-under-lock probes, failure/refund controls, wrong identity tuple matrix and reader-pin + last-owner reclamation schedule. Loom is for synchronization protocol; Miri is for unsafe-memory invariants. PLANNED / NOT RUN.

This does not imply a benchmark result, source integration, or Stage-B authorization. The only writer path is identified; lock-scope improvement remains a design recommendation until the separate GO.



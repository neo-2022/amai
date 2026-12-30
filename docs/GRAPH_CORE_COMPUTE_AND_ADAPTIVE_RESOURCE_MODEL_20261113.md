# Graph Core, adaptive compute and whole-Amai resource architecture

**Date:** 2026-11-13

**Status:** integrated architect design baseline

**Scope:** Memory Core, Graph Core, online Working Memory Activation (WMA), scientific consumers, CPU/GPU execution and whole-Amai resource governance.

**OWNER BENCHMARK CLARIFICATION 2026-11-23 / AR-0094-GRAPH:** third-party graph/sparse/parallel-runtime implementations may be used as isolated comparative benchmark arms in a separate approved benchmark-only contour. This does not make them Amai product dependencies or backends. Amai production storage, kernels, planner and scheduling remain independently implemented and owned. Exact comparator provenance, licence, source/build digests and equivalent semantic workload are mandatory. This later clarification supersedes only the earlier prohibition on external benchmark comparators; all no-product-integration constraints remain binding.

This document is the current product-level integration view. The pinned target/qualification baseline is `~/amai-workbench/architecture-renewal/01_TARGET_REQUIREMENTS.md`; it is the mandatory reference for target applicability, status and measurement boundaries. Detailed equations, derivations, agent reviews and source-by-source research are maintained in the Amai workbench file `architecture-renewal/11_GRAPH_COMPUTE_ECOSYSTEM_SYNTHESIS_2026-11-13.md`. The reproducible measurement/workload protocol is `architecture-renewal/12_AGOP_REPRODUCIBLE_BENCHMARK_PROTOCOL_2026-11-13.md` (methodology, not an SLO source). The cross-system resource envelope is in `architecture-renewal/10_RESOURCE_ALLOCATION_BASELINE_2026-11-13.md`; the typed dependency map is `architecture-renewal/07_SYSTEM_DEPENDENCY_MAP.md`. Do not let this product-level model or the benchmark protocol silently replace the pinned target baseline.

The current direction combines architect decisions AR-0033 (Amai-owned Graph Core and compute engine), AR-0035 (CPU/GPU dual-mode and adaptive host-load envelope), AR-0036 (formula-level operator selection) and AR-0037 (recent prior art and AGOP/AQLC synthesis). Frozen DOD, typed-contract, WMA and formal-oracle revisions retain their own fingerprints and history.

## 1. Position in the Amai architecture

Graph Core is the shared graph representation and graph-computation foundation used across Amai. It is central to the memory architecture, while **Memory Core remains the authority for canonical memory truth** and ExecCtl remains the authority for task/lease/control state.

The integrated stack is:

1. **Memory Core** owns canonical assertions, entities, revisions, fact-time and transaction-time, confidence/trust, conflicts, provenance, evidence and lifecycle state. PostgreSQL is the canonical durable authority.
2. **Graph Core** builds and queries typed graph projections over those authorities. It owns stable graph identities, physical graph representation, generation publication, bounded traversal and graph-native operators.
3. **WMA** performs online associative activation: incoming words, sentences and task cues activate a bounded neighborhood of relevant long-term memories. Its activation state is transient and dialogue-local.
4. **Scientific reasoning and prediction** consume versioned, admitted graph/memory cuts through typed interfaces. They explain, forecast, evaluate or optimize; they do not become canonical truth or access-control authorities.
5. **Context Composer** admits, ranks and assembles evidence-backed candidates for the current response. It preserves witnesses, provenance, temporal status and truthful completion state.

The five graph authorities remain separate and connected only through typed, revisioned references:

- canonical Memory Truth;
- Memory-Card Retrieval Neighborhood;
- Task/Commitment and Dependency Graph;
- Evidence/Provenance Graph;
- Workspace/Code Structural Graph.

A cross-domain query may compose these views, but it does not merge their truth, ACL, lifecycle, temporal semantics or ownership.

Canonical system boundaries remain: PostgreSQL — durable truth; Qdrant — derived vector retrieval; SQLite — derived/local cache; S3 — artifact bodies; NATS — transport/feed; ExecCtl — task, lease and control authority.

## 2. End-to-end memory and activation contract

The online path is one integrated flow:

1. **Ingress:** normalize the incoming cue and bind it to a trusted principal, project, namespace, requested scope, current task/dialogue and request deadline.
2. **Memory resolution:** resolve cue-to-memory candidates against canonical identity, currentness, fact-time, trust, provenance, conflict and deletion state.
3. **Graph generation:** query a coherent immutable graph generation and authority/source-cut vector. Generation-local ordinals are resolved from durable keys; a query never combines unrelated generations.
4. **Admission:** build the principal-authorized induced graph before frontier construction or planner statistics. Check seed permission, each logical EdgeKey, both endpoints, relation policy, cross-authority transition and temporal/currentness predicates.
5. **Activation:** run bounded WMA operations over the admitted graph under the current Resource Governor budget. Retain cue/source lineage, score state and EdgeKey path witnesses.
6. **Composition:** revalidate access and evidence before hydration and final disclosure. Context Composer returns ranked evidence, provenance, currentness and an honest COMPLETE/PARTIAL/DEFERRED/UNKNOWN state.
7. **Lifecycle feedback:** a separately authorized use/review/confirmation event may update durable memory lifecycle. Activation or retrieval alone is not a durable truth mutation or a durable touch.

A truncated search never reports global completeness. When budgets expire while candidates, witnesses or unseen frontier regions may still change the result, return PARTIAL/UNKNOWN. DEFERRED is valid only when a durable retry/resume has actually been scheduled and the API contract defines that state; it is not a synonym for dropped or untracked work.

## 3. Graph identity, storage and generation model

### 3.1 Durable identity and projection identity

- `VertexKey` and `EdgeKey` are durable typed identities.
- Dense vertex ordinals, CSR positions, bitmap positions and sparse-matrix coordinates are generation-local implementation coordinates.
- Every physical adjacency entry retains a reference to its logical `EdgeKey` and its typed/provenance sidecar.
- Parallel logical edges remain distinct even when they share source, destination and relation coordinates. Matrix aggregation is a compute view, never a replacement for logical edge identity or path witnesses.
- A generation owns the forward/reverse projections, key↔ordinal maps, delta state, version metadata and exact source-cut vector from which it was published.

### 3.2 Data-oriented layout

The target layout is hot/cold **Structure of Arrays (SoA)** with:

- immutable segmented CSR forward adjacency as the stable read base;
- optional reverse CSR/CSC materialized when its measured query savings amortize build, update, compaction and resident memory;
- a bounded, ordered delta overlay for additions and tombstones for deletions;
- generation-aware dirty-block tracking and local compaction;
- atomic publication of a new immutable target generation;
- reader pins and explicit generation ownership, with delayed reclamation and memory backpressure;
- adjacency-cache capacity skin with spare capacity, generation/ACL-aware invalidation and a clear separation between allocated capacity and actual membership;
- separate hot traversal fields and cold attributes, evidence and provenance payloads.

A local block compaction updates the physical projection locally. Its derived semantic effects can still be global: one bridge-edge insertion/deletion can join or split large reachable regions. The abstract equation Q(G ⊕ ΔG)=Q(G) ⊕ ΔO is only a notation until ⊕ and ΔO are defined for a particular result type; it does not prove a bounded local update exists. Every derived result therefore carries its generation/source cut and an explicit invalidation or recomputation rule.

### 3.3 Ownership-correct memory accounting

Use distinct counts:

- E0_phys: physical directed adjacency incidences/slots in the forward base (including invalid/tombstoned slots still allocated);
- E0_live: live forward incidences at the pinned generation after validity and ordered delta/tombstone resolution;
- K_edge: distinct durable logical EdgeKeys;
- E_cap: allocated forward arc-slot capacity, E_cap >= E0_phys;
- (A,T): delta addition and tombstone records;
- (I_H): physical base+delta adjacency records inspected, including rejected/tombstoned entries;
- (R_H): reached vertices under the query horizon.

For vertex segment capacity B_v, S_v = ceil(V / B_v). Per-segment offsets use (V + S_v) * b_o; a single global offsets array uses (V + 1) * b_o. These are alternative layouts and must never be counted together.

For vertex segment capacity B_v, S_v=ceil(V/B_v); local per-vertex-segment offsets use V+S_v values, while a flat CSR uses V+1. These are alternatives, not additive terms. If edge blocks have capacity B_e, S_e=ceil(E_cap/B_e) is a separate edge-block count. Directory/header/alignment allocations are charged once and must exclude offsets, key maps, arc arrays and other directory terms already counted.

A representative forward storage equation is:

```
M_forward =
  M_offsets
  + E_cap * (b_i + b_r + b_hot + b_valid + b_align)
  + K_edge * b_key
  + M_EdgeKey_to_arc
  + V * b_vk
  + M_VertexKey_to_ordinal
  + M_vertex_hot + M_cold_sidecar_refs + M_directories
```

The EdgeKey payload is stored once when the sidecar representation is used; per-arc entries contain references. If full key bytes are stored inline per arc, the key-table term for those entries is removed. The VertexKey lookup either references a separate canonical key array or contains the keys itself, never both. A hash/fingerprint field in an open-addressed map is fixed-width fingerprint/control data, not a second full VertexKey payload. Every delta-created EdgeKey value has one authoritative owner (canonical EdgeKey table or delta-owned key table); per-arc and reverse entries are generation-safe references only. E0_phys, E0_live, K_edge and E_cap are different cardinalities and must not be interchanged.

Reserved slots are already included in E_cap; do not add the same capacity slack twice. Per-slot alignment is included only when padding is physically allocated per slot; otherwise charge block/array boundary padding separately. A and T count retained physical delta records, including superseded history only when retained by the selected overlay policy. Delta payload is approximately:

```
M_delta =
  A * (2*b_i + b_r + b_hot + b_seq + b_op)
  + T * (b_r + b_seq + b_op [+ 2*b_i when endpoint lookup needs them])
  + M_delta_indexes + M_delta_offsets + M_delta_slack
  + M_delta_vertex_records
```

New-vertex additions carry their own VertexKey and attribute records in M_delta_vertex_records. New EdgeKey values are charged exactly once in their owning key table; b_r in each delta/arc is only a reference. If one EdgeKey maps to multiple projections, a tombstone must identify the projection/ArcRef or explicitly define delete-all-projections semantics. A reverse view that references forward arc positions costs its own offsets plus predecessor ordinals, forward-arc references and directory/index metadata; its E_rev_live equals E0_live only for a complete one-to-one mirror, and may differ for filtered/materialized views. E_rev_cap is allocated reverse capacity and is >= E_rev_live. A reverse ArcRef must include generation identity plus segment/slot or stable indirection; it cannot be a bare reusable dense ordinal after compaction.

For an adjacency cache with C_req actual live/resident entries (not a capacity that already includes spare slots), spare fraction sigma and hash load factor alpha, slot capacity is C_alloc = ceil((1 + sigma) * C_req / alpha), for 0<alpha<=1 and sigma>=0. The cache total includes slots/control/reference/age metadata, copied payload bytes, directories and pin/eviction metadata. For pointer-only entries, the immutable-CSR reference is charged once in the slot's reference field; do not count the same pointer again as payload. Lazy copied payload uses the actual materialized count C_payload_live<=C_req; preallocated payload capacity uses C_alloc.

Delta, reverse-index, cache, query-state, lineage, witness, pinned-generation, compaction and device memory are separate terms. A useful lineage term is:

```
M_lineage = N_state * (b_score + b_lineage_key + b_parent_ref + b_hop + b_control)
N_state <= sum_s R_<=H,s  // unique reached vertices per source through H, not persistent hop layers
```

Let A_active be the union of allocation IDs reachable from active generations and A_retired the union reachable from all pinned retired generations. M_pinned_retired = bytes(A_retired minus A_active); pages shared by multiple retired generations count once. Compaction scratch and old/new dirty blocks are included during their actual overlap interval; count each physical allocation once. Incremental build bytes are A_new minus A_old. For post-publication accounting, count A_new plus old-only pinned pages A_old minus A_new; do not add the full A_new bytes on top of A_old when COW pages are shared.

For one query, state includes frontier, visited marks/bitmap, scores, parents, lineage maps, Top-K membership, witness handles and per-thread queues/reductions. For Q concurrent requests, independent state sums across requests; shared generation pages, fixed pools and cache entries are counted once, with live query occupancy charged separately. Per-lineage/hop-layer state must not be hidden inside a one-score-per-vertex estimate. Persistent parent/witness records remain immutable/versioned while any result can reference them.

Host staging for H2D/D2H, pinned pages and NUMA replicas are host memory. VRAM separately includes device generation caches, query frontiers/lineage, kernel workspace, outputs, async buffers, device allocator/runtime overhead and fragmentation:

```text
M_device = M_generation_cache + M_device_generation_metadata + M_device_keys_offsets_weights_reverse
         + M_query_frontier_lineage_parent_topk_witness + M_kernel_workspace
         + M_outputs + M_stream_event_async_buffers + M_device_runtime + M_device_fragmentation
M_host_peak = max(M_pre_publish_highwater, M_post_publish_highwater, M_no_compaction_peak)
```

The host allocation-set envelope counts all Amai service/process memory and the selected OS accounting boundary; do not add both a generation total and its individual arrays, or count shared pages twice. The planning sum of Graph Core, other services and OS headroom is a forecast envelope, not the observed cgroup charge. For live enforcement/measurement, use cgroup-v2 memory.current and memory.peak at the complete Amai parent service tree (or non-overlapping leaf groups where services are outside that tree), with memory.stat/events/PSI for diagnosis. Process RSS/PSS is attribution data, not an additive charge on top of the same cgroup total. Do not add OS reserve to observed cgroup consumption; it is headroom relative to memory.max. The allocation-set host forecast plus `M_other_Amai_services_processes` and an OS headroom reserve is a planning envelope only, not a substitute for the observed cgroup charge. The detailed ownership-correct equation set is §4.3.9 of the workbench synthesis; H2's line-by-line review of that exact revised byte model is tracked under its existing performance task.

## 4. Graph-native mathematical operators

### 4.1 Traversal and frontier representation

For level-synchronous Push BFS, let S be unique admitted seeds, R_H reached vertices through horizon H, and X_H physical adjacency records actually inspected, including rejected records. With each reached vertex expanded once and bounded membership/filter cost:

```text
T_PushBFS = O(S + R_H + X_H)
```

The bound does not apply to per-source lineage propagation merely by using the union graph. With source-specific states, the work is proportional to the sum of reached/expanded states for each retained lineage.

For Pull, add candidate-destination visits P_H and inspected incoming records X_pull:

```text
T_hybrid = O(S + R_H + X_push + P_H + X_pull)
```

The expected early-hit estimate depends on authorized in-degree, frontier probability and adjacency order; it is a workload estimator, not a universal law.

Sparse frontier payload is approximately n * b_i bytes; bitmap payload is ceil(V / 8) bytes. Payload equality occurs near n / V = 1 / (8 * b_i). This is only a storage comparison: zeroing, setting, scanning, extracting, converting, cache effects and worker-private marks determine the actual crossover.

Push/Pull first-hit is mathematically safe for Boolean OR/exists reachability. Weighted MAX, SUM, distinct-source support and all/canonical-witness modes must examine all contributors or stop only after a sound operator-specific upper-bound proof.

### 4.2 WMA weighted activation and support

For relation r, define an admitted attenuation a(e) = g_r(e) * lambda_r in [0,1]. Best-path activation is:

```text
b_(h+1,s)(v) = max over admitted e=(u,v) of b_h,s(u) * a(e)
```

Initialize b_(0,s) with that source lineage's admitted seed score at its seed VertexKey and zero/unreachable elsewhere. Use synchronous old/next layers for at-most-H activation so one round advances by no more than one edge; in-place relaxation does not prove a hop bound. Exact-H uses only that layer, while at-most-H carries forward the prior best. A zero/rejected edge contributes no positive-strength path.

For positive values, max-product maps to max-plus through logarithms. Zero is an unreachable/negative-infinity state. Exact-hop and at-most-hop semantics are distinct: at-most-H uses a synchronous old/next recurrence so one round advances by at most one edge, or takes the maximum over exact-hop layers 0..H. In-place relaxation can traverse multiple edges in one round and does not prove a hop bound. Without a finite hop horizon, unit-weight cycles require a canonical simple-witness policy and deterministic tie ordering.

Two WMA dimensions remain separate:

- **best valid path strength:** maximum admitted path product to a candidate;
- **distinct-source support:** one maximum contribution q_s(v) per canonical source/provenance lineage, then a bounded aggregation such as:
  ```text
  support(v) = min(S_cap, sum over distinct s of phi(q_s(v)))
  ```

A scalar max over all seeds collapses source identity and therefore cannot produce distinct-source support. For support, retain one q_s(v) per canonical SourceLineageKey; with separate exact-hop states, state count can reach O(H*L*V), and parent/witness history can retain the same order even when score arrays roll. L_max is a hard cap on distinct canonical source lineages per vertex per query/source-cut; exhaustion sets support_incomplete and returns PARTIAL/UNKNOWN (or invokes explicitly budgeted exact refinement).

Support counts distinct lineages, not paths; reconvergent paths and cycles must not count one lineage repeatedly. It is not a probability and does not imply statistical independence. With one best score per (vertex, source-lineage) across hops, rolling score state is O(L * R_H). If every (vertex, hop, source-lineage) layer persists, score state is O(H * L * V) in the dense worst case; immutable parent/witness history can also approach O(HLV) even when score arrays roll. The per-vertex, per-query lineage cap L_max is hard: exhaustion sets support_incomplete and returns PARTIAL/UNKNOWN instead of silently dropping a source.

A Top-K heap over C admitted candidates costs O(C log K) selection work and O(K) heap state, but lineage membership and witness storage are additional. Preserve parent references rather than copying whole paths on every relaxation. Completion requires accounting for all potentially competitive candidates and unseen frontier regions.

### 4.3 Adaptive Quantized Log-Cost (AQLC)

AQLC is a bounded integer min-plus candidate for selected WMA workloads with reusable positive weights. With quantum delta, nearest-rounding each edge log-cost and one seed term gives a per-path log-cost bound B = (H + 1) * delta / 2, provided logarithm-evaluation error is bounded separately. If each logarithm has absolute error at most eta_ln, use B_total = (H + 1) * (delta / 2 + eta_ln).

The minimum over the same finite, fully admitted path set inherits this interval. This bounds score error; it does not guarantee that two close true paths retain their order. For a requested central-estimate relative error epsilon, delta <= 2*ln(1+epsilon)/(H+1); for an interval-endpoint ratio <= 1+epsilon, use the stricter delta <= ln(1+epsilon)/(H+1), before adding the logarithm-evaluation error term. Exact Top-K retains every candidate and unseen frontier region whose interval can cross the K boundary and refines ambiguous paths against the scalar reference. AQLC's integer range requires a positive minimum edge multiplier a_min, bounded H, checked arithmetic and a reserved INF value. H2's cost analysis shows the conversion, parent-state, ambiguity-refinement and memory-bandwidth costs can outweigh integer arithmetic savings; it remains a separately measured operator choice rather than the default WMA route.

## 5. Adaptive Graph Operator Planner (AGOP)

AGOP is Amai's operator-aware execution planner. A candidate execution plan is the typed tuple:

```text
p = (view, direction, frontier_repr, kernel, device, witness_mode, merge_mode)
```

The operation algebra is fixed before plan generation: Boolean reachability, min-plus, max-product/max-plus, plus-times, or per-lineage support. For principal p, scope s, ACL epoch a, graph generation g and source cut sigma, the planner receives only:

```text
V_p = {v | scope/read allowed(p,s,v,a) and current(v,g,sigma)}
E_p = {e | edge-traverse allowed(p,e,a)
          and src(e), dst(e) are both in V_p
          and transition allowed(p,src-scope,dst-scope,relation(e),a)
          and current(e,g,sigma)}
S_p = {seed in requested seeds | seed in V_p and seed-use allowed(p,seed,a)}
G_p = (V_p, E_p)
```

Apply admission to every logical EdgeKey before matrix-coordinate aggregation. Planner-visible degrees, frontiers, cache features and scores are derived from G_p; hidden-only topology cannot alter caller-visible results or telemetry. The planner sequence is:

1. **Semantic eligibility:** verify authorized (G_p=(V_p,E_p)), operation algebra, generation/source cut, EdgeKey/provenance preservation, witness and Top-K completeness, deterministic merge and currentness revalidation.
2. **Resource feasibility:** reserve host CPU/RAM/I/O and optional per-device GPU compute/VRAM/host-staging budgets against the current Governor envelope and request deadline.
3. **Cost selection:** among feasible plans, minimize conservative end-to-end cost, not just kernel time.

For a CPU plan:

```text
T_CPU = Q_CPU + T_scan/filter + T_reduce + T_witness + T_schedule + T_contention
```

For a GPU plan, the stages are:

```text
T_GPU_stages = Q_GPU + T_pack + T_H2D + T_launch + T_kernel + T_D2H + T_sync + T_merge
```

This sum applies only when the terms are non-overlapping elapsed intervals. With asynchronous transfer/kernel overlap, compute actual end-to-end latency as the critical path of the stage DAG; do not add overlapping intervals twice. Cold and warm generation-cache residency are separate workload modes.

For an overlapped split of independent partitions:

```text
T_HYBRID = max(T_CPU_partition, T_GPU_partition)
         + T_merge + T_sync + T_transfer_unhidden
```

Dependent phases are added serially rather than hidden inside max(). Queue delay, rejected-edge scans, bytes moved, launch/transfer, cache misses, result merge and witness creation are included. Device kernels do not gain authority over seeds, graph identities or source cuts.

Each candidate has conservative latency bounds [L_p, U_p] and peak reservations. Switch only when:

```text
U_new + C_switch + HysteresisMargin < L_current
```

or the current plan becomes infeasible because of a resource/health limit. Per-operation/per-hardware coefficients come from measured Amai workloads and robust rolling statistics. Start with an interpretable piecewise cost model; any learned compact evaluator must beat it on held-out Amai graphs and preserve the same semantics.

## 6. CPU-only and GPU-capable execution

- CPU is always present and is the complete correctness path for all supported Graph Core/WMA operations.
- GPU is discovered at runtime by stable device identity and operation capability. It is an optional acceleration path, not a platform requirement.
- CPU SIMD and CPU parallel work-stealing are available independently of GPU.
- GPU work is admitted only when residency, VRAM, queue, transfer, deadline and Governor budgets fit. Reuse pinned immutable generation segments and transfer only required segments.
- CPU and GPU share the same typed identities, authorized graph, source cut, EdgeKey witnesses, currentness checks and completion rules.
- Device loss/allocation failure has a typed cancellation/retry result. CPU continuation is selected only when CPU headroom and deadline permit; otherwise queue/defer and return a truthful status. An overloaded GPU is not automatically spilled onto an already saturated CPU.

## 7. Whole-Amai adaptive resource envelope

Resource adaptation applies to **all Amai processes and service containers**, not only Graph Core. A parent Amai budget is divided among PostgreSQL, Qdrant, NATS/event delivery, object storage, MCP/application workers, Graph Core/WMA, embeddings and maintenance. Child budgets and internal pools consume the same parent envelope; they cannot independently spend the full host headroom.

The Governor observes host and per-cgroup CPU/memory/I/O pressure, cgroup usage/throttling/reclaim, queue age, arrivals/service rates, pool contention, request deadlines and device-specific GPU utilization/VRAM/health. It distinguishes known Amai usage from external or unattributed load; unknown external use reduces the safe admission estimate rather than being assigned to Amai.

As external pressure rises, Amai reduces its own admitted concurrency, worker count, batch size, graph frontier/hop/witness budget, compaction and background work. The priority order preserves bounded ingress, recall, WMA and recovery first, while allowing even interactive work to shrink under critical pressure with PARTIAL/DEFERRED outcomes. Disposable derived caches are reduced before reader-pinned generation memory. GPU contention reduces Amai's own device queue and reservations. CPU fallback is used only when CPU headroom exists.

The control loop uses fast protective decreases, gradual recovery, hysteresis/cooldown, fair queue aging and pre-allocation reservations. For every resource class r, the child reservations must satisfy sum_j B_Amai(j,r,t) <= B_Amai(r,t) <= H_r(t), where H_r(t) is safe host headroom after disjoint external usage, OS reserve and safety margin. If attribution is incomplete, the controller uses the more conservative host/cgroup headroom and pressure signals. Live memory enforcement observes cgroup-v2 memory.current and memory.peak at the complete Amai parent service tree (or non-overlapping service leaves where no parent exists), with memory.stat/events/PSI for diagnosis. Process RSS/PSS is attribution only, not an additive measure. OS reserve is headroom relative to memory.max, not part of observed usage. On Linux cgroup v2, applicable controls include `cpu.weight`/`cpu.max`, `memory.high`/`memory.max` and `io.weight`/`io.max`; application-level admission and service pools must agree with those limits. GPU compute/VRAM reservations are maintained by the device scheduler and runtime provider per device UUID.

**Observed host/runtime snapshot (2026-11-13):** the workbench resource baseline records the Governor policy as `degraded / observe_only` with CPU/RAM budgets `null`; the confirmed Maintenance service cap is 3 CPU cores / 22 GiB. The RTX 4070 Ti SUPER is one observed host device, not an Amai hardware requirement; CUDA embedding provider availability was not established in that snapshot. The target behavior is adaptive, while measured enforcement is reported only when the live policy and resource controls prove it.

## 8. Scientific methods: typed consumers of the same memory graph

Graph-native operations belong in Graph Core. Higher-level scientific methods use versioned, admitted cuts:

| Method | Target role in Amai | Output boundary |
|---|---|---|
| Markov / CTMC / hazard | descriptive cohort transitions, hazard/retention-risk estimates and revalidation scheduling once event-time/risk-set inputs qualify | advisory explanation; canonical lifecycle changes still follow explicit policy events |
| Regression / GLM / survival models | explanatory and predictive estimates for usefulness, decay and observed outcomes | estimates with coefficients, provenance, calibration and uncertainty; no fact promotion |
| Poisson / Negative-Binomial / point processes | arrival/count and queue/capacity forecasts | forecast aids planning; Resource Governor enforces from measured load and current headroom |
| KAN | candidate nonlinear predictor or context-pack utility explanation | versioned predictor output, not canonical score/truth |
| SAT / #SAT / WMC | constraint checking, feasibility and model/count verification | bounded verification result with input snapshot and proof/unknown status |
| MaxSAT / CP-SAT | constrained choice among already admitted candidates and plans | optimization proposal; it cannot admit a denied candidate or mutate canonical truth |

Every scientific result records method/model version, source generation/cut, scope, provenance, uncertainty and resource cost. These consumers share the same Amai resource envelope and queue policy as Graph Core/WMA. The statuses already recorded in `AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md` remain authoritative for each model's existing materialized/advisory/research stage.

## 9. Measurement and acceptance contract

Performance is measured end-to-end across ingress, admission, seed resolution, graph traversal, WMA, evidence/currentness validation, ranking, witness materialization, context composition and dispatch. The applicable targets and their status are owned by `~/amai-workbench/architecture-renewal/01_TARGET_REQUIREMENTS.md`; the reproducible workload families, CPU-only/GPU/pressure/full-stack scenario matrix, counters, statistical rules and staged execution gates are specified in `architecture-renewal/12_AGOP_REPRODUCIBLE_BENCHMARK_PROTOCOL_2026-11-13.md`. The protocol is measurement preparation only and has not been executed; it does not approve or create numerical SLOs.

### 9.1 Target applicability crosswalk — mandatory design input

The following distinctions must be carried into every Graph Core/WMA cost model, algorithm comparison and performance plan. The pinned `01_TARGET_REQUIREMENTS.md` remains the source for its wider requirements and current status; this table is a routing crosswalk, not a second target registry.

| Contour | Current project value | Status and interpretation |
|---|---:|---|
| Graph selection CPU | approximately 100 ms CPU, excluding model generation | **PROPOSED / NOT APPROVED / NOT MEASURED**. CPU time for the defined graph-selection cohort; not user-visible wall time and not a per-stage allocation. |
| Graph-selection latency | P95 ≤ 250 ms | **PROPOSED / NOT APPROVED / NOT MEASURED**. Keep the cohort and start/end clock explicit; do not infer that the CPU-only 100 ms figure is the same statistic. |
| Graph/WMA cold start | P95 ≤ 500 ms | **PROPOSED / NOT APPROVED / NOT MEASURED**. A separate cold-start cohort; do not merge it silently into the warm graph-selection P95. |
| Online associative WMA bounds | up to 3 hops, 256 candidate nodes and 512 traversed edges per turn; 32 retained/staged items, 8,192 serialized memory tokens and 16 MiB hydrated payload per dialogue | **DESIGN / RESOURCE PROPOSALS, NOT MEASURED OR PROVEN ENFORCEMENT**; source: `docs/AMAI_GLOBAL_MEMORY_ROADMAP.md` §4A. Per-turn traversal and per-dialogue working-set ceilings are different budgets. The process-wide admission cap and the scope of the historical 8 MiB RSS reservation remain unresolved; never infer a safe aggregate process cap from the per-dialogue values. |
| Vector retrieval | canonical profile in `config/amai_vector_retrieval_targets.toml` | Separate **APPROVED PROJECT FLOOR / NOT YET PROVEN** contour. It measures the vector-retrieval request, not whole Graph Core/WMA activation or final context delivery. Do not copy its p95 into Graph/WMA or context-completion SLOs. |
| Whole WMA/context delivery | full scheduled-arrival-to-completed-response path | Measure separately; include cue normalization, seed retrieval, identity/scope/ACL admission, authorized graph construction/expansion, temporal/evidence checks, WMA, ranking/fusion, witness and provenance materialization, context composition, final disclosure check, dispatch and any required sink acknowledgement. |

**Cost-model rule.** A candidate execution plan must be evaluated against the remaining request deadline and its applicable contour, not only kernel time. Account for queue wait, storage/page/cache misses, authorization/admission, actual physical adjacency scans, data transfer, CPU/GPU scheduling, witness creation, merge, composition and final dispatch. For overlapping phases use the critical path of the stage DAG; do not sum overlapped intervals twice. CPU-only is the complete baseline; GPU is a separate capability contour. No unapproved per-stage millisecond allocation, push/pull threshold, CPU/GPU crossover or global resource quota may be invented: derive coefficients from representative Amai measurements and hold-out validation, then record the owner/architect disposition and exact workload manifest. If a deadline/budget is exhausted before completeness is proven, return the truthful PARTIAL/UNKNOWN/DEFERRED state without relaxing ACL, provenance, evidence or quality constraints.

**Measurement rule.** Every reported performance result identifies the target contour/status, scheduled-arrival and completion clocks, included/excluded stages, cold/warm/cache/model state, principal/scope and graph/source cut, data/query manifest, hardware/runtime/toolchain, concurrency/offered load, sample count, percentiles and confidence interval. Report p50/p95/p99/p99.9/max and offered/admitted/achieved throughput; retain queue-age, timeout/cancel/retry and resource metrics. Quality and security invariants are acceptance constraints in the same run, not post-hoc compensations for speed. ANN exact recall, semantic relevance, graph correctness and context usefulness remain separate quality dimensions.

Required workload matrix:

- CPU-only baseline;
- GPU available with cold and warm generation residency;
- GPU contended by external processes;
- external CPU pressure;
- external memory pressure and reclaim;
- external I/O pressure;
- device loss/reset and conservative recovery;
- concurrent dialogues and mixed interactive/background service load.

Capture p50/p95/p99/p99.9/max with sample count and confidence intervals, offered/achieved throughput, timeouts/errors, queue age, graph-shape counters, physical records read, tombstone membership lookups/hash probes, rejected/admitted edges, lineage/witness counts, bytes allocated/transferred, cgroup memory.current/peak and memory.stat/events/PSI, per-process RSS/PSS for attribution, VRAM/device allocator usage, CPU/GPU utilization, I/O and cache residency. Preserve dataset, query, graph generation, compiler, dependency, device/driver, warm-up, concurrency and policy settings with every run.

All thresholds and crossovers are workload/hardware-specific. Paper speedups and asymptotic complexity are design inputs, not Amai performance claims. The exact isolated Amai workload runner and resource profile must produce reproducible CPU-only/GPU/pressure evidence before numeric planner thresholds are fixed.

## 10. Safe evolution and compatibility

- Durable VertexKey/EdgeKey and canonical Memory Core schemas are separate from dense ordinals, matrix coordinates and device-local handles.
- Graph storage and backend buffers are versioned derived representations. A new representation version must support rebuild from canonical truth, source-cut verification, mixed-reader/writer compatibility, rollback/forward-fix and safe reclamation.
- Amai-owned semiring/sparse-algebra, SIMD and GPU kernels expose the same typed operator contract. No third-party graph/sparse library is linked, embedded, called by, packaged with or used as an Amai product backend. Under AR-0094-GRAPH, a pinned third-party implementation may be built/run only as an isolated external comparator in a separately authorized benchmark contour. Backend-local indices never become persisted graph identities.
- Changes to generation publication, cache keys, ACL admission, path witnesses, WMA lifecycle or Governor budgets require exact-hash pre/post audits and the matching property, fault, replay and performance matrix.

## 11. Selected external research

The architect's bounded 2025–2026 review transfers principles rather than external runtime stacks or paper thresholds:

- **AutoMI**, ACM SIGMOD Record 55(1), 2026, DOI: [10.1145/3810900.3810904](https://doi.org/10.1145/3810900.3810904) — per-source bit masks make multi-source SIMD updates correct; this is directly relevant to multiple WMA cues and distinct lineage state.
- **CGA**, IEEE TPDS, DOI: [10.1109/TPDS.2025.3624289](https://doi.org/10.1109/TPDS.2025.3624289) — workload-aware CPU/GPU kernel choice; its thresholds require Amai calibration.
- **C²Graph**, ICDE 2026, DOI: [10.1109/ICDE65706.2026.00225](https://doi.org/10.1109/ICDE65706.2026.00225) — CPU/GPU collaboration for weighted traversal; topology/weight-pruning transfer is restricted by Amai's path-witness and provenance requirements.
- **CGCGraph**, DOI: [10.1145/3744904](https://doi.org/10.1145/3744904) — multi-version graph processing and reuse of unchanged snapshot data.
- **HoloGraph**, ICS 2026, DOI: [10.1145/3797905.3807860](https://doi.org/10.1145/3797905.3807860) — CPU control/sparse work with GPU dense bulk operations and compact descriptors.
- **POEGA**, [USENIX OSDI 2026](https://www.usenix.org/conference/osdi26/technical-sessions) — proxy-graph filtering, multi-snapshot GPU kernels and adaptive state compaction for evolving graphs. Its approximate stage guides out-of-memory refinement; any analogous Amai preselection must be followed by exact evidence/path refinement before a recall result is COMPLETE.
- **Strata**, [USENIX OSDI 2026](https://www.usenix.org/conference/osdi26/technical-sessions) — hierarchical GPU/host/SSD context caching and cache-aware scheduling. Transfer: include cache-fill latency and residency in AGOP's end-to-end cost and coalesce concurrent misses where semantics and scope allow.
- **vBOIDs**, [USENIX OSDI 2026](https://www.usenix.org/conference/osdi26/technical-sessions) — coarse-grained scheduling groups and two-level balancing for dynamic container workloads. Transfer: adjust Amai service/resource groups hierarchically with hysteresis rather than thrashing per-thread allocations.
- **GAAF**, ACM ICS 2026, DOI: [10.1145/3797905.3807855](https://doi.org/10.1145/3797905.3807855), and **DYLAN**, arXiv:2611.12539 (2026 preprint accepted at SIGMOD 2027) — filtered vector/label-search designs relevant to the adjunct retrieval contour, not canonical Graph Core identity or admission.

Official systems references: Linux [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html), Linux [PSI](https://docs.kernel.org/accounting/psi.html). SuiteSparse:GraphBLAS documentation remains a research source for semiring/mask semantics; under AR-0094-GRAPH, an exact pinned GraphBLAS/SuiteSparse build may additionally serve as an isolated benchmark comparator for a suitable sparse-algebra workload after separate execution authorization. Its library, C API, binary or runtime must never become an Amai product dependency/backend. Detailed citations and applicability adjudications remain in the workbench research synthesis.


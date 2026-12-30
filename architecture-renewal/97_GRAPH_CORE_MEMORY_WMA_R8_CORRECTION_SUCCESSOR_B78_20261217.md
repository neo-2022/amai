# Graph Core / Memory-WMA R8 — additive correction successor B78

> B78 is an additive Stage-A correction over B77. It incorporates H1's exact-delivered-text security/privacy clarifications A–F: admission-accounting versus physical occupancy, full identity binding for R terminal decisions, current-policy revision fencing for conditional Q promotion, durable cleanup obligation and R reservation before effect dispatch, sink-enforced component-bound cleanup fencing, and singleton-safe observability fallback. B77/B76/B75/B74/B73 and canonical R8/R7/R6/R5 remain immutable. No new public state/schema/API, dependency, numeric threshold, owner policy or implementation primitive is selected.

**Date:** 2026-12-17  
**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (same H0/Orin owner; remains IN_PROGRESS)  
**Predecessor:** B77 SHA-256 031faaa0ff80e4b45028471c9ad9b5af03bee7d8e54eb98ffdf0cbbbfb59332f (206 LF / 33,577 bytes / 33,553 code points / final LF absent)  
**Supersedes for review:** B77 as an additive proposal only. B77/B76 and every prior artifact remain byte-for-byte immutable. This does not replace canonical R8, R7, R6, R5, DOD R2, typed Graph R8, Report R3 or Crosswalk R2.

## 1. Purpose and exact source lineage

B78 carries forward B77's response to H3's B75 conservation findings and adds H1's exact-text B77 security/privacy corrections. It retains all B77/B76 wording except for the explicit clarifications below. An unknown authority, missing receipt, incomplete sink inventory, unavailable durable-obligation store or unselected owner policy remains UNKNOWN and does not create admission credit, read permission, physical-free proof or implementation authority.

| Source | Exact fingerprint | Use and evidence boundary |
|---|---|---|
| R5 86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md | SHA-256 3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a; 4,060 lines / 383,215 bytes | Parent architecture; includes O38 observer/noninterference boundary. |
| R6 87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | SHA-256 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40; 709 lines / 63,986 bytes | OperationBindingV1 and existing R6/GTEA principal/scope/evidence read-authorization authority. |
| R7 88_GRAPH_CORE_MEMORY_WMA_CORRECTIVE_SUCCESSOR_R7_DRAFT_20261125.md | SHA-256 b26a559b17e065a63a381458fabe15bfdd4c1c674fb3b51724ed0c4cafd07d8f; 659 lines / 59,394 bytes | OwnerDispositionV1 and CapacityAllocationStateV1 terminal receipt/conservation contracts. |
| Canonical R8 89_GRAPH_CORE_MEMORY_WMA_RESOURCE_ATTRIBUTION_SUCCESSOR_R8_DRAFT_20261216.md | SHA-256 9ca9a7dc60a4dabad77abd070e104a78fbf585f25dcc6c8579fe3fe734ea7b6b; 345 lines / 33,945 bytes | Immutable resource-attribution parent; global R reuse and owner mapping remain unselected. |
| B71B 90_GRAPH_CORE_MEMORY_WMA_R8_FORMAL_CORRECTION_DELTA_20261216.md | SHA-256 b71b9db72e2fdd28cf340d25b48e50d22d8c7fc0b96c546d05f658e9f3bd0062; 229 lines / 36,924 bytes | Earlier exact-text correction lineage; unchanged. |
| B73 92_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B73_20261216.md | SHA-256 97b88664072ff17cb7d3751ca0ff4c862d04809e5ae7149426a1187bfc20c700; 243 LF / 32,633 bytes | Immutable technical successor. |
| B74 93_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B74_20261216.md | SHA-256 73113341bc394dc649035b9032b1c0c5276f66fcce2940ac8cfc36fb1eca4511; 244 LF / 32,912 bytes | Immutable editorial successor; fixes only the §12 review-target reference. |
| B75 94_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B75_20261216.md | SHA-256 370ae234ab6f53a0b5ab33fbf913229939c2ce653d098a2c0012979053a69a6e; 283 LF / 46,029 bytes | Immutable H3-corrected design predecessor; exact source was transferred as two contiguous UTF-8 parts and reviewed by H3. |
| B76 95_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B76_20261216.md | SHA-256 46533fc9fadbae6e6d35d1e4b13312a09b218940e7993410fcf7b7b2bad6ee33; 308 LF / 53,793 bytes | Immutable SRE-clarified predecessor; phase-bound UNKNOWN, cleanup responsibility, mixed A/B/C and retention measurement obligations. |
| B77 96_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B77_20261217.md | SHA-256 031faaa0ff80e4b45028471c9ad9b5af03bee7d8e54eb98ffdf0cbbbfb59332f; 206 LF / 33,577 bytes / 33,553 code points / final LF absent | Immutable H0 successor containing H3 B75 formal corrections and H1 B76 retention/privacy input; H1 later reviewed exact delivered B77 payload and required A–F clarifications. |

The Crosswalk R2 D2 lines 201–386 remain blocked/quarantined and were not opened. No new source or interpretation is inferred from that material.

### 1.1 Review inputs and provenance

- H3 integrated B75 manual Stage-A review: message 88e1effb-5675-4368-aea0-894e0ca3fdce; disposition ACCEPT-WITH-CORRECTIONS. H3 independently checked both transferred payload hashes and the reconstructed full B75 SHA/length/LF totals. This is manual supplied-text reasoning only: no solver, Lean, model checker, tests, source audit, implementation review or runtime action was performed.
- H3 B75 corrections accepted by H0 as design requirements: C1 terminally settled but not globally reusable amount is missing from the current partition; C2 the global R reusable-credit decision lacks an explicit authority/evidence mapping; P2 add a conditional Q E/V pre-LIVE promotion negative control where existing owner policy requires it.
- H1 B76 retention/observability/privacy advisory: message cc1dd0d8-8412-48d3-855d-e4214243a070. It was mailbox-only, based on H0's summary plus public primary guidance; H1 did not read B76 bytes or independently verify its hash. It is not an exact-file audit, TaskCtl child result, security sign-off or implementation approval.
- H1's earlier B76 security/privacy critique: message 8cc04492-894c-4ad8-909d-6c6080074810; supplied-text advisory only, not a file/hash audit. Its R/F2/Q separation, phase-bound receipt identity, O32 and O38 challenges remain inputs.
- H2 B73 incremental SRE/concurrency advisory: message 10a1bfdf-e99e-4fe9-9fc0-cfebf2d80003; summary-derived only. B76 incorporated its five clarifications. H2's B76 exact-text SRE review request d3f7b1d4-40d7-485c-a987-ec5440a1e0c1 is delivered but its result was still pending at B77 authoring; no H2 B76 sign-off is claimed here.
- No helper review is represented as source-level implementation verification. All H1/H2/H3 inputs are distinct from TaskCtl finish/review, owner policy, formal proof and Gate acceptance.

## 2. Normative correction 1 — complete admission conservation for terminal non-reusable amounts

B75/B76 correctly partition the original amount into (a) held subamounts and (b) exact subamounts explicitly authorized as global R reusable admission credit. The current equation is incomplete if an existing R owner can reach a terminally settled disposition in which physical free and all required owner settlement are known, but global reusable admission credit is affirmatively not authorized. Such a subamount is neither pending refund nor unknown, and it must not be relabelled as either merely to make the accounting sum close.

### 2.1 Extended internal accounting partition

Let A_total be the immutable original amount for one exact parent allocation, allocation incarnation, physical component/subamount and owner-defined unit. The internal held amount is now partitioned as:

`A_held = A_live + A_pre_reserved + A_freed_pending_refund + A_outcome_unknown + A_terminal_settled_nonreusable`

`A_total = A_held + A_R_reusable_authorized`

`R_unavailable = R_live_occupancy + R_pre_reserved_not_resident + R_freed_pending_refund + R_outcome_unknown + R_terminal_settled_nonreusable`

The new term A_terminal_settled_nonreusable is an internal accounting partition only. It means the exact affected amount has authoritative terminal physical-free and required settlement evidence, while the existing R owner has not granted global reusable admission credit and has affirmatively classified the amount as non-reusable under its existing authority/policy. It is not a public lifecycle state, a new R ticket status, a new receipt schema, a timeout bucket or a generic boolean.

This partition is disjoint from the other four held terms. A subamount cannot simultaneously be live, reserved, pending-refund, unknown and terminal-settled-nonreusable. It remains in R_unavailable for admission accounting because no global reusable credit has been authorized, even though its physical occupancy/resident bytes are zero. Do not misrepresent it as resident memory.

Entry into A_terminal_settled_nonreusable requires positive evidence that (1) the exact R-measured physical free has been proved for the same operation/incarnation/component/amount; (2) all required OwnerDisposition and parent-capacity settlement decisions are terminal under their existing authorities; and (3) the existing R admission authority has affirmatively classified the exact amount as not globally reusable. The absence of a reusable-credit receipt is not by itself proof of terminal non-reuse; absent an authoritative positive disposition, the amount remains in the appropriate pending or UNKNOWN partition.

An A_terminal_settled_nonreusable amount cannot be released by TTL, queue pressure, age, F2 head observation, Q projection, local cleanup-record closure or an unrelated sibling receipt. A later owner-authorized change may move it to A_R_reusable_authorized only through the existing R authority's exact, monotonic decision for the same identity and amount; do not infer a future entitlement or invent a new API.

All terms use one immutable owner-defined physical component and unit/quantum. Parent residual, global R reusable admission, Q liability and resident-byte observations remain separate domains and are never summed as one budget. If the owner model proves terminal non-reuse impossible, that must be established by the existing R authority contract; B77 does not assume it away.

### 2.2 O32 conservation branch

Extend existing O32 mixed-component/partial-release case (B76 #14), without adding a new oracle ID, with a fourth subamount D: physical free and required OwnerDisposition/CapacityAllocation settlement are terminally confirmed, but the existing R authority affirmatively denies global reusable credit. Across crash/replay, assert D appears exactly once in A_terminal_settled_nonreusable; it contributes to R_unavailable; resident bytes and R_phys are zero; it cannot be admitted as new capacity. A/B/C retain their own prior semantics. Duplicate or reordered D receipts are idempotent and no D evidence can settle A/B/C. Recompute the complete conservation equation at every crash/replay cut.

Negative controls: (a) missing R reusable-credit receipt alone is not a positive terminal no-reuse decision; keep the exact amount pending/UNKNOWN; (b) physical free alone cannot enter either A_R_reusable_authorized or A_terminal_settled_nonreusable; (c) CapacityAllocation RELEASED alone cannot authorize global R reuse; (d) a terminal non-reuse decision cannot be reused for another component/incarnation/amount/unit.

## 3. Normative correction 2 — map global R reusable-credit authority explicitly

B76 preserves parent-local CapacityAllocation residual and global R reusable admission as distinct authorities, but it does not identify an existing evidence mapping for the affirmative global R reusable-credit decision. B77 makes that missing mapping explicit rather than inferring it from one of the other receipt classes.

| Decision/evidence class | Existing authority required | Exact identity binding | Non-substitution rule | Current evidence status |
|---|---|---|---|---|
| Graph physical free at R-measured boundary | Existing owner of the actual allocator/pool/resource boundary measured by R | Exact operation/phase, allocation ID/incarnation, R ticket, physical component/subamount, amount, unit/quantum and proof of unreachability plus guard drain | Does not prove OwnerDisposition settlement, parent residual, Q release or global reusable credit | Exact issuer/receipt UNKNOWN |
| Owner charge settlement | Existing R7 OwnerDispositionV1 authority | Allocation ID/incarnation, original/outstanding amount, ResourceDimension, owner sequence and terminal receipt | Does not prove physical free, parent residual, Q release or global reusable credit | Contract vocabulary exists; concrete issuer/receipt UNKNOWN |
| Parent capacity residual release | Existing R7 CapacityAllocationStateV1 authority; exact RELEASE_PENDING to RELEASED or reservation cancellation transition | Allocation ID/incarnation, parent ID/incarnation, exact full amount, unit, version/sequence and terminal owner receipt | Does not prove Graph physical free, OwnerDisposition settlement, Q release or global R reusable credit | Contract vocabulary exists; concrete issuer/receipt UNKNOWN |
| Beneficiary liability release | Existing trusted beneficiary-attribution provenance and Q authority | Whole Q vector, beneficiary mapping, non-reused E/V and exact existing R6 operation binding | Does not prove physical free, parent residual or global reusable credit; never grants read authorization | Owner policy and concrete issuer UNKNOWN |
| Global R reusable admission credit | Existing R admission authority/policy owner | Same operation, allocation incarnation, R ticket, physical component/subamount, exact amount and unit; include the existing source version/generation where exposed | Only this affirmative existing-owner decision authorizes A_R_reusable_authorized; no other receipt substitutes | Existing issuer and terminal evidence mapping UNKNOWN / OWNER_UNKNOWN |
| Terminal settled but globally non-reusable disposition | Existing R admission authority/policy owner | Same exact tuple as above plus affirmative terminal no-reuse classification | Does not create admission credit; cannot be inferred from a missing grant, timeout or unrelated ceiling change | Existing decision/receipt mapping UNKNOWN / OWNER_UNKNOWN |

The same underlying issuer may be responsible for more than one decision, but the semantic decisions and evidence must remain distinct and non-substitutable. A single record/operation identity can correlate them; that correlation does not make them one transaction or one receipt. If a current authority contract does not expose a distinct global-reuse/no-reuse decision, the status remains UNKNOWN and global admission credit cannot be claimed. Do not add a new public schema, API, receipt type or dependency to fill the gap.

### 3.1 Atomicity and replay

Each global reusable-credit or terminal-no-reuse decision must be monotonic and bound to the same authority/issuer namespace, stable operation/idempotency identity, operation phase, allocation ID and incarnation, exact R ticket, physical component/subamount, amount, ResourceDimension and owner-defined unit/quantum, parent/capacity scope, and current source version/generation or owner sequence where exposed. Delayed, duplicated or reordered outcomes cannot overwrite a previously accepted mutually exclusive terminal result by arrival order. A source-version change between observation and decision must be rejected by the existing authority's atomic conditional transition. If any required tuple dimension or source-version fence is unavailable, keep the affected amount UNKNOWN/held and do not compensate or reuse.

Extend existing O32 four-way non-substitution and mixed-component schedules to drop, delay, duplicate and replay the global R decision itself, including acknowledgement loss and crash between decision commit and local recovery. Assert no double credit, no sibling/component transfer, no parent residual substitution and no credit from CapacityAllocation RELEASED or physical free alone.

Positive control: a valid affirmative terminal no-reuse decision from the existing R admission authority, bound to D's complete operation/issuer/phase/incarnation/ticket/component/subamount/amount/unit/source-version tuple, is accepted exactly once as `A_terminal_settled_nonreusable`; it does not mint reusable credit. Replaying that same receipt against another component, incarnation, unit or source version is rejected and leaves the target amount UNKNOWN/unchanged.

## 4. Conditional Q pre-LIVE promotion negative control

Q remains beneficiary liability/accounting, not read authorization. Where (and only where) an existing owner-approved policy revision explicitly requires Q E/V readiness before LIVE promotion, a candidate whose Q prerequisite is unready or UNKNOWN must not be promoted to LIVE. F2 cannot override that required pre-LIVE Q promotion gate. Keep the candidate non-readable until the same existing Q authority resolves the exact E/V condition.

If existing owner policy does not require Q readiness before LIVE, B77 does not add that prerequisite. In either policy branch, Q cannot grant, broaden, replace or independently deny R6/GTEA read authorization after LIVE. The only read-authorization authority remains existing R6/GTEA principal, scope and evidence checks.

Extend an existing O32 Q/F2 promotion schedule with both policy branches: (a) Q-required=true and E/V unready/UNKNOWN, where F2 LIVE promotion is rejected; (b) Q-required=false, where Q accounting state does not invent an extra read gate. In both branches a caller lacking R6/GTEA authorization remains unable to read, and a valid already-LIVE object's read permission is not independently denied by an unrelated Q state.

## 5. Normative clarification — retention telemetry is a separate disclosure surface

Retention/operability measurements are derived operational data, not proof, access policy or raw forensic evidence. They can disclose hidden candidate existence, phase, occupancy, beneficiary activity and global load even when the payload and raw identifiers are omitted. Treat API responses, metrics, alerts, dashboards, logs, traces and exports as separate sinks subject to the existing O38 observer/capability boundary.

### 5.1 Information classes and lifecycle

Keep three data/lifecycle classes separate:

1. Operational metrics and aggregates: bounded derived measurements for service operation, governed by approved observer audience, dimensions, sampling, retention and disclosure policy.
2. Raw audit/forensic evidence: exact operation/incarnation/component/receipt and beneficiary/owner mapping where required, held under least privilege, integrity protection, scoped investigation and audited access/export.
3. Durable cleanup-responsibility obligation: the obligation to complete/reconcile cleanup for one exact resource operation. Its retention and closure are governed by the cleanup lifecycle and matching authoritative free/settlement evidence, not by ordinary metrics/log TTL.

Deleting or expiring an operational metric does not close, free, refund or cancel a cleanup obligation. Preserving a cleanup obligation does not require exporting its raw identifiers into every dashboard or telemetry sink. Metrics expiry and forensic evidence disposal follow their own OWNER_POLICY; unresolved safety obligations do not expire merely because a retention timer, high-watermark or log budget is reached.

### 5.2 Observer and sink matrix

| Observer | Permitted projection (subject to existing authorization) | Must not appear in ordinary view |
|---|---|---|
| Tenant caller | Own authorized operation outcome and policy-approved coarse admission/health result | Foreign candidate existence/phase, ticket, operation/incarnation, beneficiary/owner identity, exact shared occupancy, guard age, pending refund or global headroom |
| Economic beneficiary | Own already-authorized economic disposition through existing policy | Allocator pointer/descriptor, cleanup claimant, foreign beneficiary, raw R ticket/operation and read/free authority inferred from Q |
| Project operator | Project-scoped aggregate for resources/budgets within current operator scope | Foreign-project/foreign-beneficiary identity, raw per-operation ticket, pointer/descriptor, unrestricted per-resource drill-down |
| Global operator | Infrastructure/resource-class health and aggregate capacity signals | Tenant names, beneficiary labels, raw per-tenant operation IDs or unrestricted per-tenant drill-down by default |
| Audit/security investigator | Exact evidence within a named incident/investigation scope, need-to-know and audited access | Unrelated tenant evidence, unscoped export, unaudited read/delete, stable cross-case correlation outside authorization |
| Infrastructure SRE | Infrastructure-level capacity/latency/queue health needed for service restoration | Economic beneficiary, tenant names, raw tickets, exact resource/thread IDs or cross-tenant activity labels in general telemetry |

The same audience classification applies to response code/subcode/detail/shape/headers/Retry-After/cursors/witnesses/timing; Prometheus scrape output and query API; alert labels/annotations/notification targets; dashboard drill-down; logs/traces/exemplars; admin/debug endpoints; support bundles; CI/test/benchmark artifacts; crash/core dumps; local spools/outboxes; exports and backups. Operator-only does not mean inherently safe: raw evidence remains least-privilege, integrity-protected and access-audited.

### 5.3 Small-cohort, differencing and cross-sink controls

Do not export beneficiary, tenant, ticket, pointer, exact operation, allocation incarnation or cleanup claimant as general Prometheus labels or ordinary alert labels. Stable hashes/pseudonyms still allow correlation and are not anonymization. Prometheus cardinality guidance is a performance warning, not a privacy boundary or access-control rule.

Oldest-age, p95/p99, exact count/bytes and UNKNOWN-phase aggregates may reveal a single operation in a small or isolatable cohort. An observer can differ queries over time, align a known tenant action with a high-watermark alert, correlate an error/Retry-After change, or join dashboard data to an alert, trace exemplar, support attachment or backup. No raw ticket is required for these side channels.

Fine-grained quantiles/oldest-age and exact per-resource measures remain restricted to authorized operational/investigative views. Cohort suppression, dimension coarsening, query-window coarsening, sampling and rate limits must be set by OWNER_POLICY; B78 selects no numeric cohort floor, threshold, window, privacy budget or DP epsilon. Do not claim constant-time or zero-leakage properties without independent evidence.

Cross-sink minimization must happen before export. Dashboard ACL, label cardinality limits, redaction after data has already entered a sink, or use of stable hashes cannot substitute for source-side minimization and audience authorization. Preserve an exact privileged evidence path for scoped investigations; a metric projection is never a terminal receipt or proof.

### 5.4 Owner-policy boundary and public guidance

Relevant public guidance is comparator input only: NIST SP 800-53 Rev. 5 controls AU-4/AU-5/AU-9/AU-11/SI-11/SI-12; NIST SP 800-188 de-identification risk/governance; Prometheus instrumentation and histogram guidance; OWASP Logging Cheat Sheet. These sources do not dictate Amai's numeric thresholds, legal retention periods, access roles, cohort floors or cleanup state machine. See: https://csrc.nist.gov/pubs/sp/800/53/r5/upd1/final ; https://csrc.nist.gov/pubs/sp/800/188/final ; https://prometheus.io/docs/practices/instrumentation/ ; https://prometheus.io/docs/practices/histograms/ ; https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html

## 6. Backpressure and reservation shedding — exact owner scope only

Backpressure must apply to the exact affected owner budget/resource domain. It must not throttle an unrelated beneficiary merely because it shares a process, service, repository, metric name or control plane. Cross-beneficiary backpressure is permitted only where the physical shared-resource/parent-budget dependency is independently established and the existing owner policy expressly governs that shared limit.

An already-dispatched or possibly-effected R_outcome_unknown amount remains unavailable against the same operation/incarnation/component/subamount until an authoritative same-operation terminal result is reconciled. Age, retry count, high-watermark, F2 head observation, Q projection, log pressure, missing receipt or cleanup-record closure cannot release it. Reservation shedding is safe only when same-operation authoritative evidence proves the request had not been dispatched and allocation/aliasing/residency never began. A timeout is not never-began evidence.

If metrics or audit storage approaches capacity, alert/escalate the responsible operator and restrict new operations that require additional durable obligations according to existing owner policy. Do not silently drop unresolved cleanup obligations, raw evidence under hold, or phase-specific UNKNOWN commitments. Retention and admission backpressure remain distinct policy dimensions.

Required O32 controls: dispatched-UNKNOWN under high-watermark remains held; pre-dispatch reservation may be shed only with positive same-op never-began proof; B's pressure does not affect unrelated owner A absent proved shared capacity; where shared budget is proved, apply the existing owner policy while keeping tenant responses non-identifying; alert/metrics storage exhaustion cannot delete safety obligations.

## 7. Cleanup responsibility, claim transfer and authority-enforced fencing

The cleanup-responsibility record remains a durable obligation only. It is not a reader pin, is excluded from the actual reader-guard-drain predicate, and does not grant payload read, physical free, refund, beneficiary settlement or global reusable-credit authority. Closing the record is not evidence that readers drained or that physical free succeeded.

Transfer/reclaim of cleanup responsibility requires a monotonically ordered current-owner fence bound to the exact cleanup operation and allocation incarnation. The authority that can perform the irreversible physical-free/refund/settlement side effect must atomically validate the current fence as part of that operation (or through its existing authoritative conditional transition). A local pre-check followed by an unfenced external call leaves a TOCTOU window.

After transfer A→B, a stale worker A with an old fence must be rejected at the physical-free/settlement authority. It must not free/refund a later allocation reusing the same address, settle another component or beneficiary, close B's obligation, or decrement the reader-guard count. If a receipt may have been produced before transfer but its acknowledgement was lost, B reconciles the same operation identity; it must not issue an independent replacement operation.

If no existing authority can demonstrate owner transfer monotonicity and sink-side fencing, the design must not assume stale worker A has been disabled. Transfer may pass responsibility to investigate/reconcile, but it must not enable concurrent competing execution capabilities. Keep exact amount/obligation UNKNOWN and do not perform a second free/refund. No new token, schema, API, lock or dependency is invented here.

Extend existing O32 cleanup lifecycle/receipt replay cases: real reader guard plus durable cleanup record (record does not self-pin); paused A transferred to B then resumed (old fence rejected at side effect); lost free/refund receipt before transfer (B reconciles same operation); owner, beneficiary and cleanup claimant deliberately differ (no identity substitution).

## 8. Required O32/O38 extensions — reuse existing oracle IDs

All schedules below are proposed deterministic falsification requirements, not executed tests. They extend existing O32/O38 case families; no new oracle family or O39+ is introduced.

1. Extend B76 O32 #14 with D = terminally settled, physically free, but affirmatively not globally reusable. Verify A/B/C/D are mutually exclusive component dispositions and the extended conservation equation holds at every crash/replay cut.
2. Extend the existing four-way receipt non-substitution schedule with global reusable-credit and terminal-no-reuse decisions: drop, delay, duplicate, reorder and replay each decision around acknowledgement loss and crashes; no double credit or cross-component reuse.
3. Extend the existing Q/F2 promotion race with the policy-required and policy-not-required branches described in §4; assert Q never substitutes for R6/GTEA read authorization.
4. Extend O38 paired-world fixed-admission and admission/resource side-effect planes with observer roles from §5.2 and all sinks in §5.2; compare status/subcode/body/detail/shape/Retry-After/receipt/cursor/witness/retry cadence and timing distributions.
5. Add a low-cohort/quantile oracle: isolate one or very few pending resources, vary exact phase/age, and query oldest/p95/p99/count/bytes over aligned time windows. Unauthorized observers must not infer the operation or beneficiary.
6. Add a differencing/cross-sink oracle: correlate aggregate metric changes with alert labels, traces/exemplars, support bundles, backup/export copies and known tenant actions. Stable hashed identifiers remain correlatable and must not escape to ordinary sinks.
7. Add a high-watermark/UNKNOWN schedule: repeated dispatched UNKNOWN consumes the exact affected budget; no timeout, alert or reservation shedding clears it. Unrelated owners remain unaffected absent a proved shared parent/pool dependency.
8. Add cleanup transfer/replay schedules: reader guards drain independent of the cleanup record; stale owner A is fenced at the physical/free/refund authority after transfer to B; B reconciles the same operation after lost receipt; no duplicate or cross-beneficiary action.
9. Add a policy-bound retention exercise: metric TTL and raw-evidence disposal do not delete the durable cleanup obligation or any terminal evidence required for reconciliation; obligations close only after matching authoritative terminal results.

Positive and negative oracles must distinguish source facts, design assertions, owner policy and unknown runtime topology. No numerical threshold, cohort floor, retention horizon, fairness promise or latency SLO is invented.

## 9. Owner-policy and evidence ledger — still open

The following remain OWNER_POLICY / UNKNOWN and are not closed by B78:

- exact R physical measurement boundary, unit/quantum and allocator/pool issuer proving physical free;
- exact current authority/receipt mapping for global R reusable credit and terminal non-reuse; no source evidence yet identifies the responsible issuer or its monotonic terminal decision;
- exact mapping from R8 transitions to R7 OwnerDispositionV1 and CapacityAllocationStateV1 receipts, including whether any one issuer owns distinct semantic attestations;
- parent-local residual, global R admission ceiling/reusable credit and Q liability closeout semantics; no inference that these are one authority or transaction;
- Q E/V readiness promotion policy and its current owner;
- actual O38 sinks, observer capabilities, raw-evidence routes, export/backup inventory and configured access controls;
- per-beneficiary/global quotas, shared-pool topology, high-watermark, maximum-retention objectives, backpressure and reservation-shedding policy; no thresholds or cohort suppression floors selected;
- exact cleanup owner/claim transfer/reclaim authority, monotonic generation and sink-side fence; if absent, stale-worker safety remains UNKNOWN;
- concrete descriptor guard/reclamation primitive, full live-reference inventory and measured retention/backpressure behaviour;
- durable operation-bound Graph head-publication history distinguishing never-committed from committed-then-superseded CAS.

## 10. H1 security/privacy corrections — admission, dispatch and reclamation

### 10.1 `A_held` is admission-accounting unavailable, not physical occupancy

`A_held` is the admission-accounting partition of the immutable original amount that is not currently authorized as global R reusable admission credit. The word “held” in this symbol does **not** mean physically resident, currently allocated, pinned, RSS or non-zero `R_phys`. `A_terminal_settled_nonreusable` may have zero resident bytes and `R_phys = 0` while remaining inside `A_held` and `R_unavailable` because no existing R authority has granted reusable admission credit.

Keep three measures distinct: physical residency/`R_phys`; owner settlement or liability disposition; and admission-accounting availability. The equations in §2 describe only the third. Never use `A_held` or `R_unavailable` as a substitute for physical-memory observations or as a claim that a freed payload remains resident. Every partition still uses the same exact owner-defined physical component, amount and unit/quantum.

### 10.2 Complete immutable identity for terminal R decisions

The reusable-credit and terminal-no-reuse decisions in §3.1 bind the full immutable identity tuple wherever the existing authorities expose it: exact authority/issuer namespace; stable operation/idempotency identity and phase; allocation ID/incarnation; exact R ticket; physical component/subamount; amount, ResourceDimension and owner-defined unit/quantum; parent/capacity scope; and current source version/generation or owner sequence.

No field may be inferred from a pointer address, beneficiary label, cleanup claimant, project role or receipt from another authority. The exact terminal decision is accepted only for the same operation/incarnation/component/subamount/unit and current source version. If a required dimension is unavailable, or source version changes between observation and terminal action without an atomic conditional transition, keep the amount UNKNOWN/held. Do not select a speculative schema or add a new public receipt/API.

### 10.3 Current-policy revision fence for conditional Q promotion

The Q E/V pre-LIVE gate in §4 is conditional on the existing owner-approved policy. When that policy requires Q readiness before LIVE promotion, the decision binds the exact current policy revision and the relevant Q E/V version at the promotion linearization point. A preflight check against an older policy revision is not sufficient.

If policy revision changes between evaluation and F2 promotion, re-evaluate against the authoritative current revision or reject/keep the candidate non-LIVE and UNKNOWN until resolved. If the existing policy authority exposes no stable revision or conditional evaluation primitive, do not invent one; treat the promotion result as UNKNOWN and fail closed. When existing policy does not require Q readiness, B78 does not add the prerequisite. In all cases Q remains accounting/promotion policy only and never grants, broadens, replaces or independently denies R6/GTEA read authorization after LIVE.

Extend existing O32 Q/F2 promotion schedules with a policy-revision-change cut between Q evaluation and F2 LIVE CAS. Test both policy-required and policy-not-required branches and assert that stale policy revision cannot authorize LIVE. Assert that neither branch alters R6/GTEA read authorization for already-LIVE objects.

### 10.4 Durable cleanup obligation and exact R reservation before effect dispatch

Before dispatching any operation that may create physical allocation, aliasing, residency or a new charged candidate, both existing authorities must have positively and durably acknowledged the exact R reservation/ticket and the durable cleanup-responsibility obligation for the same operation, allocation incarnation, physical component/subamount, amount and unit. Both acknowledgements must exist before the effectful allocation/aliasing/residency dispatch is allowed to begin. This is a pre-dispatch ordering invariant; it does not assume a distributed atomic transaction across R and cleanup authorities.

If either acknowledgement is missing, ambiguous, stale or unavailable, do not dispatch. If the R reservation succeeds but cleanup obligation cannot be durably established, retain/reconcile the same reservation and do not dispatch; cancellation requires the existing same-operation proof that the effect never began. If the cleanup-obligation store is full or unavailable before dispatch, fail closed for new operations requiring such an obligation. A metric, log line, best-effort local queue or volatile worker memory is not a durable record.

Once dispatch may have occurred, preserve the same operation-bound cleanup obligation and phase-specific UNKNOWN through retries, crash/restart and storage pressure. Do not TTL-delete, shed, overwrite or silently drop an unresolved obligation. If the obligation store reaches capacity after dispatch, existing obligations remain durable; alert/escalate and backpressure new affected operations rather than deleting an obligation or releasing R. This rule adds no schema/API or owner. The exact existing storage authority, durability acknowledgement, capacity reserve and recovery mechanism remain UNKNOWN until source/owner evidence demonstrates them. If no existing authority can satisfy the condition, the effectful operation remains disabled/NOT QUALIFIED.

Extend existing O32 admission/dispatch crash schedules: (1) obligation store full before dispatch means no allocation/aliasing/residency starts; (2) R reservation durable but obligation write uncertain means no dispatch and same-operation reconciliation; (3) both obligations durable then dispatch response lost means the same obligation and phase-bound R UNKNOWN persist; (4) store pressure after dispatch cannot TTL-delete the obligation and must backpressure new affected admissions.

### 10.5 Sink-enforced component-bound cleanup transfer fence

The cleanup-owner transfer fence in §7 binds more than the cleanup operation name and allocation incarnation. Wherever existing authorities expose them, it binds exact issuer/authority namespace, operation/idempotency identity and phase, allocation ID/incarnation, R ticket, physical component/subamount, amount/unit and monotonic current-owner generation. A stale local owner record, expired worker lease, process cancellation or local pre-check does not revoke an already-issued external capability.

The authority that performs irreversible physical-free/refund/settlement must validate the current fence atomically as part of the same side effect/conditional transition. A “read current owner, then issue an unfenced external call” sequence is a TOCTOU gap. If the sink cannot reject a stale generation or serialize transfer against the effect, the handoff does not establish exclusive execution: keep the exact amount/obligation UNKNOWN and do not let the new owner issue a competing free/refund.

Required ordering cases: (a) worker A pauses before the irreversible sink action; responsibility transfers to B; A resumes; sink rejects A's stale generation for the exact component/amount/unit; (b) A's side effect commits before transfer but its acknowledgement is lost; B reconciles that same operation identity and exact receipt without a replacement free/refund; (c) A's request remains in flight while transfer is attempted and the sink cannot order the two; operation remains UNKNOWN and transfer is not proof A is unable to commit; (d) the same numeric address is reused by allocation B; stale A operation/fence/receipt cannot free, refund or settle B.

Extend existing O32 cleanup transfer/replay schedules to assert sink-side validation, component/subamount/unit binding, generation monotonicity and same-operation reconciliation. If no existing authority can provide sink fencing, no implementation capability is inferred and stale-worker safety remains UNKNOWN.

### 10.6 Singleton-safe observer fallback

The observer matrix in §5.2 is conditional on an existing authorized audience and a safe cohort/scope. If a projection would isolate a single beneficiary/project/resource or otherwise allow inference through oldest-age, p95/p99, exact count/bytes, alert timing, Retry-After or cross-sink differencing, do not expose that granular view. Fall back only to the coarsest resource-class/global aggregate already permitted by existing owner policy and audience authorization; if no such aggregate is approved for the observer, suppress the result.

No cohort floor, threshold, window, privacy budget, DP epsilon or numeric suppression rule is invented. Stable hashed identifiers remain correlatable. Alert labels, notification recipients, traces/exemplars, support bundles, dashboards and exports are all sinks under the same authorization boundary; testing only the HTTP body is insufficient.

Extend O38 paired-world/differencing tests with singleton and low-cohort cases across repeated queries and actual alert/notification/export recipients. The positive oracle is that only the already-approved coarse projection is visible. The negative oracle is that unauthorized observers cannot infer the singleton's existence, phase, beneficiary, age or operation.
## 11. Disposition, implementation boundary and next review

**Disposition:** PROPOSED ADDITIVE CORRECTION SUCCESSOR / STAGE-A DESIGN ONLY / NOT ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO.

B78 carries forward B77's conservation, global R authority mapping, conditional Q control and O38/privacy rules, and adds H1's A–F corrections in §10. In particular, admission-accounting unavailability is separated from physical occupancy; effect dispatch is gated by durable reservation plus cleanup obligation; Q promotion is current-policy-revision fenced; and cleanup transfer is validated at the irreversible sink for the exact component and amount. These remain design requirements only, not proof that existing authorities, persistence paths, policies or sinks implement them.

No source, schema, SQL, DB, build, solver, tests, benchmark, VM, host, runtime, service or deployment operation was performed. No dependency was added. B73, B74, B75, B76, B77, canonical R8 and R5/R6/R7 remain byte-for-byte unchanged. H1 #6293/#465, H2 #41/#322/seven protected records, H3 #332/#331/#328 and Crosswalk R2 D2 201–386 remain untouched and under their existing BLOCKED/QUARANTINED/NO-RESUME rules. Gate 3 remains NO-GO; Stage B is not accepted/qualified; POC-1 remains PRE-EXECUTION HOLD / NOT QUALIFIED; Stage C remains excluded.

### Review record

- H3 B75 integrated manual Stage-A review: message 88e1effb-5675-4368-aea0-894e0ca3fdce, ACCEPT-WITH-CORRECTIONS. Exact supplied-text pair/full SHA integrity is confirmed; no formal solver/proof/test or implementation evidence.
- H1 B76 retention/observability/privacy advisory: message cc1dd0d8-8412-48d3-855d-e4214243a070. Mailbox-only summary-based advisory; not B76 exact-file verification or security sign-off. Its observer/sink matrix, small-cohort/differencing threat model, durable-obligation retention separation, backpressure and cleanup transfer fencing are incorporated as H0-authored corrections.
- H1 earlier B76 security challenge: message 8cc04492-894c-4ad8-909d-6c6080074810; summary-based advisory, not exact-file audit/sign-off.
- H1 exact-delivered-text B77 security/privacy review: message `40980a73-987d-465d-b7a3-57ec911c6bdd`; disposition `ACCEPT-WITH-CORRECTIONS`. H1 received both exact B77 mailbox payload parts and independently checked concatenation SHA-256, byte/code-point intervals, LF count and final-LF absence. This verifies the delivered text packet only; H1 did not inspect the source file/path/worktree/leases. It is not a TaskCtl review_result, source audit, security sign-off, owner approval or implementation authorization. Corrections A–F are incorporated in this B78 proposal.
- H2 B76 exact-text SRE/concurrency review: request d3f7b1d4-40d7-485c-a987-ec5440a1e0c1 was delivered; result remains pending at B78 authoring. H2 B73 summary-based advisory 10a1bfdf-e99e-4fe9-9fc0-cfebf2d80003 was an input to B76, not a B78 exact review.
- H3 B77 exact-text formal review request part 1 `5b94f772-f344-4570-8ede-565c5a22bd7c` remains queued pending H3 reconnect; no H3 B77 verdict is claimed in this B78 authoring record.
- H0 will request independent bounded mailbox-only exact-text H1/H2/H3 reviews of the B78 fingerprint after source verification. Review pickup, exact-source access, technical verdict, owner approval, adoption, implementation and gate closure remain separate.

**Next review:** exact-text cross-review of this B78 fingerprint by H1 security/privacy, H2 concurrency/SRE/resource and H3 formal correctness, mailbox-only, with explicit provenance boundary; no blocked-child RESUME, protected-file access or implementation.

# Graph Core / Memory-WMA R8 — additive correction successor B77

> B77 is an additive Stage-A design correction over B76. It closes the exact formal conservation gap identified by H3's integrated B75 review and incorporates H1's bounded retention/observability/privacy challenge. It does not replace, edit or retrospectively reinterpret B76/B75/B74/B73 or canonical R8/R7/R6/R5. No public state/schema/API, dependency, numeric threshold, owner policy or implementation primitive is selected.

**Date:** 2026-12-17  
**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (same H0/Orin owner; remains IN_PROGRESS)  
**Predecessor:** B76 SHA-256 46533fc9fadbae6e6d35d1e4b13312a09b218940e7993410fcf7b7b2bad6ee33 (308 LF / 53,793 bytes)  
**Supersedes for review:** B76 as an additive proposal only. B76 and every prior artifact remain byte-for-byte immutable. This does not replace canonical R8, R7, R6, R5, DOD R2, typed Graph R8, Report R3 or Crosswalk R2.

## 1. Purpose and exact source lineage

B77 addresses three H3 findings from the integrated manual B75 review and the security/privacy constraints from H1's B76 retention/observability challenge. It carries forward all B76 wording unless this document explicitly adds a correction or clarification. The design remains conservative: an unknown authority, missing receipt, incomplete sink inventory or unselected owner policy remains UNKNOWN and does not create admission credit, read permission, physical-free proof or implementation authority.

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

A global reusable-credit or terminal-no-reuse decision must be monotonic and bound to the same authority/issuer namespace, operation/idempotency identity, phase, allocation incarnation, component/subamount and owner-defined unit. Delayed, duplicated or reordered outcomes cannot overwrite a previously accepted mutually exclusive terminal result by arrival order. If the existing authority cannot atomically fence its source version against the terminal admission decision, keep the affected amount UNKNOWN/held and do not compensate or reuse.

Extend existing O32 four-way non-substitution and mixed-component schedules to drop, delay, duplicate and replay the global R decision itself, including acknowledgement loss and crash between decision commit and local recovery. Assert no double credit, no sibling/component transfer, no parent residual substitution and no credit from CapacityAllocation RELEASED or physical free alone.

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

Fine-grained quantiles/oldest-age and exact per-resource measures remain restricted to authorized operational/investigative views. Cohort suppression, dimension coarsening, query-window coarsening, sampling and rate limits must be set by OWNER_POLICY; B77 selects no numeric cohort floor, threshold, window, privacy budget or DP epsilon. Do not claim constant-time or zero-leakage properties without independent evidence.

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

The following remain OWNER_POLICY / UNKNOWN and are not closed by B77:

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

## 10. Disposition, implementation boundary and next review

**Disposition:** PROPOSED ADDITIVE CORRECTION SUCCESSOR / STAGE-A DESIGN ONLY / NOT ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO.

B77 closes the B75 formal accounting gap at design-text level by explicitly representing terminally settled but globally non-reusable amounts and by requiring a distinct existing-owner global reusable-credit decision. It adds a conditional Q pre-LIVE negative control without selecting Q as an ACL. It extends B76 O38 boundaries for metrics, alerts, logs/traces, exports and durable cleanup obligations, and requires owner-fenced cleanup transfer at the irreversible physical-free/settlement authority. All these corrections remain design requirements, not proof that existing authorities or sinks implement them.

No source, schema, SQL, DB, build, solver, tests, benchmark, VM, host, runtime, service or deployment operation was performed. No dependency was added. B73, B74, B75, B76, canonical R8 and R5/R6/R7 remain byte-for-byte unchanged. H1 #6293/#465, H2 #41/#322/seven protected records, H3 #332/#331/#328 and Crosswalk R2 D2 201–386 remain untouched and under their existing BLOCKED/QUARANTINED/NO-RESUME rules. Gate 3 remains NO-GO; Stage B is not accepted/qualified; POC-1 remains PRE-EXECUTION HOLD / NOT QUALIFIED; Stage C remains excluded.

### Review record

- H3 B75 integrated manual Stage-A review: message 88e1effb-5675-4368-aea0-894e0ca3fdce, ACCEPT-WITH-CORRECTIONS. Exact supplied-text pair/full SHA integrity is confirmed; no formal solver/proof/test or implementation evidence.
- H1 B76 retention/observability/privacy advisory: message cc1dd0d8-8412-48d3-855d-e4214243a070. Mailbox-only summary-based advisory; not B76 exact-file verification or security sign-off. Its observer/sink matrix, small-cohort/differencing threat model, durable-obligation retention separation, backpressure and cleanup transfer fencing are incorporated as H0-authored corrections.
- H1 earlier B76 security challenge: message 8cc04492-894c-4ad8-909d-6c6080074810; summary-based advisory, not exact-file audit/sign-off.
- H2 B76 exact-text SRE/concurrency review: request d3f7b1d4-40d7-485c-a987-ec5440a1e0c1 was delivered; result was pending when this candidate was authored. H2 B73 summary-based advisory 10a1bfdf-e99e-4fe9-9fc0-cfebf2d80003 was an input to B76, not a B77 exact review.
- H0 will request independent bounded mailbox-only H1/H2/H3 reviews of the exact B77 fingerprint after source verification. Review pickup, exact-source access, technical verdict, owner approval, adoption, implementation and gate closure remain separate.

**Next review:** exact-text cross-review of this B77 fingerprint by H1 security/privacy, H2 concurrency/SRE/resource and H3 formal correctness, mailbox-only, with explicit provenance boundary; no blocked-child RESUME, protected-file access or implementation.
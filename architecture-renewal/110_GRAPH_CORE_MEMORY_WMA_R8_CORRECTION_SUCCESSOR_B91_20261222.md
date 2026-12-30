# Graph Core / Memory-WMA R8 correction successor B91

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / INTEGRATES B90 H1 P2-A/P2-B / B90 H3 ACCEPT RETAINED AS PREDECESSOR REVIEW / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-22  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate immutable predecessor:** B90, retained byte-for-byte at its own path  
**B90 exact SHA-256:** 21f0583f6e260e987c6e5fec99b65f14f7b7fb6016ac7319c9030a10ef96feb1  
**B90 exact length:** 11,655 UTF-8 bytes / 99 LF / terminal LF  
**Predecessor path:** architecture-renewal/109_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B90_20261222.md  
**Authoring path:** architecture-renewal/110_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B91_20261222.md

B91 is a new immutable additive successor to B90. It preserves B90 byte-for-byte at its original path and integrates only H1's two P2 drafting clarifications from the exact-hash B90 security/privacy review. B90 remains the prior Stage-A candidate; this revision does not alter B89/B90 or any earlier artifact. The corrections sharpen the existing T8d-2/T8d-3 temporal oracles: (A) D revalidation must be linearized with the exact protected lookup or disclosure operation, including controlled sink acceptance after queue delay; (B) T8d-3 must prohibit protected target-read and target-dependent disclosure descendants while preserving unrelated non-protected housekeeping and independently initiated T8c reads. These are design-only clarifications, not evidence of runtime defect, test execution or implementation GO. No new case ID, harness, authority, API, permission, field, status, schema, cache, read path or test framework is added.

## 18. B91 temporal-oracle refinement for existing T8d-2 / T8d-3

### 18.1 Exact-hash evidence and bounded disposition

B89 was independently reviewed at exact SHA-256 5d2d28e2c1f651a533c68579f9ee6472d958d670f981bfa043996f4f32434e50 (20,414 UTF-8 bytes / 149 LF / terminal LF):
- H1 exact security review 0176a594-3c5a-40fc-b484-632e4259bfb2: ACCEPT; P0/P1/P2 none.
- H3 exact formal/oracle review b5f06aa9-3c5a-40fc-b484-632e4259bfb2: ACCEPT-WITH-CORRECTIONS; P0/P1 none; one P2 asks that the async callback/retry and stale-cache/revocation requirements already present in B89's invariant text be made explicit as temporal schedules within existing T8d-3 and T8d-2.
- H3 explicitly states these are refinements to existing oracles, not a new case ID/family; the current invariant may be accepted as broad design text, but explicit schedules make implementation verification more directly falsifiable.
- H1's request for cross-role adjudication was delivered, but her connection subsequently expired before a response arrived. No H1 cross-role answer is claimed for this narrow P2. B90 integrates H3's specific exact-hash formal recommendation as an architect-selected additive clarification, not as independent H1 approval.

**B89/B90 disposition:** the underlying prohibitions were already present in B89 §§17.3.1–17.3.8 and rows T8d-2/T8d-3. B90 made the schedules explicit; the further H1 P2s below address (i) check/use linearization and (ii) an over-broad phrase that could accidentally prohibit unrelated housekeeping. These remain drafting precision gaps, not proved runtime defects. No P0/P1 defect or deployed exploit is established.


### 18.1.1 B90 exact-hash cross-role review and H0 adjudication

B90 was independently reviewed from the exact delivered bytes; this record is about B90 only, not a review of B91:
- H1 message 47fa9342-b1ea-4b79-a458-a5115a30c2f9: ACCEPT-WITH-CORRECTIONS, bounded Stage-A security/privacy/identity review; P0=0, P1=0, P2=2, P3=0. H1 verified the whole B90 SHA 21f0583f6e260e987c6e5fec99b65f14f7b7fb6016ac7319c9030a10ef96feb1, 11,655 bytes / 99 LF / terminal LF, with contiguous P1/P2 ranges and exact part hashes.
- H1 P2-A: bind D revalidation and the protected lookup/emission to the same authoritative authorization version/incarnation and a defined linearization point. A queued/delayed export must revalidate at actual delivery/controlled-sink acceptance, not only when queued. H1 explicitly did not prescribe one implementation mechanism and characterized this as a drafting precision gap, not evidence of a deployed race.
- H1 P2-B: scope the T8d-3 prohibition to protected target-read helpers and target-dependent output/disclosure helpers. Permit unrelated housekeeping that cannot access protected target data, cannot produce target-dependent output and receives no transfer-originated context. Temporal overlap alone must not make an independent fresh-context, independently selected T8c read a transfer descendant.
- H3 message 3b6cea60-0a16-46bb-b68a-eee678bbed00: ACCEPT, bounded Stage-A formal/oracle exact-hash review of B90; P0=0, P1=0, P2=0, P3=0. H3 independently verified B90's two exact byte ranges and concatenated whole SHA. This is H3's review of B90 only.
- H0 adjudication: integrate the two H1 P2s as narrow textual/oracle corrections in this immutable B91 successor. Preserve B90 and B89 byte-for-byte. The H3 ACCEPT remains valid for B90's bounded scope and is not carried forward as a verdict on B91.

These mailbox notes are bounded exact-hash design reviews only. They are not TaskCtl review_result records, runtime/source audits, tests, solver/model-check evidence, normative adoption, security sign-off or implementation GO.

### 18.2 B90-A carried forward — delayed async callback/retry remains causally part of failed transfer

Refine existing B89-T8d-3 with the following explicit schedule:

| Time | Event |
|---|---|
| t0 | A transfer request carries target selector B, transfer key Kt and route/correlation context Ct. The B86-A scope-only preflight fails, is unavailable or remains UNKNOWN. The transfer path performs zero protected target reads and returns its existing non-target-dependent failure/held result. |
| t1 | A synchronous error handler, event publisher, retry scheduler, dashboard/support projection or background worker persists or queues a continuation/callback/job as a consequence of that E− result. |
| t2 | After the original request has returned (possibly in another process/session), the callback/job/retry attempts to invoke an existing read helper or projection, replaying B, Kt, Ct, a request digest/binding, route/attempt identity, or cached target resolution. The helper may claim to perform an independent D check. |

**Required oracle (B91 clarification / H1 P2-B):** fail if a protected target-read helper or a target-dependent output/disclosure helper is invoked, scheduled, retried or called back as a descendant/fallback of the failed transfer, or if transfer-originated selector, identifier, request/key/binding, route/attempt/correlation/tracing context or cached target resolution is propagated into such a protected read or target-dependent output path. Assert that the complete failed-transfer call tree performs zero protected target reads and emits no target-dependent output/disclosure. A callback's later execution, another worker/process/session, or a helper-internal D check does not change its causal provenance or make a transfer descendant independent.

This prohibition is intentionally scoped to protected target reads and target-dependent output/disclosure. It does not prohibit unrelated non-protected housekeeping (for example, local metrics or configuration reads) only where the work cannot access protected target data, cannot produce target-dependent output/disclosure and receives no transfer-originated selector, identifier, key, request/binding, route, attempt, correlation, tracing or cached-target context.

A D+ read remains available only through the B89 T8c condition: a separately initiated request with fresh request context and an independently supplied selector, not created or triggered by the failed transfer. Temporal overlap with transfer-originated background work alone does not make that independent T8c request a descendant. A later callback whose existence or parameters were generated from the failed transfer is not such a request. The independent T8c read must still pass its own current D checks at lookup and emission.

### 18.3 B90-B carried forward — cached D+ authorization is not an emission-time authorization

Refine existing B89-T8d-2 with the following explicit schedule:

| Time | Event |
|---|---|
| t0 | A separately initiated independent read is positively authorized for recipient R, field F, source/scope S and target object B. The existing read path may cache its authorization decision, materialized value or a queued export/result. |
| t1 | Before the eventual cache hit, retry, callback or output emission, one or more relevant facts change: R's delegation/recipient membership is revoked; the permitted field-set changes; source/scope or target-object binding changes; authority incarnation changes; a policy is revoked/expired; or a cached result is requested under a different recipient/cohort or security context. |
| t2 | A delayed retry, cache hit, queued export, dashboard refresh, support projection or downstream delivery attempts to read or emit the protected detail using the prior D+ result. |

**Required oracle (including H1 P2-A authorization linearization):**

Every protected lookup and every disclosure/emission is a separately authorization-fenced operation. For each operation, revalidation of the exact D predicate and the protected operation must be bound to the same authoritative authorization version/incarnation at one defined linearization point. The binding covers the exact principal/delegation, recipient, purpose, source/scope, target object, field set and governing policy/authority incarnation. A check followed by an unfenced use, or a use under a different/no-longer-current authorization version, does not pass.

Order the protected operation against authorization changes: if a revocation, recipient/field/scope change, policy change or authority-incarnation change commits before the lookup/emission operation linearizes, deny the lookup or withhold the payload. If the protected operation linearizes first, it is ordered before that change. Lookup and emission have distinct boundaries; a successful lookup does not authorize a later emission after a relevant change.

For queued or delayed export, queue insertion is not final disclosure or sink acceptance. Revalidate exact D at actual controlled-sink acceptance/delivery and bind that revalidation to the acceptance operation. If the relevant authorization change linearizes before sink acceptance, reject/withhold the payload; if acceptance linearizes first, the delivery is ordered before the change. A D+ check performed only when an item is queued is insufficient. If authoritative version/incarnation ordering or controlled-sink acceptance cannot be established, the disclosure remains WITHHELD/UNKNOWN rather than using the enqueue-time allow.

The oracle does not select a specific implementation mechanism or add an API. Compare-and-use, a transactionally fenced operation or a controlled sink-acceptance fence are examples of possible mechanisms, not a prescribed implementation.

- A previously positive D decision or cached allow/result is not perpetual authorization.
- Re-evaluate the exact D predicate at the actual protected lookup boundary. If the read has not yet occurred and authorization is no longer current/positive for the exact principal/delegation, recipient, purpose, source/scope, target object and field, do not perform the lookup; the check and lookup must use the same authoritative authorization version/incarnation and defined linearization point.
- Re-evaluate the exact D predicate at the actual emission/delivery boundary. If authorization has become stale/revoked/ambiguous/cross-scope or the recipient/field-set/security context differs, withhold the already-fetched detail from that recipient; bind the recheck to the actual controlled-sink acceptance/delivery point, not just queue insertion.
- Prevent cross-principal/cohort cache reuse and O38 inference through response, error, timing, cache metadata, trace, metric, support, alert, export, backup or downstream recipient.
- This D recheck changes neither E nor sink state: it does not authorize an effect, revoke/rollback an effect, close an old A-bound attempt, release a gross grant or change the immutable EID/K binding.
- A genuinely current D+ independent request may still return the exact allowed field after its own pre-lookup and emission checks. If no current positive authorization exists, the field remains WITHHELD/UNKNOWN.

### 18.4 Overlay scope — refine existing schedules, do not create a new oracle family

B91 carries forward B90's textual refinement of the already-existing B89 T8d-2 and T8d-3, with H1 P2-A/P2-B integrated:
- T8d-2 has a concrete multi-time stale-cache/revocation schedule and now requires each protected lookup/emission to linearize against the same authoritative authorization version/incarnation used by that operation.
- A queued/delayed export must revalidate at actual controlled-sink acceptance; an enqueue-time D+ is not sufficient.
- T8d-3 rejects protected target-read and target-dependent disclosure descendants of failed transfer, regardless of delay/process/helper-local D checks, while allowing unrelated non-protected housekeeping under the stated no-access/no-output/no-context conditions.
- Temporal overlap alone does not convert an independently initiated fresh-context T8c request into a failed-transfer descendant.
- T8c remains the only branch for E−/D+ separately initiated independent reads.
- T8d remains E−/D− or D-unknown/no independently authorized read.
- B86-A remains absolute: the failed transfer path performs zero protected target reads.
- B86-B remains unchanged: an E− independent read does not authorize a new effect or close an earlier A-bound commit-capable attempt.
- The E/D four-quadrant matrix, B89 fresh-request provenance, exact-contract exception and O38 rules remain unchanged.

No new case ID, harness, test framework, status, permission, identity, field, API, cache, receipt, read path or authority is introduced. These schedules are additional falsifiable temporal traces under existing Stage-A oracles. They are not executed tests or solver/model-check evidence.

### 18.5 OWNER_UNKNOWN and evidence boundary

B91 does not establish:
- actual deployed callbacks/jobs/retry wrappers and whether they preserve transfer-origin provenance;
- actual cache keying/invalidation, export queues, recipient binding and emission-time authorization behavior;
- actual authoritative authorization version/incarnation, revocation ordering, lookup/emission linearization, or controlled-sink acceptance fence;
- actual independent read paths, per-field disclosure policy, recipient/delegation currentness and O38 coalition/output topology;
- actual OWNER_POLICY, transfer preflight, owner decision, sink attempt/terminality or post-commit transfer operation;
- any production source call graph or runtime behavior.

The new schedules are design-oracle precision only. Actual implementation conformance remains OWNER_UNKNOWN until the relevant source paths and isolated tests/proofs are inspected and run.

### 18.6 Gates and non-goals

B91 is:
- an immutable proposed additive Stage-A clarification bound to exact B90 hash 21f0583f6e260e987c6e5fec99b65f14f7b7fb6016ac7319c9030a10ef96feb1 (11,655 UTF-8 bytes / 99 LF / terminal LF);
- not an edit of B90/B89/B88/B87/B86/B85/B84/B83/B82;
- not a new test family, runtime behavior, callback API, cache, read path, authority, permission, identity, schema, field, status, receipt or third-party dependency;
- not implementation, source/call-graph/runtime audit, tests, solver/model-check, build, benchmark or VM proof;
- not TaskCtl review_result acceptance, normative adoption, security sign-off or implementation GO.

B90's exact-hash reviews are recorded in §18.1.1. B91 itself has not yet received independent exact-hash review; any follow-up is mailbox-only and must not resume, mutate or bypass H1 #6293, H2 #41 or H3 #332. H2 resource/SRE review remains unavailable because #41 is BLOCKED; this successor creates no bypass. Product gates remain Gate 3 NO-GO; Stage B NOT ACCEPTED / NOT QUALIFIED; POC-1 PRE-EXECUTION HOLD / NO TEST RUN; Stage C EXCLUDED; Crosswalk R2/D2 201–386 PARTIAL / BLOCKED / NOT READ; H1 #6293 and H2 #41 BLOCKED; H3 #332 BLOCKED / STRICT NO RESUME.

**B91 candidate acceptance predicate:** the B89 E/D matrix, fresh independent-read provenance, no automatic transfer fallback/context propagation, B86-A zero-protected-target-read and B86-B old-attempt invariants remain unchanged. T8d-3 rejects protected target-read and target-dependent disclosure descendants after E−, but does not prohibit unrelated non-protected housekeeping or an independently initiated fresh-context T8c read merely because it overlaps in time. T8d-2 rejects stale cached allow/result and requires each protected lookup and emission to linearize against its exact authoritative authorization version/incarnation; delayed export revalidates at actual sink acceptance. These remain refinements of existing oracles only; neither creates a new authority or execution/disclosure capability.

## Review and implementation boundary

B91 may be submitted for bounded exact-hash mailbox-only H1 security/privacy and H3 formal/oracle review only after its whole-file SHA-256, UTF-8 length, line count and terminal LF are readback-verified. A B91 review is distinct from the completed B90 reviews above. No reviewer may inspect product/workbench files, acquire leases, change helper TaskCtl/checkpoint/lease state, use database/runtime, execute tests/build/solver, or touch protected/quarantined paths. Do not access Crosswalk R2/D2 201–386, H1 #6293 custody paths, H2 #41 protected lease records or H3 #332 material.

**Target applicability:** this delta tightens only authorization/currentness and disclosure-ordering oracles. It does not change Graph/WMA algorithms, resource accounting, latency/throughput budgets, workload cohorts, clocks, sample sizes or benchmark methodology. No numeric performance target is claimed or measured. The pinned absolute safety constraints continue to apply: unauthorized access and cross-project/cross-namespace leakage remain zero; B91 is a proposed design clarification, not proof that those constraints hold in runtime.

Any later edit requires a new immutable successor and fresh exact-hash reviews. B91 remains PROPOSED / NOT PUBLISHED / NOT FROZEN / NOT ADOPTED / TESTS NOT RUN / NO IMPLEMENTATION GO.

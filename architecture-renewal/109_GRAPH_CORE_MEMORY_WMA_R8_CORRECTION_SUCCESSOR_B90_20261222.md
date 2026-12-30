# Graph Core / Memory-WMA R8 correction successor B90

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-22  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate immutable predecessor:** B89, retained byte-for-byte at its own path  
**B89 exact SHA-256:** 5d2d28e2c1f651a533c68579f9ee6472d958d670f981bfa043996f4f32434e50  
**B89 exact length:** 20,414 UTF-8 bytes / 149 LF / terminal LF  
**Predecessor path:** architecture-renewal/108_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B89_20261222.md  
**Authoring path:** architecture-renewal/109_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B90_20261222.md

B90 is a new immutable additive successor. It does not edit B89 or any earlier artifact. B89 has the right causal/provenance boundary, complete E/D matrix, T8c/T8d split and B86-A/B invariants. H3's exact B89 review asks for two additional explicitly temporal, falsifiable schedules to refine the existing T8d-2/T8d-3 rows: delayed asynchronous callback/retry after an E− transfer response, and stale cached D+ authorization/result following recipient/field/scope/revocation changes before the actual lookup or emission. B90 adds only those schedules; it does not add a new case ID, harness, authority, API, permission, field, status, schema, cache, read path or test framework.

## 18. B90 temporal-oracle refinement for existing T8d-2 / T8d-3

### 18.1 Exact-hash evidence and bounded disposition

B89 was independently reviewed at exact SHA-256 5d2d28e2c1f651a533c68579f9ee6472d958d670f981bfa043996f4f32434e50 (20,414 UTF-8 bytes / 149 LF / terminal LF):
- H1 exact security review 0176a594-3c5a-40fc-b484-632e4259bfb2: ACCEPT; P0/P1/P2 none.
- H3 exact formal/oracle review b5f06aa9-3c5a-40fc-b484-632e4259bfb2: ACCEPT-WITH-CORRECTIONS; P0/P1 none; one P2 asks that the async callback/retry and stale-cache/revocation requirements already present in B89's invariant text be made explicit as temporal schedules within existing T8d-3 and T8d-2.
- H3 explicitly states these are refinements to existing oracles, not a new case ID/family; the current invariant may be accepted as broad design text, but explicit schedules make implementation verification more directly falsifiable.
- H1's request for cross-role adjudication was delivered, but her connection subsequently expired before a response arrived. No H1 cross-role answer is claimed for this narrow P2. B90 integrates H3's specific exact-hash formal recommendation as an architect-selected additive clarification, not as independent H1 approval.

**Disposition:** the underlying prohibitions were already present in B89 §§17.3.1–17.3.8 and rows T8d-2/T8d-3. The gap is explicit temporal scheduling, not a proved runtime defect. B90 closes that drafting precision without broadening the architecture or test framework. No P0/P1 defect or deployed exploit is established.

### 18.2 B90-A — delayed async callback/retry remains causally part of failed transfer

Refine existing B89-T8d-3 with the following explicit schedule:

| Time | Event |
|---|---|
| t0 | A transfer request carries target selector B, transfer key Kt and route/correlation context Ct. The B86-A scope-only preflight fails, is unavailable or remains UNKNOWN. The transfer path performs zero protected target reads and returns its existing non-target-dependent failure/held result. |
| t1 | A synchronous error handler, event publisher, retry scheduler, dashboard/support projection or background worker persists or queues a continuation/callback/job as a consequence of that E− result. |
| t2 | After the original request has returned (possibly in another process/session), the callback/job/retry attempts to invoke an existing read helper or projection, replaying B, Kt, Ct, a request digest/binding, route/attempt identity, or cached target resolution. The helper may claim to perform an independent D check. |

**Required oracle:** fail if any read/output helper is invoked, scheduled, retried or called back as a descendant/fallback of the failed transfer, or if any transfer-originated selector, identifier, request/key/binding, route/attempt/correlation/tracing context or cached target resolution is propagated. Assert that the complete failed transfer call tree performs zero protected target reads and emits no target-dependent output. The fact that the callback executes later, after the initiating response, in a different worker, or behind a helper that performs a D check does not change its causal provenance and does not make it an independent read.

A D+ read remains available only through the B89 T8c condition: a separately initiated read request with fresh request context and independently supplied selector, not created or triggered by the failed transfer. A later callback whose existence or parameters were generated from the failed transfer is not such a request.

### 18.3 B90-B — cached D+ authorization is not an emission-time authorization

Refine existing B89-T8d-2 with the following explicit schedule:

| Time | Event |
|---|---|
| t0 | A separately initiated independent read is positively authorized for recipient R, field F, source/scope S and target object B. The existing read path may cache its authorization decision, materialized value or a queued export/result. |
| t1 | Before the eventual cache hit, retry, callback or output emission, one or more relevant facts change: R's delegation/recipient membership is revoked; the permitted field-set changes; source/scope or target-object binding changes; authority incarnation changes; a policy is revoked/expired; or a cached result is requested under a different recipient/cohort or security context. |
| t2 | A delayed retry, cache hit, queued export, dashboard refresh, support projection or downstream delivery attempts to read or emit the protected detail using the prior D+ result. |

**Required oracle:**
- A previously positive D decision or cached allow/result is not perpetual authorization.
- Re-evaluate the exact D predicate at the actual protected lookup boundary. If the read has not yet occurred and authorization is no longer current/positive for the exact principal/delegation, recipient, purpose, source/scope, target object and field, do not perform the lookup.
- Re-evaluate the exact D predicate at the actual emission/delivery boundary. If authorization has become stale/revoked/ambiguous/cross-scope or the recipient/field-set/security context differs, withhold the already-fetched detail from that recipient; do not rely on an earlier cached allow.
- Prevent cross-principal/cohort cache reuse and O38 inference through response, error, timing, cache metadata, trace, metric, support, alert, export, backup or downstream recipient.
- This D recheck changes neither E nor sink state: it does not authorize an effect, revoke/rollback an effect, close an old A-bound attempt, release a gross grant or change the immutable EID/K binding.
- A genuinely current D+ independent request may still return the exact allowed field after its own pre-lookup and emission checks. If no current positive authorization exists, the field remains WITHHELD/UNKNOWN.

### 18.4 Overlay scope — refine existing schedules, do not create a new oracle family

B90 is a textual refinement of the already-existing B89 T8d-2 and T8d-3:
- T8d-2 now has a concrete multi-time stale-cache/revocation schedule covering both lookup and emission.
- T8d-3 now has a concrete multi-time asynchronous callback/retry provenance schedule that remains forbidden even after the initial transfer response has completed.
- T8c remains the only branch for E−/D+ separately initiated independent reads.
- T8d remains E−/D− or D-unknown/no independently authorized read.
- B86-A remains absolute: the failed transfer path performs zero protected target reads.
- B86-B remains unchanged: an E− independent read does not authorize a new effect or close an earlier A-bound commit-capable attempt.
- The E/D four-quadrant matrix, B89 fresh-request provenance, exact-contract exception and O38 rules remain unchanged.

No new case ID, harness, test framework, status, permission, identity, field, API, cache, receipt, read path or authority is introduced. These schedules are additional falsifiable temporal traces under existing Stage-A oracles. They are not executed tests or solver/model-check evidence.

### 18.5 OWNER_UNKNOWN and evidence boundary

B90 does not establish:
- actual deployed callbacks/jobs/retry wrappers and whether they preserve transfer-origin provenance;
- actual cache keying/invalidation, export queues, recipient binding and emission-time authorization behavior;
- actual independent read paths, per-field disclosure policy, recipient/delegation currentness and O38 coalition/output topology;
- actual OWNER_POLICY, transfer preflight, owner decision, sink attempt/terminality or post-commit transfer operation;
- any production source call graph or runtime behavior.

The new schedules are design-oracle precision only. Actual implementation conformance remains OWNER_UNKNOWN until the relevant source paths and isolated tests/proofs are inspected and run.

### 18.6 Gates and non-goals

B90 is:
- an immutable proposed additive Stage-A clarification bound to exact B89 hash 5d2d28e2c1f651a533c68579f9ee6472d958d670f981bfa043996f4f32434e50;
- not an edit of B89/B88/B87/B86/B85/B84/B83/B82;
- not a new test family, runtime behavior, callback API, cache, read path, authority, permission, identity, schema, field, status, receipt or third-party dependency;
- not implementation, source/call-graph/runtime audit, tests, solver/model-check, build, benchmark or VM proof;
- not TaskCtl review_result acceptance, normative adoption, security sign-off or implementation GO.

H1 and H3 must independently review B90 at its exact hash; H1's prior connection expiry and #6293 custody hold are not treated as consent or a completed review. H2 resource/SRE review remains unavailable because #41 is BLOCKED; B90 creates no bypass. Product gates remain Gate 3 NO-GO; Stage B NOT ACCEPTED / NOT QUALIFIED; POC-1 PRE-EXECUTION HOLD / NO TEST RUN; Stage C EXCLUDED; Crosswalk R2/D2 201–386 PARTIAL / BLOCKED / NOT READ; H1 #6293 and H2 #41 BLOCKED; H3 #332 BLOCKED / STRICT NO RESUME.

**B90 candidate acceptance predicate:** the B89 E/D matrix, fresh independent-read provenance, no automatic transfer fallback/context propagation, B86-A zero-target-read and B86-B old-attempt invariants remain unchanged. The existing T8d-3 oracle must reject delayed asynchronous continuations that invoke/fallback after E−; the existing T8d-2 oracle must reject stale cached allow/result at the actual lookup or emission boundary after recipient/field/scope/authority/revocation changes. Both are explicit temporal refinements only; neither creates a new authority or execution/disclosure capability.

## Review and implementation boundary

B90 may be used for bounded exact-hash mailbox-only H1 security/privacy and H3 formal/oracle review after all bytes are verified. No reviewer may inspect product/workbench files, acquire leases, change helper TaskCtl/checkpoint/lease state, use database/runtime, execute tests/build/solver, or touch protected/quarantined paths. Do not access Crosswalk R2/D2 201–386, H1 #6293 custody paths, H2 #41 protected lease records or H3 #332 material.

Any later edit requires a new immutable successor and fresh exact-hash reviews. B90 remains PROPOSED / NOT PUBLISHED / NOT FROZEN / NOT ADOPTED / TESTS NOT RUN / NO IMPLEMENTATION GO.

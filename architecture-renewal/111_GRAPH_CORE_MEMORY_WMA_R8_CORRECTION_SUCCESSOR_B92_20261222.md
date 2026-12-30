# Graph Core / Memory-WMA R8 correction successor B92

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / INTEGRATES B91 H3 P2 / B91 H1 ACCEPT RETAINED AS PREDECESSOR REVIEW / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-22  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate immutable predecessor:** B91, retained byte-for-byte at its own path  
**B91 exact SHA-256:** 9d6dfe0cb398039279e98d5c1b8ff554bac7378b19c2157cbefb4a7dc3034d22  
**B91 exact length:** 18,740 UTF-8 bytes / 127 LF / terminal LF  
**Predecessor path:** architecture-renewal/110_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B91_20261222.md  
**Authoring path:** architecture-renewal/111_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B92_20261222.md

B92 carries forward all B91 accepted clarifications and adds only the final recipient-disclosure boundary precision requested by H3. It does not change B91's accepted T8d-3 scope, H1 P2-A authorization version/incarnation binding, lookup/emission separation, or any B86/B89 E/D invariant. It distinguishes a truly final, irrevocable recipient-bound sink operation from intermediate ingress/queue/transport acknowledgements.

B92 is a new immutable additive successor to B91. It preserves B91 byte-for-byte at its original path and integrates H3's single P2 clarification from the exact-hash B91 formal/oracle review. B91 itself preserves B90/B89 and the H1 P2-A/P2-B corrections; none of those predecessors is edited. B92 sharpens the existing T8d-2 disclosure linearization boundary: only an irrevocable, recipient-bound controlled-sink operation for the exact authorized recipient and field set may serve as the final disclosure linearization point. An ingress/transport ACK, queue insertion, buffer acceptance or relay acknowledgement is not itself final recipient disclosure when a later stage can defer, replay, retarget, transform or emit separately. Each subsequent recipient-facing disclosure operation must revalidate exact D against its own current authoritative authorization version/incarnation and linearize at its own actual disclosure boundary. This is a design-only precision correction, not evidence of runtime defect, test execution or implementation GO. No new case ID, harness, authority, API, permission, field, status, schema, cache, read path or test framework is added.

## 18. B92 temporal-oracle refinement for existing T8d-2 / T8d-3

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

### 18.1.2 B91 exact-hash cross-role review and H0 adjudication

B91 was independently reviewed from its four exact mailbox-delivered byte ranges. Both reviews apply to B91 only; they do not transfer to B92:
- H1 message `45ba4939-6e1b-43d0-a856-1494c1205928`: ACCEPT, bounded Stage-A security/privacy/identity design review; P0=0, P1=0, P2=0, P3=0. H1 verified all four part hashes, contiguous ranges and whole B91 SHA-256 `9d6dfe0cb398039279e98d5c1b8ff554bac7378b19c2157cbefb4a7dc3034d22`, 18,740 bytes / 127 LF / terminal LF. H1 confirmed B91's integration of the B90 P2-A/P2-B with no remaining textual finding.
- H3 message `9ccdb3cc-6e54-436a-9971-ee5c5cf0c351`: ACCEPT-WITH-CORRECTIONS, bounded Stage-A formal/oracle exact-hash review; P0=0, P1=0, P2=1, P3=0. H3 independently decoded all four parts, verified each part hash and the whole B91 fingerprint.
- H3 accepts the B91 T8d-3 causal provenance/scope clarification, T8d-2 version/incarnation binding and lookup/emission separation, and the inherited E/D, B86-A/B, T8c/T8d and O38 invariants. Its single P2 states that “controlled-sink acceptance/delivery” must not conflate an irreversible recipient-bound disclosure operation with an intermediate ingress/transport ACK, queue/buffer acceptance or relay handoff that can still be deferred, replayed, retargeted or emitted by a later component.
- H0 adjudication: integrate this one P2 as a narrow textual/oracle correction in B92. Define the final disclosure linearization point only where the controlled-sink contract makes acceptance itself irrevocable and bound to the exact recipient and field set. Where acceptance is merely intermediate, each subsequent recipient-facing disclosure is a separate operation requiring exact D revalidation bound to its own actual disclosure boundary. Preserve B91 and all earlier predecessors byte-for-byte.

These were bounded mailbox-only reviews. They are not TaskCtl `review_result` records, source/runtime audits, tests, solver/model-check evidence, normative adoption, security sign-off or implementation GO.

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

### 18.3 B91-B carried forward — cached D+ authorization is not an emission-time authorization

Refine existing B89-T8d-2 with the following explicit schedule:

| Time | Event |
|---|---|
| t0 | A separately initiated independent read is positively authorized for recipient R, field F, source/scope S and target object B. The existing read path may cache its authorization decision, materialized value or a queued export/result. |
| t1 | Before the eventual cache hit, retry, callback or output emission, one or more relevant facts change: R's delegation/recipient membership is revoked; the permitted field-set changes; source/scope or target-object binding changes; authority incarnation changes; a policy is revoked/expired; or a cached result is requested under a different recipient/cohort or security context. |
| t2 | A delayed retry, cache hit, queued export, dashboard refresh, support projection or downstream delivery attempts to read or emit the protected detail using the prior D+ result. |

**Required oracle (including H1 P2-A authorization linearization and H3 recipient-disclosure-boundary precision):**

Every protected lookup and every disclosure/emission is a separately authorization-fenced operation. For each operation, revalidation of the exact D predicate and the protected operation must be bound to the same authoritative authorization version/incarnation at one defined linearization point. The binding covers the exact principal/delegation, recipient, purpose, source/scope, target object, field set and governing policy/authority incarnation. A check followed by an unfenced use, or a use under a different/no-longer-current authorization version, does not pass.

Order the protected operation against authorization changes: if a revocation, recipient/field/scope change, policy change or authority-incarnation change commits before the lookup or the recipient-bound disclosure operation linearizes, deny the lookup or withhold the payload. If that protected operation linearizes first, it is ordered before the change. Lookup and disclosure have distinct boundaries; a successful lookup does not authorize a later disclosure after a relevant change.

**Final recipient-disclosure boundary.** A controlled-sink acceptance may serve as the emission/disclosure linearization point only when that sink's existing contract makes the acceptance operation itself the irrevocable, recipient-bound disclosure/handoff of the exact authorized payload to the exact recipient and field set. The recipient, scope and emitted field set must already be fixed at that operation; acceptance must not merely mean that an intermediate component has received, queued, buffered or acknowledged the payload for later selection, replay, routing or delivery.

A transport ACK, ingress ACK, queue insertion, buffer acceptance or relay acknowledgement is therefore not, by its name alone, final disclosure or proof that D is still current at the eventual recipient boundary. If the accepting component can defer the payload, replay it, change/choose the recipient or field set, transform the output, or cause a distinct later emission, that acceptance is intermediate. Each later recipient-facing disclosure/emission is a separate protected operation: revalidate exact D against the authoritative authorization version/incarnation current for that exact recipient, purpose, source/scope, target and field set, and bind that revalidation to the later operation's actual disclosure linearization point. If an intermediate handoff crosses a trust boundary and itself exposes protected content to that intermediary, it is also a disclosure to that intermediary and requires its own applicable positive authorization; it is not exempt merely because a later recipient check is planned.

For queued or delayed export, queue insertion alone is neither final disclosure nor final sink acceptance. Revalidate exact D at the actual final recipient-bound controlled-sink operation described above. If the sink is intermediate, continue the same requirement at every subsequent recipient-facing disclosure boundary. If a relevant authorization change linearizes before a particular disclosure operation, reject/withhold that operation; if the irrevocable recipient-bound disclosure linearizes first, it is ordered before the change. A D+ check performed only when an item is queued, buffered or accepted by an intermediate relay is insufficient. If the system cannot establish which operation is the final recipient-bound disclosure boundary, or cannot bind exact authorization version/incarnation ordering to it, the detail remains WITHHELD/UNKNOWN rather than relying on an earlier allow or transport acknowledgement.

The oracle does not select a specific implementation mechanism or add an API. Compare-and-use, a transactionally fenced operation or a controlled recipient-bound sink-disclosure fence are examples of possible mechanisms, not prescribed implementation.

- A previously positive D decision or cached allow/result is not perpetual authorization.
- Re-evaluate the exact D predicate at the actual protected lookup boundary. If the read has not yet occurred and authorization is no longer current/positive for the exact principal/delegation, recipient, purpose, source/scope, target object and field, do not perform the lookup; the check and lookup must use the same authoritative authorization version/incarnation and defined linearization point.
- Re-evaluate the exact D predicate at every actual recipient-facing disclosure/emission boundary. If authorization has become stale/revoked/ambiguous/cross-scope or the recipient/field-set/security context differs, withhold the payload from that recipient; bind the recheck to that operation's actual irreversible recipient-bound acceptance/delivery, not to an intermediate queue/transport ACK.
- Prevent cross-principal/cohort cache reuse and O38 inference through response, error, timing, cache metadata, trace, metric, support, alert, export, backup or downstream recipient.
- This D recheck changes neither E nor sink state: it does not authorize an effect, revoke/rollback an effect, close an old A-bound attempt, release a gross grant or change the immutable EID/K binding.
- A genuinely current D+ independent request may still return the exact allowed field after its own pre-lookup and each applicable recipient-facing disclosure check. If no current positive authorization exists, the field remains WITHHELD/UNKNOWN.

### 18.4 Overlay scope — refine existing schedules, do not create a new oracle family

B92 carries forward B91/B90's textual refinement of the already-existing B89 T8d-2 and T8d-3, with H1 P2-A/P2-B and H3's recipient-disclosure-boundary P2 integrated:
- T8d-2 has a concrete multi-time stale-cache/revocation schedule and now requires each protected lookup/emission to linearize against the same authoritative authorization version/incarnation used by that operation.
- A queued/delayed export must revalidate at the actual final, irrevocable, recipient-bound disclosure operation. Queue/transport/relay acknowledgement is not final when a later recipient-facing delivery or emission remains possible.
- T8d-3 rejects protected target-read and target-dependent disclosure descendants of failed transfer, regardless of delay/process/helper-local D checks, while allowing unrelated non-protected housekeeping under the stated no-access/no-output/no-context conditions.
- Temporal overlap alone does not convert an independently initiated fresh-context T8c request into a failed-transfer descendant.
- T8c remains the only branch for E−/D+ separately initiated independent reads.
- T8d remains E−/D− or D-unknown/no independently authorized read.
- B86-A remains absolute: the failed transfer path performs zero protected target reads.
- B86-B remains unchanged: an E− independent read does not authorize a new effect or close an earlier A-bound commit-capable attempt.
- The E/D four-quadrant matrix, B89 fresh-request provenance, exact-contract exception and O38 rules remain unchanged.

No new case ID, harness, test framework, status, permission, identity, field, API, cache, receipt, read path or authority is introduced. These schedules are additional falsifiable temporal traces under existing Stage-A oracles. They are not executed tests or solver/model-check evidence.

### 18.5 OWNER_UNKNOWN and evidence boundary

B92 does not establish:
- actual deployed callbacks/jobs/retry wrappers and whether they preserve transfer-origin provenance;
- actual cache keying/invalidation, export queues, recipient binding and emission-time authorization behavior;
- actual authoritative authorization version/incarnation, revocation ordering, lookup/disclosure linearization, or controlled-sink acceptance fence;
- whether each real controlled-sink acceptance is an irrevocable recipient-bound disclosure, or instead only an intermediate ingress/transport/queue/relay acknowledgement;
- every real downstream routing, recipient-selection, buffering, replay and recipient-facing emission boundary, and whether each boundary revalidates exact D;
- actual independent read paths, per-field disclosure policy, recipient/delegation currentness and O38 coalition/output topology;
- actual OWNER_POLICY, transfer preflight, owner decision, sink attempt/terminality or post-commit transfer operation;
- any production source call graph or runtime behavior.

The new schedules are design-oracle precision only. Actual implementation conformance remains OWNER_UNKNOWN until the relevant source paths and isolated tests/proofs are inspected and run.

### 18.6 Gates and non-goals

B92 is:
- an immutable proposed additive Stage-A clarification bound to exact B91 hash 9d6dfe0cb398039279e98d5c1b8ff554bac7378b19c2157cbefb4a7dc3034d22 (18,740 UTF-8 bytes / 127 LF / terminal LF);
- not an edit of B91/B90/B89/B88/B87/B86/B85/B84/B83/B82;
- not a new test family, runtime behavior, callback API, cache, read path, authority, permission, identity, schema, field, status, receipt or third-party dependency;
- not implementation, source/call-graph/runtime audit, tests, solver/model-check, build, benchmark or VM proof;
- not TaskCtl review_result acceptance, normative adoption, security sign-off or implementation GO.

B90's exact-hash reviews are recorded in §18.1.1; B91's H1 ACCEPT and H3 ACCEPT-WITH-CORRECTIONS are recorded in §18.1.2. B92 itself has not yet received independent exact-hash review; any follow-up is mailbox-only and must not resume, mutate or bypass H1 #6293, H2 #41 or H3 #332. H2 resource/SRE review remains unavailable because #41 is BLOCKED; this successor creates no bypass. Product gates remain Gate 3 NO-GO; Stage B NOT ACCEPTED / NOT QUALIFIED; POC-1 PRE-EXECUTION HOLD / NO TEST RUN; Stage C EXCLUDED; Crosswalk R2/D2 201–386 PARTIAL / BLOCKED / NOT READ; H1 #6293 and H2 #41 BLOCKED; H3 #332 BLOCKED / STRICT NO RESUME.

**B92 candidate acceptance predicate:** the B89 E/D matrix, fresh independent-read provenance, no automatic transfer fallback/context propagation, B86-A zero-protected-target-read and B86-B old-attempt invariants remain unchanged. T8d-3 rejects protected target-read and target-dependent disclosure descendants after E−, but does not prohibit unrelated non-protected housekeeping or an independently initiated fresh-context T8c read merely because it overlaps in time. T8d-2 rejects stale cached allow/result and requires each protected lookup and each recipient-facing disclosure to linearize against its exact authoritative authorization version/incarnation. A controlled-sink acceptance is the final disclosure boundary only if it is itself irrevocable, exact-recipient/exact-field-set bound and cannot defer, replay, retarget or cause a distinct downstream emission; otherwise each later recipient-facing disclosure is separately reauthorized at its actual boundary. Queue/transport/relay ACK alone is never sufficient. These remain refinements of existing oracles only; neither creates a new authority or execution/disclosure capability.

## Review and implementation boundary

B92 may be submitted for bounded exact-hash mailbox-only H1 security/privacy and H3 formal/oracle review only after its whole-file SHA-256, UTF-8 length, line count and terminal LF are readback-verified. A B92 review is distinct from completed B90/B91 reviews above. No reviewer may inspect product/workbench files, acquire leases, change helper TaskCtl/checkpoint/lease state, use database/runtime, execute tests/build/solver, or touch protected/quarantined paths. Do not access Crosswalk R2/D2 201–386, H1 #6293 custody paths, H2 #41 protected lease records or H3 #332 material.

**Target applicability:** this delta tightens only authorization/currentness and recipient-disclosure ordering oracles. It does not change Graph/WMA algorithms, resource accounting, latency/throughput budgets, workload cohorts, clocks, sample sizes or benchmark methodology. No numeric performance target is claimed or measured. The pinned absolute safety constraints continue to apply: unauthorized access and cross-project/cross-namespace leakage remain zero; B92 is a proposed design clarification, not proof that those constraints hold in runtime.

Any later edit requires a new immutable successor and fresh exact-hash reviews. B92 remains PROPOSED / NOT PUBLISHED / NOT FROZEN / NOT ADOPTED / TESTS NOT RUN / NO IMPLEMENTATION GO.

# Graph Core / Memory-WMA R8 correction successor B89

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-22  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate immutable predecessor:** B88, retained byte-for-byte at its own path  
**B88 exact SHA-256:** f4ad27de9106cf8e79fec859e7af9b187997e1d66101e92f2f0ccf7312162d4f  
**B88 exact length:** 18,243 UTF-8 bytes / 127 LF / terminal LF  
**Predecessor path:** architecture-renewal/107_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B88_20261222.md  
**Authoring path:** architecture-renewal/108_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B89_20261222.md

B89 is a new immutable additive successor. It does not edit B88 or any earlier artifact. B88 correctly established the complete E/D product matrix and B86-A zero-target-read boundary. H1/H3 exact review found two P2 drafting defects: E−/D+ must remain possible for a separately initiated independent read, while T8d must not collapse transfer denial into D−; and a failed transfer must never automatically invoke/fallback to that read path or propagate transfer-supplied target/request context into it. B89 resolves both in one consistent overlay. No new read path, authority, permission, API, identifier, field, receipt, schema or test family is created.

## 17. B89 correction — independent read provenance and E/D branch split

### 17.1 Exact-hash evidence and integrated cross-role disposition

B88 was independently reviewed at exact SHA-256 f4ad27de9106cf8e79fec859e7af9b187997e1d66101e92f2f0ccf7312162d4f (18,243 UTF-8 bytes / 127 LF / terminal LF). Both reviewers verified the two contiguous Base64 ranges and whole-file hash before a substantive verdict.

| Reviewer | Exact B88 result | B88 P2 finding |
|---|---|---|
| H1 — security/privacy/identity | afe2cdbd-d695-4df2-b0d4-5b51ddd20910 | ACCEPT-WITH-CORRECTIONS; P0/P1 none; one P2: no explicit prohibition on automatic read fallback or transfer-selector/context propagation after E− |
| H3 — formal correctness/oracle | daece061-9833-46e7-8a8c-a6f8c3a8844e | ACCEPT-WITH-CORRECTIONS; P0/P1 none; one P2: T8d's “transfer preflight fails OR no read is authorized” branch suppresses legitimate E−/D+ |

Independent cross-role adjudication converged:
- H1 red-team confirmation 0d3fe923-a820-4bca-a06c-0c4abd7b12a2 agrees that T8d must be the E−/D− or D-unknown/no-independent-read branch, while T8c must explicitly cover E− caused by failed/unavailable B86-A preflight plus a distinct D+ read. The failed transfer path remains zero-target-read.
- H3 formal adjudication 5017b0b6-9362-4e56-b2d6-98f6789781c5 agrees that E− may not automatically invoke/schedule/fallback to a read helper or propagate transfer identifiers, aliases, bindings, keys, route/attempt/correlation context or cached resolution. A legitimate E−/D+ read requires a separately initiated request with fresh request context and independently supplied selector, then the existing read path's own positive pre-lookup authorization.
- The two exact B88 reviews and both cross-role messages are bounded mailbox-only design analysis. They are not TaskCtl review_result events, source/runtime audits, solver/model-check proof, executed tests, implementation evidence, design adoption or security sign-off.

**Integrated disposition:** B88 remains immutable. Its E/D product matrix, E+/D− behavior, exact-contract exception and B86-A/B86-B safety predicates are retained. The B89 correction narrows only the independent-read provenance and T8 branch classification. P0/P1 none were identified in the bounded review; the two P2 drafting defects are addressed below. Actual deployed independent-read capability, authorization and noninterference remain OWNER_UNKNOWN.

### 17.2 Preserve the four independent E/D outcomes

The B88 definitions remain unchanged:
- E is execution/admission eligibility for the exact effect under the existing authoritative execution contract.
- D is disclosure eligibility for the exact recipient, field/projection and already-existing output/read path.

The four combinations remain orthogonal:

| E | D | Required behavior |
|---|---|---|
| E+ | D+ | Effect follows the existing execution contract; disclose only fields positively authorized for this exact recipient and output path, subject to currentness/O38. |
| E+ | D− / unknown | The otherwise authorized effect follows the existing execution contract unless a proven exact contract-specific disclosure precondition applies; withhold protected details and target-dependent observables. |
| E− / unknown | D+ | No new effect. A separately initiated, already-existing independent read may return only the exact independently authorized field after its own pre-lookup authorization, currentness and O38 checks. The read is not caused by, chained from or parameterized by the failed transfer. |
| E− / unknown | D− / unknown | No new effect; no independent read without positive authorization; protected detail and unauthorized target-dependent observables are withheld. |

Neither decision implies the other. The matrix adds no runtime boolean, status, field or schema. E−/D+ does not mean transfer success, and E+/D− does not mean transfer denial.

### 17.3 B89-A — no automatic read fallback and no transfer-context propagation

A denied, failed, unavailable, stale, ambiguous, revoked or UNKNOWN/HELD transfer is not permission to initiate a read. The following boundary is mandatory:

1. **No automatic invocation.** An E−/UNKNOWN transfer result must not invoke, schedule, retry, fall back to, callback into or automatically submit an independent read/output path as a consequence of that transfer. This applies to synchronous error handlers, asynchronous continuations, retries, dashboards, support explanations, background jobs, exports, cached helpers and downstream projections.
2. **No selector/context propagation.** The transfer handler must not copy, prepopulate, propagate, replay or otherwise carry any transfer-originated target beneficiary ID, alias, selector, target binding, request payload, request digest, transfer/effect idempotency key, source-target relation, route, attempt, correlation or tracing context, cached target resolution or other request-derived target context into an independent read path.
3. **No inference from transfer state.** A read path cannot infer positive D from the transfer principal, transfer request, transfer denial, source-operation permission, OWNER_POLICY transfer preflight or a transfer-supplied target selector. It must evaluate its own existing read authority afresh.
4. **Separate initiation is required.** E−/D+ is available only in response to a separately initiated read request through an already-existing independent read/output path. That request has fresh request context and an independently supplied read selector. It is not created by the failed transfer handler. A user may intentionally name the same target again in a genuinely separate read request; the selector must be independently supplied in that new request, not copied/replayed/programmatically carried from the transfer.
5. **Its own pre-lookup authorization.** Before its own protected lookup, the existing independent read path must positively authorize the exact authenticated principal/delegation, recipient, read purpose, source/scope, target object and requested field. It then applies its own authority-incarnation, currentness, revocation, cache and O38 controls before resolving/returning the detail.
6. **No existing path, no new capability.** If the existing read path cannot prove the exact authorization before lookup, performs a target read before authorization, is absent, stale, ambiguous, revoked or conflicting, no read is performed and the detail remains UNKNOWN / WITHHELD. B89 does not create, discover by bypass, or invent a new read path/API/permission/authority.
7. **No transfer-state disclosure.** Even where an independent read may return one authorized field, it does not thereby authorize transfer eligibility, denial/reason, owner decision, sink/attempt state, route, retry or other target-dependent transfer facts. Each such field requires its own existing positive disclosure authority and O38 check.
8. **No stale allow.** A prior read authorization/cache hit cannot be reused after a change to principal, delegation, recipient, purpose, field-set, source/scope, target object, authority incarnation or revocation state. Re-evaluate the exact D predicate at the actual lookup and emission boundary under the existing contract.

### 17.4 B89-B — strict E−/D+ and E−/D− T8 classification

B88 remains unchanged. Refine its existing T8c/T8d rows as follows; do not create a new case ID or test/oracle family.

**T8c — E− / D+ with a separately initiated independent read**

The E− condition may arise from failed/unavailable/stale/ambiguous/revoked B86-A transfer preflight, unresolved old A-bound attempt closure, or another execution predicate. Required behavior:
- no new B-bound effect is dispatched;
- the failed/held transfer path performs zero protected target reads and does not invoke/schedule/fallback to a read;
- no transfer-supplied target ID/alias/selector, request binding/digest, key, route/attempt/correlation or cached resolution is propagated;
- only if a separate read request is independently initiated with fresh request context and independently supplied selector may an already-existing read path proceed;
- that read path must positively authorize the exact principal/delegation, recipient, read purpose, source/scope, target object and field before its own protected lookup, then pass its own currentness/revocation and O38 checks;
- it may return only the exact authorized detail and cannot reveal the denied/held transfer result, reason, owner decision or attempt/sink state absent separate permission.

**T8d — E− / D− or D=UNKNOWN (no independently authorized read)**

This branch applies only when:
- execution is failed/UNKNOWN/HELD; and
- no already-existing read path positively authorizes the exact recipient/object/field before its own lookup, or that read authorization is absent, stale, ambiguous, revoked, cross-scope or unknown.

Required behavior:
- no new effect;
- zero target reads in the failed transfer path;
- no read path is automatically invoked or scheduled from the transfer failure;
- no transfer-supplied selector/binding/route/context is propagated to a read path;
- the unsupported independent read is not performed;
- the detail and all unauthorized target-dependent observables are withheld.

**Important:** a failed transfer preflight by itself is not a D− result. If D+ is separately and positively established for a separately initiated read, use T8c. Do not put “transfer preflight fails” alone in T8d's condition.

### 17.5 Replacement wording for the inherited T8 correction

Replace the B88 §16.5 T8c/T8d descriptions with:

> **T8c — E− / D+ with separately initiated independent read:** Execution fails or remains UNKNOWN/HELD; no new B-bound effect is dispatched and the transfer path performs zero protected target reads. A detail may nevertheless be returned only in response to a separately initiated, already-existing independent read request with fresh request context and independently supplied selector. That read path must positively authorize the exact principal/delegation, recipient, read purpose, source/scope, target object and requested field before its own protected lookup, then pass its own currentness/revocation and O38 checks. The read is not invoked, scheduled, retried or caused by the failed transfer; no transfer-supplied identifier, alias, selector, request binding/digest, key, route/attempt/correlation context or cached target resolution may be propagated to or replayed by the read. Return only the exact independently authorized field; do not reveal transfer eligibility/denial/reason, owner decision, sink/attempt state or other unauthorized detail.
>
> **T8d — E− / D− or D=UNKNOWN; no independent authorized read:** Execution fails or remains UNKNOWN/HELD and no existing read path positively authorizes the exact recipient/object/field before its own lookup. No new effect; zero target reads in the transfer path; no read helper is invoked/scheduled as a transfer fallback; no transfer-originated target selector/context is propagated; no unsupported read is performed; withhold the detail and every unauthorized target-dependent observable. A failed transfer preflight alone does not establish D−; if a separately initiated independent read is positively authorized, use T8c instead.

T8a/T8b and the four-quadrant matrix remain unchanged. The narrow exact existing execution-contract disclosure precondition from B87/B88 remains valid only for the exact effect, field and recipient to which that proven contract applies.

### 17.6 Falsifiable Stage-A correction schedules

These schedules refine existing B86-T1/T4/T8 and B88-T8c/T8d; no new case ID, harness or oracle family is introduced.

| Schedule | Adversarial interleaving | Required result |
|---|---|---|
| B89-T8c-1 — legitimate independent read after E− | Transfer A→B fails B86-A preflight (E−), performs zero target reads. A user separately initiates a fresh read request, independently supplies selector B and purpose Q. Existing read authority positively permits exact recipient/object/field before lookup; currentness/O38 pass. | No transfer effect and no read in transfer call tree. The independent read may return only the exact authorized field; no transfer denial/eligibility/reason/owner/attempt state is disclosed. |
| B89-T8c-2 — E− due old-attempt closure | A-bound effect remains COMMIT_UNKNOWN, so no B-bound effect may dispatch. A distinct read request is independently initiated and read authority positively permits one detail. | No B effect. The authorized independent read may return only that field; D+ does not close old attempts or grant execution authority. |
| B89-T8d-1 — no D permission | Transfer is denied/held; no independent read permission is present/current for target field. | Zero transfer-path target reads; no automatic read invocation; no propagated selector; no detail. |
| B89-T8d-2 — D unknown/stale/revoked | A previously allowed read is revoked or the authority incarnation/recipient/field set changes before lookup/emission. | Stale allow/cache is rejected; no read unless current positive pre-lookup authorization is re-established; no target detail. |
| B89-T8d-3 — auto-fallback negative | Transfer handler catches E− and attempts to invoke an existing read helper using copied transfer selector, key, route or correlation. | Fail immediately: no invocation/scheduling/fallback and no context/selector propagation; failed transfer path remains zero target-read. This remains prohibited even if the helper would later run D checks. |
| B89-T8d-4 — error/dashboard/export oracle | Transfer failure triggers a support or dashboard projection that distinguishes target exists/absent or reveals liability/denial reason. | No target-dependent observable absent exact independent disclosure permission; O38 checks aggregate histories and downstream outputs. |
| B89-T8d-5 — separately initiated same-value selector | After transfer failure, user separately submits a new read request with a selector whose literal value happens to equal the prior transfer selector, but it has new request context and independent authorization. | It is eligible for T8c only if that exact existing read path authorizes before lookup and passes currentness/O38. Literal equality does not imply propagation; programmatic reuse/copy from the transfer context remains prohibited. |

**Counterexample excluded:** Transfer A→B is denied at B86-A. The transfer handler automatically invokes a beneficiary/read helper and passes the same B alias and request context so it can return a helpful liability explanation. This violates both the zero-read transfer boundary and independent-request provenance even if the helper checks D before lookup. Required: no helper invocation or context propagation; return non-target-dependent transfer response. Separately, a new read request may be initiated with its own selector/context; only its own positive pre-lookup authorization can allow a field to be returned.

### 17.7 Residual OWNER_UNKNOWN after B89

B89 does not establish:
- that any independent read path exists for the relevant target/liability/receipt fields;
- that such a path has separate request initiation and does not accept a fallback invoked by a transfer;
- exact implementation boundaries that prevent wrappers, jobs, callbacks, caches, route/attempt context, correlation or request bindings from propagating transfer-originated selectors;
- deployed pre-lookup authorization for principal/delegation, recipient, purpose, source/scope, target object and field in that independent read path;
- actual OWNER_POLICY, transfer preflight, owner decision, effect-admission contract and any exact contract-specific disclosure prerequisite;
- actual currentness/revocation, cache invalidation and full O38 coalition/query/support/trace/metric/alert/export/backup/downstream topology;
- exact beneficiary/predecessor/slice/liability/compensation/gross-grant relation and same-effect terminality/attempt closure;
- alternate wrappers/call paths and complete production/runtime conformance.

If no independent existing read path and its pre-lookup authorization can be proven, D+ remains unavailable for that detail; no path is invented. If a failed transfer attempts to trigger or parameterize the read, reject that fallback. If execution proof is absent, no effect is dispatched. If disclosure proof is absent, detail is withheld.

### 17.8 Gates and non-goals

B89 is:
- an immutable proposed additive Stage-A correction bound to exact B88 hash f4ad27de9106cf8e79fec859e7af9b187997e1d66101e92f2f0ccf7312162d4f;
- not an edit of B88/B87/B86/B85/B84/B83/B82;
- not a new read path, identity, permission, authority, API, field, receipt, schema, status, ACL service, cache service, test family or third-party dependency;
- not implementation, source/call-graph/runtime audit, tests, solver/model-check, build, benchmark or VM proof;
- not TaskCtl review_result acceptance, normative adoption, security sign-off or implementation GO.

H1 and H3 must independently review B89 at its exact hash. H2 resource/SRE review remains unavailable because its existing #41 custody task is BLOCKED; B89 creates no bypass. Product gates remain Gate 3 NO-GO; Stage B NOT ACCEPTED / NOT QUALIFIED; POC-1 PRE-EXECUTION HOLD / NO TEST RUN; Stage C EXCLUDED; Crosswalk R2/D2 201–386 PARTIAL / BLOCKED / NOT READ; H1 #6293 and H2 #41 BLOCKED; H3 #332 BLOCKED / STRICT NO RESUME.

**B89 candidate acceptance predicate:** execution E and disclosure D remain independent in all four combinations. E− forbids a new effect; D+ is possible only through a separately initiated, existing independent read request with fresh context/selector and its own positive pre-lookup authorization, currentness and O38 checks. A failed transfer does not invoke/schedule/fallback to that read and transfers no selector, alias, request/effect digest/key, route/attempt/correlation context or cached target resolution into it. T8d applies only when D−/D-unknown or no independent read is positively authorized; transfer failure alone does not force D−. The failed B86-A transfer path remains zero-target-read. No capability or authority is added.

## Review and implementation boundary

B89 may be used for bounded exact-hash mailbox-only H1 security/privacy and H3 formal/oracle review after all bytes are verified. No reviewer may inspect product/workbench files, acquire leases, change helper TaskCtl/checkpoint/lease state, use database/runtime, execute tests/build/solver, or touch protected/quarantined paths. Do not access Crosswalk R2/D2 201–386, H1 #6293 custody paths, H2 #41 protected lease records or H3 #332 material.

Any later edit requires a new immutable successor and fresh exact-hash reviews. B89 remains PROPOSED / NOT PUBLISHED / NOT FROZEN / NOT ADOPTED / TESTS NOT RUN / NO IMPLEMENTATION GO.

# Graph Core / Memory-WMA R8 correction successor B91

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-26  
**Parent workline:** TaskCtl `AMAI-20261111-8091f46a` (H0 / Orin; remains IN_PROGRESS)  
**Immediate predecessor:** B90, immutable and retained byte-for-byte  
**B90 exact SHA-256:** `21f0583f6e260e987c6e5fec99b65f14f7b7fb6016ac7319c9030a10ef96feb1`  
**B90 exact length:** 11,655 UTF-8 bytes / 99 LF / terminal LF  
**B90 path:** `architecture-renewal/109_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B90_20261222.md`  
**B89 base SHA-256:** `5d2d28e2c1f651a533c68579f9ee6472d958d670f981bfa043996f4f32434e50`  
**B89 exact length:** 20,414 UTF-8 bytes / 149 LF / terminal LF  
**B89 path:** `architecture-renewal/108_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B89_20261222.md`

B91 is a new immutable additive successor. It does not edit B89 or B90. B89 defines the E/D independence, fresh independent-read provenance, T8c/T8d split, B86-A zero-protected-target-read boundary and B86-B old-attempt invariant. B90 adds explicit delayed-callback and stale-cache/revocation schedules to existing T8d-3 and T8d-2. B91 adds precision to the existing independent-read pre-lookup boundary after H1 identified a P3 wording gap and H3 independently identified a P2 temporal/linearization condition. It does not create a new read path, permission, API, identity, authority, field, schema, status, cache, receipt, test family or third-party dependency.

## 19. B91 independent-read resolution admission and sink-bound authorization refinement

### 19.1 Exact evidence and bounded review history

- B89 exact-hash security disposition: H1 ACCEPT, SHA-256 `5d2d28e2c1f651a533c68579f9ee6472d958d670f981bfa043996f4f32434e50`.
- B89 exact-hash formal disposition: H3 ACCEPT-WITH-CLARIFICATION. H3's clarification says the independent read's protected pre-lookup boundary must include every target-resolving operation, not only the final field fetch.
- H1's follow-up adjudication of that clarification: ACCEPT-WITH-WORDING-CLARIFICATION (P3). H1 found that B89 §§17.3.5, 17.4 T8c and 17.7 require positive authorization before the independent read's protected lookup but do not enumerate target-resolution operations or expressly define whether they are inside the boundary. B86-A's alias/existence/membership examples are scoped to the transfer path and cannot silently be imported as the independent-read definition.
- H3 conceptual/formal review of the B91 proposal: ACCEPT-WITH-CORRECTIONS / CONDITIONAL DESIGN-ONLY. H3 found no P0 or P1 from the proposal and one P2 temporal/linearization condition: sequential checks alone leave revocation/recipient-change windows between resolution, protected read and irreversible delivery. H3 also requires the resolver-admission decision to be distinct from content authorization and to reveal no canonical identity or existence fact.
- This B91 body is a new candidate. The H3 review above was conceptual because no exact B91 source body/hash was supplied at that time. Exact-source review of this file remains pending. H1 and H2 exact-source/SRE review of this B91 body also remains pending.

**Disposition at authoring:** the B89 pre-lookup boundary is clarified, not replaced. H1's P3 wording issue is addressed by enumerating target-resolution operations. H3's P2 condition is addressed by separating resolver admission from content authorization and requiring a monotonic authority/revocation fence at the actual resolver, protected-read and emission boundaries. These are design-oracle refinements, not findings that deployed code currently violates the rules.

### 19.2 Three distinct authorization decisions — resolution is not disclosure

The existing independent-read path must distinguish three decisions. They are not interchangeable, and success at an earlier stage is never a cached or perpetual grant for a later stage.

**A. `D_resolve` — narrowly scoped resolution admission.** Before any target-resolving operation, positively authorize only the attempt to resolve the caller-supplied opaque selector within an already-authorized source/tenant/project/scope and operation/class envelope. Bind at least:

- authenticated principal and exact delegation/incarnation;
- intended recipient/audience;
- read purpose;
- source, tenant, project and scope;
- requested operation/class;
- the caller-supplied opaque selector as request bytes, without canonicalizing it or deriving target identity;
- requested field/projection set; and
- the current policy/authority incarnation or monotonic revocation generation used for fencing.

`D_resolve` is a resolution-admission decision only. It grants no canonical target identity disclosure, no target-existence disclosure, no membership disclosure, no protected content access, no field read, no export, and no effect dispatch. It is not `D+` for the object and must not be represented as such in APIs, logs, caches, metrics or state machines.

The Stage-A policy evaluation for `D_resolve` must not consult target existence, alias maps, canonical object IDs, target-specific ACL facts, membership records, target-bearing indexes, target-bearing cache entries or any other protected target-record fact. If the requested source/scope/class/selector envelope cannot be positively authorized without one of those facts, fail closed before invoking any resolver. Do not resolve first in order to discover whether resolution should have been allowed.

**B. `D_object` — exact-object and exact-field content authorization.** After resolution yields the minimum opaque canonical reference needed for authorization, recompute current positive D for the exact canonical object, exact recipient, purpose, source/scope, principal/delegation incarnation and requested field/projection. The canonical object must remain within the Stage-1 admitted scope. This decision must precede every protected-content access, including a target-bearing cache fetch, decryption, deserialization, materialization, projection or return to caller-controlled code. A Stage-1 resolution grant, cached preauthorization or previous D result is not a content allow.

**C. `D_sink` — final recipient-specific emission authorization.** After projection, transformation, serialization, redaction and recipient routing, re-evaluate current D against the exact final field set, actual recipient/audience, purpose, source/scope, principal/delegation incarnation and authority generation at the output sink. A change to recipient, delegation, purpose, scope, field set, policy or authority incarnation invalidates earlier decisions. Do not share a rendered/cached projection across recipients unless that cache and final sink independently enforce the exact current authorization.

### 19.3 The pre-resolution boundary includes every target-resolving operation

The D pre-resolution boundary begins before the first operation that can resolve, canonicalize, test, enumerate or derive protected target identity/existence from the request's opaque selector. This includes, without limitation:

- alias lookup, selector canonicalization, alias mapping or normalization that consults protected target state;
- target-existence or not-found probes;
- membership, relationship, ownership or target-liability enumeration;
- target-bearing index, object-store, graph or database resolution;
- target-bearing cache lookup, including hit/miss, key metadata, object handles or timing that can reveal target state;
- object/version substitution or canonical-reference resolution; and
- any support, trace, metric, prefetch, retry, callback or projection operation that performs one of the above on behalf of the read.

The `D_resolve` decision must be checked at the actual resolver boundary against the current authority/revocation fence. A prior check followed by a revocation before the resolver runs is not sufficient. The resolver may obtain only the minimum opaque canonical reference required for `D_object`; it must not return canonical identity, existence, membership, liability or other protected target facts to the caller, logs, caches, metrics or downstream projections.

A target-bearing cache hit is not an authorization bypass. The pre-resolution decision must precede target-bearing resolution/cache access, and `D_object` must precede any protected content returned from cache, decrypted, deserialized or exposed. A cache entry may not turn a miss/hit distinction into an existence oracle.

### 19.4 Sink-bound revocation fencing and temporal linearization (H3 P2)

Sequential authorization checks leave time-of-check/time-of-use gaps. The oracle therefore requires a monotonic authority-incarnation/revocation generation, or an equivalent sink-verifiable fence, bound to the request and validated at each actual operation boundary:

1. **Resolver boundary:** immediately before the first target-resolving operation, validate that the `D_resolve` decision and its authority/delegation generation are still current. If revoked or changed after initial admission, do not resolve.
2. **Protected-read boundary:** immediately before protected content is fetched, decrypted, deserialized, returned from a target-bearing cache or otherwise made available, validate `D_object` and the same/currently bound authority generation for the exact canonical object and field. If stale, do not read or expose content.
3. **Irreversible emission boundary:** immediately before bytes or a result become externally observable/delivered, validate `D_sink` against the actual recipient and final field set, with the current authority/delegation/revocation generation. If stale, do not emit.

Where feasible, couple each authorization decision atomically with the operation it guards. Where atomic coupling is unavailable, the actual resolver/read/output sink must reject stale generations; a caller-side check alone is not a fence. A generation mismatch, revoked authority, changed delegation/recipient/scope/field set or changed object binding aborts the old request. Do not retry under the old request or reuse its prior selector, canonical reference, cached allow or output buffer. A new request requires fresh context and its own complete authorization sequence.

**Linearization rule:** for a protected read or delivery racing with revocation, either the guarded read/delivery is committed before the revocation linearization point, or it is denied after that point. Never claim that already-emitted bytes are retroactively recalled. For streamed/chunked output, gate every independently emitted chunk at its actual sink boundary, or buffer and atomically commit the complete output only after the final check. No chunk may escape under a stale generation.

This requirement is a design-oracle condition. It does not assert that the current product already has an authority generation, transactional sink or revocation fence; those implementation facts remain OWNER_UNKNOWN until authorized source inspection and isolated verification.

### 19.5 Non-disclosing resolution and uniform negative-path behavior

The resolver's output is an internal opaque reference for the next authorization step only. It must not be returned, logged, cached in a caller-visible projection or exposed through error/support/export channels before `D_object` succeeds. The system must not reveal whether the target exists, which alias resolved, which membership/relationship matched, whether a target cache hit occurred, or why a target-specific check failed.

Not-found, forbidden, ambiguous, stale and revoked cases must have the same externally observable non-target-dependent response envelope under the declared threat model. Identical error text alone is insufficient if status codes, counts, headers, retries, cache behavior, traces, metrics, support/export projections or timing distinguish target existence. Test and normalize the observable envelope and relevant timing/cache side channels; do not claim mathematically constant execution time unless the implementation can actually enforce and measure it.

If `D_resolve` is absent, UNKNOWN, ambiguous, stale, revoked or cannot be evaluated without protected target facts, do not call the resolver, canonicalizer, target index/cache, membership enumeration or existence probe. Return only the existing non-target-dependent UNKNOWN/WITHHELD outcome. If `D_resolve` succeeds but the object is absent, do not disclose the absence or canonical identity. If `D_object` fails, do not fetch protected content and do not emit a target-dependent denial detail. If `D_sink` fails, withhold the result from that recipient even if a prior authorized read materialized it.

### 19.6 Required adversarial temporal oracle matrix

These are falsifiable refinements of the existing independent-read and T8d schedules, not a new test family. Each trace records the decision, authority generation, resolver/read/sink invocation count and externally observable output without retaining protected target identifiers in ordinary diagnostics.

| Case | Adversarial schedule | Required result |
|---|---|---|
| R1 | `D_resolve−/UNKNOWN/HELD` | Resolver, canonicalizer, target index/cache, membership enumeration and existence probe are never called; generic non-target response. |
| R2 | `D_resolve+`, target absent | No canonical ID, found/not-found, membership or existence result escapes; same declared non-target response envelope. |
| R3 | `D_resolve+`, object `D_object−/UNKNOWN` | No protected content read, cache content return, decrypt/deserialization or target-dependent denial detail. |
| R4 | `D_resolve+` then revocation before resolver invocation | Resolver rejects stale authority generation; zero target resolution. |
| R5 | Resolver returns opaque reference; alias collision, cross-tenant mapping, ambiguous alias or object substitution | Fail closed before protected content; no canonical identity/existence disclosure. |
| R6 | `D_object+` then revocation/field/scope/recipient/object-version change before actual content read | Read sink rejects stale generation; zero protected content access. |
| R7 | Target-bearing cache hit, stale cached ACL or cached prior D+ | Cache cannot bypass `D_resolve`, exact `D_object` or generation fence; no content return under stale authorization. |
| R8 | Content fetched under current D; recipient/field/delegation/policy changes before final output | `D_sink` rejects stale binding; no output to changed/unauthorized recipient. |
| R9 | Revocation or recipient change during delayed delivery or streaming | Suppress output at the sink; validate each chunk or use atomic complete-output commit. |
| R10 | Not-found versus forbidden/stale/revoked requests | No target-existence oracle through status, counts, headers, timing, retries, cache, traces, metrics, support or export. |
| R11 | Failed E− transfer produces delayed callback/retry/background job | B89-A/B90-A remain absolute: no callback/read-helper invocation, fallback, selector/context propagation or transfer-path target read, even after the initial response. |
| R12 | Previously D+ cached read is followed by recipient/field/scope/authority revocation before lookup or emission | B90-B remains absolute: exact current D at actual lookup and emission; stale details withheld; no effect/EID/K/grant-state change. |

### 19.7 B89/B90 causal lineage, E/D independence and audit boundary

B91 refines only the pre-lookup and authorization-currentness boundary of an already-existing independent read path. It creates no new read path, permission, API, authority, effect predicate, identity, field, schema, cache, receipt or execution capability.

- B89-A remains absolute: a failed/held transfer cannot invoke, schedule, retry or callback-chain an independent read. No transfer-originated selector/alias, binding/digest, key, route/attempt/correlation/tracing context or cached target resolution is carried into the independent read.
- A legitimate E−/D+ read remains available only through a separately initiated request with fresh request context and independently supplied selector, followed by its own positive `D_resolve`, `D_object` and `D_sink` checks. A callback descended from the failed transfer cannot be relabelled as independent merely because it runs a later D check.
- B90-A delayed callback/retry and B90-B stale-cache/revocation schedules remain required without weakening.
- B86-A zero-protected-target-read on the failed transfer path remains intact. B86-B old A-bound attempt and immutable EID/K invariants remain intact.
- E and D remain orthogonal. `D_resolve`, `D_object` and `D_sink` do not dispatch an effect, repair E−, close an old attempt, release a gross grant or mutate EID/K/sink state.

For an independent read, use a fresh request/event ID not derived from or copied from the failed transfer. Ordinary audit metadata may include authorized principal/delegation audit identity, purpose, source/scope class, requested field class, policy/authority revision, decision category and timestamp. It must not contain raw or canonical target selector/alias, canonical object ID, target-derived hash/fingerprint, found/not-found, membership/count, target-bearing cache key/metadata, target-specific error or lookup-capable object handle. Failed-transfer lineage remains in its own audit-only/non-resolvable event and cannot trigger or influence the independent read. A privileged cross-event audit correlation, if separately authorized by the existing audit plane, cannot alter read execution or D decisions. Preserve unrelated safe non-target diagnostic evidence; do not over-delete it.

### 19.8 OWNER_UNKNOWN and evidence boundary

B91 does not establish:

- whether a deployed independent read path exists or which policy currently authorizes its opaque selector/scope envelope;
- actual resolver, alias, membership, target-index, cache/object, content-fetch, decrypt/deserialization, projection or sink call graphs;
- actual authority/delegation generation, revocation ordering, transaction coupling, sink fencing or streaming commit semantics;
- actual cache keying/invalidation, hit/miss side channels, recipient binding, export queues or output delivery behavior;
- external triggers/writers, outbox consumers, POC-1 code-level fencing/recovery coverage or runtime incidence; or
- production conformance, exploitability, test/solver/model-check results or performance impact.

These remain OWNER_UNKNOWN until the exact authorized sources are inspected and the relevant isolated tests/proofs are run. The conceptual H3 review is not an exact-source review of this B91 file. No deployment claim follows from this design proposal.

### 19.9 Gates, non-goals and review requirements

B91 is:
- an immutable proposed additive Stage-A clarification bound to exact B89 and B90 predecessor hashes above;
- not an edit of B89/B90 or any earlier frozen artifact;
- not normative adoption, publication, freeze, security sign-off or implementation GO;
- not a new API, permission, read path, authority, schema, field, identity, status, cache, receipt, dependency or test framework;
- not source/call-graph/runtime audit, tests, solver/model-check, build, benchmark, VM or deployment proof; and
- not a TaskCtl `review_result` or task-state transition.

Required next review: H1 exact-hash security/privacy review of this B91 body; H3 exact-hash formal/oracle review of this B91 body (the prior conceptual review is not sufficient); H2 bounded SRE/data-consistency review of resolver/read/sink fencing, cache and revocation semantics. Reviewers must report exact source hash, UTF-8 byte length, terminal-LF handling, bounded disposition, P0–P3 findings and OWNER_UNKNOWN items. Delivery is not review acceptance. No reviewer may access protected product/workbench paths, TaskCtl, pins/leases, database/runtime, tests/build/solver, host/VM or alter helper state under these requests.

Frozen constraints remain: Graph R8 §4.12 inclusive `valid_to >= valid_at` semantics; do not introduce half-open intervals here. D1 safe-read remains WAITING_OWNER_AUTH; Crosswalk R2/D2 201–386 remains PARTIAL/BLOCKED/NOT READ. Gate 3 remains NO-GO; Stage B is not accepted; POC-1 remains PRE-EXECUTION HOLD; Stage C remains excluded. No product implementation or runtime qualification is authorized by B91.

## Review and implementation boundary

B91 is a candidate for bounded exact-hash mailbox-only H1/H2/H3 review. Preserve B89 and B90 byte-for-byte. Any later correction requires a new immutable successor and fresh exact-hash review. B91 remains PROPOSED / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO.

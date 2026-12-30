# Graph Core / Memory-WMA R8 correction successor B87

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-22  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate immutable predecessor:** B86, retained byte-for-byte at its own path  
**B86 exact SHA-256:** 372a31f3c83070232988619c1ca2329c04a85c52bab8923e5797bfb548441ed2  
**B86 exact length:** 30,933 UTF-8 bytes / 165 LF / terminal LF  
**Predecessor path:** architecture-renewal/105_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B86_20261222.md  
**B87 canonical publication:** NOT PUBLISHED / not frozen; this is a managed authoring-worktree candidate only  
**Authoring path:** architecture-renewal/106_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B87_20261222.md

> B87 is a new immutable additive successor. It does not edit B86 or any earlier artifact. B86 and its B85 predecessor remain exact, separate artifacts. B87 resolves one B86 P2 wording ambiguity identified independently by H3 and H1: audience-specific permission to disclose protected details is a separate gate from permission to execute/transfer the effect. Missing disclosure permission withholds the affected detail and target-dependent observables; it does not by itself veto an otherwise authorized effect. The only exception is a proven, already-existing authoritative execution contract that expressly makes the exact disclosure to the specified recipient a precondition of this exact effect. No such dependency is inferred or created here.

## 15. B87 correction — separate execution eligibility from audience-specific disclosure eligibility

### 15.1 Exact-hash evidence and integrated disposition

B86 was independently reviewed at exact SHA-256 372a31f3c83070232988619c1ca2329c04a85c52bab8923e5797bfb548441ed2 (30,933 UTF-8 bytes / 165 LF / terminal LF). Both reviewers verified the two contiguous Base64 ranges and whole-file hash before a substantive verdict.

| Reviewer | Exact B86 result | Disposition before B87 |
|---|---|---|
| H1 — security/privacy/identity | 20023ccb-0bde-43c4-9361-a161e5a69fa1, followed by cross-role adjudication aa11205f-5de3-40e8-9b0e-9a5dc24d025f | Initial ACCEPT was explicitly superseded by ACCEPT-WITH-CORRECTIONS after adjudicating H3's P2; P0/P1 none; one P2 on execution/disclosure separation |
| H3 — formal correctness/oracle | 668f8ec0-c0a5-4e7d-a209-fcd869896864 | ACCEPT-WITH-CORRECTIONS; P0/P1 none; one P2 on execution/disclosure separation |

H1 confirmed that B86 §14.3.8, T8, §14.6 and §14.7 could be read as making disclosure authorization a prerequisite to execution. H3 identified the same issue independently. Both agree that B86-A (preflight before protected target access) and B86-B (immutable binding plus old-effect closure) remain substantively sound. B87 addresses only the disclosure/execution ambiguity. It adds no authority, identifier, field, status, schema, API, receipt, ACL service, cache service, test family or third-party dependency.

### 15.2 Two independent decisions

The design must distinguish:

**Execution/admission decision.** Whether the exact transfer/compensation effect may become commit-capable is determined only by the existing authoritative execution contract and its applicable preconditions. For the B86-A/B86-B case, these include:
- authenticated principal and existing delegation;
- exact source-operation permission;
- current OWNER_POLICY transfer preflight over principal/delegation, exact transfer class, source scope and opaque requested target scope, before any protected target lookup;
- target canonical identity and authority incarnation resolved only after successful preflight;
- exact positive existing owner decision for the predecessor slice/effect;
- both source-side and target-side liability dispositions;
- immutable target/decision/request/effect binding before the first commit-capable attempt;
- terminal resolution and closure of every earlier attempt/descendant that could still commit for the same predecessor/liability obligation;
- any additional preconditions expressly imposed by the existing authoritative effect contract.

These are execution controls. A general permission to read a beneficiary, liability balance, decision, receipt or support record is not an implicit prerequisite for executing an independently authorized effect.

**Audience-specific disclosure decision.** Whether a particular recipient may receive a particular protected field, detail or projection is decided separately for that actual audience and output. It applies before the detail is returned through a response, status, error, retry result, dashboard, support surface, trace, metric, alert, export or downstream projection. Authorization to execute or transfer does not imply authorization to see every detail; conversely, inability to disclose a detail does not itself revoke a valid execution authorization.

The two decisions must not be collapsed into one boolean or one undifferentiated UNKNOWN/HELD result. The existing policy/authority remains the source of each decision. B87 does not prescribe a new policy API or a new runtime representation.

### 15.3 Required behavior when disclosure is denied or unknown

When the execution/admission preconditions are satisfied but the current recipient lacks permission to receive one or more protected details:

1. The already-authorized effect follows the existing execution contract. Missing disclosure permission, by itself, must not block, delay, roll back or reclassify that effect as UNKNOWN/HELD.
2. Withhold the unauthorized target identity, owner decision, liability, predecessor, receipt and any dependent protected detail from that recipient.
3. Do not replace the withheld detail with a different value that still reveals target existence, identity, liability, authorization outcome or receipt state. Do not leak it through response shape, status, error, retryability, timing branch, cache, support, trace, metric, alert, export, backup or downstream recipient.
4. Return only an already-permitted, non-target-dependent response, if the existing contract permits one. If no such response is defined, omit the protected output; do not invent a new response field/status/API.
5. Apply O38 coalition/noninterference constraints to the recipient's combined history and all other outputs available to that principal or coalition. A field withheld in one surface must not be inferable by joining another surface.
6. If the recipient's disclosure permission is stale, revoked, ambiguous, missing or conflicting, the affected disclosure remains UNKNOWN / WITHHELD / NOT QUALIFIED. That disclosure result is not automatically an execution hold.

**Narrow execution-contract exception.** Disclosure may also be an execution/admission precondition only where an already-existing, authoritative contract expressly makes that exact disclosure, to that specified recipient, a prerequisite of admission or commit for this exact effect. The dependency must be proven at the correct authority and effect boundary. Do not infer it from general disclosure policy, a dashboard/read privilege, operator practice, a receipt format or a desired UX. Do not add a new disclosure acknowledgement, receipt, API or policy. If such an existing dependency is actually asserted but its contract/currentness cannot be proven, that alleged dependency remains OWNER_UNKNOWN and the effect may be held only on that specific unresolved execution-contract requirement—not merely because general read permission is absent.

### 15.4 B87 correction overlay against B86 — exact affected clauses

The following replacements/interpretations are normative for the B87 candidate. B86 remains unchanged.

**A. B86 §14.3.8 — execution hold list**

Replace the sentence that includes “disclosure authority” in the undifferentiated list of missing conditions that imply “do not dispatch a new B-bound effect” with this separation:

> “If old-effect terminality, attempt/descendant closure, owner policy, preflight permission, canonical identity, positive owner decision, delegation/currentness, both-side liability disposition, immutable pre-admission binding or any other applicable existing execution-contract precondition is unknown or conflicting, preserve UNKNOWN / HELD and do not dispatch a new B-bound effect. Evaluate audience-specific disclosure authorization separately for each protected field or projection. Missing, denied, stale, ambiguous or conflicting disclosure permission withholds that detail and any target-dependent observable for that recipient; it does not by itself block, delay, roll back or reclassify an otherwise authorized effect. Only an already-existing authoritative execution contract that expressly makes the exact disclosure to the specified recipient a precondition of this exact effect may make that disclosure condition an execution hold; no such dependency is inferred or created here.”

**B. B86 T8 — positive control and paired disclosure-negative branch**

T8's execution-positive conditions are limited to:
- successful existing policy preflight without target lookup;
- canonical target resolution within the authorized target scope;
- exact positive owner decision and both-side liability accounting;
- immutable binding before the first commit-capable attempt;
- no prior A-bound effect/attempt/descendant still able to commit;
- separate grant/physical disposition remaining unresolved unless its own authority proves it.

T8 must no longer place disclosure authorization among the universal preconditions for effect execution. Retain the already-existing O38 disclosure requirement as a separate output branch within T8 (not a new trace ID or oracle family):

- **Disclosure-positive branch:** when the actual recipient is authorized for the exact target/decision/liability fields requested, only those authorized details may be disclosed, subject to O38 and currentness.
- **Disclosure-negative branch:** when execution preconditions pass but the recipient is not authorized to see those details, the effect follows the existing execution authority; the protected details and all target-dependent observables are withheld from that recipient. Only an already-permitted non-target-dependent response may be returned. The absence of read/disclosure permission alone does not stop the effect.
- **Contract-specific exception:** if an already-existing authoritative contract expressly requires that exact disclosure to that exact recipient before this effect can be admitted/committed, that proven contract condition remains part of execution eligibility. Do not infer it from the generic disclosure gate.

**C. B86 §14.6 — residual OWNER_UNKNOWN**

Split the final disposition language:
- Missing/stale/revoked/ambiguous/conflicting execution authority, preflight, identity, owner decision, dual-side liability, immutable binding, old-effect terminality or attempt/descendant closure leaves the affected operation/slice OWNER_UNKNOWN / UNKNOWN / HELD / NOT QUALIFIED.
- Missing/stale/revoked/ambiguous/conflicting disclosure permission leaves only the affected detail/projection WITHHELD / UNKNOWN / NOT QUALIFIED for that recipient. It does not alone place an otherwise authorized execution on hold.
- Whether an already-existing effect contract expressly makes a particular disclosure to a particular recipient a commit precondition remains UNKNOWN unless that exact contract is evidenced. Do not manufacture such a dependency.

**D. B86 §14.7 — candidate acceptance predicate**

Separate design acceptance into:
1. **Execution predicate:** existing current OWNER_POLICY authorizes from exact source scope to opaque requested target scope before any target record access; target resolution and positive owner decision follow that preflight; target/decision/liability/effect binding is immutable before the first commit-capable attempt; no distinct B effect can commit while an earlier A-bound effect or descendant remains commit-capable; the existing authorities prove the required liability and other execution dispositions.
2. **Disclosure predicate:** for every protected detail/projection actually returned, the exact recipient is independently authorized for that field/set at the current disclosure boundary; otherwise that detail and target-dependent observables are withheld.
3. **Contract-specific execution dependency:** disclosure is additionally part of the execution predicate only where an already-existing authoritative contract expressly makes that exact disclosure to that exact recipient a prerequisite of this exact effect. The dependency must be proven, not inferred.

The B86-A and B86-B requirements remain unchanged. The new separation changes neither OWNER_POLICY nor the transfer/compensation authority; it only prevents an unrelated disclosure privilege from becoming an implicit execution veto.

### 15.5 Falsifiable Stage-A correction oracle

This correction adds no new case ID or test family. It refines the existing B86-T8 positive control with a paired disclosure-negative branch.

| Branch | Conditions | Required result |
|---|---|---|
| T8 execution-positive / disclosure-positive | All existing execution predicates pass; recipient is also authorized for the requested protected details | Effect may proceed under existing execution authority; only the authorized details may be disclosed, subject to O38/currentness |
| T8 execution-positive / disclosure-negative | All existing execution predicates pass; recipient is not authorized for beneficiary/decision/liability/receipt details; no existing contract makes that disclosure a commit precondition | Effect follows existing execution authority; details and target-dependent observables are withheld; only an already-permitted non-target-dependent response may be returned |
| T8 execution-negative | One or more actual execution predicates fail or remain UNKNOWN/HELD | No new B-bound effect is dispatched; no target-dependent detail or observable is disclosed |
| T8 contract-specific disclosure precondition | An already-existing authoritative contract expressly requires the exact disclosure to the exact recipient before this exact effect can commit; the evidence is current and bound to this effect | That proven contract condition participates in execution eligibility; do not generalize it to other recipients/effects |

**Falsifiable counterexample excluded:** P has current permission to execute an exact A→B transfer, the scope-only preflight and positive owner decision pass, the canonical identity/liability binding is immutable, and every prior A-bound attempt is terminally closed. P is not permitted to view B's identity or liability detail. The earlier B86 wording could hold the effect solely due to the absent disclosure privilege. Under B87, the effect is executed only as the existing execution contract permits; B's protected details and target-dependent status/trace/support/cache/export observables remain withheld from P. No detail is disclosed merely because execution was authorized.

**Falsifiable contract-exception control:** if a pinned existing authoritative execution contract expressly requires a specific disclosure/acknowledgement to recipient R before this exact effect is admitted, the effect remains held until that exact precondition is satisfied. If no such contract is evidenced, reviewers must reject an inferred disclosure dependency. No new acknowledgement or receipt is proposed.

### 15.6 Residual OWNER_UNKNOWN after B87

B87 does not resolve:
- actual deployed current OWNER_POLICY, transfer preflight, owner decision and execution-admission contracts;
- whether any existing effect contract expressly makes a particular disclosure to a particular recipient a commit prerequisite;
- actual audiences, per-field disclosure rules and current authorization/revocation evidence;
- full O38 recipient/coalition/cache/query/support/trace/metric/alert/export/backup/downstream topology;
- exact canonical beneficiary, predecessor/slice, liability, compensation-effect and gross-grant authority relations;
- same-effect durability, sink terminalization and closure of every commit-capable attempt/descendant;
- any post-commit transfer/disposition operation;
- alternate wrappers/call paths and full production/runtime source behavior.

A missing disclosure right is not evidence that an effect is unauthorized. A valid execution decision is not evidence that protected information may be disclosed. If an asserted contract-specific disclosure prerequisite is not proven, it remains UNKNOWN as a claimed dependency; do not convert the general disclosure rule into a universal execution hold. Missing actual execution proof still leaves the operation UNKNOWN/HELD. Missing actual disclosure proof still withholds the affected detail.

### 15.7 Gates, lineage and non-goals

B87 is:
- an immutable proposed additive clarification bound to exact B86 hash 372a31f3c83070232988619c1ca2329c04a85c52bab8923e5797bfb548441ed2;
- not an edit of B86/B85/B84/B83/B82;
- not a new identity, permission, authority, API, receipt, field, schema, status, ACL service, cache service, acknowledgement or test harness;
- not product implementation, source/call-graph/runtime audit, tests, solver/model-check, build, benchmark or VM proof;
- not TaskCtl review_result acceptance, normative adoption, security sign-off or implementation GO.

H1 and H3 must independently review B87 at its exact hash. H2 resource/SRE review remains unavailable because its existing #41 custody task is BLOCKED; B87 does not create an alternate H2 task or bypass. Product gates remain unchanged: Gate 3 NO-GO; Stage B NOT ACCEPTED / NOT QUALIFIED; POC-1 PRE-EXECUTION HOLD / NO TEST RUN; Stage C EXCLUDED; Crosswalk R2/D2 201–386 PARTIAL / BLOCKED / NOT READ; H1 #6293 and H2 #41 BLOCKED; H3 #332 BLOCKED / STRICT NO RESUME.

**B87 candidate acceptance predicate:** the candidate is coherent for Stage-A design only when (1) the B86-A pre-lookup transfer authorization and B86-B immutable-effect/old-attempt closure predicates remain intact; (2) execution eligibility depends only on actual existing execution-contract preconditions; (3) audience-specific disclosure authorization gates only the protected fields/projections actually returned, preserving non-disclosure and O38 noninterference; and (4) disclosure gates execution only when an already-existing authoritative contract expressly makes that exact disclosure to that exact recipient a prerequisite of this exact effect. No such dependency may be invented or inferred.

## Review and implementation boundary

B87 may be used for bounded exact-hash mailbox-only H1 security/privacy and H3 formal/oracle review after all bytes are verified. No reviewer may inspect product/workbench files, acquire leases, change helper TaskCtl/checkpoint/lease state, use database/runtime, execute tests/build/solver, or touch protected/quarantined paths. Do not access Crosswalk R2/D2 201–386, H1 #6293 custody paths, H2 #41 protected lease records or H3 #332 material.

Any later edit requires a new immutable successor and fresh exact-hash reviews. B87 remains PROPOSED / NOT PUBLISHED / NOT FROZEN / NOT ADOPTED / TESTS NOT RUN / NO IMPLEMENTATION GO.

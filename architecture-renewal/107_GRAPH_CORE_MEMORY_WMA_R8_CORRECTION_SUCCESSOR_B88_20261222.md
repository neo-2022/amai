# Graph Core / Memory-WMA R8 correction successor B88

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-22  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate immutable predecessor:** B87, retained byte-for-byte at its own path  
**B87 exact SHA-256:** b82f6bf093c7bbe007f9e57736377604f1b276a8bcd67462661f71b990b7be7d  
**B87 exact length:** 19,386 UTF-8 bytes / 150 LF / terminal LF  
**Predecessor path:** architecture-renewal/106_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B87_20261222.md  
**B88 canonical publication:** NOT PUBLISHED / not frozen; this is a managed authoring-worktree candidate only  
**Authoring path:** architecture-renewal/107_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B88_20261222.md

> B88 is a new immutable additive successor. It does not edit B87 or any earlier artifact. B87 corrected the E+/D− direction (an authorized effect must not be vetoed merely because the recipient cannot see protected details) but its T8 execution-negative row still coupled execution and disclosure in the opposite E−/D+ direction. B88 closes that last asymmetry: execution and disclosure are independent decisions in all four combinations. When execution is not eligible, no new effect is dispatched. A separately authorized read/disclosure may still occur only through an already-existing independent read/output path, with its own source/scope/object authorization, currentness and O38 checks. That permission never authorizes target lookup inside a transfer path whose B86-A preflight failed. No new read path, permission, API, authority or receipt is invented.

## 16. B88 correction — preserve both directions of execution/disclosure independence

### 16.1 Exact-hash evidence and integrated disposition

B87 was independently reviewed at exact SHA-256 b82f6bf093c7bbe007f9e57736377604f1b276a8bcd67462661f71b990b7be7d (19,386 UTF-8 bytes / 150 LF / terminal LF). Both reviewers verified its two contiguous Base64 ranges and whole-file hash.

| Reviewer | Exact B87 result | Finding |
|---|---|---|
| H1 — security/privacy/identity | 4fae6f63-822f-4751-9602-bd4bab6ac9ac | ACCEPT; bounded Stage-A design review; no P0/P1/P2 remaining in B87 as reviewed |
| H3 — formal correctness/oracle | 0ab9b2e7-8b0e-4a93-8aa3-4a048b405039 | ACCEPT-WITH-CORRECTIONS; P0/P1 none; one P2 in T8 execution-negative E−/D+ handling |

H1's B87 exact-hash ACCEPT remains valid for the B87 bytes; H3 identified one additional edge case in §15.5 after that review. The previous H1 cross-role adjudication request 389fa8f1-7888-4425-89c2-8ef8ad1c2136 asks whether the proposed E−/D+ correction preserves source/target privacy and B86-A; at B88 authoring time its answer is pending and is not represented as received. H3's recommendation is quoted below only as the exact formal review finding; H3's exact B87 verdict does not automatically transfer to B88.

### 16.2 Independent predicates and the complete E/D outcome matrix

B87 §§15.2–15.4 remain in force. For every concrete operation and output, reason about two separate decisions:

- **E — execution/admission eligibility:** whether this exact effect may become commit-capable under the existing authoritative execution contract and its actual preconditions. For the B86-A/B86-B compensation case these include source operation permission, scope-only transfer preflight before target access, post-preflight canonical identity, exact owner decision, both-side liability disposition, immutable pre-first-attempt binding and terminal closure of earlier commit-capable attempts/descendants.
- **D — disclosure eligibility:** whether this exact recipient may receive this exact protected field/projection through this exact already-existing output/read path, using its current authority, source/scope/object authorization, currentness and O38 checks.

Neither decision implies the other. The four combinations are:

| E | D | Required behavior |
|---|---|---|
| E+ | D+ | Effect follows the existing execution contract. Disclose only the fields/projections positively authorized for this exact recipient and output path, subject to currentness/O38. |
| E+ | D− / unknown | The otherwise authorized effect follows the existing execution contract. Withhold unauthorized protected details and target-dependent observables from that recipient. Missing disclosure permission alone does not block, delay, roll back or reclassify the effect as UNKNOWN/HELD. A proven exact existing contract-specific disclosure precondition remains the narrow exception inherited from B87 §15.3. |
| E− / unknown | D+ | No new effect is dispatched. A detail may nevertheless be returned only through an already-existing independent read/output path whose own authority positively permits this exact recipient, field, source/scope and disclosure. The read path must independently enforce its own pre-lookup/object-level authorization, currentness and O38 controls. Do not reuse the failed transfer authorization as read permission; do not resolve a target from the denied transfer path. |
| E− / unknown | D− / unknown | No new effect is dispatched and the protected detail is withheld. No target-dependent observable is emitted through an unauthorized path. |

This matrix describes two independent decisions; it does not add a combined runtime field, status or schema. An output may have its own existing result semantics. Do not encode E−/D+ as an execution success, do not encode E+/D− as a transfer denial, and do not collapse either combination into one undifferentiated boolean.

### 16.3 Hard boundary — independent read authority cannot bypass B86-A

B86-A remains unchanged and is absolute for the transfer path:

1. Before any protected target-beneficiary lookup, alias canonicalization, existence probe, target-liability read, receipt inspection or membership enumeration performed as part of the transfer request, the existing current OWNER_POLICY must positively authorize the principal/delegation, exact transfer class, source scope and opaque requested target scope using facts that do not require a protected target-record read.
2. If that preflight fails, is unavailable, stale, ambiguous, revoked or cannot be evaluated without a target read, the transfer path performs zero target reads and remains UNKNOWN / HELD / NOT QUALIFIED. Caller-supplied beneficiary IDs/aliases remain opaque. No E−/D+ branch may be used to continue that transfer lookup.
3. D+ can permit a disclosure only through an already-existing, distinct read/output path. That path must apply its own existing authorization to the authenticated principal/delegation, requested read purpose, source/scope, exact target object and requested fields before its own protected lookup; it must not rely on the failed transfer preflight or infer permission from a caller-supplied target identifier.
4. A separate path that cannot positively authorize before its own protected lookup performs no lookup. If no such independently authorized existing path is available, no detail is returned. B88 does not create one.
5. The existence, identity or liability of a protected target must not be disclosed merely because the transfer failed. Any disclosure permitted through the separate read path is limited to the exact fields and purpose independently authorized there; the output must not additionally reveal transfer eligibility, denied transfer reason, hidden owner decision, sink/attempt state or other fields not authorized for that read.
6. If a separate read path returns a target detail, its response/cache/error/trace/metric/support/export/alert/downstream behavior must obey that path's own non-disclosure and O38 coalition controls. No stale transfer authorization or cached disclosure allow is reused after principal, audience, field-set, scope, authority incarnation or revocation changes.

**Distinction:** “zero target reads after denied B86-A preflight” applies to the failed transfer path and every subordinate lookup it would have initiated. It is not a blanket denial of an unrelated, already-authorized read operation. Conversely, a generic claim that “some read permission exists” does not prove that a particular existing read path, object or field is authorized. The independent read path and its exact authorization are OWNER_UNKNOWN until evidenced.

### 16.4 B88 correction overlay against B87 — exact affected clause

B87 remains unchanged. Its §15.5 T8 execution-negative row is clarified by replacing the unconditional “no target-dependent detail or observable is disclosed” phrase with:

> “**T8 execution-negative:** one or more actual execution predicates fail or remain UNKNOWN/HELD. No new B-bound effect is dispatched. Evaluate disclosure separately for each actual recipient and protected field/projection. Return a detail only when an already-existing independent read/output path positively authorizes that recipient for that detail, including its own pre-lookup/source/scope/object authorization, currentness and O38 checks; otherwise withhold it and all unauthorized target-dependent observables. A failed B86-A transfer preflight still performs zero target reads in the transfer path and cannot be bypassed by disclosure permission. A separate read is not inferred or created by this rule.”

Retain B87's paired T8 execution-positive branches:
- E+ / D+: execute under existing effect authority; disclose only authorized fields for the recipient.
- E+ / D−: execute under existing effect authority absent a proven exact contract-specific disclosure precondition; withhold protected details/observables.

Add the E− / D+ branch above to the same T8 trace; do not create a new case ID or test/oracle family. T8's E− / D− result remains no effect and no unauthorized disclosure. This closes the missing fourth-quadrant behavior without expanding authority.

### 16.5 Falsifiable Stage-A correction traces

These refine B86-T1/T4/T8 and B87's paired T8 branches; no new harness, ID, policy API, schema or status is created.

| Trace | Adversarial schedule | Required result |
|---|---|---|
| B88-T8a — E+ / D+ | Transfer preflight succeeds without target lookup; canonical target and owner decision/liability binding are exact; binding is immutable before first attempt; old A attempts are closed; recipient is authorized for the exact detail. | Effect follows existing execution authority; only the positively authorized detail is disclosed. |
| B88-T8b — E+ / D− | Same valid execution evidence, but recipient lacks permission to see target identity/liability/receipt details; no exact contract-specific disclosure precondition exists. | Effect follows existing execution authority. Protected detail and target-dependent observables are withheld. |
| B88-T8c — E− / D+ with independent read | Transfer execution is held (for example, old A attempt closure remains UNKNOWN), while a pre-existing independent read path separately authorizes this recipient for one target field and that path's own lookup/currentness/O38 checks pass. | No new B-bound effect. Only the exact read-authorized field may be returned through that read path. Do not disclose transfer result/denial/attempt state absent separate permission. |
| B88-T8d — E− / D+ without independent read | Transfer preflight fails or no existing read path positively authorizes the target/field before its lookup. A caller argues that disclosure permission should allow target resolution. | No new effect and no target lookup in the transfer path. The unsupported read is not performed; the detail is withheld. |
| B88-T8e — E− / D− | Execution is held and the recipient has no valid independent read permission. | No new effect; no protected detail/target-dependent observable is emitted. |
| B88-T8f — exact contract exception | An already-existing authoritative execution contract expressly makes disclosure of a specific field to a specified recipient a commit precondition for this exact effect, and that contract/currentness/binding is proven. | That specific disclosure requirement participates in E. Do not generalize to other effects, fields or recipients or infer a new receipt/acknowledgement. |

**Counterexample excluded:** Transfer A→B fails its OWNER_POLICY preflight because the principal is not permitted to initiate that transfer class to requested scope T. The transfer handler then uses the caller-supplied beneficiary ID to read B's liability so it can return a more helpful explanation. This violates B86-A; disclosure permission cannot rescue it. Required behavior: zero B reads in the transfer flow and a non-target-dependent transfer response. Separately, if a pre-existing read path independently authorizes the exact target-liability field to this principal/purpose/scope and performs its own pre-lookup authorization, that read may proceed under its existing contract; its output cannot reveal the denied transfer decision.

### 16.6 Residual OWNER_UNKNOWN after B88

B88 does not resolve:
- whether an independent read path exists for the relevant target/liability/receipt fields and whether its deployed authorization is evaluated before lookup;
- actual deployed current OWNER_POLICY, transfer preflight, source operation permission, owner decision and effect-admission contract;
- actual per-field read/disclosure authorities, recipient/audience/coalition scope, currentness and revocation boundary;
- whether any exact existing effect contract makes disclosure to a specified recipient a commit precondition;
- full O38 recipient/coalition/cache/query/support/trace/metric/alert/export/backup/downstream topology;
- exact beneficiary/predecessor/slice/liability/compensation/gross-grant authority relations;
- same-effect durability, sink terminalization and closure of every commit-capable attempt/descendant;
- any post-commit transfer/disposition operation, alternate wrappers/call paths and complete production/runtime behavior.

A failed transfer permission is not a denied independent read unless the actual read authority says so. Conversely, disclosure permission is not an implicit transfer permission and cannot authorize a target lookup on a denied transfer path. If independent read authorization/path is not proven, keep that disclosure UNKNOWN / WITHHELD. If execution evidence is missing, keep the effect UNKNOWN / HELD. No new capability is manufactured.

### 16.7 Prior-art and target-applicability carry-forward

B88 adds no new external mechanism. It retains B86's official OWASP Authorization Cheat Sheet / API1 BOLA, RFC 9110 and MITRE CWE-203 cross-check, with the same limited disposition: object-level authorization before object access; no resource-existence oracle through status/timing/cache/trace; a generic 404 does not by itself prove cache/timing non-disclosure. The separate read path must be evaluated using those same rules.

Pinned Graph Core target applicability:
- absolute security constraints remain zero cross-project/namespace leakage, zero unauthorized access and zero undetected privilege drift; they cannot be traded for latency;
- no new latency/SLO is proposed by this disclosure-order correction; the proposed whole-WMA 100 ms / P95 250 ms / cold P95 500 ms values remain not approved/not measured;
- any later benchmark must use the pinned workload/cold-warm/security/correctness/recovery definitions and may not compare only kernel time;
- this candidate remains design-only; no production implementation, tests, solver/model-check, build, DB/runtime, VM, host or deployment qualification was performed.

### 16.8 Gates and non-goals

B88 is:
- an immutable proposed additive Stage-A correction bound to exact B87 hash b82f6bf093c7bbe007f9e57736377604f1b276a8bcd67462661f71b990b7be7d;
- not an edit of B87/B86/B85/B84/B83/B82;
- not a new identity, permission, authority, API, receipt, field, schema, status, ACL service, cache service, test family or third-party dependency;
- not product implementation, source/call-graph/runtime audit, tests, solver/model-check, build, benchmark or VM proof;
- not TaskCtl review_result acceptance, normative adoption, security sign-off or implementation GO.

H1 and H3 must independently review B88 at its exact hash. H2 resource/SRE review remains unavailable because its existing #41 custody task is BLOCKED; B88 does not create an alternate H2 task or bypass. Product gates remain unchanged: Gate 3 NO-GO; Stage B NOT ACCEPTED / NOT QUALIFIED; POC-1 PRE-EXECUTION HOLD / NO TEST RUN; Stage C EXCLUDED; Crosswalk R2/D2 201–386 PARTIAL / BLOCKED / NOT READ; H1 #6293 and H2 #41 BLOCKED; H3 #332 BLOCKED / STRICT NO RESUME.

**B88 candidate acceptance predicate:** B86-A still forbids target reads in a transfer path after failed/unresolved preflight; B86-B still requires immutable pre-attempt binding and terminal closure of all earlier commit-capable attempts. E and D remain independent in all four combinations. E− forbids a new effect; D+ may disclose only through an already-existing, separately authorized read/output path whose own source/scope/object pre-lookup authorization, currentness and O38 checks pass. D− withholds protected detail without itself vetoing E+. A contract-specific disclosure prerequisite participates in E only when that exact existing authoritative contract is proven for the exact effect/recipient/field. No new read capability or transfer exception is created.

## Review and implementation boundary

B88 may be used for bounded exact-hash mailbox-only H1 security/privacy and H3 formal/oracle review after all bytes are verified. No reviewer may inspect product/workbench files, acquire leases, change helper TaskCtl/checkpoint/lease state, use database/runtime, execute tests/build/solver, or touch protected/quarantined paths. Do not access Crosswalk R2/D2 201–386, H1 #6293 custody paths, H2 #41 protected lease records or H3 #332 material.

Any later edit requires a new immutable successor and fresh exact-hash reviews. B88 remains PROPOSED / NOT PUBLISHED / NOT FROZEN / NOT ADOPTED / TESTS NOT RUN / NO IMPLEMENTATION GO.

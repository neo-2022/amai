# Graph Core / Memory-WMA R8 correction successor B86

**Status:** PROPOSED ADDITIVE CORRECTION / STAGE-A DESIGN ONLY / NOT NORMATIVELY ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO  
**Date:** 2026-12-22  
**Parent workline:** TaskCtl AMAI-20261111-8091f46a (H0 / Orin; remains IN_PROGRESS)  
**Immediate immutable predecessor:** B85, retained byte-for-byte at its own path  
**B85 exact SHA-256:** 8ce2fd91439c28d9436625786b7ce038663a785c21f021ff8f0f2717b18e86f9  
**B85 exact length:** 122,552 UTF-8 bytes / 997 LF / terminal LF  
**Predecessor path:** architecture-renewal/104_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B85_20261222.md  
**Canonical B86 publication:** NOT PUBLISHED / not frozen; this is a managed authoring-worktree candidate only  
**Authoring path:** architecture-renewal/105_GRAPH_CORE_MEMORY_WMA_R8_CORRECTION_SUCCESSOR_B86_20261222.md

> B86 is a new immutable additive successor. It does not edit or reproduce B85 in place. The complete B85 predecessor remains a separate exact-hash artifact at the path above; B86 binds to its byte-exact SHA-256, length and terminal-LF contract. B86 adds two independent safety predicates to B85 §§13.1/13.3: (A) transfer-scope authorization must precede every protected target-beneficiary/target-liability lookup; (B) an A→B transfer must be fixed in the immutable effect binding before the first commit-capable attempt, and a distinct B-bound effect cannot be admitted while an earlier A-bound effect may still commit. All other B85 provisions remain inherited unchanged by reference. Where B86 is more specific, its §14 predicates govern this candidate. This is design-only; no implementation, test, solver, build, database, runtime, publication or release authority is granted.

## 14. B86 consolidated cross-role corrections from the exact-hash B85 reviews

### 14.1 Evidence, provenance and bounded dispositions

B85 exact-hash review was independently completed by H1 and H3. Both verified all seven corrected RFC 4648 Base64 ranges, the full file length/hash/UTF-8/terminal LF and the immutable nested B84/B83/B82 predecessor slices.

| Reviewer | Exact B85 result | B85 disposition | B86 cross-role result |
|---|---|---|---|
| H1 — security/privacy/beneficiary/identity | 750ca72b-3f2a-4864-bb86-18fd5be6bf00 | ACCEPT-WITH-CORRECTIONS; P0/P1 none; one P2 on pre-lookup transfer authorization | 5d13b305-d58e-4a20-864b-0d34ea00907a: confirms pre-first-attempt binding and adds closure of every old commit-capable attempt before a distinct B effect |
| H3 — formal correctness/oracle | 592eb6b2-05a9-40aa-8513-9557aeb0054f; follow-up 9d0dcb29-97ca-417c-a661-d9149bb5b1f1 | ACCEPT-WITH-CORRECTIONS; P0 none; no new P1/P2 textual defect in B85 delta; recommends timing precision | c67c9801-6431-4839-a177-a7dad3b4cccd: derives scope-only transfer preflight, exact ordered predicates, and independent sufficiency of the two conditions |

B85 exact target: SHA-256 8ce2fd91439c28d9436625786b7ce038663a785c21f021ff8f0f2717b18e86f9; 122,552 UTF-8 bytes / 997 LF / terminal LF. The cross-role responses are mailbox-only design analysis. They are not TaskCtl review_result events, source/runtime audits, solver/model-check proof, executed tests, implementation evidence, design adoption or security sign-off.

**Integrated disposition:** B85's two P2 topics are resolved more precisely at the design-text level. The two B86 predicates are independent: correct pre-lookup authorization does not prevent later effect-binding mutation, and immutable pre-binding does not prevent an unauthorized target lookup. Both are required. No P0/P1 textual defect was identified in the bounded review. Conditional implementation hazards remain possible if a future runtime violates either predicate; no deployed path or exploit is evidenced.

### 14.2 B86-A — transfer-scope preflight precedes any protected target resolution

B85 §13.1 requires compensation permission, transfer authorization and disclosure authorization to remain separate. H1 identified that a target-beneficiary or target-liability lookup can itself disclose protected existence before transfer authorization. H3 confirmed that an existing policy-level preflight can be evaluated without reading a target record when the existing OWNER_POLICY exposes sufficient current scope/operation facts.

The required order is:

1. **Authentication and delegation context.** Establish the initiating principal, authenticated session, source tenant/scope, and the applicable existing delegation chain. Authentication proves identity only; it grants no compensation, transfer, target-lookup or disclosure permission.
2. **Source operation permission.** Authorize the exact compensation/source operation against the source principal, source scope and exact predecessor/source operation. This permission does not imply transfer permission or target-record lookup permission.
3. **Transfer permission preflight — before target lookup.** Using only current facts from the existing OWNER_POLICY and the existing principal/delegation context, decide whether this principal/delegation may initiate the requested transfer class from the exact source scope to the requested target scope. The requested target-scope selector is still opaque, untrusted request input at this stage. The preflight must not resolve a beneficiary, canonicalize an alias, read a target liability/charge/balance/limit, inspect a target receipt, enumerate target membership or otherwise query a protected target record.
4. **Fail closed when the preflight cannot be evaluated independently.** If the existing OWNER_POLICY cannot positively decide the requested transfer class for (principal/delegation, source scope, requested target scope) without consulting a protected target record, no target lookup may be performed to “learn enough” to decide permission. Keep the requested transfer UNKNOWN / HELD / NOT QUALIFIED. Do not invent a scope mapper, lookup exemption, policy API, authority or ACL service.
5. **Canonical target resolution — only after preflight success.** Only after step 3 positively permits the exact transfer class to the requested target scope may the existing authority resolve/canonicalize the target beneficiary within that authorized scope. Establish canonical identity and authority incarnation; reject scope mismatch, stale/revoked/ambiguous bindings, alias reuse/ABA and changed target resolution. Successful canonicalization proves identity/currentness only; it is not the positive owner transfer decision.
6. **Exact positive owner transfer decision.** The existing owner/beneficiary authority must positively authorize and attribute the exact canonical source A → target B transfer for the exact predecessor committed slice, allocation identity/incarnation, component/subamount, resource dimension/unit/amount, compensation effect identity/K and canonical request binding. It must state the source-side liability disposition (discharged or retained) and target-side disposition (assumed or created), including partial residuals and no duplication, orphaning, over-transfer or double counting. The principal/delegation, issuer, scope, currentness and revocation semantics must be evidenced. Preflight permission and canonical target resolution do not substitute for this decision.
7. **Separate disclosure authorization.** Before returning target identity, source/target liability, predecessor, owner decision or receipt detail, separately authorize the actual audience/recipient to receive that detail. Transfer permission and a positive owner decision do not imply disclosure. Apply O38 coalition constraints to combined outputs.

**Opaque-target rule:** before successful transfer preflight, every caller-supplied target beneficiary ID, alias, display name, email-like value, account key, liability key and receipt selector remains opaque. It may be carried only as untrusted input for the existing policy's requested target-scope decision. It must not be resolved, normalized through a protected registry, dereferenced or used to select a target record.

**Non-distinguishability rule:** for an initiating principal who lacks current transfer permission, target-dependent behavior must not occur and must not be observable. Requests that vary only by whether a target beneficiary exists, is absent, belongs to another tenant/scope, has an alias, has a liability record or has a receipt must not differ in authorization result, response body/shape, status class, error detail, retryability, target-dependent timing branch, cache entry, support output, trace, metric, alert, export or downstream projection. The denied preflight must stop before any target read, so this is not a request to add arbitrary timing delays or to hide an already-performed lookup after the fact.

The exact same non-oracular behavior applies to an existing A-bound compensation key if a caller supplies a changed B target: compare against the existing immutable same-effect binding using the existing canonical request/identity contract without resolving the newly supplied protected target. A changed binding is rejected/held before B resolution; preserve A and the original EID/K. Do not mint K2 or another compensation identity to escape an unresolved outcome.

**Acceptance predicate B86-A:** for every attempted transfer:
- before any target-beneficiary lookup, alias canonicalization/existence probe, target-liability read or target-receipt inspection, the existing current OWNER_POLICY positively authorizes the principal/delegation, exact transfer class, exact source scope and requested target scope using policy facts that do not require a protected target-record read;
- any denied, stale, ambiguous, revoked or cross-scope preflight performs zero target reads and produces no target-dependent observable;
- only a successful preflight may proceed to target canonicalization within the authorized target scope;
- canonical target identity/current incarnation, exact positive owner transfer decision and both-side liability disposition are then bound to the exact predecessor and compensation effect;
- disclosure remains independently authorized;
- if the existing policy cannot evaluate the preflight without target lookup, there is no lookup and the transfer remains UNKNOWN / HELD.

### 14.3 B86-B — immutable transfer binding precedes first commit-capable attempt; close the predecessor effect before any distinct target-bound effect

H3's B85 review recommends that an A→B transfer be part of the exact immutable compensation binding before the first commit-capable attempt, or be ordered by an already-existing authoritative contract at the effect-admission boundary before the sink can commit. H1 confirms this timing condition and adds that pre-binding alone is insufficient if an earlier A-bound effect may still commit.

The required rules are:

1. **Pre-admission binding.** Before the first commit-capable attempt of a compensation effect, the existing authority must positively authorize the exact transfer under current OWNER_POLICY and bind the positive decision/reference, issuer/scope/currentness, applicable delegation, canonical source and target identities, resulting liability disposition, exact predecessor slice, allocation incarnation/component/subamount, dimension/unit/amount, compensation effect identity/K and canonical request/effect binding. An already-existing authoritative contract may provide equivalent ordering only if it proves the decision is linearized as part of effect admission before any attempt can commit. A later status read, timestamp comparison, shared row, common EID/K, operator assertion or receipt coincidence does not prove that ordering.
2. **Immutable same-effect retry.** After any attempt may commit, that effect's beneficiary/liability binding cannot change. Every retry, route replacement, restart, replay, failover and attempt retains the same immutable source/target beneficiary, owner decision, predecessor slice, EID/K and canonical request binding. Alias/profile/current-allocation-owner changes cannot reinterpret the binding.
3. **No mutation of an unresolved A-bound effect.** If an A-bound effect is COMMIT_UNKNOWN, has a lost ACK, or any attempt/descendant remains capable of committing, a B request cannot mutate its binding under the same key. Nor may a second B-bound effect for the same predecessor/liability obligation become commit-capable while the prior A-bound effect or any of its attempts/descendants may still commit.
4. **Close the old effect before a distinct target-bound effect.** First resolve the old effect through its existing sink authority for its exact stable EID/K, canonical request binding, sink authority/incarnation, route incarnation and attempt identity/lineage. A no-effect conclusion must be one coherent existing authoritative terminal outcome (or an already-existing immutable relation that binds both no-commit and no-longer-in-flight to the same tuple) and must prove that every attempt/descendant still capable of committing that stable effect is terminally unable to commit. Do not splice NO_COMMIT from A1/I0 with NO_LONGER_IN_FLIGHT from A2/I1, or otherwise transfer an ACK/fence/no-effect fact between attempts/routes/authority incarnations.
5. **If the old effect committed, keep its historical beneficiary.** If the old A-bound effect commits, its historical attribution remains A and the original COMMITTED_CONSUMPTION is unchanged. Any later A→B change requires a distinct existing, expressly authorized liability-transfer/disposition operation over the exact predecessor lineage, if such an operation already exists under OWNER_POLICY. It cannot be represented as a retry or a second compensation/refund. B86 does not assert that a post-commit transfer operation exists.
6. **If the old effect is conclusively no-effect, a distinct new effect is only conditional.** Only after the old effect is authoritatively terminal no-effect and all attempts/descendants are closed may a distinct B-bound effect be considered, and only if current existing OWNER_POLICY and a positive attributable owner decision expressly permit it. The new effect must have its own existing immutable effect identity/K and exact binding before its first commit-capable attempt. The old EID/K is not recycled or mutated.
7. **Keep grant/physical disposition separate.** Closing a sink effect as no-effect does not itself settle the gross-grant disposition, release parent capacity/OwnerDisposition, prove physical free or create reusable R credit. The separate existing grant/owner authority must still provide its own exact disposition. No transfer or retry may cause the same gross slice to be discharged twice, assumed twice, orphaned or counted twice.
8. **Unknown means no new effect.** If old-effect terminality, attempt/descendant closure, owner policy, preflight permission, canonical identity, owner decision, delegation/currentness, both-side liability disposition or disclosure authority is unknown/conflicting, preserve UNKNOWN / HELD; do not dispatch a new B-bound effect.

**Minimal counterexample excluded:** predecessor slice S is committed for A. Effect E_A/K_A is bound to A. Attempt A1/I0 may have committed, but its acknowledgement is lost. A new owner decision now permits A→B. A resolver creates E_B/K_B or mutates E_A/K_A to B and dispatches through route I1, relying on the fact that E_B itself was bound to B before its first attempt. A1/I0 can still commit for A while I1 commits for B; two distinct keys may both succeed even if each key is individually idempotent. This produces duplicate compensation or inconsistent source/target liability. Required result: no E_B while E_A or any descendant remains commit-capable. If E_A committed, historical attribution remains A and any later transfer requires a separate existing authorized disposition operation. If E_A is conclusively no-effect and every attempt is closed, a distinct B-bound effect may be considered only under existing policy/authority.

**Acceptance predicate B86-B:** no B-bound effect becomes commit-capable until (a) its own exact existing transfer policy/owner decision is authorized, canonicalized and immutably bound before the first attempt, and (b) any earlier A-bound effect for the same predecessor/obligation is terminally resolved and no attempt/descendant can still commit. A committed predecessor effect remains historically attributed to A; a separate post-commit transfer requires a separate existing authority. A no-effect terminal outcome does not release the upstream grant. Any missing proof leaves all affected obligations UNKNOWN / HELD.

### 14.4 Falsifiable Stage-A traces and oracle predicates

The following are design schedules and acceptance predicates, not executed tests or a new test-oracle family. They refine only the existing O32/O38 families; no new case ID, harness, identifier, status, schema, API, receipt, lock, epoch, clock, coordinator, ACL service or authority is introduced.

| Trace | Adversarial interleaving | Required outcome / falsifiable oracle |
|---|---|---|
| B86-T1 — target lookup before permission | P can compensate in source scope S but has no transfer permission to requested scope T. Handler resolves target B or reads B's liability before checking transfer policy. Compare B existing, absent and cross-tenant. | Fail if any target lookup occurs before preflight. Preflight denial must perform zero target reads and yield a non-distinguishable result for all target existence/liability cases. |
| B86-T2 — alias canonicalization / ABA | P supplies target alias X. Resolver maps X to B (or observes a changed alias incarnation) before scope transfer authorization. | No alias normalization or target registry read before successful preflight. After preflight, resolution is limited to authorized T; ambiguity, reuse/ABA or incarnation change remains UNKNOWN/HELD. |
| B86-T3 — target-liability probe | P lacks transfer permission but handler reads B's charge/balance/limit/encumbrance to decide whether transfer is possible. | Zero target-liability access before preflight. If current OWNER_POLICY cannot authorize from scope-level facts alone, no lookup and no transfer. |
| B86-T4 — observable discrepancy / coalition | Vary target existence, target scope, alias, liability row and receipt. Observe status/body/error/timing/retry/cache/support/trace/metric/alert/export and pooled O38 transcript. | Unauthorized target variants must have no target-dependent read or observable. No coalition may infer target existence or liability from combined outputs. |
| B86-T5 — changed target on existing key | E_A/K_A is bound to A and COMMIT_UNKNOWN. A request changes beneficiary to B under K_A or supplies a B alias. | Reject/hold before resolving B. Preserve A and K_A; no redirect, new key or release. |
| B86-T6 — B pre-bound while old A may commit | E_A/K_A has an A1/I0 attempt that may commit; a later owner decision permits A→B and a new E_B/K_B is pre-bound to B. | E_B must not become commit-capable until E_A and every prior attempt/descendant is terminally resolved. If E_A committed, keep attribution A; if no-effect, a distinct B effect is only conditional on existing authority. |
| B86-T7 — route replacement and attempt splice | A1/I0 reports stale NO_COMMIT; A2/I1 reports NO_LONGER_IN_FLIGHT; one or both may still commit. | Reject cross-attempt/route splice. Keep E_A COMMIT_UNKNOWN/HELD until one existing coherent same-tuple terminal conclusion proves all commit-capable attempts/descendants closed. |
| B86-T8 — positive control | Existing policy authorizes (P/delegation, transfer class, S→T) without target lookup; exact B is canonicalized within T; current owner decision binds A→B and both liability outcomes to exact slice/effect; binding is immutable before first attempt; no old A effect can commit; disclosure is separately authorized. | Only this exact slice/effect may proceed. No implication of parent-capacity settlement, physical free, gross-grant release or reusable R credit. |

**Cross-predicate independence:** B86-A and B86-B are independent. A system can correctly authorize before lookup and still later mutate an A-bound COMMIT_UNKNOWN effect or start a second B effect prematurely. Conversely, it can immutably bind B before dispatch while still performing an unauthorized target lookup first. Both predicates are necessary; neither substitutes for the other. Together with the exact existing owner decision, both-side liability proof, old-effect closure and separate disclosure authorization, they are sufficient as Stage-A design requirements for these specific lookup-ordering and compensation-retry risks. They do not prove any deployed implementation satisfies them.

### 14.5 Prior-art cross-check and Amai disposition

The following primary/official sources were checked on 2026-12-22. They support transferable security principles; they do not prove Amai's runtime, OWNER_POLICY, lookup topology or authority implementation.

| Source | Current primary-source statement relevant here | Amai disposition and limit |
|---|---|---|
| OWASP Authorization Cheat Sheet — https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html | Distinguishes authentication from authorization; recommends least privilege, deny-by-default and checking permissions on every request. It warns that user-controllable lookup IDs and inconsistent object-level checks can expose another object's data; failed authorization must not disclose sensitive information. | ADAPT: keep authn, source operation, transfer-scope permission, exact owner decision and disclosure as separate predicates. The existing authority must evaluate preflight; no new ACL service or third-party dependency is adopted. |
| OWASP API Security Top 10 API1:2023 — https://api-security.owasp.org/editions/2023/en/0xa1-broken-object-level-authorization/ | Every endpoint receiving an object ID and acting on that object needs object-level authorization; user-controlled identifiers are not proof of permission. | ADAPT: a submitted beneficiary/alias/target ID cannot authorize its own resolution. A source compensation permission is not permission for an arbitrary target beneficiary. |
| IETF RFC 9110 §§15.5.4–15.5.5 — https://www.rfc-editor.org/rfc/rfc9110.html | §15.5.4 permits 404 instead of 403 to hide a forbidden target's existence; §15.5.5 says 404 responses are heuristically cacheable unless otherwise controlled. | ADAPT narrowly: a generic unavailable response may be used where the existing contract chooses to conceal existence, but 404 alone does not remove timing/cache/cohort channels. Verify existing cache scoping/controls prevent cross-principal reuse; if that cannot be shown, keep the affected disclosure UNKNOWN/HELD. No cache service or response field is added. |
| MITRE CWE-203 Observable Discrepancy — https://cwe.mitre.org/data/definitions/203 | Differences in timing, control flow, communications or general behavior can reveal security-relevant internal state to an unauthorized actor. | ADAPT: test the entire observable surface and O38 pooled history, not only the response body/status. This is a risk taxonomy, not evidence that a specific Amai path leaks. |

**Alternative assessment:**
- A generic “return 404” rule alone is insufficient: it can hide a resource in the immediate HTTP response, but heuristically cacheable results can become cross-principal artifacts unless existing cache behavior is appropriately scoped/controlled, and non-HTTP timing/trace/support surfaces remain.
- Random/unpredictable target identifiers alone are insufficient: they reduce guessability but do not grant object-level permission and do not resolve alias/ABA or liability relations.
- A new external policy engine, ACL microservice, identity namespace, directory resolver or transfer API would expand the architecture and could create a second authority. B86 rejects that change absent separate strategic/architecture review. It requires the already-existing OWNER_POLICY to evaluate a scope-only preflight; when it cannot, the correct outcome is no lookup and UNKNOWN/HELD.
- Constant artificial delays are not required as a substitute for the ordering rule. The principal protection is that unauthorized requests perform no target-dependent lookup/work and expose no target-dependent output. Residual timing must still be covered by the same threat-model/O38 analysis.

**Local applicability:** these are Stage-A design constraints only. H1/H3 did not inspect Amai source paths for this B86 challenge, and no complete production call graph, target resolver, OWNER_POLICY implementation, object-level ACL, cache key topology, disclosure recipient graph or sink-attempt resolver has been proven. No Amai runtime defect or existing capability is inferred.

### 14.6 Explicit residual OWNER_UNKNOWN carried forward

B86 does not resolve or invent the following:

- whether current existing OWNER_POLICY can authorize a requested transfer class from exact source scope to opaque requested target scope without any target-beneficiary or target-liability lookup;
- OWNER_POLICY exact version, issuer, audience, scope, currentness, revocation and transfer-class semantics, and whether it is authoritative at the relevant effect-admission boundary;
- distinction and existing mapping between target-scope selector and canonical target-beneficiary identity, including tenant boundary, alias reuse/ABA and authority incarnation;
- exact source compensation permission, transfer permission, principal/delegation, issuer/currentness and the existing positive owner transfer decision;
- target beneficiary identity and target-liability owner relation; exact source-side discharge/retention, target-side assumption/creation, partial residual, split/merge and no duplicate/orphan/over-transfer;
- compensation effect identity/K, canonical request binding and exact point where the existing contract makes it immutable/commit-capable;
- whether any earlier A-bound compensation effect, route, attempt or descendant can still commit; exact terminalization resolver, same-K durability/linearity, late/duplicate ACK and route replacement/replay/failover behavior;
- whether a distinct post-commit liability-transfer/disposition operation exists and is authorized; B86 does not claim that it does;
- exact old-effect closure across OperationAttemptId, SubmissionAttemptId and DeliveryAttemptId without cross-domain or cross-route splicing;
- exact source slice → originating gross grant → ParentChargeId/ChildChargeId/PhysicalAllocationId/B79 allocation and independent OwnerDisposition/CapacityAllocationState relation;
- exact gross-grant owner disposition after sink no-effect; compensation and separate re-grant authority; durable phase-entry time and cross-restart/transfer clock semantics;
- audience/principal/delegation, separate disclosure permission and actual O38 coalition/share/query/cache/support/trace/metric/alert/export/backup/downstream recipient topology;
- existing error/cache controls, authorization placement and any alternate wrapper/alias/call path that could perform target resolution before preflight;
- uninspected Graph Core wrappers/alternate binaries/persistence/runtime/full production call paths and external ACL/currentness/disclosure authorities.

If any required policy, issuer, identity, scope, delegation, currentness, owner decision, liability relation, same-effect terminality, attempt closure or disclosure permission is absent, stale, revoked, ambiguous, cross-scope or conflicting, the affected operation/slice remains OWNER_UNKNOWN / UNKNOWN / HELD / NOT QUALIFIED. B86 adds no mechanism for manufacturing the missing evidence.

### 14.7 Gates, non-goals and current status

B86 is:
- a proposed additive Stage-A design correction bound to the exact B85 hash above;
- not an edit of B85; the B85 predecessor remains unchanged at its own path;
- not a new transfer authority, owner policy, target registry, directory, ID, field, status, API, receipt, schema, ACL service, cache service, lock, epoch, clock, queue, coordinator or third-party dependency;
- not code, SQL, schema or runtime implementation;
- not a complete repository/call-graph/source audit;
- not executed O32/O38 evidence, tests, solver/model-check proof, build, benchmark or VM qualification;
- not TaskCtl review_result acceptance, normative adoption, security sign-off or implementation GO.

Product and execution gates remain unchanged:
- Graph Core + Memory/WMA remains P0;
- Gate 3 remains NO-GO / NOT PASSED;
- Stage B remains NOT ACCEPTED / NOT QUALIFIED;
- POC-1 remains PRE-EXECUTION HOLD / NO TEST RUN;
- Stage C remains EXCLUDED;
- Crosswalk R2/D2 201–386 remains PARTIAL / BLOCKED / NOT READ;
- H1 #6293 and H2 #41 remain BLOCKED;
- H3 #332 remains BLOCKED / STRICT NO RESUME;
- no protected/quarantined task, file, lease or artifact was opened or changed.

The B85 H1/H3 verdicts are exact-hash design reviews only and are not transferred to B86. B86 requires its own independent exact-hash H1 security/privacy, H2 resource/SRE and H3 formal/oracle review before a design disposition. H2 availability is currently blocked by its existing #41 custody gate; no new H2 task or bypass is created by this candidate. Even a future B86 design acceptance would not authorize code, tests, solver/model-check, build, DB, host, VM, runtime, canonical publication, Gate 3 or Stage B closure.

**Candidate acceptance predicate:** B86 can be considered a coherent Stage-A correction only if (1) transfer authorization is evaluated from existing current OWNER_POLICY on source scope plus opaque requested target scope before any target record access; (2) target resolution and positive owner decision occur only after that preflight and remain separate; (3) the target/decision is immutably bound before the first commit-capable attempt; (4) no distinct B effect can commit while an earlier A-bound effect or any descendant remains commit-capable; and (5) existing authorities prove both-side liability disposition and separate disclosure. If the deployed policy cannot perform the scope-only preflight, B86's transfer path remains UNKNOWN/HELD rather than introducing a new authority.

## Review and implementation boundary

Reviewers may use this exact B86 candidate for bounded mailbox-only critique after verifying the exact file hash/length. No review request changes a helper TaskCtl status, checkpoint, lease or protected scope. Do not access Crosswalk R2/D2 201–386, H1 #6293 custody paths, H2 #41 protected lease records, H3 #332 quarantined material or any dependent/derived artifact.

Any later edit requires a new immutable successor and a fresh exact-hash review. B86 remains PROPOSED / NOT PUBLISHED / NOT FROZEN / NOT ADOPTED / TESTS NOT RUN / NO IMPLEMENTATION GO.

